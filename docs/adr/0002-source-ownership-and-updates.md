# ADR 0002: Source ownership and updates

Status: accepted (D-008), 2026-12-24

## Context
Installed components become the consumer's code. People and agents will edit them, and updates must not destroy those edits or leave a half-written project.

## Decision
**State in the consumer project**, all committed:

| Path | Content |
|---|---|
| `anui.json` | Target, install path, theme, policy |
| `anui.lock` | Component versions, digests, installed file hashes |
| `.anui/base/<sha256>` | Original text of each installed file, needed for merging |

**Plan, then apply**
1. Resolve dependencies and compute the result in memory.
2. Print a plan: files, diff, dependency changes, conflicts and a digest. The digest covers the plan, the registry, the policy and the current hash of every target file.
3. `apply` recomputes the digest and refuses if anything changed.
   The saved plan is only the request. `apply` computes everything again, so an edited plan file has no effect.
4. Write to a staging folder on the same filesystem, write a journal, rename each file, and commit by renaming the transaction folder to `.anui/undo`.
5. If a journal exists at start, roll back before doing anything else.

**Update rules** for each file:

| Local file | Registry | Result |
|---|---|---|
| Unchanged | Changed | Replace |
| Edited | Unchanged | Keep |
| Edited | Changed, merges cleanly | Merge, shown in the plan |
| Edited | Changed, conflicts | Report conflict; the whole plan writes nothing |
| Deleted | Any | Report; restore only on request |

- `undo` restores the previous state if no affected file changed since.
- Dependency files change only with `--allow-deps`. ANUI prints the install command and never runs it.

- `add` touches only the named components and their dependencies, even if the registry has newer versions of others.
- Generated files (theme, `qmldir`, `mod.rs`) follow the same rules, so an edit to them is never lost.

## Alternatives
- **Package dependency.** Updates are easy, but the source is no longer owned or readable in place.
- **Always overwrite and rely on git.** Not every project uses git, and an agent may not notice the loss.
- **Conflict markers in files.** They leave the project unbuildable.

## Consequences
Projects carry a second copy of installed files. Renaming several files is not one atomic step, so correctness depends on journal recovery, which S3 tests by stopping at every step.

## Reopen if
Stored originals become a burden, or recovery proves unreliable on a supported filesystem.
