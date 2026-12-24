//! One function per command.

use crate::{Command, Outcome};
use anui_core::contract::Context;
use anui_core::contract::{Step, Target};
use anui_core::project::{Project, anui_home};
use anui_core::{Diagnostic, Result, Status, schema, tokens, verify};
use clap::Args;
use serde_json::json;
use std::fmt::Write;
use std::path::{Path, PathBuf};

#[derive(Args)]
pub struct DoctorArgs {
    /// Targets to check. All of them when omitted.
    #[arg(long)]
    target: Vec<Target>,
}

#[derive(Args)]
pub struct RunArgs {
    /// Scenario files.
    #[arg(required = true)]
    scenarios: Vec<PathBuf>,
    /// Print the commands that would run, and stop.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Args)]
pub struct SchemaArgs {
    /// Fail when the files differ, without writing.
    #[arg(long)]
    check: bool,
    /// Folder for the schema files. Defaults to ANUI's own `schemas`.
    #[arg(long)]
    out: Option<PathBuf>,
}

#[derive(Args)]
pub struct ThemeArgs {
    /// Resolver file. Defaults to ANUI's own tokens.
    #[arg(long)]
    tokens: Option<PathBuf>,
    /// Target to generate for. Without it, tokens are only checked.
    #[arg(long, requires = "out")]
    target: Option<Target>,
    /// Folder for the generated file.
    #[arg(long, requires = "target")]
    out: Option<PathBuf>,
}

pub fn dispatch(command: Command, workspace: &Path) -> Result<Outcome> {
    match command {
        Command::Doctor(a) => doctor(a),
        Command::Run(a) => run(a, workspace),
        Command::Schema(a) => schema(a),
        Command::Theme(a) => theme(a),
    }
}

fn doctor(a: DoctorArgs) -> Result<Outcome> {
    let targets = if a.target.is_empty() { Target::ALL.to_vec() } else { a.target };
    let checks = verify::doctor::check(&targets)?;
    let mut text = String::new();
    for c in &checks {
        let _ = writeln!(text, "{:6} {:5} {}: {}", c.target, c.status, c.name, c.detail);
        if let Some(fix) = &c.fix {
            let _ = writeln!(text, "       fix: {fix}");
        }
    }
    Ok(Outcome::new(Status::combine(checks.iter().map(|c| c.status)), json!({ "checks": checks }), text))
}

fn run(a: RunArgs, workspace: &Path) -> Result<Outcome> {
    let project = Project::open(workspace)?;
    if a.dry_run {
        let commands = verify::planned_commands(&project);
        return Ok(Outcome::new(Status::Pass, json!({ "commands": commands }), commands.join("\n")));
    }
    // Read every scenario first, so a typo does not surface after minutes of building.
    let scenarios = a.scenarios.iter().map(|p| verify::load_scenario(p)).collect::<Result<Vec<_>>>()?;
    let (mut text, mut artifacts, mut diagnostics, mut reports) = (String::new(), vec![], vec![], vec![]);
    for s in &scenarios {
        let r = verify::run(&project, s)?;
        let _ =
            writeln!(text, "{} {} {} (build {} ms, run {} ms)", r.target, r.scenario, r.status, r.build_ms, r.run_ms);
        for step in r.steps.iter().filter(|s| s.status != Status::Pass) {
            let what = serde_json::to_string::<Step>(&step.step).expect("steps serialize");
            let message = if step.problems.is_empty() { "not reached".into() } else { step.problems.join("; ") };
            diagnostics.push(
                Diagnostic::new(&format!("step.{}", step.status), message)
                    .subject(format!("{} step {} {what}", r.scenario, step.index)),
            );
        }
        artifacts.extend(r.snapshots.iter().flat_map(|s| [s.image.clone(), s.tree.clone()]));
        artifacts.push(format!(".anui/runs/{}/report.json", r.scenario));
        reports.push(r);
    }
    let mut out = Outcome::new(Status::combine(reports.iter().map(|r| r.status)), json!({ "runs": reports }), text);
    out.diagnostics = diagnostics;
    out.artifacts = artifacts;
    Ok(out)
}

fn schema(a: SchemaArgs) -> Result<Outcome> {
    let dir = match a.out {
        Some(d) => d,
        None => anui_home()?.join("schemas"),
    };
    if a.check {
        let stale = schema::stale(&dir);
        let status = if stale.is_empty() { Status::Pass } else { Status::Fail };
        let mut out = Outcome::new(status, json!({ "stale": stale }), stale.join("\n"));
        if status == Status::Fail {
            out.diagnostics
                .push(Diagnostic::new("schema.stale", "schema files do not match the types").fix("run `anui schema`"));
        }
        return Ok(out);
    }
    let paths = schema::write(&dir)?;
    let mut out = Outcome::new(Status::Pass, json!({ "written": paths.len() }), paths.join("\n"));
    out.artifacts = paths;
    Ok(out)
}

fn theme(a: ThemeArgs) -> Result<Outcome> {
    let source = match a.tokens {
        Some(p) => p,
        None => anui_home()?.join("registry/tokens/anui.resolver.json"),
    };
    let set = tokens::load(&source)?;
    let pairs = set.check_contrast()?;
    let failed: Vec<_> = pairs.iter().filter(|p| !p.pass).collect();
    let status = if failed.is_empty() { Status::Pass } else { Status::Fail };
    let text = format!("{} tokens, {} contrast checks, {} failed", set.base.len(), pairs.len(), failed.len());
    let mut out = Outcome::new(status, json!({ "tokens": set.base.len(), "contrast": pairs }), text);
    for p in failed {
        let message = format!("{} on {} is {}:1, below {}:1", p.text, p.on, p.ratio, p.min);
        out.diagnostics
            .push(Diagnostic::new("tokens.contrast", message).subject(&p.theme).fix("change one of the two colors"));
    }
    // A theme that fails its own checks is not written.
    if let (Some(target), Some(dir), Status::Pass) = (a.target, a.out, status) {
        std::fs::create_dir_all(&dir).context("io.write", dir.display())?;
        for file in tokens::emit(&set, target) {
            let path = dir.join(file.path);
            std::fs::write(&path, file.text).context("io.write", path.display())?;
            out.artifacts.push(path.display().to_string());
        }
    }
    Ok(out)
}
