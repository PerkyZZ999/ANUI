//! Parent side of Code Mode: starts the runner, answers its calls, and enforces the limits.

use crate::runner::{self, Message, OUTPUT, SCRIPT_TIME, Start};
use crate::{Outcome, sdk};
use anui_core::contract::Context;
use anui_core::{Diagnostic, Error, Result, Status};
use schemars::JsonSchema;
use serde::Serialize;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::{Duration, Instant};

pub const MAX_CALLS: usize = 100;
/// Longest message from the runner. Escaping can double the size of the output.
const MAX_LINE: u64 = 4 * OUTPUT as u64;

#[derive(Debug, Serialize, JsonSchema)]
pub struct Executed {
    /// What the program returned. Text cut from its JSON form when `truncated` is true.
    pub value: Value,
    pub truncated: bool,
    pub logs: Vec<String>,
    pub calls: Vec<Called>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct Called {
    pub function: String,
    pub status: Status,
}

/// Kills the runner however this function ends.
struct Runner(Child);

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn start() -> Result<Runner> {
    // On Linux this path works even after the file was replaced by an update.
    let exe = if cfg!(target_os = "linux") {
        PathBuf::from("/proc/self/exe")
    } else {
        std::env::current_exe().context("execute.failed", "runner")?
    };
    let child = Command::new(exe)
        .arg(runner::ARGUMENT)
        .env_clear()
        .current_dir(if cfg!(windows) { "C:\\" } else { "/" })
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .context("execute.failed", "runner")?;
    Ok(Runner(child))
}

/// Run a program. `cancelled` is asked often, so a client can stop a program that waits.
pub fn execute(program: &str, workspace: &Path, cancelled: &dyn Fn() -> bool) -> Result<Outcome> {
    let fail = |code: &str, message: String| -> Error { Diagnostic::new(code, message).into() };
    let mut runner = start()?;
    let mut input = runner.0.stdin.take().expect("stdin is piped");
    let output = runner.0.stdout.take().expect("stdout is piped");
    let (send, lines) = channel();
    std::thread::spawn(move || {
        let mut output = BufReader::new(output);
        loop {
            let mut line = vec![];
            let read = output.by_ref().take(MAX_LINE).read_until(b'\n', &mut line);
            if !matches!(read, Ok(n) if n > 0) || send.send(line).is_err() {
                return;
            }
        }
    });
    let names = sdk::functions().iter().map(|f| f.name.to_string()).collect();
    let first =
        serde_json::to_string(&Start { program: program.into(), functions: names }).expect("programs serialize");
    // A runner that already failed has a message waiting, so ignore the closed pipe.
    let _ = writeln!(input, "{first}");

    let mut calls: Vec<Called> = vec![];
    let mut used = Duration::ZERO;
    loop {
        // The runner limits itself; the extra second is for a runner that no longer does.
        let since = Instant::now();
        let line = loop {
            if cancelled() {
                return Err(fail("execute.cancelled", "the client cancelled the program".into()));
            }
            if used + since.elapsed() > SCRIPT_TIME + Duration::from_secs(1) {
                return Err(fail(
                    "execute.time",
                    format!("the program used more than {} s of its own time", SCRIPT_TIME.as_secs()),
                ));
            }
            match lines.recv_timeout(Duration::from_millis(50)) {
                Ok(l) => break l,
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => {
                    return Err(fail(
                        "execute.failed",
                        "the program's process ended early, probably at a memory limit".into(),
                    ));
                }
            }
        };
        used += since.elapsed();
        let message = serde_json::from_slice(&line)
            .map_err(|_| fail("execute.failed", "the program sent a message that is too long or invalid".into()))?;
        match message {
            Message::Call { name, args } => {
                if calls.len() == MAX_CALLS {
                    return Err(fail("execute.calls", format!("the program made more than {MAX_CALLS} calls")));
                }
                let answer = sdk::call(&name, &args, workspace).unwrap_or_else(Outcome::from_error);
                calls.push(Called { function: name.clone(), status: answer.status });
                let answer = serde_json::to_string(&answer.envelope(&name)).expect("envelopes serialize");
                let _ = writeln!(input, "{answer}");
            }
            Message::Done { value, truncated, logs } => {
                let value =
                    if truncated { Value::String(value) } else { serde_json::from_str(&value).unwrap_or(Value::Null) };
                // The worst status of all calls, so that a program cannot hide a failure.
                let status = Status::combine(calls.iter().map(|c| c.status).chain([Status::Pass]));
                let mut out = Outcome::new(status, Executed { value, truncated, logs, calls }, String::new());
                if truncated {
                    out.diagnostics.push(
                        Diagnostic::new(
                            "execute.truncated",
                            format!("the returned value is longer than {OUTPUT} bytes"),
                        )
                        .fix("return only the fields you need"),
                    );
                }
                return Ok(out);
            }
            Message::Failed { code, message, logs } => {
                let mut d = Diagnostic::new(&code, message);
                if !logs.is_empty() {
                    d = d.subject(logs.join("\n"));
                }
                return Err(d.into());
            }
        }
    }
}
