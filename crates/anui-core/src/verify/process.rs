//! Child processes with a time limit, a clean environment and no surviving children.

use crate::contract::{Context, Diagnostic, Result};
use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Everything a build tool or driver needs from the caller's environment. Anything else, such as
/// tokens, stays behind.
const PASS_ENV: [&str; 12] = [
    "PATH",
    "HOME",
    "USER",
    "TMPDIR",
    "CARGO_HOME",
    "RUSTUP_HOME",
    "XDG_CACHE_HOME",
    "PLAYWRIGHT_BROWSERS_PATH",
    "CMAKE_PREFIX_PATH",
    "SYSTEMROOT",
    "USERPROFILE",
    "LOCALAPPDATA",
];

pub struct Job<'a> {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub cwd: &'a Path,
    pub env: Vec<(&'a str, String)>,
    pub timeout: Duration,
    /// Receives stdout and stderr together.
    pub log: PathBuf,
    /// Receives stdout alone when set.
    pub stdout: Option<PathBuf>,
}

impl<'a> Job<'a> {
    pub fn new(program: impl Into<PathBuf>, cwd: &'a Path, log: PathBuf) -> Self {
        Job {
            program: program.into(),
            args: vec![],
            cwd,
            env: vec![],
            timeout: Duration::from_secs(60),
            log,
            stdout: None,
        }
    }
    pub fn args<S: Into<OsString>>(mut self, args: impl IntoIterator<Item = S>) -> Self {
        self.args.extend(args.into_iter().map(Into::into));
        self
    }
    pub fn env(mut self, key: &'a str, value: impl Into<String>) -> Self {
        self.env.push((key, value.into()));
        self
    }
    pub fn timeout(mut self, seconds: u64) -> Self {
        self.timeout = Duration::from_secs(seconds);
        self
    }

    /// Run to completion. A nonzero exit or a timeout is an error that quotes the log.
    /// Returns the most memory the process itself used, in megabytes, where the system tells.
    pub fn run(self) -> Result<Option<f64>> {
        let name = self.program.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let log = File::create(&self.log).context("io.write", self.log.display())?;
        let err = log.try_clone().context("io.write", self.log.display())?;
        let out = match &self.stdout {
            Some(p) => File::create(p).context("io.write", p.display())?,
            None => log,
        };
        let mut cmd = Command::new(&self.program);
        cmd.args(&self.args).current_dir(self.cwd).stdin(Stdio::null()).stdout(out).stderr(err).env_clear();
        cmd.envs(PASS_ENV.iter().filter_map(|k| Some((k, std::env::var_os(k)?))));
        cmd.env("LANG", "C.UTF-8").envs(self.env.iter().map(|(k, v)| (k, v)));
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
        let mut child = cmd.spawn().map_err(|e| {
            Diagnostic::new("tool.missing", format!("cannot start `{name}`: {e}"))
                .subject(&name)
                .fix("run `anui doctor`")
        })?;

        #[cfg(unix)]
        let watcher = watch(child.id());

        let deadline = Instant::now() + self.timeout;
        let mut peak = None;
        let status = loop {
            peak = peak_memory(child.id()).or(peak);
            if let Some(status) = child.try_wait().context("process.wait", &name)? {
                break Some(status);
            }
            if Instant::now() >= deadline {
                break None;
            }
            std::thread::sleep(Duration::from_millis(5));
        };
        #[cfg(unix)]
        if let Some(mut w) = watcher {
            let _ = w.kill();
            let _ = w.wait();
        }
        // Also after a normal exit: a driver must not leave helpers behind.
        kill_group(&mut child);
        match status {
            Some(s) if s.success() => Ok(peak),
            Some(s) => Err(Diagnostic::new("process.failed", format!("`{name}` failed ({s})\n{}", tail(&self.log)))
                .subject(name)
                .into()),
            None => Err(Diagnostic::new(
                "process.timeout",
                format!("`{name}` was stopped after {} s\n{}", self.timeout.as_secs_f32(), tail(&self.log)),
            )
            .subject(name)
            .into()),
        }
    }
}

