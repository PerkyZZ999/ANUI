# Threat model

Scope: the MVP on a developer workstation. The consuming agent usually has shell access already, so ANUI cannot contain a hostile agent. Its duty is to add no new path from untrusted data to action, and to keep what it does visible and reversible.

## Assets and trust

| Zone | Trust | Notes |
|---|---|---|
| ANUI binary and bundled registry | Trusted | Built and reviewed in this repository |
| Registry given by path | Untrusted data | May carry hostile text, paths or source |
| Agent requests and Code Mode programs | Semi-trusted | May be steered by injected text |
| Consumer project | User-owned | Its build runs its own code by design |
| Rendered application output | Untrusted data | Text and labels flow into trees and reports |
| Human reviewer | Trusted | The only source of approval |

Assets: user source and local edits, secrets in the environment, integrity of evidence, integrity of approvals.

## Threats

| ID | Threat | Mitigation | Checked by |
|---|---|---|---|
| T-01 | Manifest path escapes the workspace (`..`, absolute path, symlink) | Accept only normalized relative paths; open parents without following links; validate again at apply | W-037, W-038 |
| T-02 | Registry content altered after review | SHA-256 per file and per component, pinned in the lockfile and checked before staging | W-039 |
| T-03 | Installed source is itself malicious | Not preventable by hashes. Full diff before apply, license and provenance shown, bundled registry only in the MVP | Human review |
| T-04 | Registry or UI text instructs the agent | Returned only in data fields marked untrusted; never merged into skills, tool descriptions or remediation text | W-116 |
| T-05 | Code Mode program reaches files, network or secrets | QuickJS with no host globals, in a child process with cleared environment; Landlock and seccomp on Linux | W-112, W-114 |
| T-06 | Code Mode program exhausts resources | Limits on time, memory, stack, host calls and output; the parent kills the child | W-113 |
| T-07 | Mutation without intent | Code Mode can only create plans. `apply` is a separate tool that needs the plan digest | W-115 |
| T-08 | Plan is stale at apply | Digest covers the registry, every target file hash and the policy | W-041 |
| T-09 | Crash leaves a half-written project | Staging, journal, recovery on next start | W-042 |
| T-10 | Dependency scripts run | ANUI edits dependency files only with `--allow-deps` and never runs a package manager. Our own Bun installs use `--ignore-scripts`, which `bunfig.toml` also sets, and refuse packages younger than three days | W-040 |
| T-11 | Registry causes command execution | Manifests have no command, script or hook fields; unknown fields are rejected | W-036 |
| T-12 | Verification runs project code | Inherent. Only adapter-defined commands run, listed by `--dry-run`, with a minimal environment and process-group kill on timeout | W-013 |
| T-13 | Report executes hostile content | Escape all text, no scripts, strict CSP, no remote resources | W-105 |
| T-14 | Evidence or approval is forged or stale | Hash every artifact; bind approval to source and bundle hashes | W-107 |
| T-15 | Agent approves its own work | Approval needs a terminal and is absent from MCP | W-108 |
| T-16 | Compromised upstream RUNE commit | Exact revision and lockfile; bump only as a reviewed change; build in CI without secrets | D-004 |
| T-18 | Text from a user is rendered as markup, and loads images from the network | React and RUNE show text as it is. QML guesses the format by default, so every QML text sets `Text.PlainText` | Test `qml_text_is_never_read_as_markup`, scenario `plain-text` |
| T-17 | Secrets leak into logs or bundles | Child environments use an allowlist; bundles record tool versions, not environment variables; paths are workspace-relative | W-106 |

## Accepted limits

- **T-15 is weak locally.** An agent running as the same user can fake a terminal or edit files. The approval is a record, not a signature. A signed approval needs a key the agent cannot reach, which is later work.
- **Hashes prove identity, not safety.** Registry signing matters once a remote registry exists.
- **Landlock and seccomp are Linux-only.** Other systems rely on the engine and process boundary until their runners exist.

## Rollback

| What | How |
|---|---|
| Failed or interrupted apply | Automatic from the journal |
| Successful apply | `anui undo` restores the previous files, if they are unchanged since |
| RUNE, Qt or browser bump | Revert the pin commit; the lockfile restores the earlier state |
| Token or schema change | Schema version in every file; older lockfiles are migrated or rejected, never guessed |
