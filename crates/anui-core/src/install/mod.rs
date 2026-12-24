//! Plan, apply, update and undo. Installed source belongs to the project: ANUI replaces a file
//! only when it is unchanged, merges when it can, and otherwise reports a conflict.

mod deps;
pub mod txn;

use crate::compose;
use crate::contract::*;
use crate::project::{CONFIG_FILE, Project, ProjectConfig, anui_home, check_version};
use crate::registry::{Dependency, Registry, sha256};
use crate::tokens;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use txn::Change;

pub const LOCK_FILE: &str = "anui.lock";
const BASE_DIR: &str = ".anui/base";

/// Contents of `anui.lock`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lockfile {
    pub schema_version: u32,
    pub components: BTreeMap<String, LockedComponent>,
    /// Project path to the digest of the original content ANUI installed there.
    pub files: BTreeMap<String, String>,
    /// Specifications whose views `update` generates again.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub compositions: BTreeSet<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LockedComponent {
    pub version: semver::Version,
    pub digest: String,
}

/// What to do. A plan is computed from this and the current files, and nothing else.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    /// Components to add, or to restore if their files were deleted.
    #[serde(default)]
    pub add: Vec<String>,
    /// Move everything installed to the registry's versions.
    #[serde(default)]
    pub update: bool,
    #[serde(default)]
    pub allow_deps: bool,
    /// Specification to compose: a *.json path in the project, or the name of a recipe to copy.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compose: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Create,
    Replace,
    /// Both sides changed, without overlap.
    Merge,
    /// The local edit stays; the registry has nothing new.
    KeepEdit,
    /// Deleted locally, and left that way.
    KeepDeleted,
    /// Both sides changed the same lines, or an unmanaged file is in the way.
    Conflict,
    /// No longer part of the registry's component, and never edited.
    Remove,
    Unchanged,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PlannedFile {
    pub path: String,
    pub action: Action,
    /// Unified diff from the current file to the result.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub diff: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Plan {
    pub schema_version: u32,
    /// Pass this to `anui apply`. It changes whenever anything below or any affected file does.
    pub digest: String,
    pub request: Request,
    pub components: BTreeMap<String, semver::Version>,
    pub files: Vec<PlannedFile>,
    /// Packages the project still needs.
    pub dependencies: Vec<Dependency>,
    /// Run this after applying, if `dependencies` is not empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dependency_command: Option<String>,
    /// One-time steps in the project's own code.
    pub setup: Vec<String>,
}

impl Plan {
    pub fn conflicts(&self) -> impl Iterator<Item = &PlannedFile> {
        self.files.iter().filter(|f| f.action == Action::Conflict)
    }
    pub fn is_empty(&self) -> bool {
        self.files.iter().all(|f| matches!(f.action, Action::Unchanged | Action::KeepEdit | Action::KeepDeleted))
    }
}

struct Computed {
    plan: Plan,
    changes: Vec<Change>,
}

pub fn open_registry() -> Result<Registry> {
    Registry::open(&anui_home()?.join("registry"))
}

pub fn read_lock(root: &Path) -> Result<Lockfile> {
    let path = root.join(LOCK_FILE);
    let Some(bytes) = txn::read_optional(&path)? else {
        return Ok(Lockfile { schema_version: SCHEMA_VERSION, ..Default::default() });
    };
    let lock: Lockfile = serde_json::from_slice(&bytes).context("lock.invalid", LOCK_FILE)?;
    check_version(lock.schema_version, LOCK_FILE)?;
    Ok(lock)
}

/// Create `anui.json`, for an existing project without one.
pub fn init(root: &Path, target: Option<Target>) -> Result<ProjectConfig> {
    let root = root.canonicalize().context("project.missing", root.display())?;
    if root.join(CONFIG_FILE).exists() {
        return Err(Diagnostic::new("project.exists", "this folder already has an anui.json")
            .subject(CONFIG_FILE)
            .into());
    }
    let target = target.or_else(|| detect(&root)).ok_or_else(|| {
        Diagnostic::new("project.target", "cannot tell which target this project uses")
            .fix("pass --target react, qml or rune")
    })?;
    let config = ProjectConfig::new(target);
    let guard = txn::open(&root)?;
    let text = |v: &ProjectConfig| serde_json::to_string_pretty(v).expect("configuration serializes") + "\n";
    txn::commit(&root, &guard, &[Change { path: CONFIG_FILE.into(), content: Some(text(&config)) }])?;
    Ok(config)
}

