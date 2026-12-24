//! End-to-end runs against the example applications. They need each target's tools, so they are
//! ignored by default:
//!     cargo test -p anui --test targets -- --ignored react

use anui_core::contract::{Scenario, Status, Step, Target};
use anui_core::project::Project;
use anui_core::verify;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn scenario(name: &str) -> Scenario {
    verify::load_scenario(&repo().join(format!("scenarios/{name}.json"))).unwrap()
}

/// Every scenario passes, and the button scenario fails once its handler is gone.
fn verify_target(target: Target) {
    let project = Project::open(&repo().join("examples").join(target.name())).unwrap();
    let mut names: Vec<_> = std::fs::read_dir(repo().join("scenarios"))
        .unwrap()
        .map(|e| e.unwrap().path().file_stem().unwrap().to_str().unwrap().to_string())
        .collect();
    names.sort();
    assert!(names.contains(&"button".to_string()));
    let failures: Vec<_> = names
        .iter()
        .map(|n| verify::run(&project, &scenario(n)).unwrap())
        .filter(|r| r.status != Status::Pass)
        .map(|r| {
            let bad: Vec<_> = r.steps.into_iter().filter(|s| s.status != Status::Pass).collect();
            format!("{}: {bad:#?}", r.scenario)
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));

    let mut inert = scenario("button");
    inert.id = "button-inert".into();
    inert.fixture = "button-inert".into();
    let report = verify::run(&project, &inert).unwrap();
    let first = report.steps.iter().find(|s| s.status != Status::Pass).expect("an inert button must fail");
    assert_eq!((report.status, first.status), (Status::Fail, Status::Fail));
    assert!(matches!(&first.step, Step::Expect(e) if e.id == "status"), "{first:?}");

    let mut lost = scenario("button");
    lost.id = "button-lost".into();
    lost.steps = vec![Step::Click("nowhere".into()), Step::Snapshot("after".into())];
    let report = verify::run(&project, &lost).unwrap();
    assert_eq!(report.steps.iter().map(|s| s.status).collect::<Vec<_>>(), [Status::Fail, Status::NotRun]);
}

#[test]
#[ignore = "needs Bun, Node and the Playwright browser"]
fn react() {
    verify_target(Target::React);
}

#[test]
#[ignore = "needs CMake and Qt 6"]
fn qml() {
    verify_target(Target::Qml);
}

#[test]
#[ignore = "needs Rust 1.99.1 and fetched RUNE sources"]
fn rune() {
    verify_target(Target::Rune);
}
