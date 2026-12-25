use super::*;
use crate::install::{self, Action as Planned, Request, open_registry};
use crate::project::Project;
use serde_json::json;
use std::fs;

fn recipe() -> Value {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry/recipes/settings.ui.json");
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

fn view(root: Value) -> Value {
    json!({ "schemaVersion": 1, "id": "demo", "title": "Demo", "state": { "on": true, "name": "x" }, "handlers": ["save"], "root": root })
}

fn problems(spec: Value, target: Target) -> Vec<String> {
    let parsed = match Spec::parse(&spec.to_string(), "demo.ui.json") {
        Ok(s) => s,
        Err(e) => return e.0.into_iter().map(|d| d.code).collect(),
    };
    check(&parsed, &open_registry().unwrap(), target)
        .err()
        .map_or(vec![], |e| e.0.into_iter().map(|d| d.code).collect())
}

#[test]
fn every_mistake_is_named_and_nothing_is_guessed() {
    let button = |extra: Value| {
        let mut n = json!({ "id": "a", "component": "button", "props": { "label": "Go" } });
        n.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        view(n)
    };
    assert!(problems(button(json!({})), Target::React).is_empty());
    for (extra, want) in [
        (json!({ "component": "carousel" }), "compose.unsupported"),
        (json!({ "component": "icon", "props": { "name": "x" } }), "compose.unsupported"),
        (json!({ "props": {} }), "compose.prop"),
        (json!({ "props": { "label": "Go", "size": "xl" } }), "compose.prop"),
        (json!({ "props": { "label": "Go", "variant": "neon" } }), "compose.prop"),
        (json!({ "props": { "label": { "state": "name" } } }), "compose.prop"),
        (json!({ "on": { "hover": [] } }), "compose.event"),
        (json!({ "on": { "press": [{ "call": "launch" }] } }), "compose.handler"),
        (json!({ "on": { "press": [{ "set": { "state": "on", "to": "yes" } }] } }), "compose.state"),
        (json!({ "on": { "press": [{ "eval": "alert(1)" }] } }), "compose.invalid"),
        (json!({ "children": [{ "id": "b", "component": "separator" }] }), "compose.slot"),
        (json!({ "id": "a b" }), "compose.invalid"),
        (json!({ "layout": { "kind": "row" } }), "compose.invalid"),
    ] {
        for t in Target::ALL {
            assert!(
                problems(button(extra.clone()), t).contains(&want.to_string()),
                "{extra} on {t}: {:?}",
                problems(button(extra.clone()), t)
            );
        }
    }
    let twice =
        json!({ "id": "a", "layout": { "kind": "row" }, "children": [{ "id": "a", "component": "separator" }] });
    assert_eq!(problems(view(twice), Target::Qml), ["compose.invalid"]);
    let shared = json!({ "id": "r", "layout": { "kind": "row" }, "children": [
        { "id": "a", "component": "text-input", "props": { "label": "A", "value": { "state": "name" } } },
        { "id": "b", "component": "text-input", "props": { "label": "B", "value": { "state": "name" } } }
    ] });
    assert!(problems(view(shared), Target::Rune).contains(&"compose.state".to_string()));
}

#[test]
fn text_from_a_specification_stays_text() {
    let evil = r#""}; alert(1); //</Button>{x}"#;
    let spec = view(json!({ "id": "a", "component": "button", "props": { "label": evil } }));
    let spec = Spec::parse(&spec.to_string(), "demo").unwrap();
    let source = |t| generate(&spec, t, "src/anui").view.1;
    assert!(source(Target::React).contains(&format!("{{{}}}", serde_json::to_string(evil).unwrap())));
    assert!(source(Target::Qml).contains(&format!("text: {}", serde_json::to_string(evil).unwrap())));
    assert!(source(Target::Rune).contains(&format!("{evil:?}")));
}

#[test]
fn a_sidebar_follows_the_window_unless_told_otherwise() {
    let source = |compact: Option<bool>, t| {
        let mut r = recipe();
        if let Some(c) = compact {
            r["root"]["children"][0]["props"]["compact"] = c.into();
        }
        generate(&Spec::parse(&r.to_string(), "demo").unwrap(), t, "src/anui").view.1
    };
    for (t, follows, fixed) in [
        (Target::React, "compact={compact}", "compact={true}"),
        (Target::Qml, "compact: view.width < 640", "compact: true"),
        (Target::Rune, "&s.section, compact,", "&s.section, true,"),
    ] {
        assert!(source(None, t).contains(follows) && !source(None, t).contains(fixed), "{t}");
        assert!(source(Some(true), t).contains(fixed) && !source(Some(true), t).contains("640"), "{t}");
    }
}

#[test]
fn regenerating_keeps_handlers_and_reports_edited_views() {
    let registry = open_registry().unwrap();
    for (target, view, own) in [
        (Target::React, "src/anui/settings-view.tsx", "src/settings.tsx"),
        (Target::Qml, "anui/SettingsView.qml", "Settings.qml"),
        (Target::Rune, "src/anui/settings_view.rs", "src/settings.rs"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        fs::write(root.join("package.json"), "{}").unwrap();
        fs::write(root.join("Cargo.toml"), "[package]\nname = \"x\"\n").unwrap();
        install::init(&root, Some(target)).unwrap();
        let project = Project::open(&root).unwrap();
        let spec = root.join("settings.ui.json");
        let write = |title: &str| {
            let mut r = recipe();
            r["root"]["children"][1]["children"][1]["children"][1]["props"]["label"] = title.into();
            fs::write(&spec, r.to_string()).unwrap();
        };
        let request = Request { compose: Some("settings.ui.json".into()), ..Default::default() };
        let go = || {
            let plan = install::plan(&project, &registry, &request)?;
            install::apply(&project, &registry, &plan.digest)
        };

        // A broken specification writes nothing.
        let mut broken = recipe();
        broken["root"]["children"][0]["props"]["zoom"] = json!(2);
        fs::write(&spec, broken.to_string()).unwrap();
        assert!(
            go().unwrap_err().0.iter().any(|d| d.code == "compose.prop" && d.subject.as_deref() == Some("sections"))
        );
        assert!(!root.join(view).exists() && !root.join("anui.lock").exists());

        write("Save");
        go().unwrap();
        fs::write(root.join(own), "mine").unwrap();
        write("Store it");
        go().unwrap();
        assert!(fs::read_to_string(root.join(view)).unwrap().contains("Store it"));
        assert_eq!(fs::read_to_string(root.join(own)).unwrap(), "mine");

        // An edit to the view has no place in the specification, so it must not vanish.
        let edited = fs::read_to_string(root.join(view)).unwrap() + "// tweak\n";
        fs::write(root.join(view), &edited).unwrap();
        write("Keep");
        let plan = install::plan(&project, &registry, &request).unwrap();
        assert!(plan.files.iter().any(|f| f.path == view && f.action == Planned::Conflict));
        assert!(install::apply(&project, &registry, &plan.digest).is_err());
        assert_eq!(fs::read_to_string(root.join(view)).unwrap(), edited);
    }
}
