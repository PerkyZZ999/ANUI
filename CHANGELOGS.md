# Changelog

Newest first. Each entry is one slice of the [roadmap](docs/project/ROADMAP.md).

## Unreleased

### S2: Share tokens and switch themes (2026-12-24)

**Added**
- One DTCG 2025.10 token source with dark and light themes and two densities, in `registry/tokens`.
- `anui theme` checks the tokens and generates CSS with a Tailwind 4 mapping, a QML singleton, or a Rust module.
- 120 contrast checks across every theme. A theme that fails is not written.
- Runtime theme switching in the three example applications, with a scenario that checks the resulting colors.
- `scripts/check.sh` runs every CI check locally, in parallel.

**Changed**
- Button is now a real component with `primary`, `secondary`, `ghost` and `danger` variants, built only from tokens.
- Scenarios can check `color` and `background`.

**Fixed**
- CI: a type error in the React example, and a `cargo deny` flag that newer versions moved.

### S1: Verify one button on three targets (2026-12-24)

**Added**
- `anui run` plays one scenario on React, QML and RUNE without a display. It uses real pointer and keyboard input and stores images, normalized element trees and a report.
- `anui doctor` checks the tools of each target and prints the fix for each problem.
- `anui schema` writes JSON Schemas for the envelope, project file, scenario and tree.
- `--json` prints one versioned envelope. Five check states and stable exit codes.
- Child processes run with a time limit, an environment allowlist and no surviving children.
- Example applications for the three targets, with Inter as the shared font.
- Linux CI with one job per target, dependency and license checks.

**Known limits**
- Linux only. Rendering uses software renderers.
- RUNE needs one extra process for each stored image.

### Planning (2026-12-24)

- Requirements, architecture, seven ADRs, threat model, capability matrix, roadmap and work items, approved by the project owner.
