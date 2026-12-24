# Requirements

Status: approved 2026-12-24. "Target" means React, QML and RUNE. "Three targets" is literal: a target that cannot meet a criterion reports `unsupported` and the human decides.

## MVP

### R-001 Verify natively on each target
- Acceptance:
  - [ ] One command builds, launches headless, captures a PNG and a tree, runs scripted pointer and keyboard steps, and tears down, on each target.
  - [ ] No display server is needed.
  - [ ] `doctor` reports each missing tool or capability with a fix.

### R-002 Predictable machine contract
- Acceptance:
  - [ ] `--json` output is one versioned envelope on stdout; logs go to stderr.
  - [ ] Every check is `pass`, `fail`, `unsupported`, `not_run` or `error`. Only `pass` counts as passing.
  - [ ] Exit codes are documented and stable. Commands never prompt when non-interactive.
  - [ ] Trees from all targets validate against one normalized schema and keep target-specific fields.

### R-003 Shared design tokens
- Acceptance:
  - [ ] One DTCG 2025.10 source produces CSS variables with a Tailwind 4 mapping, a QML singleton and a Rust module.
  - [ ] Output is byte-identical across runs.
  - [ ] Type errors, cycles, missing references and unsupported types fail with a path to the token.
  - [ ] Dark and light themes meet WCAG 2 AA for each declared pair.

### R-004 Versioned component contracts
- Acceptance:
  - [ ] Every component has a manifest that validates against a published JSON Schema.
  - [ ] The registry index is generated; CI fails when it is stale.
  - [ ] A manifest that claims a target without a passing scenario fails CI.

### R-005 Transactional install
- Acceptance:
  - [ ] `add` prints a plan with a digest and diff. Apply refuses a changed plan or workspace.
  - [ ] An interrupted apply recovers to the exact earlier state.
  - [ ] Two installs into identical clean projects produce identical files and lockfile.
  - [ ] ANUI runs no package manager or script; it reports the needed command.

### R-006 Local edits are safe
- Acceptance:
  - [ ] `update` never overwrites an edited file silently. It merges cleanly or reports a conflict and writes nothing.

### R-007 Twelve components
- Acceptance:
  - [ ] Button, icon button, text input, label, checkbox, switch, select, separator, card, sidebar, dialog and toast exist on three targets.
  - [ ] Each passes its scenario for states, keyboard use and accessible name and role.

### R-008 Discovery within a context budget
- Acceptance:
  - [ ] `search` ranks by intent and target and returns rationale and limitations, offline.
  - [ ] `context` serves levels L0 to L4 within a byte budget, reports truncation, and never drops critical constraints.

### R-009 Compose native source
- Acceptance:
  - [ ] One settings specification generates idiomatic source on three targets, and each builds without edits.
  - [ ] Unsupported nodes or props fail before any file is written.

### R-010 Detect defects and guide repair
- Acceptance:
  - [ ] Validation covers overflow, clipping, unintended overlap, contrast, focus order, accessible names and token use.
  - [ ] Each seeded defect is found on three targets; the clean fixture yields no findings.
  - [ ] Each finding names the element, the measurement, the source location when known and a suggested repair.

### R-011 Reviewable evidence
- Acceptance:
  - [ ] `review` writes a self-contained offline bundle with intent, versions, diff, screenshots, trees, results, unsupported checks and hashes.
  - [ ] Any change to source or evidence makes an approval stale.
  - [ ] Approval is never available through MCP or non-interactive mode.

### R-012 MCP Code Mode
- Acceptance:
  - [ ] Any MCP client over stdio can discover and execute with three tools, without special client support.
  - [ ] Agent code has no filesystem, network, shell or environment access, and is limited in time, memory and output.
  - [ ] MCP and CLI return the same result for the same operation.

### R-013 Agent Skills
- Acceptance:
  - [ ] Five skills validate against the Agent Skills specification.
  - [ ] An agent completes the settings task on each target from the skills, without a human writing UI code.

### R-014 Benchmark baseline
- Acceptance:
  - [ ] Raw results compare ANUI with an ordinary workflow under equal conditions, including failures and limitations.

### R-015 Safe by default
- Acceptance:
  - [ ] Path traversal, symlink escapes and digest mismatches are rejected before any write.
  - [ ] `--offline` performs no network access; the MVP registry is local.
  - [ ] Registry content reaches agents only as labeled data.

### R-016 Reproducible build and CI
- Acceptance:
  - [ ] Toolchains, dependencies, fonts, viewport, scale, locale and motion settings are pinned.
  - [ ] Linux CI runs every check on three targets from a clean checkout.

### R-017 Usable settings application
- Acceptance:
  - [ ] The whole settings flow works by keyboard, with visible focus and focus returned after the dialog closes.
  - [ ] Theme switching works at runtime on three targets.

## Later

Interactive Review Studio, more archetypes, a remote signed registry, semantic retrieval, richer composition, Windows and macOS runners, performance budgets, docs site, and skills for composition, migration, optimization, accessibility and component authoring.

## Non-goals

- No mandatory LLM, hosted service, vector database or paid dependency.
- No universal UI runtime and no ANUI library inside generated applications.
- No drag-and-drop designer and no large component catalog.
- No mobile certification and no accessibility certification.
- No code execution from registry metadata.
- No framework forks without a documented blocker.
- No pixel identity between targets.
- No general source-to-specification round trip.
