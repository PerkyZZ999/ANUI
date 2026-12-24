//! Packages from the target's ecosystem. ANUI can edit the manifest, but never installs anything.

use crate::contract::{Context, Diagnostic, Result, Target};
use crate::registry::Dependency;
use serde_json::Value;
use std::path::Path;

/// Manifest that lists packages for a target, if it has one.
pub fn manifest_file(target: Target) -> Option<&'static str> {
    match target {
        Target::React => Some("package.json"),
        Target::Rune => Some("Cargo.toml"),
        Target::Qml => None,
    }
}

/// Command that installs what the manifest lists. Shown to the caller, never run.
pub fn install_command(target: Target, root: &Path) -> Option<&'static str> {
    let has = |f: &str| root.join(f).is_file();
    match target {
        Target::Rune => Some("cargo fetch"),
        Target::React if has("pnpm-lock.yaml") => Some("pnpm install --ignore-scripts"),
        Target::React if has("package-lock.json") => Some("npm install --ignore-scripts"),
        Target::React => Some("bun install --ignore-scripts"),
        Target::Qml => None,
    }
}

/// Packages the manifest does not list, or lists with another version.
pub fn missing(target: Target, manifest: &str, wanted: &[Dependency]) -> Result<Vec<Dependency>> {
    let has: Box<dyn Fn(&Dependency) -> bool> = match target {
        Target::React => {
            let doc: Value = serde_json::from_str(manifest).context("dependencies.invalid", "package.json")?;
            Box::new(move |d| ["dependencies", "devDependencies"].iter().any(|k| doc[k][&d.name] == d.version))
        }
        Target::Rune => {
            let doc: toml_edit::DocumentMut = manifest.parse().context("dependencies.invalid", "Cargo.toml")?;
            Box::new(move |d| {
                let entry = doc.get("dependencies").and_then(|t| t.get(&d.name));
                let field = |k: &str| entry.and_then(|e| e.get(k)).and_then(|v| v.as_str()).map(String::from);
                field("git") == d.git && field("rev").as_ref() == Some(&d.version)
            })
        }
        Target::Qml => Box::new(|_| true),
    };
    Ok(wanted.iter().filter(|d| !has(d)).cloned().collect())
}

/// The manifest with these packages added or moved to the wanted version.
pub fn add(target: Target, manifest: &str, wanted: &[Dependency]) -> Result<String> {
    match target {
        Target::React => {
            let mut doc: Value = serde_json::from_str(manifest).context("dependencies.invalid", "package.json")?;
            let root = doc
                .as_object_mut()
                .ok_or_else(|| Diagnostic::new("dependencies.invalid", "package.json is not an object"))?;
            for d in wanted {
                let dev = root.get("devDependencies").is_some_and(|v| v.get(&d.name).is_some());
                let key = if dev { "devDependencies" } else { "dependencies" };
                let list = root.entry(key).or_insert_with(|| Value::Object(Default::default()));
                let list = list
                    .as_object_mut()
                    .ok_or_else(|| Diagnostic::new("dependencies.invalid", format!("`{key}` is not an object")))?;
                list.insert(d.name.clone(), d.version.clone().into());
                list.sort_keys();
            }
            Ok(serde_json::to_string_pretty(&doc).expect("JSON serializes") + "\n")
        }
        Target::Rune => {
            let mut doc: toml_edit::DocumentMut = manifest.parse().context("dependencies.invalid", "Cargo.toml")?;
            for d in wanted {
                let mut entry = toml_edit::InlineTable::new();
                if let Some(git) = &d.git {
                    entry.insert("git", git.as_str().into());
                }
                entry.insert("rev", d.version.as_str().into());
                doc["dependencies"].or_insert(toml_edit::table())[&d.name] = toml_edit::value(entry);
            }
            Ok(doc.to_string())
        }
        Target::Qml => Ok(manifest.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifests_keep_everything_else() {
        let d = Dependency { name: "@base-ui/react".into(), version: "1.10.0".into(), git: None };
        let before = r#"{"name":"app","scripts":{"b":"x","a":"y"},"dependencies":{"react":"19.3.1"}}"#;
        assert_eq!(missing(Target::React, before, std::slice::from_ref(&d)).unwrap().len(), 1);
        let after = add(Target::React, before, std::slice::from_ref(&d)).unwrap();
        assert!(missing(Target::React, &after, &[d]).unwrap().is_empty());
        let names: Vec<_> = after.lines().map(str::trim).collect();
        assert_eq!(names[1..5], ["\"name\": \"app\",", "\"scripts\": {", "\"b\": \"x\",", "\"a\": \"y\""]);

        let d = Dependency { name: "rune".into(), version: "abc".into(), git: Some("https://example.com/r".into()) };
        let before = "# mine\n[package]\nname = \"app\" # keep\n\n[dependencies]\nrune = { git = \"https://example.com/r\", rev = \"old\" }\n";
        assert_eq!(missing(Target::Rune, before, std::slice::from_ref(&d)).unwrap().len(), 1);
        let after = add(Target::Rune, before, std::slice::from_ref(&d)).unwrap();
        assert!(after.contains("# mine") && after.contains("# keep") && after.contains("rev = \"abc\""), "{after}");
        assert!(missing(Target::Rune, &after, &[d]).unwrap().is_empty());
    }
}
