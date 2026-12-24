//! Build, launch, inspect and drive an application, then judge what it did.

pub mod doctor;
mod process;
mod qml;
mod react;
mod rune;

use crate::contract::*;
use crate::project::{Project, check_slug, check_version};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// What an adapter observed at one `snapshot` or `expect` step.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Capture {
    step: usize,
    roots: Vec<Node>,
    #[serde(default)]
    rules: Vec<RuleViolation>,
}

/// A broken rule reported by a target's own accessibility engine.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RuleViolation {
    pub rule: String,
    pub element: String,
    pub message: String,
    pub help: String,
}

/// Raw result of one driver session.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Session {
    captures: Vec<Capture>,
    /// Step that could not be carried out, with the reason. Later steps did not run.
    #[serde(default)]
    stopped: Option<Stopped>,
    #[serde(default)]
    environment: Value,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Stopped {
    step: usize,
    message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepReport {
    pub index: usize,
    pub step: Step,
    pub status: Status,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Snapshot {
    pub name: String,
    /// Paths relative to the project.
    pub image: String,
    pub tree: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<RuleViolation>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RunReport {
    pub schema_version: u32,
    pub target: Target,
    pub scenario: String,
    pub status: Status,
    pub steps: Vec<StepReport>,
    pub snapshots: Vec<Snapshot>,
    pub environment: Value,
    pub build_ms: u64,
    pub run_ms: u64,
}

pub fn load_scenario(path: &Path) -> Result<Scenario> {
    let text = std::fs::read_to_string(path).context("scenario.missing", path.display())?;
    let s: Scenario = serde_json::from_str(&text).context("scenario.invalid", path.display())?;
    check_scenario(&s)?;
    Ok(s)
}

fn check_scenario(s: &Scenario) -> Result<()> {
    check_version(s.schema_version, &s.id)?;
    check_slug(&s.id)?;
    s.fixture.as_deref().map_or(Ok(()), check_slug)?;
    for (i, step) in s.steps.iter().enumerate() {
        let fail = |m: String| Err(Diagnostic::new("scenario.invalid", m).subject(format!("steps[{i}]")).into());
        match step {
            Step::Snapshot(name) => check_slug(name)?,
            Step::Key(k) if !KEYS.contains(&k.as_str()) && k.chars().count() != 1 => {
                return fail(format!("unknown key `{k}`; use a single character or one of {}", KEYS.join(", ")));
            }
            Step::Wait(ms) if *ms > 30_000 => return fail("wait is limited to 30000 ms".into()),
            _ => {}
        }
    }
    if !s.steps.iter().any(|s| matches!(s, Step::Expect(_) | Step::Snapshot(_))) {
        return Err(Diagnostic::new("scenario.invalid", "the scenario observes nothing")
            .subject(&s.id)
            .fix("add an `expect` or `snapshot` step")
            .into());
    }
    Ok(())
}

/// Commands `run` would start, for `--dry-run`.
pub fn planned_commands(project: &Project) -> Vec<String> {
    match project.config.target {
        Target::React => react::commands(),
        Target::Qml => qml::commands(project),
        Target::Rune => rune::commands(project),
    }
}

/// A built application, ready to be played any number of times.
pub struct App {
    path: PathBuf,
    build_ms: u64,
}

pub fn build(project: &Project) -> Result<App> {
    let dir = project.fresh_run_dir("build")?;
    let started = Instant::now();
    let path = match project.config.target {
        Target::React => react::build(project, &dir)?,
        Target::Qml => qml::build(project, &dir)?,
        Target::Rune => rune::build(project, &dir)?,
    };
    Ok(App { path, build_ms: started.elapsed().as_millis() as u64 })
}

/// Build, then play one scenario and store the evidence under `.anui/runs/<scenario>`.
pub fn run(project: &Project, scenario: &Scenario) -> Result<RunReport> {
    check_scenario(scenario)?;
    play(project, &build(project)?, scenario, true)
}

/// Do independent work on a few threads, and keep the order of the results.
pub fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> Result<R> + Sync) -> Result<Vec<R>> {
    // Each item is a browser or an application; more of them at once only compete.
    let threads = std::thread::available_parallelism().map_or(1, |n| (n.get() / 3).clamp(1, 4)).min(items.len().max(1));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(vec![]);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some((i, item)) =
                    Some(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)).and_then(|i| Some((i, items.get(i)?)))
                {
                    let result = work(item);
                    done.lock().expect("no thread panics while holding it").push((i, result));
                }
            });
        }
    });
    let mut done = done.into_inner().expect("all threads ended");
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

