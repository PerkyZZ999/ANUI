use super::*;
use crate::validate::{Check, CheckReport, Finding};
use crate::verify::{RunReport, Snapshot, StepReport};

const EVIL: &str = "</title><script>alert(1)</script><img src=x onerror=alert(2)>\u{202e}'\"&";

fn bundle(findings: Vec<Finding>, checks: Vec<(Check, Status)>) -> Bundle {
    Bundle {
        schema_version: 1,
        intent: EVIL.into(),
        created: now(),
        anui: "0".into(),
        registry: "r".into(),
        source: "s".into(),
        since: Some("abc".into()),
        commit: None,
        changed_files: vec![],
        no_diff: None,
        machine: json!({ "processor": EVIL }),
        scenarios: vec![],
        validation: Validation {
            schema_version: 1,
            target: Target::React,
            status: Status::combine(checks.iter().map(|c| c.1)),
            checks: checks
                .into_iter()
                .map(|(check, status)| CheckReport { check, status, detail: EVIL.into() })
                .collect(),
            findings,
            runs: vec![RunReport {
                schema_version: 1,
                target: Target::React,
                scenario: EVIL.into(),
                status: Status::Pass,
                steps: vec![StepReport {
                    index: 0,
                    step: Step::Type(EVIL.into()),
                    status: Status::Pass,
                    problems: vec![EVIL.into()],
                }],
                snapshots: vec![Snapshot { name: EVIL.into(), image: "a.png".into(), tree: "a".into(), rules: vec![] }],
                environment: json!({ "browser": EVIL }),
                build_ms: 1,
                run_ms: 1,
            }],
        },
        artifacts: BTreeMap::new(),
    }
}

#[test]
fn hostile_text_stays_text_everywhere() {
    let f = Finding {
        check: Check::Name,
        element: EVIL.into(),
        scenario: EVIL.into(),
        snapshot: EVIL.into(),
        message: EVIL.into(),
        repair: EVIL.into(),
        sources: vec![EVIL.into()],
    };
    let checks = vec![(Check::Name, Status::Fail), (Check::Baseline, Status::NotRun)];
    let patch = format!("--- a/{EVIL}\n+++ b/{EVIL}\n@@ {EVIL}\n+{EVIL}\n-{EVIL}\n {EVIL}\n");
    let page = html::render(&bundle(vec![f], checks), &BTreeMap::new(), &patch);
    assert!(page.matches("&lt;script&gt;").count() >= 12, "some text is missing from the page");
    assert!(!page.contains("<script") && !page.contains("<img src=x") && !page.contains('\u{202e}'));
    // Every attribute value and tag in the page is one of ours.
    assert!(!page.contains("onerror=alert(2)>"));
}

#[test]
fn the_summary_never_claims_more_than_was_checked() {
    let line = |checks| html::render(&bundle(vec![], checks), &BTreeMap::new(), "");
    assert!(line(vec![(Check::Name, Status::Pass)]).contains("All checks passed."));
    for s in [Status::Unsupported, Status::NotRun] {
        let page = line(vec![(Check::Name, Status::Pass), (Check::Baseline, s)]);
        assert!(
            !page.contains("All checks passed.")
                && page.contains("1 check was not carried out")
                && page.contains("Not checked")
        );
    }
}

fn project() -> (tempfile::TempDir, Project) {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("anui.json"), r#"{ "schemaVersion": 1, "target": "react" }"#).unwrap();
    std::fs::write(d.path().join("app.tsx"), "one").unwrap();
    let p = Project::open(d.path()).unwrap();
    (d, p)
}

/// A bundle on disk, as `create` leaves it, without running an application.
fn store(p: &Project) -> (String, PathBuf) {
    let mut b = bundle(vec![], vec![(Check::Name, Status::Pass)]);
    b.source = source_digest(&p.root).unwrap();
    b.artifacts = BTreeMap::from([("index.html".into(), sha256("page"))]);
    let text = serde_json::to_string_pretty(&b).unwrap();
    let id = sha256(&text)[..12].to_string();
    let dir = p.root.join(DIR).join(&id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("bundle.json"), text).unwrap();
    std::fs::write(dir.join("index.html"), "page").unwrap();
    std::fs::write(p.root.join(DIR).join("latest"), &id).unwrap();
    (id, dir)
}

