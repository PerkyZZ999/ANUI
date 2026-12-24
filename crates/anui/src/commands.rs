//! One function per command.

use crate::{Command, Outcome};
use anui_core::contract::Context;
use anui_core::contract::{Step, Target};
use anui_core::discover::{self, Level};
use anui_core::install::{self, Action, Plan, Request};
use anui_core::project::{Project, anui_home};
use anui_core::registry;
use anui_core::review::{self, ChangeRequest, Decision, ReviewStatus, Severity, State};
use anui_core::{Diagnostic, Result, Status, schema, tokens, validate, verify};
use clap::{Args, Subcommand};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::fmt::Write;
use std::path::{Path, PathBuf};

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct DoctorArgs {
    /// Targets to check. All of them when omitted.
    #[arg(long)]
    #[serde(default)]
    target: Vec<Target>,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct RunArgs {
    /// Scenario files.
    #[arg(required = true)]
    scenarios: Vec<PathBuf>,
    /// Print the commands that would run, and stop.
    #[arg(long)]
    #[serde(skip)]
    dry_run: bool,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ValidateArgs {
    /// Scenario files.
    #[arg(required = true)]
    scenarios: Vec<PathBuf>,
    /// Accept the new images as the ones to compare with from now on.
    #[arg(long)]
    #[serde(skip)]
    accept_baseline: bool,
}

#[derive(Subcommand)]
pub enum ReviewCommand {
    /// Validate, then write one offline page with images, faults, gaps and the source diff.
    Create(ReviewArgs),
    /// Is the newest bundle approved, and does the approval still count?
    Status,
    /// Approve the newest bundle. Asks a person at a terminal.
    Approve {
        #[arg(long, default_value = "")]
        comment: String,
    },
    /// Ask for changes, each as "element-id: what should change" or "element-id@image: ...". Asks a person at a terminal.
    Request {
        #[arg(required = true)]
        changes: Vec<String>,
        /// These are wishes, not conditions.
        #[arg(long)]
        optional: bool,
    },
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ReviewArgs {
    /// What was asked for, in the person's words.
    #[arg(long)]
    intent: String,
    /// Scenario files.
    #[arg(required = true)]
    scenarios: Vec<PathBuf>,
    /// Git revision to compare with. Defaults to the last approved one, else the last commit.
    #[arg(long)]
    since: Option<String>,
}

/// For SDK functions without arguments.
#[derive(Deserialize, JsonSchema)]
pub struct Nothing {}

fn limit() -> usize {
    5
}

fn level() -> Level {
    Level::L2
}

fn budget() -> usize {
    16_000
}

/// The CLI gets a query as separate words, a program passes one text.
fn one<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Vec<String>, D::Error> {
    String::deserialize(d).map(|s| vec![s])
}

#[derive(Serialize, JsonSchema)]
pub struct SearchResult {
    hits: Vec<discover::Hit>,
    target: Option<Target>,
    /// More components match than `limit` allows.
    truncated: bool,
}

#[derive(Serialize, JsonSchema)]
pub struct DiffResult {
    edits: Vec<install::PlannedFile>,
}

#[derive(Serialize, JsonSchema)]
pub struct DoctorResult {
    checks: Vec<verify::doctor::ToolCheck>,
}

#[derive(Serialize, JsonSchema)]
pub struct RunResult {
    runs: Vec<verify::RunReport>,
}

#[derive(Serialize, JsonSchema)]
pub struct ReviewResult {
    id: String,
    /// Offline HTML page for the person.
    page: String,
    findings: Vec<validate::Finding>,
    checks: Vec<validate::CheckReport>,
}

#[derive(Serialize, JsonSchema)]
pub struct ThemeResult {
    tokens: usize,
    contrast: Vec<tokens::ContrastResult>,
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

#[derive(Args, Default)]
pub struct ThemeArgs {
    /// Copy ANUI's tokens to `anui-tokens/`, so the project can change them.
    #[arg(long)]
    eject: bool,
}

#[derive(Args)]
pub struct InitArgs {
    /// Detected from the project's files when omitted.
    #[arg(long)]
    target: Option<Target>,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct SearchArgs {
    /// What the interface needs, in your own words. Lists everything when omitted.
    #[serde(default, deserialize_with = "one")]
    #[schemars(with = "String")]
    query: Vec<String>,
    /// Only components that work on this target. Taken from anui.json when there is one.
    #[arg(long)]
    target: Option<Target>,
    #[arg(long, default_value_t = limit())]
    #[serde(default = "limit")]
    limit: usize,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ContextArgs {
    /// Component IDs.
    #[arg(required = true)]
    components: Vec<String>,
    /// L0 purpose and rules, L1 contract, L2 native usage, L3 behavior, L4 source.
    #[arg(long, default_value = "L2")]
    #[serde(default = "level")]
    level: Level,
    /// Most bytes to return. Four bytes are roughly one token of English.
    #[arg(long, default_value_t = budget())]
    #[serde(default = "budget")]
    budget: usize,
    /// Continue from the `next` value of an earlier result.
    #[arg(long, default_value_t = 0)]
    #[serde(default)]
    start: usize,
    /// Taken from anui.json when omitted.
    #[arg(long)]
    target: Option<Target>,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct AddArgs {
    /// Component IDs.
    #[arg(required = true)]
    components: Vec<String>,
    #[command(flatten)]
    #[serde(flatten)]
    plan: PlanArgs,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct UpdateArgs {
    #[command(flatten)]
    #[serde(flatten)]
    plan: PlanArgs,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
pub struct ComposeArgs {
    /// A *.ui.json file in the project, or the name of a recipe, such as `settings`, to copy and start from.
    spec: String,
    #[command(flatten)]
    #[serde(flatten)]
    plan: PlanArgs,
}

#[derive(Args, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase")]
struct PlanArgs {
    /// Also edit package.json or Cargo.toml. Packages are never installed by ANUI.
    #[arg(long)]
    #[serde(default)]
    allow_deps: bool,
    /// Apply at once instead of printing a plan to review.
    #[arg(long)]
    #[serde(skip)]
    apply: bool,
}

#[derive(Args)]
pub struct ApplyArgs {
    /// Digest printed by `add`, `update` or `compose`.
    pub digest: String,
}

pub fn dispatch(command: Command, workspace: &Path) -> Result<Outcome> {
    match command {
        Command::Init(a) => init(a, workspace),
        Command::Search(a) => search(a, workspace),
        Command::Context(a) => context(a, workspace),
        Command::Add(a) => plan(Request { add: a.components, ..Default::default() }, a.plan, workspace),
        Command::Update(a) => plan(Request { update: true, ..Default::default() }, a.plan, workspace),
        Command::Compose(a) => plan(Request { compose: Some(a.spec), ..Default::default() }, a.plan, workspace),
        Command::Apply(a) => {
            let project = Project::open(workspace)?;
            Ok(describe(&install::apply(&project, &install::open_registry()?, &a.digest)?, true))
        }
        Command::Diff => diff(workspace),
        Command::Undo => {
            let files = install::undo(&Project::open(workspace)?)?;
            let text = files.iter().fold(String::new(), |s, f| s + "restored " + f + "\n");
            Ok(Outcome::new(Status::Pass, json!({ "files": files }), text))
        }
        Command::Doctor(a) => doctor(a),
        Command::Run(a) => run(a, workspace),
        Command::Schema(a) => schema(a),
        Command::Validate(a) => validate(a, workspace),
        Command::Review(a) => review(a, workspace),
        Command::Theme(a) => theme(a, workspace),
        Command::Mcp => crate::mcp::serve(workspace),
    }
}

fn init(a: InitArgs, workspace: &Path) -> Result<Outcome> {
    let config = install::init(workspace, a.target)?;
    let text = format!("created anui.json for {}; components go to {}", config.target, config.dir());
    let mut out = Outcome::new(Status::Pass, &config, text);
    out.artifacts = vec!["anui.json".into()];
    Ok(out)
}

/// The project's target, unless the caller named one or there is no project.
fn target(given: Option<Target>, workspace: &Path) -> Result<Option<Target>> {
    match (given, Project::open(workspace)) {
        (Some(t), _) => Ok(Some(t)),
        (None, Ok(p)) => Ok(Some(p.config.target)),
        (None, Err(e)) if e.0[0].code == "project.missing" => Ok(None),
        (None, Err(e)) => Err(e),
    }
}

fn search(a: SearchArgs, workspace: &Path) -> Result<Outcome> {
    let target = target(a.target, workspace)?;
    // One more than asked for, to tell whether results were cut.
    let mut hits = discover::search(&install::open_registry()?, &a.query.join(" "), target, a.limit.saturating_add(1))?;
    let truncated = hits.len() > a.limit;
    hits.truncate(a.limit);
    let mut text = String::new();
    for h in &hits {
        let _ = writeln!(text, "{} {}: {}\n  {}", h.id, h.version, h.intent, h.rationale);
        for l in &h.limitations {
            let _ = writeln!(text, "  - {l}");
        }
        for o in &h.alternatives {
            let _ = writeln!(text, "  or {} {}", o.id, o.when);
        }
    }
    let empty = hits.is_empty();
    let mut out = Outcome::new(Status::Pass, SearchResult { hits, target, truncated }, text);
    if empty {
        out.diagnostics.push(
            Diagnostic::new("search.empty", "no component matches")
                .fix("use other words, or list everything with `anui search --limit 50`"),
        );
    } else if truncated {
        out.diagnostics.push(
            Diagnostic::new("search.truncated", format!("more than {} components match", a.limit)).fix("raise --limit"),
        );
    }
    Ok(out)
}

fn context(a: ContextArgs, workspace: &Path) -> Result<Outcome> {
    let target = target(a.target, workspace)?
        .ok_or_else(|| Diagnostic::new("target.missing", "which target?").fix("pass --target react, qml or rune"))?;
    let pack = discover::context(&install::open_registry()?, &a.components, target, a.level, a.budget, a.start)?;
    let text = pack.text.clone();
    let mut out = Outcome::new(Status::Pass, &pack, text);
    if let Some(next) = pack.next {
        let message = format!("left out for lack of space: {}", pack.omitted.join(", "));
        out.diagnostics.push(
            Diagnostic::new("context.truncated", message)
                .fix(format!("continue with --start {next}, or raise --budget")),
        );
    }
    Ok(out)
}

fn plan(request: Request, a: PlanArgs, workspace: &Path) -> Result<Outcome> {
    let (project, registry) = (Project::open(workspace)?, install::open_registry()?);
    let plan = install::plan(&project, &registry, &Request { allow_deps: a.allow_deps, ..request })?;
    if a.apply {
        return Ok(describe(&install::apply(&project, &registry, &plan.digest)?, true));
    }
    Ok(describe(&plan, false))
}

/// A plan for people and agents. A plan with conflicts fails, because it cannot be applied.
fn describe(plan: &Plan, applied: bool) -> Outcome {
    let mut text = String::new();
    for f in plan.files.iter().filter(|f| f.action != Action::Unchanged) {
        let action = serde_json::to_value(f.action).expect("actions serialize");
        let _ = writeln!(text, "{:12} {}", action.as_str().unwrap_or_default(), f.path);
        if !applied && matches!(f.action, Action::Merge | Action::Replace) {
            let _ = writeln!(text, "{}", f.diff);
        }
    }
    if let Some(command) = &plan.dependency_command {
        let names: Vec<_> = plan.dependencies.iter().map(|d| format!("{} {}", d.name, d.version)).collect();
        let how = if plan.request.allow_deps { "" } else { " (add them yourself, or plan again with --allow-deps)" };
        let _ = writeln!(text, "needs {}{how}, then run `{command}`", names.join(", "));
    }
    for s in &plan.setup {
        let _ = writeln!(text, "setup: {s}");
    }
    if plan.is_empty() && plan.conflicts().next().is_none() {
        text.push_str("nothing to change\n");
    } else if !applied {
        let _ = writeln!(text, "apply with: anui apply {}", plan.digest);
    }
    let conflicts: Vec<_> = plan
        .conflicts()
        .map(|f| {
            Diagnostic::new("plan.conflict", "local and registry changes overlap, or an unmanaged file is in the way")
                .subject(&f.path)
        })
        .collect();
    let status = if conflicts.is_empty() { Status::Pass } else { Status::Fail };
    let mut out = Outcome::new(status, plan, text);
    out.diagnostics = conflicts;
    out
}

fn diff(workspace: &Path) -> Result<Outcome> {
    let edits = install::local_edits(&Project::open(workspace)?)?;
    let mut text = String::new();
    for e in &edits {
        let _ = writeln!(text, "{}", if e.diff.is_empty() { format!("deleted {}", e.path) } else { e.diff.clone() });
    }
    Ok(Outcome::new(Status::Pass, DiffResult { edits }, text))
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
    let status = Status::combine(checks.iter().map(|c| c.status));
    Ok(Outcome::new(status, DoctorResult { checks }, text))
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
    let app = verify::build(&project)?;
    for r in verify::parallel(&scenarios, |s| verify::play(&project, &app, s, true))? {
        let _ =
            writeln!(text, "{} {} {} (build {} ms, run {} ms)", r.target, r.scenario, r.status, r.build_ms, r.run_ms);
        diagnostics.extend(step_problems(&r));
        artifacts.extend(r.snapshots.iter().flat_map(|s| [s.image.clone(), s.tree.clone()]));
        artifacts.push(format!(".anui/runs/{}/report.json", r.scenario));
        reports.push(r);
    }
    let status = Status::combine(reports.iter().map(|r| r.status));
    let mut out = Outcome::new(status, RunResult { runs: reports }, text);
    out.diagnostics = diagnostics;
    out.artifacts = artifacts;
    Ok(out)
}

fn validate(a: ValidateArgs, workspace: &Path) -> Result<Outcome> {
    let project = Project::open(workspace)?;
    let scenarios = a.scenarios.iter().map(|p| verify::load_scenario(p)).collect::<Result<Vec<_>>>()?;
    let v = validate::validate(&project, &scenarios, a.accept_baseline)?;
    let mut text = String::new();
    let mut diagnostics = vec![];
    for c in &v.checks {
        let name = serde_json::to_value(c.check).expect("checks serialize");
        let _ = writeln!(text, "{:11} {:13} {}", c.status, name.as_str().unwrap_or_default(), c.detail);
    }
    for f in &v.findings {
        let name = serde_json::to_value(f.check).expect("checks serialize");
        let at = if f.sources.is_empty() { "source unknown".into() } else { f.sources.join(" or ") };
        let place = format!("{} at {at}, in {}/{}", f.element, f.scenario, f.snapshot);
        diagnostics.push(
            Diagnostic::new(&format!("check.{}", name.as_str().unwrap_or_default()), &f.message)
                .subject(place)
                .fix(&f.repair),
        );
    }
    diagnostics.extend(v.runs.iter().flat_map(step_problems));
    let mut out = Outcome::new(v.status, &v, text);
    out.artifacts = v.runs.iter().flat_map(|r| r.snapshots.iter().map(|s| s.image.clone())).collect();
    out.diagnostics = diagnostics;
    Ok(out)
}

fn review(a: ReviewCommand, workspace: &Path) -> Result<Outcome> {
    let project = Project::open(workspace)?;
    match a {
        ReviewCommand::Create(ReviewArgs { intent, scenarios, since }) => {
            let scenarios = scenarios.iter().map(|p| verify::load_scenario(p)).collect::<Result<Vec<_>>>()?;
            let (id, b) = review::create(&project, &intent, &scenarios, since.as_deref())?;
            let page = format!(".anui/reviews/{id}/index.html");
            let text =
                format!("{page}\n{} faults, {} files changed", b.validation.findings.len(), b.changed_files.len());
            let artifacts = vec![page.clone(), format!(".anui/reviews/{id}/bundle.json")];
            let result = ReviewResult { id, page, findings: b.validation.findings, checks: b.validation.checks };
            let mut out = Outcome::new(b.validation.status, result, text);
            out.artifacts = artifacts;
            Ok(out)
        }
        ReviewCommand::Status => Ok(describe_review(&review::status(&project)?)),
        ReviewCommand::Approve { comment } => {
            Ok(describe_review(&review::decide(&project, Decision::Approved, &comment, vec![])?))
        }
        ReviewCommand::Request { changes, optional } => {
            let severity = if optional { Severity::Should } else { Severity::Must };
            let requests = changes
                .iter()
                .map(|c| match c.split_once(':') {
                    Some((at, text)) if !at.contains(' ') => {
                        let (element, snapshot) = at.split_once('@').map_or((at, None), |(e, s)| (e, Some(s.into())));
                        ChangeRequest { element: element.into(), snapshot, comment: text.trim().into(), severity }
                    }
                    _ => ChangeRequest { element: String::new(), snapshot: None, comment: c.trim().into(), severity },
                })
                .collect();
            Ok(describe_review(&review::decide(&project, Decision::ChangesRequested, "", requests)?))
        }
    }
}

/// Only a decision that still counts is a pass.
fn describe_review(s: &ReviewStatus) -> Outcome {
    let status = match s.state {
        State::Approved => Status::Pass,
        State::ChangesRequested => Status::Fail,
        State::None | State::Stale => Status::NotRun,
    };
    let name = serde_json::to_value(s.state).expect("states serialize");
    let mut text = format!("{}\n", name.as_str().unwrap_or_default());
    s.reasons.iter().for_each(|r| text += &format!("  {r}\n"));
    for r in &s.requests {
        let severity = serde_json::to_value(r.severity).expect("severities serialize");
        text += &format!(
            "  {} {}: {}\n",
            severity.as_str().unwrap_or_default(),
            if r.element.is_empty() { "view" } else { &r.element },
            r.comment
        );
    }
    Outcome::new(status, s, text)
}

/// Steps that did not pass, as diagnostics.
fn step_problems(r: &verify::RunReport) -> Vec<Diagnostic> {
    r.steps
        .iter()
        .filter(|s| s.status != Status::Pass)
        .map(|step| {
            let what = serde_json::to_string::<Step>(&step.step).expect("steps serialize");
            let message = if step.problems.is_empty() { "not reached".into() } else { step.problems.join("; ") };
            Diagnostic::new(&format!("step.{}", step.status), message)
                .subject(format!("{} step {} {what}", r.scenario, step.index))
        })
        .collect()
}

fn schema(a: SchemaArgs) -> Result<Outcome> {
    let home = anui_home()?;
    let dir = a.out.clone().unwrap_or(home.join("schemas"));
    let index = registry::build_index(&home.join("registry"))?;
    let index_text = serde_json::to_string_pretty(&index).expect("the index serializes") + "\n";
    let mut files = vec![(dir.join("anui-sdk.d.ts"), crate::sdk::declarations())];
    if a.out.is_none() {
        files.push((home.join("llms.txt"), llms(&home, &index)?));
        files.push((home.join("registry/index.json"), index_text));
    }
    if a.check {
        let mut stale = schema::stale(&dir);
        for (path, text) in &files {
            if std::fs::read_to_string(path).ok().as_ref() != Some(text) {
                stale.push(path.strip_prefix(&home).unwrap_or(path).display().to_string());
            }
        }
        let status = if stale.is_empty() { Status::Pass } else { Status::Fail };
        let mut out = Outcome::new(status, json!({ "stale": stale }), stale.join("\n"));
        if status == Status::Fail {
            out.diagnostics.push(
                Diagnostic::new("schema.stale", "generated files do not match their sources").fix("run `anui schema`"),
            );
        }
        return Ok(out);
    }
    let mut paths = schema::write(&dir)?;
    for (path, text) in files {
        std::fs::write(&path, text).context("io.write", path.display())?;
        paths.push(path.display().to_string());
    }
    let mut out = Outcome::new(Status::Pass, json!({ "written": paths.len() }), paths.join("\n"));
    out.artifacts = paths;
    Ok(out)
}

/// Entry point for language models, after llmstxt.org.
fn llms(home: &Path, index: &registry::Index) -> Result<String> {
    let mut out = String::from(
        "# ANUI\n\n> Verified UI components for React, QML and RUNE, built for coding agents and reviewed by people. \
         Components are installed as source into the project, and every view can be checked without a display.\n\n\
         Use the `anui` command, or `anui mcp` as an MCP server. Only the status `pass` means success.\n\n\
         ## Documentation\n\n\
         - [README](README.md): installation and commands\n\
         - [SDK types](schemas/anui-sdk.d.ts): functions for programs that run through the MCP tool `execute`\n\
         - [Capabilities](docs/project/CAPABILITIES.md): what each target can and cannot do\n\n\
         ## Skills\n\n",
    );
    let mut skills: Vec<_> = std::fs::read_dir(home.join("skills"))
        .context("skills.missing", "skills")?
        .flatten()
        .map(|e| e.path())
        .collect();
    skills.sort();
    for dir in skills {
        let name = dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(dir.join("SKILL.md")).context("skills.missing", &name)?;
        let about = text.lines().find_map(|l| l.strip_prefix("description: ")).unwrap_or_default();
        let _ = writeln!(out, "- [{name}](skills/{name}/SKILL.md): {about}");
    }
    out.push_str("\n## Components\n\n");
    // Not through `open_registry`, which refuses components that changed since the last index.
    for id in index.components.keys() {
        let path = home.join(format!("registry/components/{id}/component.json"));
        let text = std::fs::read_to_string(&path).context("registry.missing", id)?;
        let m: registry::Manifest = serde_json::from_str(&text).context("registry.invalid", id)?;
        let _ = writeln!(out, "- [{id}](registry/components/{id}/component.json): {}", m.intent);
    }
    Ok(out)
}

/// Check the tokens the project uses, or ANUI's own outside a project.
fn theme(a: ThemeArgs, workspace: &Path) -> Result<Outcome> {
    let project = Project::open(workspace);
    if a.eject {
        let files = install::eject_tokens(&project?)?;
        let mut out = Outcome::new(Status::Pass, json!({ "files": files }), files.join("\n"));
        out.artifacts = files;
        return Ok(out);
    }
    let source = match &project {
        Ok(p) => install::token_source(p)?,
        Err(e) if e.0[0].code == "project.missing" => anui_home()?.join("registry/tokens/anui.resolver.json"),
        Err(_) => return Err(project.unwrap_err()),
    };
    let set = tokens::load(&source)?;
    let pairs = set.check_contrast()?;
    let failed: Vec<_> = pairs.iter().filter(|p| !p.pass).cloned().collect();
    let status = if failed.is_empty() { Status::Pass } else { Status::Fail };
    let text = format!("{} tokens, {} contrast checks, {} failed", set.base.len(), pairs.len(), failed.len());
    let mut out = Outcome::new(status, ThemeResult { tokens: set.base.len(), contrast: pairs }, text);
    for p in failed {
        let message = format!("{} on {} is {}:1, below {}:1", p.text, p.on, p.ratio, p.min);
        out.diagnostics
            .push(Diagnostic::new("tokens.contrast", message).subject(&p.theme).fix("change one of the two colors"));
    }
    Ok(out)
}
