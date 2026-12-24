//! The child process that runs one Code Mode program. It gives up every power of a normal process
//! before it reads the program, and talks to the parent in lines of JSON on stdin and stdout.

use rquickjs::{CatchResultExt, CaughtError, Context, Function, Runtime, promise::MaybePromise};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::cell::{Cell, RefCell};
use std::io::{BufRead, Write};
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Hidden first argument that turns `anui` into the runner.
pub const ARGUMENT: &str = "js-runner";

/// Time for the program itself. Waiting for ANUI does not count.
pub const SCRIPT_TIME: Duration = Duration::from_secs(5);
const MEMORY: usize = 64 << 20;
const STACK: usize = 256 << 10;
/// Most bytes of a returned value or of all log lines.
pub const OUTPUT: usize = 64 << 10;
const LOGS: usize = 16 << 10;

/// First line from the parent.
#[derive(Serialize, Deserialize)]
pub struct Start {
    pub program: String,
    pub functions: Vec<String>,
}

/// Every line from the child.
#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Message {
    /// The program calls an SDK function. The parent answers with one line.
    Call {
        name: String,
        args: String,
    },
    Done {
        value: String,
        truncated: bool,
        logs: Vec<String>,
    },
    Failed {
        code: String,
        message: String,
        logs: Vec<String>,
    },
}

/// Runs in the page before the program. Takes copies of what it needs, so that a program that
/// changes `JSON` only confuses itself.
const PRELUDE: &str = r#"(host, log, names) => {
  const { parse, stringify } = JSON
  const api = {}
  for (const name of names) api[name] = (args = {}) => parse(host(name, stringify(args)))
  const text = (v) => (typeof v === 'string' ? v : (stringify(v) ?? String(v)))
  const print = (...a) => log(a.map(text).join(' '))
  globalThis.anui = Object.freeze(api)
  globalThis.console = Object.freeze({ log: print, info: print, warn: print, error: print })
  return (v) => stringify(v) ?? 'null'
}"#;

pub fn main() -> ExitCode {
    if let Err(e) = confine() {
        // Never run a program without the protection that this system should have.
        send(&Message::Failed { code: "execute.sandbox".into(), message: e, logs: vec![] });
        return ExitCode::FAILURE;
    }
    #[cfg(debug_assertions)]
    if std::env::args().nth(2).as_deref() == Some("probe") {
        println!("{}", probe());
        return ExitCode::SUCCESS;
    }
    let Some(start) = read_line().and_then(|l| serde_json::from_str::<Start>(&l).ok()) else {
        return ExitCode::FAILURE;
    };
    send(&run(&start));
    ExitCode::SUCCESS
}

fn read_line() -> Option<String> {
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line).ok().filter(|n| *n > 0)?;
    Some(line)
}

fn send(m: &Message) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{}", serde_json::to_string(m).expect("messages serialize"));
    let _ = out.flush();
}

/// Shorten to at most `max` bytes without splitting a character.
fn cut(s: &mut String, max: usize) -> bool {
    let long = s.len() > max;
    if long {
        s.truncate(s.floor_char_boundary(max));
    }
    long
}

fn run(start: &Start) -> Message {
    let logs = Rc::new(RefCell::new(Vec::<String>::new()));
    let failed =
        |code: &str, message: String| Message::Failed { code: code.into(), message, logs: logs.borrow().clone() };
    let (Ok(rt), begin) = (Runtime::new(), Instant::now()) else {
        return failed("execute.failed", "QuickJS did not start".into());
    };
    rt.set_memory_limit(MEMORY);
    rt.set_max_stack_size(STACK);
    let (waited, late) = (Rc::new(Cell::new(Duration::ZERO)), Rc::new(Cell::new(false)));
    rt.set_interrupt_handler(Some(Box::new({
        let (waited, late) = (waited.clone(), late.clone());
        move || {
            late.set(begin.elapsed().saturating_sub(waited.get()) > SCRIPT_TIME);
            late.get()
        }
    })));
    let Ok(ctx) = Context::full(&rt) else { return failed("execute.failed", "QuickJS did not start".into()) };

    let result = ctx.with(|js| -> Result<String, String> {
        let host = move |name: String, args: String| -> rquickjs::Result<String> {
            let since = Instant::now();
            send(&Message::Call { name, args });
            let answer = read_line();
            waited.set(waited.get() + since.elapsed());
            answer.ok_or(rquickjs::Error::Unknown)
        };
        let log = {
            let logs = logs.clone();
            move |mut line: String| {
                let mut logs = logs.borrow_mut();
                let used: usize = logs.iter().map(|l| l.len() + 1).sum();
                if used < LOGS {
                    if cut(&mut line, LOGS - used) {
                        line.push_str(" [log cut off]");
                    }
                    logs.push(line);
                }
            }
        };
        let evaluate = || -> rquickjs::Result<String> {
            let setup: Function = js.eval(PRELUDE)?;
            let names = start.functions.clone();
            let stringify: Function =
                setup.call((Function::new(js.clone(), host)?, Function::new(js.clone(), log)?, names))?;
            // An async function, so that both `return` and `await` work. On the first line, so that
            // positions in error messages are right.
            let program: Function = js.eval(format!("(async () => {{{}\n}})", start.program))?;
            let value: rquickjs::Value = program.call::<_, MaybePromise>(())?.finish()?;
            stringify.call((value,))
        };
        evaluate().catch(&js).map_err(|e| match e {
            CaughtError::Error(rquickjs::Error::WouldBlock) => {
                "the program waits for a promise that nothing will resolve; there are no timers or events".into()
            }
            // With no memory left, the engine cannot even create the error.
            CaughtError::Value(v) if v.is_null() => "out of memory".into(),
            e => e.to_string(),
        })
    });
    match result {
        Ok(mut value) => {
            let truncated = cut(&mut value, OUTPUT);
            Message::Done { value, truncated, logs: logs.borrow().clone() }
        }
        Err(_) if late.get() => {
            failed("execute.time", format!("the program used more than {} s of its own time", SCRIPT_TIME.as_secs()))
        }
        Err(mut e) => {
            cut(&mut e, 4096);
            let code = if e.contains("out of memory") { "execute.memory" } else { "execute.failed" };
            failed(code, e.trim().into())
        }
    }
}

