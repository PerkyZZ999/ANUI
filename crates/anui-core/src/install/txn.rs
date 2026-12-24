//! All-or-nothing file changes.
//!
//! A transaction is prepared in `.anui/txn`: new contents, old contents and a journal. Files are
//! then renamed into place one by one. Renaming `.anui/txn` to `.anui/undo` is the commit. If
//! `.anui/txn` exists when ANUI starts, the last change did not commit and is rolled back.

use crate::contract::{Context, Diagnostic, Error, Result};
use crate::registry::{check_relative, sha256};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

const GITIGNORE: &str = "# base/ belongs in version control: it holds the original of each installed file.\n/lock\n/plans/\n/reviews/\n/runs/\n/txn/\n/undo/\n";

/// One file to write (`Some`) or remove (`None`).
#[derive(Clone, Debug, PartialEq)]
pub struct Change {
    pub path: String,
    pub content: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    path: String,
    /// Digest before and after. `None` means the file did not or will not exist.
    before: Option<String>,
    after: Option<String>,
}

/// Exclusive access to a project's ANUI state for as long as it lives.
pub struct Guard {
    lock: File,
}

impl Drop for Guard {
    fn drop(&mut self) {
        // Closing is not enough: a child process forked at this moment shares the open file.
        let _ = self.lock.unlock();
    }
}

/// Take the lock, then finish or roll back whatever an interrupted run left behind.
pub fn open(root: &Path) -> Result<Guard> {
    let dir = root.join(".anui");
    // Not through a symlink: state written elsewhere could overwrite other files.
    check_no_symlink(root, ".anui/lock")?;
    fs::create_dir_all(&dir).context("io.write", dir.display())?;
    let lock = File::create(dir.join("lock")).context("io.write", dir.display())?;
    lock.try_lock().map_err(|_| {
        Diagnostic::new("project.locked", "another ANUI process is changing this project")
            .fix("wait for it, then try again")
    })?;
    let guard = Guard { lock };
    let ignore = dir.join(".gitignore");
    if !ignore.exists() {
        fs::write(&ignore, GITIGNORE).context("io.write", ignore.display())?;
    }
    recover(root)?;
    Ok(guard)
}

fn recover(root: &Path) -> Result<()> {
    recover_with(root, &mut |_| Ok(()))
}

fn recover_with(root: &Path, checkpoint: &mut dyn FnMut(&str) -> Result<()>) -> Result<()> {
    let txn = root.join(".anui/txn");
    if !txn.exists() {
        return Ok(());
    }
    // Without a complete journal nothing was renamed yet.
    if let Ok(text) = fs::read_to_string(txn.join("journal.json")) {
        let entries: Vec<Entry> = serde_json::from_str(&text).context("journal.invalid", txn.display())?;
        for (i, e) in entries.iter().enumerate() {
            checkpoint("restore")?;
            let target = resolve(root, &e.path)?;
            match &e.before {
                Some(_) => {
                    // Copy first, so a second interruption still finds the original.
                    let tmp = txn.join(format!("{i}.restore"));
                    fs::copy(txn.join(format!("{i}.old")), &tmp).context("io.write", tmp.display())?;
                    make_parent(&target)?;
                    fs::rename(&tmp, &target).context("io.write", target.display())?;
                }
                None => {
                    remove_file(&target)?;
                    prune_empty_parents(root, &target);
                }
            }
        }
    }
    fs::remove_dir_all(&txn).context("io.write", txn.display())
}

/// Apply every write, or none. Needs the guard so that only one process does this.
pub fn commit(root: &Path, _guard: &Guard, writes: &[Change]) -> Result<()> {
    commit_with(root, writes, &mut |_| Ok(())).inspect_err(|_| {
        // Best effort now; `open` tries again next time.
        let _ = recover(root);
    })
}

