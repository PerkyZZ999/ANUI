//! Evidence a person can judge without running anything, and approvals that expire when anything
//! they were given for changes.

mod html;

use crate::contract::*;
use crate::install::{open_registry, txn};
use crate::project::Project;
use crate::registry::sha256;
use crate::validate::{self, Validation};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const DIR: &str = ".anui/reviews";

/// Contents of `bundle.json`. Paths are relative to the bundle.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Bundle {
    pub schema_version: u32,
    /// What was asked for, in the person's words.
    pub intent: String,
    pub created: String,
    pub anui: String,
    /// Digest of the component registry.
    pub registry: String,
    /// Digest of the project's source when the evidence was made.
    pub source: String,
    /// Git revision the diff starts from, if the project uses Git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub changed_files: Vec<ChangedFile>,
    /// Why there is no diff, if there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_diff: Option<String>,
    pub machine: Value,
    /// Fixture, window size and steps of every scenario, as they were played.
    pub scenarios: Vec<Scenario>,
    pub validation: Validation,
    /// Every other file of the bundle with its SHA-256.
    pub artifacts: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangedFile {
    pub path: String,
    pub added: usize,
    pub removed: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    Approved,
    ChangesRequested,
}

/// Contents of `approval.json`: a person's decision about one exact bundle.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Approval {
    pub schema_version: u32,
    pub decision: Decision,
    /// SHA-256 of `bundle.json`.
    pub bundle: String,
    pub source: String,
    pub date: String,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub requests: Vec<ChangeRequest>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ChangeRequest {
    /// ID of the element, or empty for the whole view.
    pub element: String,
    /// Image that shows the problem, if the person named one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<String>,
    pub comment: String,
    pub severity: Severity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Must,
    Should,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// No bundle, or no decision about the newest one.
    None,
    Approved,
    ChangesRequested,
    /// Source or evidence changed after the decision.
    Stale,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReviewStatus {
    pub state: State,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bundle: Option<String>,
    pub reasons: Vec<String>,
    pub requests: Vec<ChangeRequest>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub comment: String,
}

/// Validate the scenarios and pack everything a reviewer needs. Returns the bundle's ID, which is
/// the start of its hash.
pub fn create(
    project: &Project,
    intent: &str,
    scenarios: &[Scenario],
    since: Option<&str>,
) -> Result<(String, Bundle)> {
    let intent = intent.trim();
    if intent.is_empty() {
        return Err(Diagnostic::new("review.intent", "say what was asked for").fix("pass --intent \"...\"").into());
    }
    let source = source_digest(&project.root)?;
    let mut validation = validate::validate(project, scenarios, false)?;
    if source_digest(&project.root)? != source {
        return Err(Diagnostic::new("review.changed", "the source changed while the evidence was made")
            .fix("run it again")
            .into());
    }

    // The lock keeps two reviews apart, and `resolve` refuses links that lead out of the project.
    let _lock = txn::open(&project.root)?;
    let work = txn::resolve(&project.root, &format!("{DIR}/.new"))?;
    if work.exists() {
        std::fs::remove_dir_all(&work).context("io.write", work.display())?;
    }
    std::fs::create_dir_all(work.join("snapshots")).context("io.write", work.display())?;
    let mut artifacts = BTreeMap::new();
    let mut put = |name: String, bytes: Vec<u8>| -> Result<()> {
        artifacts.insert(name.clone(), sha256(&bytes));
        std::fs::write(work.join(&name), bytes).context("io.write", &name)
    };
    let mut images = BTreeMap::new();
    for run in &mut validation.runs {
        for s in &mut run.snapshots {
            for (path, kind) in [(&mut s.image, "png"), (&mut s.tree, "tree.json")] {
                let bytes = std::fs::read(project.root.join(&*path)).context("io.read", &path)?;
                *path = format!("snapshots/{}--{}.{kind}", run.scenario, s.name);
                if kind == "png" {
                    images.insert(path.clone(), bytes.clone());
                }
                put(path.clone(), bytes)?;
            }
        }
    }

    let previous = last_approved(&project.root)?;
    let diff = git_diff(&project.root, since.or(previous.as_deref()));
    let (since, commit, patch, no_diff) = match diff {
        Ok(d) => (Some(d.since), d.commit, d.patch, None),
        Err(why) => (None, None, String::new(), Some(why)),
    };
    let changed_files = summarize(&patch);
    if !patch.is_empty() {
        put("changes.patch".into(), patch.clone().into_bytes())?;
    }

    let mut bundle = Bundle {
        schema_version: SCHEMA_VERSION,
        intent: intent.into(),
        created: now(),
        anui: env!("CARGO_PKG_VERSION").into(),
        registry: open_registry()?.digest(),
        source,
        since,
        commit,
        changed_files,
        no_diff,
        machine: machine(),
        scenarios: scenarios.to_vec(),
        validation,
        artifacts: BTreeMap::new(),
    };
    // The page shows the bundle, and the bundle lists the page's hash, so the page comes first.
    let page = html::render(&bundle, &images, &patch);
    put("index.html".into(), page.into_bytes())?;
    bundle.artifacts = artifacts;
    let text = serde_json::to_string_pretty(&bundle).expect("bundles serialize") + "\n";
    std::fs::write(work.join("bundle.json"), &text).context("io.write", "bundle.json")?;
    let id = sha256(&text)[..12].to_string();
    let dir = project.root.join(DIR).join(&id);
    std::fs::rename(&work, &dir).context("io.write", dir.display())?;
    std::fs::write(project.root.join(DIR).join("latest"), &id).context("io.write", "latest")?;
    Ok((id, bundle))
}

fn latest(root: &Path) -> Result<Option<(String, PathBuf)>> {
    let Some(id) = txn::read_optional(&root.join(DIR).join("latest"))? else { return Ok(None) };
    let id = String::from_utf8_lossy(&id).trim().to_string();
    if id.len() != 12 || !id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(Diagnostic::new("review.invalid", "`latest` does not name a bundle").subject(DIR).into());
    }
    let dir = txn::resolve(root, &format!("{DIR}/{id}"))?;
    Ok(Some((id, dir)))
}