/// Give up files, network, processes and new executable memory, for good.
#[cfg(target_os = "linux")]
fn confine() -> Result<(), String> {
    use landlock::{ABI, Access, AccessFs, AccessNet, Ruleset, RulesetAttr};
    use rustix::process::{Resource, Rlimit, setrlimit};
    use seccompiler::{
        BpfProgram, SeccompAction, SeccompCmpArgLen as Len, SeccompCmpOp as Op, SeccompCondition as Arg, SeccompFilter,
        SeccompRule,
    };

    let cap = |r, n| setrlimit(r, Rlimit { current: Some(n), maximum: Some(n) }).map_err(|e| format!("rlimit: {e}"));
    // Backstops, should the engine's own limits fail.
    cap(Resource::Cpu, SCRIPT_TIME.as_secs() * 3)?;
    cap(Resource::Fsize, 0)?;
    cap(Resource::Core, 0)?;
    cap(Resource::As, 2 << 30)?;

    // Older kernels enforce the part they know. The filter below does not depend on it.
    let landlock = || -> Result<_, landlock::RulesetError> {
        Ruleset::default()
            .handle_access(AccessFs::from_all(ABI::V5))?
            .handle_access(AccessNet::from_all(ABI::V5))?
            .create()?
            .restrict_self()
    };
    landlock().map_err(|e| format!("landlock: {e}"))?;

    // Only what QuickJS and the two pipes need. Everything else fails with EPERM.
    let arg = |i, op, v| Arg::new(i, Len::Dword, op, v).and_then(|c| SeccompRule::new(vec![c]));
    let no_exec = Op::MaskedEq(libc::PROT_EXEC as u64);
    let rules = || -> Result<_, seccompiler::BackendError> {
        let mut rules = std::collections::BTreeMap::from([
            (libc::SYS_read, vec![arg(0, Op::Eq, 0)?]),
            (libc::SYS_write, vec![arg(0, Op::Eq, 1)?, arg(0, Op::Eq, 2)?]),
            (libc::SYS_mmap, vec![arg(2, no_exec.clone(), 0)?]),
            (libc::SYS_mprotect, vec![arg(2, no_exec, 0)?]),
        ]);
        for call in [
            libc::SYS_munmap,
            libc::SYS_mremap,
            libc::SYS_brk,
            libc::SYS_madvise,
            libc::SYS_futex,
            libc::SYS_clock_gettime,
            libc::SYS_getrandom,
            libc::SYS_sched_yield,
            libc::SYS_sigaltstack,
            libc::SYS_rt_sigaction,
            libc::SYS_rt_sigprocmask,
            libc::SYS_rt_sigreturn,
            libc::SYS_restart_syscall,
            libc::SYS_exit,
            libc::SYS_exit_group,
        ] {
            rules.insert(call, vec![]);
        }
        Ok(rules)
    };
    let arch = std::env::consts::ARCH.try_into().map_err(|e| format!("seccomp: {e}"))?;
    let program: BpfProgram = rules()
        .and_then(|r| SeccompFilter::new(r, SeccompAction::Errno(libc::EPERM as u32), SeccompAction::Allow, arch))
        .and_then(TryInto::try_into)
        .map_err(|e| format!("seccomp: {e}"))?;
    seccompiler::apply_filter(&program).map_err(|e| format!("seccomp: {e}"))
}

/// Other systems rely on the separate process and on QuickJS, which has no access to the system.
#[cfg(not(target_os = "linux"))]
fn confine() -> Result<(), String> {
    Ok(())
}

/// What a program that broke out of QuickJS could still do. Tests expect `false` everywhere.
#[cfg(debug_assertions)]
fn probe() -> Value {
    json!({
        "read": std::fs::read("/etc/hostname").or_else(|_| std::fs::read("/proc/self/status")).is_ok(),
        "list": std::fs::read_dir("/").is_ok(),
        "write": std::fs::write("/tmp/anui-probe", "x").is_ok(),
        "connect": !matches!(
            std::net::TcpStream::connect("127.0.0.1:9"),
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied
        ),
        "spawn": std::process::Command::new("/bin/true").status().is_ok(),
        "thread": std::thread::Builder::new().spawn(|| ()).is_ok(),
    })
}