/// `checkpoint` is called before each step that changes the disk. Tests use it to stop halfway.
fn commit_with(root: &Path, writes: &[Change], checkpoint: &mut dyn FnMut(&str) -> Result<()>) -> Result<()> {
    let txn = root.join(".anui/txn");
    checkpoint("prepare")?;
    fs::create_dir(&txn).context("io.write", txn.display())?;
    let mut entries = vec![];
    for (i, w) in writes.iter().enumerate() {
        checkpoint("stage")?;
        let target = resolve(root, &w.path)?;
        let before = read_optional(&target)?;
        if let Some(old) = &before {
            write_synced(&txn.join(format!("{i}.old")), old)?;
        }
        if let Some(new) = &w.content {
            write_synced(&txn.join(format!("{i}.new")), new.as_bytes())?;
        }
        entries.push(Entry { path: w.path.clone(), before: before.map(sha256), after: w.content.as_ref().map(sha256) });
    }
    checkpoint("journal")?;
    let journal = serde_json::to_string(&entries).expect("journal serializes");
    write_synced(&txn.join("journal.tmp"), journal.as_bytes())?;
    fs::rename(txn.join("journal.tmp"), txn.join("journal.json")).context("io.write", txn.display())?;
    sync_dir(&txn);

    for (i, w) in writes.iter().enumerate() {
        checkpoint("rename")?;
        let target = resolve(root, &w.path)?;
        if w.content.is_some() {
            make_parent(&target)?;
            checkpoint("rename after folder")?;
            fs::rename(txn.join(format!("{i}.new")), &target).context("io.write", target.display())?;
        } else {
            remove_file(&target)?;
        }
        target.parent().inspect(|p| sync_dir(p));
    }
    checkpoint("commit")?;
    let undo = root.join(".anui/undo");
    if undo.exists() {
        fs::remove_dir_all(&undo).context("io.write", undo.display())?;
    }
    checkpoint("commit after cleanup")?;
    fs::rename(&txn, &undo).context("io.write", undo.display())?;
    sync_dir(&root.join(".anui"));
    Ok(())
}

/// Reverse the last committed change. Refuses if any of its files changed since.
pub fn undo(root: &Path, guard: &Guard) -> Result<Vec<String>> {
    let dir = root.join(".anui/undo");
    let text = fs::read_to_string(dir.join("journal.json"))
        .map_err(|_| Diagnostic::new("undo.empty", "there is nothing to undo").subject(".anui/undo"))?;
    let entries: Vec<Entry> = serde_json::from_str(&text).context("journal.invalid", dir.display())?;
    let mut writes = vec![];
    let mut changed = vec![];
    for (i, e) in entries.iter().enumerate() {
        if read_optional(&resolve(root, &e.path)?)?.map(sha256) != e.after {
            changed.push(
                Diagnostic::new("undo.changed", "the file changed after the last apply")
                    .subject(&e.path)
                    .fix("undo would lose that change; revert it by hand if you want to continue"),
            );
            continue;
        }
        let content = match &e.before {
            None => None,
            Some(_) => {
                let old = dir.join(format!("{i}.old"));
                Some(fs::read_to_string(&old).context("io.read", old.display())?)
            }
        };
        writes.push(Change { path: e.path.clone(), content });
    }
    if !changed.is_empty() {
        return Err(Error(changed));
    }
    commit(root, guard, &writes)?;
    for w in writes.iter().filter(|w| w.content.is_none()) {
        prune_empty_parents(root, &resolve(root, &w.path)?);
    }
    Ok(writes.into_iter().map(|w| w.path).collect())
}

/// Absolute path of a project file, after proving that no symlink leads elsewhere.
pub fn resolve(root: &Path, relative: &str) -> Result<PathBuf> {
    check_relative(relative)?;
    check_no_symlink(root, relative)?;
    Ok(root.join(relative))
}

fn check_no_symlink(root: &Path, relative: &str) -> Result<()> {
    let mut at = root.to_path_buf();
    for part in Path::new(relative).components() {
        at.push(part);
        match fs::symlink_metadata(&at) {
            Ok(m) if m.file_type().is_symlink() => {
                return Err(Diagnostic::new("path.symlink", "ANUI does not write through symbolic links")
                    .subject(at.strip_prefix(root).unwrap_or(&at).display().to_string())
                    .fix("replace the link with a real folder or file, or choose another `dir` in anui.json")
                    .into());
            }
            Ok(_) => {}
            Err(_) => break,
        }
    }
    Ok(())
}

pub fn read_optional(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(b) => Ok(Some(b)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e).context("io.read", path.display()),
    }
}

fn write_synced(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = File::create(path).context("io.write", path.display())?;
    f.write_all(bytes).and_then(|()| f.sync_all()).context("io.write", path.display())
}

/// Make renames durable. Not every platform can open a folder, and none needs it to be correct.
fn sync_dir(path: &Path) {
    let _ = File::open(path).and_then(|f| f.sync_all());
}

fn make_parent(path: &Path) -> Result<()> {
    let parent = path.parent().expect("project files have a parent");
    fs::create_dir_all(parent).context("io.write", parent.display())
}

fn remove_file(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e).context("io.write", path.display()),
        _ => Ok(()),
    }
}