fn detect(root: &Path) -> Option<Target> {
    let has = |file: &str, word: &str| std::fs::read_to_string(root.join(file)).is_ok_and(|t| t.contains(word));
    let qml = || {
        let mut files = std::fs::read_dir(root).into_iter().flatten().flatten();
        files.any(|e| e.path().extension().is_some_and(|x| x == "qml"))
    };
    let found = [
        (Target::React, has("package.json", "\"react\"")),
        (Target::Rune, has("Cargo.toml", "rune")),
        (Target::Qml, qml()),
    ];
    let mut found = found.into_iter().filter(|f| f.1).map(|f| f.0);
    // Two matches are a guess, not an answer.
    found.next().filter(|_| found.next().is_none())
}

/// Text of a bundled recipe.
fn recipe(name: &str) -> Result<String> {
    crate::project::check_slug(name)?;
    std::fs::read_to_string(anui_home()?.join(format!("registry/recipes/{name}.ui.json"))).map_err(|_| {
        Diagnostic::new("compose.missing", format!("`{name}` is neither a file nor a recipe"))
            .subject(name)
            .fix("pass a path to a *.ui.json file, or the recipe `settings`")
            .into()
    })
}

/// Copy ANUI's tokens into the project, so it can change them. `anui update` then rebuilds the theme.
pub fn eject_tokens(project: &Project) -> Result<Vec<String>> {
    const DIR: &str = "anui-tokens";
    let root = &project.root;
    if project.config.tokens.is_some() || root.join(DIR).exists() {
        return Err(Diagnostic::new("tokens.exist", "the project already has its own tokens").subject(DIR).into());
    }
    let source = anui_home()?.join("registry/tokens");
    let mut changes = vec![];
    for e in std::fs::read_dir(&source).context("tokens.missing", source.display())? {
        let e = e.context("tokens.missing", source.display())?;
        let text = std::fs::read_to_string(e.path()).context("tokens.missing", e.path().display())?;
        changes.push(Change { path: format!("{DIR}/{}", e.file_name().to_string_lossy()), content: Some(text) });
    }
    changes.sort_by(|a, b| a.path.cmp(&b.path));
    let config = ProjectConfig { tokens: Some(format!("{DIR}/anui.resolver.json")), ..project.config.clone() };
    let text = serde_json::to_string_pretty(&config).expect("configuration serializes") + "\n";
    changes.push(Change { path: CONFIG_FILE.into(), content: Some(text) });
    txn::commit(root, &txn::open(root)?, &changes)?;
    Ok(changes.into_iter().map(|c| c.path).collect())
}

/// Compute a plan and remember its request under `.anui/plans`.
pub fn plan(project: &Project, registry: &Registry, request: &Request) -> Result<Plan> {
    let _guard = txn::open(&project.root)?;
    let plan = compute(project, registry, request)?.plan;
    let dir = project.root.join(".anui/plans");
    std::fs::create_dir_all(&dir).context("io.write", dir.display())?;
    let path = dir.join(format!("{}.json", plan.digest));
    std::fs::write(&path, serde_json::to_string(request).expect("requests serialize"))
        .context("io.write", path.display())?;
    Ok(plan)
}

/// Compute the plan again and apply it, if it is still the one the caller saw.
pub fn apply(project: &Project, registry: &Registry, digest: &str) -> Result<Plan> {
    if digest.len() != 64 || !digest.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Diagnostic::new("plan.unknown", "a plan digest has 64 hexadecimal digits").subject(digest).into());
    }
    let path = project.root.join(format!(".anui/plans/{digest}.json"));
    let text = std::fs::read_to_string(&path).map_err(|_| {
        Diagnostic::new("plan.unknown", "no plan has this digest")
            .subject(digest)
            .fix("run `anui add` or `anui update` again")
    })?;
    let request: Request = serde_json::from_str(&text).context("plan.invalid", path.display())?;
    let guard = txn::open(&project.root)?;
    let computed = compute(project, registry, &request)?;
    if computed.plan.digest != digest {
        return Err(Diagnostic::new("plan.stale", "files, tokens or the registry changed since this plan was made")
            .subject(digest)
            .fix("plan again and review the new diff")
            .into());
    }
    let conflicts: Vec<_> = computed
        .plan
        .conflicts()
        .map(|f| {
            Diagnostic::new("plan.conflict", "cannot be merged; nothing was written")
                .subject(&f.path)
                .fix("bring your file closer to the registry's version, or move it away, then plan again")
        })
        .collect();
    if !conflicts.is_empty() {
        return Err(Error(conflicts));
    }
    if !computed.changes.is_empty() {
        txn::commit(&project.root, &guard, &computed.changes)?;
    }
    let _ = std::fs::remove_file(&path);
    Ok(computed.plan)
}