/// Play one scenario. `rules` also runs the target's accessibility engine at each snapshot,
/// which takes time.
pub fn play(project: &Project, app: &App, scenario: &Scenario, rules: bool) -> Result<RunReport> {
    check_scenario(scenario)?;
    if scenario.id == "build" {
        return Err(Diagnostic::new("scenario.invalid", "`build` is a reserved name").subject("id").into());
    }
    let dir = project.fresh_run_dir(&scenario.id)?;
    let target = project.config.target;
    let started = Instant::now();
    let session = match target {
        Target::React => react::drive(&app.path, scenario, &dir, rules)?,
        Target::Qml => qml::drive(project, &app.path, scenario, &dir)?,
        Target::Rune => rune::drive(project, &app.path, scenario, &dir)?,
    };
    let run_ms = started.elapsed().as_millis() as u64;

    let mut snapshots = vec![];
    let mut steps = vec![];
    for (index, step) in scenario.steps.iter().enumerate() {
        let mut problems = vec![];
        let capture = session.captures.iter().find(|c| c.step == index);
        let mut status = Status::Pass;
        if let Some(stop) = session.stopped.as_ref().filter(|s| s.step <= index) {
            if stop.step == index {
                status = Status::Fail;
                problems.push(stop.message.clone());
            } else {
                status = Status::NotRun;
            }
        } else if matches!(step, Step::Expect(_) | Step::Snapshot(_)) {
            let Some(capture) = capture else {
                return Err(Diagnostic::new(
                    "adapter.protocol",
                    format!("the {target} driver returned nothing for step {index}"),
                )
                .into());
            };
            let tree = Tree {
                schema_version: SCHEMA_VERSION,
                target,
                viewport: scenario.viewport,
                roots: capture.roots.clone(),
            };
            tree.check_ids()?;
            match step {
                Step::Expect(e) => {
                    problems = mismatches(&tree, e);
                    let gaps = e.states.keys().filter_map(|s| Some(format!("`{s}`: {}", missing_state(target, s)?)));
                    let gaps: Vec<_> = gaps.collect();
                    if problems.is_empty() && !gaps.is_empty() {
                        status = Status::Unsupported;
                        steps.push(StepReport { index, step: step.clone(), status, problems: gaps });
                        continue;
                    }
                }
                Step::Snapshot(name) => {
                    let (image, path) = (dir.join(format!("{name}.png")), dir.join(format!("{name}.tree.json")));
                    if !image.is_file() {
                        return Err(Diagnostic::new(
                            "adapter.protocol",
                            format!("the {target} driver wrote no image `{name}`"),
                        )
                        .into());
                    }
                    write_json(&path, &tree)?;
                    snapshots.push(Snapshot {
                        name: name.clone(),
                        image: project.relative(&image),
                        tree: project.relative(&path),
                        rules: capture.rules.clone(),
                    });
                }
                _ => unreachable!(),
            }
            if !problems.is_empty() {
                status = Status::Fail;
            }
        }
        steps.push(StepReport { index, step: step.clone(), status, problems });
    }

    let report = RunReport {
        schema_version: SCHEMA_VERSION,
        target,
        scenario: scenario.id.clone(),
        status: Status::combine(steps.iter().map(|s| s.status)),
        steps,
        snapshots,
        environment: session.environment,
        build_ms: app.build_ms,
        run_ms,
    };
    write_json(&dir.join("report.json"), &report)?;
    Ok(report)
}

/// States a platform cannot express. Expecting one is `unsupported`, neither pass nor fail.
fn missing_state(target: Target, state: &str) -> Option<&'static str> {
    match (target, state) {
        (Target::Qml, "invalid") => Some("Qt Quick has no invalid state for assistive technology"),
        (Target::Qml, "modal") => Some("Qt Quick cannot tell assistive technology that a dialog is modal"),
        _ => None,
    }
}