/// Is the newest bundle approved, and does the approval still count?
pub fn status(project: &Project) -> Result<ReviewStatus> {
    let mut out =
        ReviewStatus { state: State::None, bundle: None, reasons: vec![], requests: vec![], comment: String::new() };
    let Some((id, dir)) = latest(&project.root)? else {
        out.reasons.push("no review bundle exists; run `anui review create`".into());
        return Ok(out);
    };
    out.bundle = Some(format!("{DIR}/{id}/index.html"));
    let Some(text) = txn::read_optional(&dir.join("approval.json"))? else {
        out.reasons.push("nobody has decided on the newest bundle".into());
        return Ok(out);
    };
    let approval: Approval = serde_json::from_slice(&text).context("review.invalid", "approval.json")?;
    out.reasons = changed(project, &id, &dir, &approval)?;
    out.state = match approval.decision {
        _ if !out.reasons.is_empty() => State::Stale,
        Decision::Approved => State::Approved,
        Decision::ChangesRequested => State::ChangesRequested,
    };
    out.requests = approval.requests;
    out.comment = approval.comment;
    Ok(out)
}

/// Everything that no longer matches what the person saw.
fn changed(project: &Project, id: &str, dir: &Path, approval: &Approval) -> Result<Vec<String>> {
    let mut out = vec![];
    let text = std::fs::read(dir.join("bundle.json")).context("review.invalid", "bundle.json")?;
    let hash = sha256(&text);
    if hash != approval.bundle || !hash.starts_with(id) {
        out.push("the evidence was changed".into());
        return Ok(out);
    }
    let bundle: Bundle = serde_json::from_slice(&text).context("review.invalid", "bundle.json")?;
    for (name, want) in &bundle.artifacts {
        if txn::read_optional(&dir.join(name))?.map(sha256).as_ref() != Some(want) {
            out.push(format!("the evidence file `{name}` was changed"));
        }
    }
    if source_digest(&project.root)? != approval.source || approval.source != bundle.source {
        out.push("the source changed after the evidence was made".into());
    }
    Ok(out)
}

