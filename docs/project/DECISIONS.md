# Decisions

`locked` decisions were approved by the human on 2026-12-24 at the planning gate and change only through a replacement. `assumption` is cheap to reverse and the agent may change it.

## Decision log

**Confirmed requirements** (stated by the human or the specifications)

- Agents are the primary users; humans review and approve.
- React, QML and RUNE are first-class; unsupported capabilities are reported.
- Rust for infrastructure, Bun for web tooling, Linux first, portable architecture.
- No mandatory AI, hosted or paid service, runtime abstraction or model lock-in.
- Source is owned by the consumer; local edits are never silently overwritten.
- MVP: one settings application, 12 components, the full loop, then a benchmark baseline.
- RUNE uses the latest available commit (D-004).
- The build runs autonomously, with one commit per slice. `AGENTS.md` and `CHANGELOGS.md` stay current. The repository is `PerkyZZ999/ANUI` with SHA-256 objects.

**Approved recommendations:** D-001 to D-003, D-005 to D-016.

**Assumptions:** D-017 to D-021.

**Unresolved questions**

| Question | Needed by | Default if unanswered |
|---|---|---|
| Public name and packages (D-016) | First release | Ship no packages |
| Benchmark spending limit and agents | S11 | Do not run paid trials |
| Windows and macOS timing | After the MVP | Linux only |

**Blockers:** none.

**Conflicts between the skill and the ANUI documents**

| Conflict | Resolution |
|---|---|
| The skill has a human gate at each of phases 1, 3, 4 and 5; the request asks for one planning gate | All four are drafted and presented as one checkpoint |
| The skill writes an ADR when a decision locks; the request asks for ADRs now | ADRs were written with status `proposed` and accepted at the gate |
| The specifications put plans in `docs/planning` and `docs/architecture` | The skill's `docs/project` is used; ADRs stay in `docs/adr` |
| The skill's `BRIEF.md` overlaps `PROJECT_BRIEF.md` | `BRIEF.md` is a condensed gate document that links to the original |
| The specifications define gates P0 to P4; the skill wants vertical slices | Slices S1 to S11, mapped to P0 to P3 in [ROADMAP.md](ROADMAP.md) |
| The skill rejects tests on markup snapshots; the specifications want golden and visual tests | Goldens cover generated output, which is the product's contract. Visual baselines are evidence, not unit tests |
| The skill creates `AGENTS.md` and `README.md` only when commands exist | Neither exists yet; both are S1 work items |

---

