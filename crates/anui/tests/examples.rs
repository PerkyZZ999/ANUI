//! The example projects are ordinary ANUI projects. They must match the registry exactly.

use anui_core::contract::Target;
use anui_core::install::{self, Request};
use anui_core::project::Project;
use std::path::Path;

#[test]
fn examples_match_the_registry() {
    let registry = install::open_registry().unwrap();
    for target in Target::ALL {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples").join(target.name());
        let project = Project::open(&root).unwrap();
        assert!(install::local_edits(&project).unwrap().is_empty(), "edit registry/, not examples/{target}");
        let plan = install::plan(
            &project,
            &registry,
            &Request { add: vec![], update: true, allow_deps: false, compose: None },
        )
        .unwrap();
        assert!(
            plan.is_empty() && plan.dependencies.is_empty(),
            "run `anui update --apply --workspace examples/{target}`"
        );
        // Every component of the registry is shown on every target that supports it.
        for id in registry.index.components.keys() {
            assert!(plan.components.contains_key(id), "`{id}` is missing from examples/{target}");
        }
    }
}
