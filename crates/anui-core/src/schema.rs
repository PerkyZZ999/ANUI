//! JSON Schema files generated from the Rust types.

use crate::contract::{Context, Envelope, Result, Scenario, Tree};
use crate::project::ProjectConfig;
use schemars::schema_for;
use std::path::Path;

/// Name and pretty-printed schema of every published contract.
pub fn all() -> Vec<(&'static str, String)> {
    let mut out = vec![
        ("envelope", schema_for!(Envelope)),
        ("project", schema_for!(ProjectConfig)),
        ("scenario", schema_for!(Scenario)),
        ("tree", schema_for!(Tree)),
    ];
    out.sort_by_key(|(n, _)| *n);
    out.into_iter()
        .map(|(n, s)| (n, serde_json::to_string_pretty(&s).expect("schemas are valid JSON") + "\n"))
        .collect()
}

/// Names of schema files in `dir` that differ from the types.
pub fn stale(dir: &Path) -> Vec<String> {
    all()
        .into_iter()
        .filter(|(n, s)| std::fs::read_to_string(dir.join(format!("{n}.schema.json"))).ok().as_ref() != Some(s))
        .map(|(n, _)| format!("{n}.schema.json"))
        .collect()
}

pub fn write(dir: &Path) -> Result<Vec<String>> {
    std::fs::create_dir_all(dir).context("io.write", dir.display())?;
    let mut paths = vec![];
    for (name, text) in all() {
        let path = dir.join(format!("{name}.schema.json"));
        std::fs::write(&path, text).context("io.write", path.display())?;
        paths.push(path.display().to_string());
    }
    Ok(paths)
}