pub fn undo(project: &Project) -> Result<Vec<String>> {
    let guard = txn::open(&project.root)?;
    txn::undo(&project.root, &guard)
}

/// Local edits: each installed file that differs from its original.
pub fn local_edits(project: &Project) -> Result<Vec<PlannedFile>> {
    let lock = read_lock(&project.root)?;
    let mut out = vec![];
    for (path, base) in &lock.files {
        let local = read_text(&txn::resolve(&project.root, path)?)?;
        let original = read_base(&project.root, base)?;
        match local {
            None => out.push(PlannedFile { path: path.clone(), action: Action::KeepDeleted, diff: String::new() }),
            Some(l) if l != original => {
                out.push(PlannedFile { path: path.clone(), action: Action::KeepEdit, diff: diff(path, &original, &l) });
            }
            Some(_) => {}
        }
    }
    Ok(out)
}

fn compute(project: &Project, registry: &Registry, request: &Request) -> Result<Computed> {
    let (root, config) = (&project.root, &project.config);
    let lock = read_lock(root)?;
    for id in &request.add {
        crate::project::check_slug(id)?;
    }

    let mut files = vec![];
    let mut changes: Vec<Change> = vec![];
    let mut specs = BTreeSet::new();
    // A recipe becomes a file of the project, which the person may change afterwards.
    let mut copied = None;
    if let Some(name) = &request.compose {
        let path = if name.ends_with(".json") { name.clone() } else { format!("{name}.ui.json") };
        if path != *name && read_text(&txn::resolve(root, &path)?)?.is_none() {
            let text = recipe(name)?;
            files.push(PlannedFile { path: path.clone(), action: Action::Create, diff: diff(&path, "", &text) });
            changes.push(Change { path: path.clone(), content: Some(text.clone()) });
            copied = Some(text);
        }
        specs.insert(path);
    }
    if request.update {
        specs.extend(lock.compositions.iter().cloned());
    }
    let mut seen = vec![]; // Digest input: the state of every file the plan looked at.
    let mut views = vec![];
    for path in &specs {
        let copy = copied.take_if(|_| files.iter().any(|f| f.path == *path));
        let text = read_text(&txn::resolve(root, path)?)?.or(copy).ok_or_else(|| {
            Error::from(
                Diagnostic::new("compose.missing", "the specification does not exist")
                    .subject(path)
                    .fix("restore the file, or compose another one"),
            )
        })?;
        let spec = compose::Spec::parse(&text, path)?;
        compose::check(&spec, registry, config.target)?;
        seen.push((path.clone(), Some(sha256(&text))));
        views.push(spec);
    }

    // Only what this request names is touched. Everything else keeps its files and version, even
    // when the registry has moved on.
    let named = if request.update {
        lock.components.keys().chain(&request.add).cloned().collect()
    } else {
        let used = views.iter().flat_map(compose::Spec::components).filter(|id| !lock.components.contains_key(id));
        request.add.iter().cloned().chain(used).collect::<Vec<_>>()
    };
    let manifests = registry.resolve(&named)?;

    let mut new_lock = lock.clone();
    new_lock.schema_version = SCHEMA_VERSION;
    new_lock.compositions.extend(specs);
    let mut desired: BTreeMap<String, String> = BTreeMap::new();
    let mut dependencies = BTreeSet::new();
    for m in &manifests {
        let entry = &registry.index.components[&m.id];
        if let Some(old) = lock.components.get(&m.id).filter(|o| o.digest != entry.digest && !request.update) {
            let message = format!("version {} is installed and the registry has {}", old.version, m.version);
            return Err(Diagnostic::new("component.outdated", message)
                .subject(&m.id)
                .fix("run `anui update` first")
                .into());
        }
        let locked = LockedComponent { version: m.version.clone(), digest: entry.digest.clone() };
        new_lock.components.insert(m.id.clone(), locked);
        for (name, content) in registry.files(m, config.target)? {
            let path = format!("{}/{name}", config.dir());
            if desired.insert(path.clone(), content).is_some() {
                return Err(Diagnostic::new("registry.overlap", "two components install the same file")
                    .subject(path)
                    .into());
            }
        }
        dependencies.extend(m.targets[&config.target].dependencies.iter().cloned());
    }

    // Composed views. The person's handler file is created once, and then left alone.
    let mut composed = BTreeSet::new();
    let mut handlers = vec![];
    for spec in &views {
        let c = compose::generate(spec, config.target, config.dir());
        let path = format!("{}/{}", config.dir(), c.view.0);
        composed.insert(path.clone());
        if desired.insert(path.clone(), c.view.1).is_some() {
            return Err(Diagnostic::new(
                "compose.overlap",
                "another file has this name; change the specification's `id`",
            )
            .subject(path)
            .into());
        }
        handlers.push((c.handlers, c.setup));
    }

    // Generated files follow the same rules as components, so an edited one is never lost.
    for f in tokens::emit(&tokens::load(&token_source(project)?)?, config.target) {
        desired.insert(format!("{}/{}", config.dir(), f.path), f.text);
    }
    let prefix = format!("{}/", config.dir());
    // On update, files the registry dropped leave the index too.
    let kept = lock.files.keys().filter(|_| !request.update);
    let all: BTreeSet<&str> = desired.keys().chain(kept).filter_map(|p| p.strip_prefix(&prefix)).collect();
    if let Some((name, text)) = module_index(config.target, all.into_iter()) {
        desired.insert(format!("{prefix}{name}"), text);
    }

    let mut setup = if lock.files.is_empty() { setup(config) } else { vec![] };
    for ((path, text), show) in handlers {
        let local = read_text(&txn::resolve(root, &path)?)?;
        seen.push((path.clone(), local.as_ref().map(sha256)));
        if local.is_none() {
            setup.push(show);
            files.push(PlannedFile { path: path.clone(), action: Action::Create, diff: diff(&path, "", &text) });
            changes.push(Change { path, content: Some(text) });
        }
    }
    if request.update {
        for (path, sha) in lock.files.iter().filter(|(p, _)| !desired.contains_key(*p)) {
            let local = read_text(&txn::resolve(root, path)?)?;
            new_lock.files.remove(path);
            seen.push((path.clone(), local.as_ref().map(sha256)));
            // An edited file stays, and is the project's own from now on.
            let action =
                if local.as_ref().map(sha256).as_ref() == Some(sha) { Action::Remove } else { Action::KeepEdit };
            if action == Action::Remove {
                changes.push(Change { path: path.clone(), content: None });
            }
            files.push(PlannedFile { path: path.clone(), action, diff: String::new() });
        }
    }
    for (path, new) in desired {
        let local = read_text(&txn::resolve(root, &path)?)?;
        let old = lock.files.get(&path);
        seen.push((path.clone(), local.as_ref().map(sha256)));
        let base = old.map(|sha| read_base(root, sha)).transpose()?;
        let restore = !request.add.is_empty() || (request.compose.is_some() && composed.contains(&path));
        let (mut action, mut result) = decide(base.as_deref(), local.as_deref(), &new, restore);
        // Edits to a generated view have no place in the specification, so do not hide them in a merge.
        if action == Action::Merge && composed.contains(&path) {
            (action, result) = (Action::Conflict, None);
        }
        let shown = result.as_ref().map(|r| diff(&path, local.as_deref().unwrap_or_default(), r));
        files.push(PlannedFile { path: path.clone(), action, diff: shown.unwrap_or_default() });
        let sha = sha256(&new);
        let base_path = format!("{BASE_DIR}/{sha}");
        if !root.join(&base_path).is_file() && !changes.iter().any(|c| c.path == base_path) {
            changes.push(Change { path: base_path, content: Some(new) });
        }
        new_lock.files.insert(path.clone(), sha);
        if let Some(content) = result {
            changes.push(Change { path, content: Some(content) });
        }
    }

    let dependencies: Vec<_> = dependencies.into_iter().collect();
    let mut missing = vec![];
    if let Some(name) = deps::manifest_file(config.target).filter(|_| !dependencies.is_empty()) {
        let path = txn::resolve(root, name)?;
        let text = read_text(&path)?.ok_or_else(|| {
            Error::from(Diagnostic::new("project.dependencies", format!("the project has no {name}")).subject(name))
        })?;
        seen.push((name.into(), Some(sha256(&text))));
        missing = deps::missing(config.target, &text, &dependencies)?;
        if request.allow_deps && !missing.is_empty() {
            let new = deps::add(config.target, &text, &missing)?;
            files.push(PlannedFile { path: name.into(), action: Action::Merge, diff: diff(name, &text, &new) });
            changes.push(Change { path: name.into(), content: Some(new) });
        }
    }

    let used: BTreeSet<_> = new_lock.files.values().collect();
    for old in lock.files.values().collect::<BTreeSet<_>>() {
        if !used.contains(old) && root.join(format!("{BASE_DIR}/{old}")).is_file() {
            changes.push(Change { path: format!("{BASE_DIR}/{old}"), content: None });
        }
    }
    if new_lock != lock {
        changes.push(Change {
            path: LOCK_FILE.into(),
            content: Some(serde_json::to_string_pretty(&new_lock).expect("lockfiles serialize") + "\n"),
        });
    }

    let mut plan = Plan {
        schema_version: SCHEMA_VERSION,
        digest: String::new(),
        request: request.clone(),
        components: new_lock.components.iter().map(|(id, c)| (id.clone(), c.version.clone())).collect(),
        files,
        dependency_command: deps::install_command(config.target, root)
            .filter(|_| !missing.is_empty())
            .map(String::from),
        dependencies: missing,
        setup,
    };
    let input = serde_json::to_string(&(&plan, registry.digest(), config, &lock, &seen)).expect("plans serialize");
    plan.digest = sha256(input);
    Ok(Computed { plan, changes })
}

