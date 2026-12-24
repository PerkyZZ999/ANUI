# ADR 0007: Review evidence

Status: accepted (D-013), 2026-12-24

## Context
A human should be able to approve or reject without running anything. The evidence must say exactly what was checked, what was not, and which source it describes.

## Decision
- `anui review` writes a folder: `bundle.json`, `index.html`, screenshots, trees, scenario results and the source diff.
- `index.html` is static, with no scripts and no remote resources. All text is escaped.
- The first screen answers four questions: what was asked, what changed, what failed, and what was not checked.
- Check states are `pass`, `fail`, `unsupported`, `not_run` and `error`. The summary counts all five. "All checks passed" appears only when the other four are zero.
- Every artifact has a SHA-256. `bundle.json` also holds the source hash, registry, theme, ANUI and tool versions, fixture settings and environment. The bundle hash is the hash of `bundle.json` in canonical form.
- Automated results and human approval are separate records. `approval.json` stores the decision, comment, date, bundle hash and source hash.
- `anui review status` reports `approved`, `changes_requested`, `stale` or `none`. Any change in source or evidence makes an approval stale.
- Approving needs an interactive terminal, where the human types the short bundle hash. It is not in MCP and refuses `--non-interactive`.
- A change request is structured: element ID, screenshot, comment and severity, so an agent can act on it.
- Bundles stay in `.anui/reviews/`, ignored by git by default.

## Alternatives
- **Markdown bundle.** Easy to diff, but poor for comparing images.
- **A local web application.** Better for annotation; planned after the MVP.
- **Approve through a pull request.** Useful where one exists, but not every project has one. A bundle can be attached.

## Consequences
Approval is a record, not a signature. An agent running as the same user could forge it; see T-14 and T-15 in the [threat model](../project/THREAT_MODEL.md).

## Reopen if
Approvals need to be trusted by someone else, which requires signing.
