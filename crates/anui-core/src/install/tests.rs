use super::*;
use crate::registry::tests::fixture;
use serde_json::json;
use std::collections::BTreeMap;
use std::fs;

struct Lab {
    dir: tempfile::TempDir,
    registry: Registry,
}

const V1: &str = "one\ntwo\nthree\nfour\nfive\nsix\nseven\n";

fn lab() -> Lab {
    let dir = tempfile::tempdir().unwrap();
    let registry = fixture(
        &dir.path().join("registry"),
        &[("a", "1.0.0", json!({ "b": "*" }), V1), ("b", "1.0.0", json!({}), "b\n")],
    );
    Lab { dir, registry }
}

impl Lab {
    fn project(&self, name: &str) -> Project {
        let root = self.dir.path().join(name);
        fs::create_dir_all(&root).unwrap();
        init(&root, Some(Target::React)).unwrap();
        Project::open(&root).unwrap()
    }
    fn publish(&mut self, version: &str, source: &str) {
        self.registry = fixture(
            &self.dir.path().join("registry"),
            &[("a", version, json!({ "b": "*" }), source), ("b", "1.0.0", json!({}), "b\n")],
        );
    }
    fn go(&self, p: &Project, r: Request) -> Result<Plan> {
        let plan = plan(p, &self.registry, &r)?;
        apply(p, &self.registry, &plan.digest)
    }
}

fn add(id: &str) -> Request {
    Request { add: vec![id.into()], update: false, allow_deps: false, compose: None }
}

fn update() -> Request {
    Request { add: vec![], update: true, allow_deps: false, compose: None }
}

fn action(p: &Plan, path: &str) -> Action {
    p.files.iter().find(|f| f.path == path).unwrap_or_else(|| panic!("{path} not in {p:#?}")).action
}

/// Files that belong in version control.
fn tree(root: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(d) = todo.pop() {
        for e in fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            let name = p.strip_prefix(root).unwrap().display().to_string();
            if [".anui/lock", ".anui/.gitignore", ".anui/plans", ".anui/undo", ".anui/txn"].contains(&name.as_str()) {
                continue;
            }
            if p.is_dir() {
                todo.push(p)
            } else {
                out.insert(name, fs::read_to_string(&p).unwrap());
            }
        }
    }
    out
}

#[test]
fn two_clean_installs_are_identical() {
    let l = lab();
    let (one, two) = (l.project("one"), l.project("two"));
    for p in [&one, &two] {
        l.go(p, add("a")).unwrap();
    }
    let t = tree(&one.root);
    assert_eq!(t, tree(&two.root));
    assert!(
        t.contains_key("src/anui/a.tsx") && t.contains_key("src/anui/b.tsx") && t.contains_key("src/anui/theme.css")
    );
    assert!(plan(&one, &l.registry, &add("a")).unwrap().is_empty(), "a second install has nothing to do");
}

#[test]
fn edits_survive_updates() {
    let mut l = lab();
    let p = l.project("p");
    l.go(&p, add("a")).unwrap();
    let file = p.root.join("src/anui/a.tsx");
    fs::write(&file, V1.replace("one", "MINE")).unwrap();

    // Nothing new in the registry: the edit simply stays.
    let same = l.go(&p, update()).unwrap();
    assert_eq!(action(&same, "src/anui/a.tsx"), Action::KeepEdit);

    // A distant change merges with the edit.
    let v2 = V1.replace("seven", "SEVEN");
    l.publish("1.1.0", &v2);
    let merged = l.go(&p, update()).unwrap();
    assert_eq!(action(&merged, "src/anui/a.tsx"), Action::Merge);
    assert_eq!(fs::read_to_string(&file).unwrap(), V1.replace("one", "MINE").replace("seven", "SEVEN"));
    assert_eq!(merged.components["a"], semver::Version::new(1, 1, 0));

    // A change to the edited line conflicts, and then nothing at all is written.
    l.publish("1.2.0", &v2.replace("one", "THEIRS"));
    let before = tree(&p.root);
    let plan = plan(&p, &l.registry, &update()).unwrap();
    assert_eq!(action(&plan, "src/anui/a.tsx"), Action::Conflict);
    let e = apply(&p, &l.registry, &plan.digest).unwrap_err();
    assert_eq!(e.0[0].code, "plan.conflict");
    assert_eq!(tree(&p.root), before);

    // The next update still merges against the right original.
    fs::write(&file, v2.replace("one", "THEIRS").replace("four", "FOUR")).unwrap();
    l.go(&p, update()).unwrap();
    assert!(fs::read_to_string(&file).unwrap().contains("FOUR"));
}