/// Ask the person at the terminal. There is deliberately no other way to approve.
pub fn decide(
    project: &Project,
    decision: Decision,
    comment: &str,
    requests: Vec<ChangeRequest>,
) -> Result<ReviewStatus> {
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        return Err(Diagnostic::new("review.interactive", "only a person at a terminal can decide on a review")
            .fix("open the bundle's index.html, then run this command yourself in a terminal")
            .into());
    }
    let Some((id, dir)) = latest(&project.root)? else {
        return Err(Diagnostic::new("review.missing", "there is no bundle to decide on")
            .fix("run `anui review create`")
            .into());
    };
    eprintln!("Bundle {id}: {}", dir.join("index.html").display());
    eprint!("Type the first 6 characters of the bundle's ID to confirm: ");
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).context("review.interactive", "terminal")?;
    if line.trim() != &id[..6] {
        return Err(Diagnostic::new("review.cancelled", "the ID does not match; nothing was recorded").into());
    }
    record(project, &id, &dir, decision, comment, requests)
}

fn record(
    project: &Project,
    id: &str,
    dir: &Path,
    decision: Decision,
    comment: &str,
    requests: Vec<ChangeRequest>,
) -> Result<ReviewStatus> {
    let text = std::fs::read(dir.join("bundle.json")).context("review.invalid", "bundle.json")?;
    let bundle: Bundle = serde_json::from_slice(&text).context("review.invalid", "bundle.json")?;
    let approval = Approval {
        schema_version: SCHEMA_VERSION,
        decision,
        bundle: sha256(&text),
        source: bundle.source,
        date: now(),
        comment: comment.into(),
        requests,
    };
    let reasons = changed(project, id, dir, &approval)?;
    if !reasons.is_empty() {
        return Err(Diagnostic::new("review.stale", reasons.join("; "))
            .fix("make a new bundle with `anui review create`")
            .into());
    }
    let json = serde_json::to_string_pretty(&approval).expect("approvals serialize") + "\n";
    std::fs::write(dir.join("approval.json"), json).context("io.write", "approval.json")?;
    status(project)
}

/// Git commit of the newest approved bundle, to show only what is new since then.
fn last_approved(root: &Path) -> Result<Option<String>> {
    let mut found: Vec<(String, String)> = vec![];
    for e in std::fs::read_dir(root.join(DIR)).into_iter().flatten().flatten() {
        let read = |name: &str| std::fs::read(e.path().join(name)).ok();
        let Some(a) = read("approval.json").and_then(|t| serde_json::from_slice::<Approval>(&t).ok()) else { continue };
        let Some(b) = read("bundle.json").and_then(|t| serde_json::from_slice::<Bundle>(&t).ok()) else { continue };
        if let (Decision::Approved, Some(commit)) = (a.decision, b.commit) {
            found.push((a.date, commit));
        }
    }
    Ok(found.into_iter().max().map(|f| f.1))
}

/// Folders that hold tools, output or ANUI's own state.
const SKIP: [&str; 6] = ["node_modules", "target", "dist", "build", ".git", ".anui"];

/// Digest of every source file with its path.
pub fn source_digest(root: &Path) -> Result<String> {
    let mut files = vec![];
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for e in std::fs::read_dir(&dir).context("io.read", dir.display())? {
            let e = e.context("io.read", dir.display())?;
            let kind = e.file_type().context("io.read", e.path().display())?;
            if kind.is_dir() {
                if !SKIP.contains(&e.file_name().to_string_lossy().as_ref()) {
                    todo.push(e.path());
                }
            } else {
                files.push((e.path(), kind.is_symlink()));
            }
        }
    }
    files.sort();
    let mut all = String::new();
    for (path, link) in files {
        let name = path.strip_prefix(root).unwrap_or(&path).display().to_string();
        let hash = if link {
            // Where a link points is part of the source; what it points to may be anywhere.
            sha256(std::fs::read_link(&path).context("io.read", &name)?.to_string_lossy().as_bytes())
        } else {
            sha256(std::fs::read(&path).context("io.read", &name)?)
        };
        all += &format!("{name}\0{hash}\n");
    }
    Ok(sha256(all))
}