## D-001 Repository and crate layout
- **Status:** locked
- **Decision:** Two crates: `anui-core` (all logic) and `anui` (CLI, `anui mcp` and a hidden Code Mode runner). Target drivers live in `adapters/`. Layout in [ARCHITECTURE.md](ARCHITECTURE.md#repository-layout).
- **Rationale:** The specifications ask to consolidate until boundaries are proven. Modules give the same separation without the ceremony.
- **Alternatives:** The 12 crates sketched in the specifications.
- **Consequences:** `anui-core` compiles as one unit; module boundaries need review discipline.
- **Reopen if:** A module needs its own release, or build time hurts.

## D-002 Toolchain pins
- **Status:** locked
- **Decision:** Rust 1.100.1 for ANUI, 1.99.1 for RUNE projects, Bun 1.5.0, Qt 6.12.1, and the web versions in [CAPABILITIES.md](CAPABILITIES.md). Lockfiles are committed. Bun installs use `--ignore-scripts`.
- **Rationale:** These are the versions the spikes ran.
- **Alternatives:** Version ranges, which break reproducibility.
- **Consequences:** Upgrades are deliberate changes that rerun verification.
- **Reopen if:** A security fix or a target requires a newer version.

## D-003 React foundation
- **Status:** locked
- **Decision:** Base UI 1.10 for select, dialog, toast, checkbox and switch; native elements elsewhere. Tailwind 4 for styling.
- **Rationale:** One MIT package covers the complex behavior. Checkbox, switch and select confirmed it in S4.
- **Alternatives:** Radix 1.9 (equally viable), or our own behavior code (rejected: accessibility risk).
- **Consequences:** Installing those five components adds one dependency to the consumer.
- **Reopen if:** The first Base UI component fails its scenario in S4.

## D-004 RUNE revision
- **Status:** locked
- **Decision:** Use the latest available `dev` commit, recorded as an exact revision: `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.
- **Rationale:** The human's choice. The spike passed on it.
- **Alternatives:** `2c23e0a` (2026-12-07), the last commit with passing upstream Linux/Windows tests.
- **Consequences:** Upstream tests fail at this revision, so ANUI's own contract suite is the only quality signal. Cadence: move to the newest commit at the start of each slice, only if the suite passes, and otherwise keep the current pin and report it.
- **Reopen if:** The contract suite fails on newer commits for two consecutive slices.
- **Approver / date:** the human, 2026-12-24

## D-005 RUNE foundation
- **Status:** locked
- **Decision:** Build on `rune` and `rune-headless`. Do not depend on `rune-kit`.
- **Rationale:** `rune-headless` has behavior and accessibility without style. `rune-kit` has its own token schema.
- **Alternatives:** Wrap `rune-kit` (competing tokens), or `rune` alone (rewrites behavior).
- **Consequences:** ANUI writes the visuals of all 12 components.
- **Reopen if:** `rune-headless` lacks a behavior that `rune-kit` has.

## D-006 QML foundation
- **Status:** locked
- **Decision:** Style Qt Quick Controls Basic. Use LGPL modules only. Qt 6.12 is the oldest supported version, because `Accessible.expanded` starts there. Inspect with a small C++ harness. No Rust bridge in the MVP.
- **Rationale:** The spike proved the harness. A Rust bridge (`cxx-qt`) adds a build system and proves nothing the MVP needs.
- **Alternatives:** `qmltestrunner` alone (works, but its report has no tree), or `cxx-qt`.
- **Consequences:** The repository contains one C++ program.
- **Reopen if:** An example needs Rust application logic behind QML.

## D-007 Registry contracts
- **Status:** locked. [ADR 0001](../adr/0001-registry-contracts.md)
- **Decision:** One JSON manifest per component, a published JSON Schema generated from Rust types, a generated index.

## D-008 Source ownership and updates
- **Status:** locked. [ADR 0002](../adr/0002-source-ownership-and-updates.md)
- **Decision:** Installed source belongs to the consumer. Plan then apply with a digest, a lockfile, stored originals and three-way merge.

## D-009 Token compiler
- **Status:** locked. [ADR 0003](../adr/0003-token-compiler.md)
- **Decision:** A Rust compiler for a documented subset of DTCG 2025.10.

## D-010 Target adapters
- **Status:** locked. [ADR 0004](../adr/0004-target-adapters.md)
- **Decision:** Adapters are out-of-process drivers. ANUI links no UI framework.

## D-011 MCP and Code Mode sandbox
- **Status:** locked. [ADR 0005](../adr/0005-mcp-code-mode-sandbox.md)
- **Decision:** MCP 2026-07-28 over stdio with three tools; QuickJS in a confined child process.

## D-012 Composition specification
- **Status:** locked. [ADR 0006](../adr/0006-composition-ir.md)
- **Decision:** A small, optional, one-way specification limited to what the settings application needs.

## D-013 Review evidence
- **Status:** locked. [ADR 0007](../adr/0007-review-evidence.md)
- **Decision:** A static, hashed bundle. Approvals bind to source and evidence hashes.

## D-014 Command surface
- **Status:** locked
- **Decision:** 16 commands: `init`, `search`, `context`, `add`, `update`, `apply`, `diff`, `undo`, `doctor`, `theme`, `compose`, `run`, `validate`, `review`, `schema`, `mcp`.
- **Rationale:** One headless launch can capture, inspect and interact, so `preview`, `inspect-ui`, `interact` and `test` become `run <scenario>`. `list` and `inspect` become `search` and `context`. `apply`, `undo` and `schema` are new; `add`, `update` and `compose` only create plans. `bench` is repository tooling, not a product command.
- **Alternatives:** The 18 commands in the specifications, some with overlapping names (`inspect`, `inspect-ui`).
- **Consequences:** Differs from the specifications.
- **Reopen if:** Benchmarks show agents looking for the missing names.

## D-015 License
- **Status:** locked
- **Decision:** `MIT OR Apache-2.0` for ANUI, and `MIT-0` for registry component source, which consumers copy.
- **Rationale:** MIT-0 leaves no notice obligation in generated applications. Component code must therefore be original, not copied from `rune-kit` or shadcn/ui.
- **Alternatives:** MIT everywhere (adds a notice to every consumer), or a copyleft license (discourages use).
- **Consequences:** Lucide icons and Inter keep their own notices.
- **Reopen if:** Legal advice differs. This is not legal advice.

## D-016 Name and distribution
- **Status:** locked
- **Decision:** Keep the name ANUI and the command `anui`. Publish nothing during the MVP.
- **Rationale:** npm `anui` is taken. A Rust binary needs no npm package, and `anui` is free on crates.io today.
- **Alternatives:** Reserve names now, which is a publishing action that needs approval.
- **Consequences:** A name could be lost before release.
- **Reopen if:** The human wants names reserved, or a trademark check fails.

## D-017 Workflow profile
- **Status:** assumption
- **Decision:** Profile `product`. A threat model is added although only `high-risk` requires one.

## D-018 Search engine
- **Status:** assumption
- **Decision:** SQLite FTS5 through bundled `rusqlite`, built in memory from the index. No cache file until loading is slow.

## D-019 Fixture font
- **Status:** assumption
- **Decision:** Inter under the OFL for fixtures and the default theme. RUNE already embeds it.

## D-020 CI host
- **Status:** assumption
- **Decision:** GitHub Actions on Linux.

## D-021 Registry hosting
- **Status:** assumption
- **Decision:** The registry ships inside the binary, or is read from a local path. No remote registry or signing in the MVP.