#[test]
fn any_change_ends_an_approval() {
    type Change = fn(&Project, &Path);
    let changes: [(&str, Change); 5] = [
        ("source", |p, _| std::fs::write(p.root.join("app.tsx"), "two").unwrap()),
        ("new file", |p, _| std::fs::write(p.root.join("more.tsx"), "x").unwrap()),
        ("page", |_, d| std::fs::write(d.join("index.html"), "other").unwrap()),
        ("results", |_, d| {
            let t = std::fs::read_to_string(d.join("bundle.json")).unwrap();
            std::fs::write(d.join("bundle.json"), t.replace("\"pass\"", "\"fail\"")).unwrap();
        }),
        ("missing file", |_, d| std::fs::remove_file(d.join("index.html")).unwrap()),
    ];
    for (what, change) in changes {
        let (_d, p) = project();
        assert_eq!(status(&p).unwrap().state, State::None);
        let (id, dir) = store(&p);
        assert_eq!(status(&p).unwrap().state, State::None, "a bundle alone is no approval");
        let s = record(&p, &id, &dir, Decision::Approved, "fine", vec![]).unwrap();
        assert_eq!(s.state, State::Approved);
        change(&p, &dir);
        let s = status(&p).unwrap();
        assert_eq!(s.state, State::Stale, "{what}");
        assert!(!s.reasons.is_empty());
        // Nor can the old evidence be approved again.
        assert!(record(&p, &id, &dir, Decision::Approved, "", vec![]).is_err(), "{what}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_cannot_lead_the_review_out_of_the_project() {
    let (_d, p) = project();
    let (id, dir) = store(&p);
    let outside = tempfile::tempdir().unwrap();
    std::fs::rename(&dir, outside.path().join(&id)).unwrap();
    std::os::unix::fs::symlink(outside.path().join(&id), &dir).unwrap();
    assert_eq!(status(&p).unwrap_err().0[0].code, "path.symlink");
}

#[test]
fn a_program_cannot_decide() {
    let (_d, p) = project();
    store(&p);
    // Under `cargo test` neither stream is a terminal, exactly as for an agent.
    if std::io::stdin().is_terminal() && std::io::stderr().is_terminal() {
        return;
    }
    let e = decide(&p, Decision::Approved, "", vec![]).unwrap_err();
    assert_eq!(e.0[0].code, "review.interactive");
    assert_eq!(status(&p).unwrap().state, State::None);
}

#[test]
fn secret_files_are_named_but_not_copied() {
    let (_d, p) = project();
    let git = |args: &[&str]| {
        let id = ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"];
        assert!(Command::new("git").args(id).args(args).current_dir(&p.root).output().unwrap().status.success());
    };
    assert_eq!(git_diff(&p.root, None).err().unwrap(), "the project is not in a Git repository");
    git(&["init", "-q"]);
    git(&["add", "app.tsx"]);
    git(&["commit", "-q", "-m", "x"]);
    std::fs::write(p.root.join("app.tsx"), "two\n").unwrap();
    std::fs::write(p.root.join("new.tsx"), "fresh\n").unwrap();
    std::fs::write(p.root.join(".env.local"), "TOKEN=hunter2\n").unwrap();
    let d = git_diff(&p.root, None).unwrap();
    assert!(
        d.patch.contains("+two")
            && d.patch.contains("+fresh")
            && d.patch.contains(".env.local")
            && !d.patch.contains("hunter2")
    );
    let files = summarize(&d.patch);
    let app = files.iter().find(|f| f.path == "app.tsx").unwrap();
    assert_eq!((app.added, app.removed), (1, 1));
    // A revision is data, not an option.
    assert!(git_diff(&p.root, Some("--output=/tmp/x")).is_err());
}

#[test]
fn dates_are_civil() {
    let d = now();
    assert!(d.len() == 20 && d.starts_with("20") && d.ends_with('Z'), "{d}");
}