struct Diff {
    since: String,
    commit: Option<String>,
    patch: String,
}

/// Changes since a revision, including files Git does not know yet. The error says why there is none.
fn git_diff(root: &Path, since: Option<&str>) -> std::result::Result<Diff, String> {
    let git = |args: &[&str]| -> std::result::Result<String, String> {
        // No external diff tools, text filters, file monitors or pagers from the repository's configuration.
        let out = Command::new("git")
            .args(["-c", "core.fsmonitor=false", "-c", "core.quotepath=false", "--no-pager"])
            .args(args)
            .current_dir(root)
            .stdin(Stdio::null())
            .output()
            .map_err(|e| format!("Git is not available: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).lines().next().unwrap_or("Git failed").into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    git(&["rev-parse", "--git-dir"]).map_err(|_| "the project is not in a Git repository".to_string())?;
    let head = git(&["rev-parse", "--verify", "HEAD"]).map_err(|_| "the repository has no commit yet".to_string())?;
    let since =
        git(&["rev-parse", "--verify", "--end-of-options", &format!("{}^{{commit}}", since.unwrap_or("HEAD"))])?;
    let since = since.trim().to_string();
    let mut patch = git(&["diff", "--no-ext-diff", "--no-textconv", "--no-color", "--relative", &since, "--", "."])?;
    for path in git(&["ls-files", "--others", "--exclude-standard", "--", "."])?.lines() {
        // Files that usually hold secrets are named, but not copied.
        let name = path.rsplit('/').next().unwrap_or(path);
        if name.starts_with(".env") || [".pem", ".key", ".p12"].iter().any(|x| name.ends_with(x)) {
            patch += &format!("--- /dev/null\n+++ b/{path}\n(content not shown: it may be secret)\n");
        } else if let Ok(text) = std::fs::read_to_string(root.join(path)) {
            patch += &format!("--- /dev/null\n+++ b/{path}\n@@ -0,0 +1,{} @@\n", text.lines().count());
            patch.extend(text.lines().map(|l| format!("+{l}\n")));
        } else {
            patch += &format!("--- /dev/null\n+++ b/{path}\n(binary file)\n");
        }
    }
    Ok(Diff { since, commit: Some(head.trim().into()), patch })
}

fn summarize(patch: &str) -> Vec<ChangedFile> {
    let mut out: Vec<ChangedFile> = vec![];
    let mut old = "";
    for line in patch.lines() {
        if let Some(p) = line.strip_prefix("--- ") {
            old = p;
        } else if let Some(p) = line.strip_prefix("+++ ") {
            let path = if p == "/dev/null" { old } else { p };
            let path = path.strip_prefix("a/").or(path.strip_prefix("b/")).unwrap_or(path);
            out.push(ChangedFile { path: path.into(), added: 0, removed: 0 });
        } else if let Some(f) = out.last_mut() {
            f.added += usize::from(line.starts_with('+'));
            f.removed += usize::from(line.starts_with('-'));
        }
    }
    out
}

fn machine() -> Value {
    let read = |path: &str, key: &str| -> Option<String> {
        let text = std::fs::read_to_string(path).ok()?;
        Some(text.lines().find(|l| l.starts_with(key))?.split_once(':')?.1.trim().to_string())
    };
    json!({
        "system": std::env::consts::OS,
        "architecture": std::env::consts::ARCH,
        "processor": read("/proc/cpuinfo", "model name"),
        "threads": std::thread::available_parallelism().map(|n| n.get()).ok(),
        "memory": read("/proc/meminfo", "MemTotal"),
    })
}

/// Current time in UTC, as `2026-12-24T19:25:46Z`.
fn now() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    // Days to a civil date, after Howard Hinnant's algorithm.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest / 60 % 60, rest % 60)
}

#[cfg(test)]
mod tests;