/// What happens to one file. The text is the new content, when the file changes.
fn decide(base: Option<&str>, local: Option<&str>, new: &str, restore: bool) -> (Action, Option<String>) {
    match (base, local) {
        (_, Some(l)) if l == new => (Action::Unchanged, None),
        (None, None) => (Action::Create, Some(new.into())),
        (None, Some(_)) => (Action::Conflict, None),
        (Some(_), None) if restore => (Action::Create, Some(new.into())),
        (Some(_), None) => (Action::KeepDeleted, None),
        (Some(b), Some(l)) if l == b => (Action::Replace, Some(new.into())),
        (Some(b), Some(_)) if b == new => (Action::KeepEdit, None),
        (Some(b), Some(l)) => match diffy::merge(b, l, new) {
            Ok(merged) => (Action::Merge, Some(merged)),
            Err(_) => (Action::Conflict, None),
        },
    }
}

fn diff(path: &str, old: &str, new: &str) -> String {
    if old == new {
        return String::new();
    }
    diffy::DiffOptions::new()
        .set_original_filename(format!("a/{path}"))
        .set_modified_filename(format!("b/{path}"))
        .create_patch(old, new)
        .to_string()
}

fn read_text(path: &Path) -> Result<Option<String>> {
    txn::read_optional(path)?.map(|b| String::from_utf8(b).context("file.encoding", path.display())).transpose()
}

