//! End-to-end runs against the example applications. They need each target's tools, so they are
//! ignored by default:
//!     cargo test -p anui --test targets -- --ignored react

#![allow(clippy::unwrap_used)]

use anui_core::contract::{Scenario, Status, Step, Target};
use anui_core::install;
use anui_core::project::Project;
use anui_core::registry::Support;
use anui_core::review;
use anui_core::validate::{Check, validate};
use anui_core::verify;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scenario(name: &str) -> Scenario {
    verify::load_scenario(&repo().join(format!("scenarios/{name}.json"))).unwrap()
}

fn partial(component: &str, target: Target) -> bool {
    let registry = install::open_registry().unwrap();
    registry.manifest(component).is_ok_and(|m| m.targets[&target].status == Support::Partial)
}

/// Every supported component has a scenario, so no claim goes unproven.
#[test]
fn every_claim_has_a_scenario() {
    let registry = install::open_registry().unwrap();
    for id in registry.index.components.keys() {
        let name = registry.manifest(id).unwrap().scenario;
        let path = repo().join(format!("scenarios/{name}.json"));
        assert!(path.is_file(), "`{id}` claims support but scenarios/{name}.json does not exist");
        let text = std::fs::read_to_string(path).unwrap();
        assert!(id == "icon" || text.contains("\"role\""), "scenario `{name}` never checks a role");
    }
}

/// Every scenario passes, and the button scenario fails once its handler is gone.
fn verify_target(target: Target) {
    let project = Project::open(&repo().join("examples").join(target.name())).unwrap();
    let mut names: Vec<_> = std::fs::read_dir(repo().join("scenarios"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.is_file())
        .map(|p| p.file_stem().unwrap().to_str().unwrap().to_string())
        .collect();
    names.sort();
    assert!(names.contains(&"button".to_string()));
    let app = verify::build(&project).unwrap();
    let scenarios: Vec<_> = names.iter().map(|n| scenario(n)).collect();
    let failures: Vec<_> = verify::parallel(&scenarios, |s| verify::play(&project, &app, s, true))
        .unwrap()
        .into_iter()
        // A gap is accepted only where the component's manifest admits it.
        .filter(|r| r.status != Status::Pass && !(r.status == Status::Unsupported && partial(&r.scenario, target)))
        .map(|r| {
            let bad: Vec<_> = r.steps.into_iter().filter(|s| s.status != Status::Pass).collect();
            format!("{}: {bad:#?}", r.scenario)
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let mut inert = scenario("button");
    inert.id = "button-inert".into();
    inert.fixture = Some("button-inert".into());
    let report = verify::play(&project, &app, &inert, false).unwrap();
    let first = report.steps.iter().find(|s| s.status != Status::Pass).expect("an inert button must fail");
    assert_eq!((report.status, first.status), (Status::Fail, Status::Fail));
    assert!(matches!(&first.step, Step::Expect(e) if e.id == "status"), "{first:?}");

    let mut lost = scenario("button");
    lost.id = "button-lost".into();
    lost.steps = vec![Step::Click("nowhere".into()), Step::Snapshot("after".into())];
    let report = verify::play(&project, &app, &lost, false).unwrap();
    assert_eq!(report.steps.iter().map(|s| s.status).collect::<Vec<_>>(), [Status::Fail, Status::NotRun]);
}

/// Each seeded defect is found on the right element, and the settings application has none.
fn validate_target(target: Target) {
    let project = Project::open(&repo().join("examples").join(target.name())).unwrap();
    let seeded = [
        ("overflow", Check::Overflow),
        ("clipping", Check::Clipping),
        ("overlap", Check::Overlap),
        ("contrast", Check::Contrast),
        ("name", Check::Name),
        ("focus-order", Check::FocusOrder),
        ("focus-later", Check::FocusOrder),
        ("focus-visible", Check::FocusVisible),
        ("message", Check::Overlap),
        ("tokens", Check::Tokens),
        ("scroll-wide", Check::Clipping),
    ];
    let scenarios: Vec<_> = seeded.iter().map(|(n, _)| scenario(&format!("defects/{n}"))).collect();
    let v = validate(&project, &scenarios, false).unwrap();
    for (name, check) in seeded {
        let here: Vec<_> = v.findings.iter().filter(|f| f.scenario == format!("defect-{name}")).collect();
        assert!(here.iter().any(|f| f.check == check && f.element == "culprit"), "{target} missed `{name}`: {here:#?}");
        assert!(
            here.iter().all(|f| f.element == "culprit" && !f.sources.is_empty() && !f.repair.is_empty()),
            "{here:#?}"
        );
    }

    // Without ANUI's theme there is nothing to compare colors with. That is no fault, and no pass.
    let mut foreign = project.clone();
    foreign.config.dir = Some("elsewhere".into());
    let v = validate(&foreign, &[scenario("defects/tokens")], false).unwrap();
    assert!(v.findings.is_empty(), "{target}: {:#?}", v.findings);
    assert!(v.checks.iter().any(|c| c.check == Check::Tokens && c.status == Status::NotRun));

    // Long content must scroll or wrap, and must not look like a fault while it does.
    let sound = [
        "settings",
        "settings-narrow",
        "select-long",
        "dialog-long",
        "dialog-plain",
        "toast-long",
        "plain-text",
        "scroll-area",
        "scroll-page",
    ]
    .map(scenario);
    let clean = validate(&project, &sound, true).unwrap();
    assert!(clean.findings.is_empty(), "{target}: {:#?}", clean.findings);
    let gaps: Vec<_> = clean.checks.iter().filter(|c| c.status != Status::Pass).map(|c| c.check).collect();
    assert_eq!(gaps, if target == Target::React { vec![] } else { vec![Check::AxeRules] });
}

/// A bundle describes the machine and the run, but gives nothing private away.
fn review_target(target: Target) {
    let project = Project::open(&repo().join("examples").join(target.name())).unwrap();
    let (id, bundle) = review::create(&project, "Check the button", &[scenario("button")], None).unwrap();
    assert!(bundle.validation.findings.is_empty());
    let dir = project.root.join(".anui/reviews").join(id);
    // Cargo's own variables repeat public facts, such as the license.
    let private: Vec<(String, String)> = std::env::vars()
        .filter(|(k, v)| v.len() > 11 && !k.starts_with("CARGO"))
        // The bundle names the commit on purpose, and CI has the same value in a variable.
        .filter(|(_, v)| Some(v) != bundle.commit.as_ref())
        .collect();
    let mut texts = vec!["bundle.json".to_string(), "index.html".into()];
    texts.extend(bundle.artifacts.keys().filter(|n| n.ends_with(".tree.json")).cloned());
    for name in texts {
        let text = std::fs::read_to_string(dir.join(&name)).unwrap();
        assert!(!text.contains(repo().to_str().unwrap()), "{target}: {name} holds an absolute path");
        for (key, value) in &private {
            assert!(!text.contains(value.as_str()), "{target}: {name} holds the value of {key}");
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "needs Bun, Node and the Playwright browser"]
fn react() {
    verify_target(Target::React);
    validate_target(Target::React);
    review_target(Target::React);
}

#[test]
#[ignore = "needs CMake and Qt 6"]
fn qml() {
    verify_target(Target::Qml);
    validate_target(Target::Qml);
    review_target(Target::Qml);
}

#[test]
#[ignore = "needs Rust 1.99.1 and fetched RUNE sources"]
fn rune() {
    verify_target(Target::Rune);
    validate_target(Target::Rune);
    review_target(Target::Rune);
}