/// A driver has a group of its own, so Ctrl-C does not reach it, and an ANUI that was killed cannot
/// stop it. This helper can: its input closes when ANUI ends, for whatever reason.
#[cfg(unix)]
fn watch(group: u32) -> Option<Child> {
    let mut cmd = Command::new("/bin/sh");
    cmd.args(["-c", &format!("read _; kill -9 -{group}")]).env_clear();
    cmd.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
    std::os::unix::process::CommandExt::process_group(&mut cmd, 0);
    cmd.spawn().ok()
}

#[cfg(unix)]
fn kill_group(child: &mut Child) {
    if let Some(pid) = rustix::process::Pid::from_raw(child.id() as i32) {
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
    }
    let _ = child.wait();
}

// shortcut: only the direct child is stopped here, use a job object once Windows is supported.
#[cfg(not(unix))]
fn kill_group(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Highest resident memory so far, from Linux's process table.
fn peak_memory(pid: u32) -> Option<f64> {
    let text = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
    let line = text.lines().find_map(|l| l.strip_prefix("VmHWM:"))?;
    Some((line.trim().strip_suffix(" kB")?.trim().parse::<f64>().ok()? / 1024.0 * 10.0).round() / 10.0)
}

/// Last lines of a log, enough to act on without flooding the caller.
fn tail(log: &Path) -> String {
    let text = String::from_utf8_lossy(&std::fs::read(log).unwrap_or_default()).into_owned();
    let lines: Vec<_> = text.lines().filter(|l| !l.trim().is_empty()).collect();
    lines[lines.len().saturating_sub(20)..].join("\n")
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// The grandchild is reaped by init, so allow a moment.
    fn ends(pid: i32) -> bool {
        (0..100).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            rustix::process::test_kill_process(rustix::process::Pid::from_raw(pid).expect("a process ID is not 0"))
                .is_err()
        })
    }

    /// Not a test: the process that the next test kills.
    #[test]
    #[ignore = "helper of a_driver_dies_with_anui"]
    fn helper_runs_a_driver() {
        let Some(dir) = std::env::var_os("ANUI_TEST_DIR").map(PathBuf::from) else { return };
        let script = "echo $$ > pid.new && mv pid.new pid && exec sleep 60";
        let _ = Job::new("sh", &dir, dir.join("log")).args(["-c", script]).run();
    }

    #[test]
    fn a_driver_dies_with_anui() {
        let dir = tempfile::tempdir().unwrap();
        let mut anui = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "--ignored", "verify::process::tests::helper_runs_a_driver"])
            .env("ANUI_TEST_DIR", dir.path())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let pid = (0..500).find_map(|_| {
            std::thread::sleep(Duration::from_millis(10));
            std::fs::read_to_string(dir.path().join("pid")).ok()
        });
        anui.kill().unwrap();
        anui.wait().unwrap();
        let pid = pid.expect("the driver started").trim().parse().unwrap();
        assert!(ends(pid), "driver {pid} survived");
    }

    #[test]
    fn a_hanging_driver_dies_with_its_children() {
        let dir = tempfile::tempdir().unwrap();
        let pid_file = dir.path().join("pid");
        let script = format!("sleep 60 & echo $! > {}; wait", pid_file.display());
        let mut job = Job::new("sh", dir.path(), dir.path().join("log")).args(["-c", &script]);
        job.timeout = Duration::from_millis(300);
        let started = Instant::now();
        let err = job.run().unwrap_err();
        assert_eq!(err.0[0].code, "process.timeout");
        assert!(started.elapsed() < Duration::from_secs(5));

        let pid: i32 = std::fs::read_to_string(pid_file).unwrap().trim().parse().unwrap();
        assert!(ends(pid), "child {pid} survived");
    }

    #[test]
    fn secrets_in_the_environment_do_not_reach_children() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("out");
        // CARGO_MANIFEST_DIR is always set under `cargo test` and is not on the allowlist.
        assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
        let mut job = Job::new("env", dir.path(), dir.path().join("log"));
        job.stdout = Some(out.clone());
        job.run().unwrap();
        let env = std::fs::read_to_string(out).unwrap();
        assert!(env.contains("PATH=") && !env.contains("CARGO_MANIFEST_DIR"), "{env}");
    }
}