#[test]
fn an_unmanaged_file_is_never_taken_over() {
    let l = lab();
    let p = l.project("p");
    let file = p.root.join("src/anui/a.tsx");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "my own component").unwrap();
    assert_eq!(l.go(&p, add("a")).unwrap_err().0[0].code, "plan.conflict");
    assert_eq!(fs::read_to_string(&file).unwrap(), "my own component");
}

#[test]
fn a_plan_is_refused_once_anything_changed() {
    let mut l = lab();
    let p = l.project("p");
    let first = plan(&p, &l.registry, &add("a")).unwrap();
    let stale = |l: &Lab| apply(&p, &l.registry, &first.digest).unwrap_err().0[0].code.clone();

    let file = p.root.join("src/anui/b.tsx");
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, "b\n").unwrap();
    assert_eq!(stale(&l), "plan.stale");
    fs::remove_file(&file).unwrap();

    l.publish("1.0.1", "changed\n");
    assert_eq!(stale(&l), "plan.stale");
    l.publish("1.0.0", V1);
    apply(&p, &l.registry, &first.digest).unwrap();
    assert_eq!(stale(&l), "plan.unknown", "a plan works once");
    assert_eq!(apply(&p, &l.registry, "../../../etc/passwd").unwrap_err().0[0].code, "plan.unknown");
}

#[test]
fn adding_one_component_leaves_others_as_they_are() {
    let mut l = lab();
    let p = l.project("p");
    l.go(&p, add("b")).unwrap();
    fs::remove_file(p.root.join("src/anui/b.tsx")).unwrap();
    l.registry =
        fixture(&l.dir.path().join("registry"), &[("a", "1.0.0", json!({}), V1), ("b", "2.0.0", json!({}), "b2\n")]);
    let r = l.go(&p, add("a")).unwrap();
    assert!(!p.root.join("src/anui/b.tsx").exists());
    assert!(r.files.iter().all(|f| f.path != "src/anui/b.tsx"));
    assert_eq!(r.components["b"], semver::Version::new(1, 0, 0));
    assert_eq!(l.go(&p, add("b")).unwrap_err().0[0].code, "component.outdated");
}

#[test]
fn files_the_registry_dropped_are_removed_unless_edited() {
    for edited in [false, true] {
        let mut l = lab();
        let p = l.project("p");
        l.go(&p, add("a")).unwrap();
        let old = p.root.join("src/anui/a.tsx");
        if edited {
            fs::write(&old, "mine").unwrap();
        }
        // Version 2 renames the file.
        let dir = l.dir.path().join("registry/components/a");
        let manifest = fs::read_to_string(dir.join("component.json")).unwrap();
        fs::write(dir.join("component.json"), manifest.replace("a.tsx", "renamed.tsx").replace("1.0.0", "2.0.0"))
            .unwrap();
        fs::rename(dir.join("react/a.tsx"), dir.join("react/renamed.tsx")).unwrap();
        let index = crate::registry::build_index(&l.dir.path().join("registry")).unwrap();
        l.registry.index = index;
        l.go(&p, update()).unwrap();
        assert_eq!(old.exists(), edited);
        assert!(p.root.join("src/anui/renamed.tsx").exists());
        assert!(!read_lock(&p.root).unwrap().files.contains_key("src/anui/a.tsx"));
    }
}

#[test]
fn undo_removes_an_install() {
    let l = lab();
    let p = l.project("p");
    let before = tree(&p.root);
    l.go(&p, add("a")).unwrap();
    undo(&p).unwrap();
    assert_eq!(tree(&p.root), before);
}

#[test]
fn the_module_index_does_not_list_itself() {
    let (_, text) = module_index(Target::Rune, ["button.rs", "mod.rs", "theme.rs"].into_iter()).unwrap();
    let modules: Vec<_> = text.lines().filter(|l| l.starts_with("pub mod")).collect();
    assert_eq!(modules, ["pub mod button;", "pub mod theme;"]);
}