fn read_base(root: &Path, sha: &str) -> Result<String> {
    let path = root.join(BASE_DIR).join(sha);
    let text = std::fs::read_to_string(&path).ok().filter(|t| sha256(t) == *sha);
    text.ok_or_else(|| {
        Diagnostic::new("base.missing", "the stored original of an installed file is missing or damaged")
            .subject(format!("{BASE_DIR}/{sha}"))
            .fix("restore .anui/base from version control")
            .into()
    })
}

pub fn token_source(project: &Project) -> Result<PathBuf> {
    match &project.config.tokens {
        Some(p) => txn::resolve(&project.root, p),
        None => Ok(anui_home()?.join("registry/tokens/anui.resolver.json")),
    }
}

/// File that makes the folder importable as one unit, for targets that need one.
fn module_index<'a>(target: Target, files: impl Iterator<Item = &'a str>) -> Option<(&'static str, String)> {
    // `mod` is the index itself, which is already installed when a second component is added.
    let stem = |f: &'a str, ext: &str| f.strip_suffix(ext).filter(|s| !s.contains('/') && *s != "mod");
    match target {
        Target::React => None,
        Target::Qml => {
            let line = |s| if s == "Theme" { "singleton Theme Theme.qml\n".into() } else { format!("{s} {s}.qml\n") };
            Some(("qmldir", files.filter_map(|f| stem(f, ".qml")).map(line).collect()))
        }
        Target::Rune => {
            // Without `skip`, `cargo fmt` with another style would look like an edit to every file.
            let note = "//! Generated by ANUI from the installed components. Do not edit.\n#![allow(dead_code)]\n\n";
            Some((
                "mod.rs",
                files
                    .filter_map(|f| stem(f, ".rs"))
                    .fold(note.to_string(), |s, m| s + &format!("#[rustfmt::skip]\npub mod {m};\n")),
            ))
        }
    }
}

fn setup(config: &ProjectConfig) -> Vec<String> {
    let dir = config.dir();
    match config.target {
        Target::React => vec![
            format!("import `{dir}/theme.css` in the main stylesheet, after `@import 'tailwindcss'`"),
            format!("exclude `{dir}` from automatic formatting, or ANUI sees the changes as edits"),
        ],
        Target::Qml => vec![format!("add `import \"{dir}\" as Anui` where components are used")],
        Target::Rune => vec![
            "add `mod anui;` to main.rs".into(),
            "build `anui::theme::Tokens::new(theme, density)` in the view".into(),
        ],
    }
}

#[cfg(test)]
mod tests;
