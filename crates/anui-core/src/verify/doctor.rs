//! Is this machine ready for a target? Every problem comes with a command that fixes it.

use super::process::Job;
use crate::contract::*;
use crate::project::anui_home;
use schemars::JsonSchema;
use serde::Serialize;
use std::path::Path;

#[derive(Clone, Debug, Serialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ToolCheck {
    pub target: Target,
    pub name: String,
    pub status: Status,
    pub detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fix: Option<String>,
}

/// Rust toolchain that RUNE pins at the tested revision.
const RUNE_RUST: &str = "1.99.1";

pub fn check(targets: &[Target]) -> Result<Vec<ToolCheck>> {
    let home = anui_home()?;
    let tmp = std::env::temp_dir().join(format!("anui-doctor-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).context("io.write", tmp.display())?;
    let mut out = vec![];
    for &target in targets {
        let mut add = |name: &str, found: Result<String>, fix: &str| {
            let ok = found.is_ok();
            out.push(ToolCheck {
                target,
                name: name.into(),
                status: if ok { Status::Pass } else { Status::Error },
                detail: found.unwrap_or_else(|e| e.0[0].message.lines().next().unwrap_or_default().into()),
                fix: (!ok).then(|| fix.into()),
            });
        };
        match target {
            Target::React => {
                let adapter = home.join("adapters/react");
                add("bun", output("bun", &["--version"], &tmp), "install Bun 1.5 from https://bun.sh");
                add("node", output("node", &["--version"], &tmp), "install Node.js 22.12 or newer");
                let installed = adapter.join("node_modules/playwright").is_dir();
                let deps =
                    if installed { Ok("installed".into()) } else { Err(missing("adapter packages are not installed")) };
                add(
                    "adapter packages",
                    deps,
                    &format!("run `bun install --ignore-scripts --frozen-lockfile` in {}", adapter.display()),
                );
                if installed {
                    // Without the variable, Playwright deletes browser builds other tools still use.
                    let fix = format!(
                        "run `PLAYWRIGHT_SKIP_BROWSER_GC=1 bunx playwright install chromium-headless-shell` in {}",
                        adapter.display()
                    );
                    let driver = adapter.join("driver.ts").display().to_string();
                    add("browser", output("bun", &[&driver, "--browser"], &tmp), &fix);
                }
            }
            Target::Qml => {
                add("cmake", output("cmake", &["--version"], &tmp), "install CMake 3.21 or newer");
                let built = super::qml::build_harness(&tmp).and_then(|p| {
                    let mut job =
                        Job::new(p, &tmp, tmp.join("log")).args(["--version"]).env("QT_QPA_PLATFORM", "offscreen");
                    job.stdout = Some(tmp.join("out"));
                    job.run()?;
                    let version = std::fs::read_to_string(tmp.join("out")).context("io.read", "out")?;
                    Ok(format!("Qt {version}, harness built"))
                });
                add("qt", built, "install Qt 6.12 with Qt Quick, Quick Controls and Test, then run doctor again");
            }
            Target::Rune => {
                add("cargo", output("cargo", &["--version"], &tmp), "install Rust with rustup");
                let toolchain = output("rustup", &["run", RUNE_RUST, "rustc", "--version"], &tmp);
                add("rune toolchain", toolchain, &format!("run `rustup toolchain install {RUNE_RUST}`"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
    Ok(out)
}

fn missing(message: &str) -> Error {
    Diagnostic::new("tool.missing", message).into()
}

/// First line the program prints.
fn output(program: &str, args: &[&str], tmp: &Path) -> Result<String> {
    let out = tmp.join("out");
    let mut job = Job::new(program, tmp, tmp.join("log")).args(args).timeout(20);
    job.stdout = Some(out.clone());
    job.run()?;
    let text = std::fs::read_to_string(&out).context("io.read", out.display())?;
    Ok(text.lines().next().unwrap_or_default().trim().into())
}