/// Differences between an element and its expectation, in words an agent can act on.
fn mismatches(tree: &Tree, e: &Expect) -> Vec<String> {
    let id = &e.id;
    let Some(n) = tree.find(id) else {
        return if e.exists == Some(false) {
            vec![]
        } else {
            let known: Vec<_> = tree.walk().map(|n| n.id.as_str()).collect();
            vec![format!("no element `{id}`; present: {}", known.join(", "))]
        };
    };
    if e.exists == Some(false) {
        return vec![format!("`{id}` exists but should not")];
    }
    let mut out = vec![];
    let mut cmp = |what: &str, want: Option<&str>, got: &str| {
        if let Some(want) = want.filter(|w| *w != got) {
            out.push(format!("`{id}` {what}: expected `{want}`, found `{got}`"));
        }
    };
    cmp("role", e.role.as_deref(), &n.role);
    cmp("name", e.name.as_deref(), &n.name);
    cmp("text", e.text.as_deref(), n.text.as_deref().unwrap_or(""));
    cmp("value", e.value.as_deref(), n.value.as_deref().unwrap_or(""));
    cmp("focused", e.focused.map(|b| if b { "true" } else { "false" }), if n.focused { "true" } else { "false" });
    cmp("color", e.color.as_deref(), n.color.as_deref().unwrap_or("none"));
    cmp("background", e.background.as_deref(), n.background.as_deref().unwrap_or("none"));
    for (state, want) in e.states.iter().filter(|(s, _)| missing_state(tree.target, s).is_none()) {
        if n.states.contains(state) != *want {
            out.push(format!("`{id}` state `{state}`: expected {want}, found {}", !want));
        }
    }
    out
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let text = serde_json::to_string_pretty(value).expect("report types serialize") + "\n";
    std::fs::write(path, text).context("io.write", path.display())
}

fn read_session(path: &Path) -> Result<Session> {
    let text = std::fs::read_to_string(path).context("adapter.protocol", path.display())?;
    serde_json::from_str(&text).context("adapter.protocol", path.display())
}

/// Input file for the out-of-process drivers.
fn write_request(dir: &Path, app: &Path, scenario: &Scenario, rules: bool) -> Result<PathBuf> {
    let path = dir.join("request.json");
    write_json(&path, &serde_json::json!({ "app": app, "out": dir, "rules": rules, "scenario": scenario }))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expectations_report_every_difference() {
        let node = Node {
            id: "save".into(),
            role: "button".into(),
            name: "Save".into(),
            states: ["disabled".to_string()].into(),
            ..Default::default()
        };
        let tree = Tree { schema_version: 1, target: Target::React, viewport: Viewport::default(), roots: vec![node] };
        let e = |json: &str| mismatches(&tree, &serde_json::from_str(json).unwrap()).len();
        assert_eq!(e(r#"{"id":"save","role":"button","name":"Save","focused":false,"states":{"disabled":true}}"#), 0);
        assert_eq!(
            e(r#"{"id":"save","role":"link","name":"Send","focused":true,"states":{"disabled":false,"checked":true}}"#),
            5
        );
        assert_eq!(e(r#"{"id":"gone"}"#), 1);
        assert_eq!(e(r#"{"id":"gone","exists":false}"#), 0);
        assert_eq!(e(r#"{"id":"save","exists":false}"#), 1);
    }

    #[test]
    fn scenarios_must_be_runnable_and_observe_something() {
        let s = |steps: &str| {
            check_scenario(
                &serde_json::from_str(&format!(r#"{{"schemaVersion":1,"id":"a","fixture":"a","steps":{steps}}}"#))
                    .unwrap(),
            )
        };
        assert!(s(r#"[{"key":"Tab"},{"snapshot":"one"}]"#).is_ok());
        assert!(s(r#"[{"key":"Tab"}]"#).is_err());
        assert!(s(r#"[{"key":"tab"},{"snapshot":"one"}]"#).is_err());
        assert!(s(r#"[{"snapshot":"../../etc"}]"#).is_err());
    }
}