/// Remove folders that became empty. `remove_dir` never deletes a folder with content.
fn prune_empty_parents(root: &Path, path: &Path) {
    for dir in path.ancestors().skip(1).take_while(|d| *d != root && !d.ends_with(".anui")) {
        if fs::remove_dir(dir).is_err() {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Every file outside `.anui`, plus folders, so leftovers are noticed too.
    fn state(root: &Path) -> BTreeMap<String, Option<String>> {
        let mut out = BTreeMap::new();
        let mut todo = vec![root.to_path_buf()];
        while let Some(dir) = todo.pop() {
            for e in fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let name = p.strip_prefix(root).unwrap().display().to_string();
                if name == ".anui" {
                    continue;
                }
                if p.is_dir() {
                    out.insert(name, None);
                    todo.push(p);
                } else {
                    out.insert(name, Some(fs::read_to_string(&p).unwrap()));
                }
            }
        }
        out
    }

    fn project() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        fs::write(d.path().join("keep.txt"), "one").unwrap();
        fs::write(d.path().join("drop.txt"), "two").unwrap();
        d
    }

    fn writes() -> Vec<Change> {
        let w = |path: &str, content: Option<&str>| Change { path: path.into(), content: content.map(Into::into) };
        vec![
            w("keep.txt", Some("ONE")),
            w("new/deep/file.txt", Some("three")),
            w("drop.txt", None),
            w("last.txt", Some("four")),
        ]
    }

    #[test]
    fn stopping_at_any_step_recovers_the_earlier_files() {
        let mut steps = 0;
        let stop: Error = Diagnostic::new("test.stop", "stop").into();
        loop {
            let d = project();
            // An earlier commit, so replacing the undo folder is part of the test.
            commit(
                d.path(),
                &open(d.path()).unwrap(),
                &[Change { path: "keep.txt".into(), content: Some("0".into()) }],
            )
            .unwrap();
            let before = state(d.path());
            let mut left = steps;
            let guard = open(d.path()).unwrap();
            let result = commit_with(d.path(), &writes(), &mut |_| {
                left -= 1;
                if left < 0 { Err(stop.clone()) } else { Ok(()) }
            });
            drop(guard);
            if result.is_ok() {
                assert_ne!(state(d.path()), before);
                break;
            }
            // Recovery itself is interrupted after two files, then runs again.
            let mut left = 2;
            let _ = recover_with(d.path(), &mut |_| {
                left -= 1;
                if left < 0 { Err(stop.clone()) } else { Ok(()) }
            });
            open(d.path()).unwrap();
            assert_eq!(state(d.path()), before, "stopped after {steps} steps");
            assert!(!d.path().join(".anui/txn").exists());
            steps += 1;
        }
        assert!(steps > 10, "only {steps} steps were tested");
    }

    #[test]
    fn undo_restores_everything_unless_something_changed_since() {
        let d = project();
        let before = state(d.path());
        commit(d.path(), &open(d.path()).unwrap(), &writes()).unwrap();
        fs::write(d.path().join("keep.txt"), "my edit").unwrap();
        let edited = state(d.path());
        let e = undo(d.path(), &open(d.path()).unwrap()).unwrap_err();
        assert_eq!((e.0[0].code.as_str(), e.0[0].subject.as_deref()), ("undo.changed", Some("keep.txt")));
        assert_eq!(state(d.path()), edited);

        fs::write(d.path().join("keep.txt"), "ONE").unwrap();
        undo(d.path(), &open(d.path()).unwrap()).unwrap();
        assert_eq!(state(d.path()), before);
    }

    #[cfg(unix)]
    #[test]
    fn links_never_lead_a_write_outside() {
        let outside = tempfile::tempdir().unwrap();
        fs::write(outside.path().join("victim.txt"), "safe").unwrap();
        for (link, to, path) in [("src", ".", "src/victim.txt"), ("victim.txt", "victim.txt", "victim.txt")] {
            let d = project();
            std::os::unix::fs::symlink(outside.path().join(to), d.path().join(link)).unwrap();
            let guard = open(d.path()).unwrap();
            let e =
                commit(d.path(), &guard, &[Change { path: path.into(), content: Some("evil".into()) }]).unwrap_err();
            assert_eq!(e.0[0].code, "path.symlink");
            assert_eq!(fs::read_to_string(outside.path().join("victim.txt")).unwrap(), "safe");
        }
        let d = project();
        std::os::unix::fs::symlink(outside.path(), d.path().join(".anui")).unwrap();
        assert!(open(d.path()).is_err());
        assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_second_process_waits_its_turn() {
        let d = project();
        let _first = open(d.path()).unwrap();
        assert_eq!(open(d.path()).err().unwrap().0[0].code, "project.locked");
    }
}
