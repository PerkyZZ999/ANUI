# Roadmap

Status: approved 2026-12-24. Work items are in [WORK_ITEMS.md](WORK_ITEMS.md).

The specifications' P0 gate (native evidence per target) was met by the [spikes](CAPABILITIES.md). P1 is S1 to S3, P2 is S4 to S7 and S10, and P3 is S8, S9 and S11. P4 is after the MVP.

```mermaid
flowchart LR
  S1 --> S2 --> S3 --> S4 --> S5 --> S7 --> S8 --> S9 --> S10 --> S11
  S3 --> S6 --> S10
```

S6 can run beside S4 and S5. Everything else is sequential.

## S1 Verify one button on three targets
- Outcome: `anui run` proves that a button renders, exposes its tree and responds to pointer and keyboard on React, QML and RUNE.
- Acceptance: the same scenario passes on all three from a clean checkout with no display; removing the press handler makes each fail; a missing tool is reported by `doctor`; CI is green.
- Requirements: R-001, R-002, R-015 (process limits), R-016
- Main risk: RUNE takes one snapshot path per run.
- Status: done

## S2 Share tokens and switch themes
- Outcome: one token file themes the button on three targets, dark and light.
- Acceptance: golden outputs match; every declared contrast pair passes; the theme changes at runtime on each target.
- Requirements: R-003, R-017 (theme)
- Main risk: runtime theme change on RUNE is untested.
- Status: done

## S3 Install and update safely
- Outcome: an agent installs Button into three clean projects, edits it and updates it without losing the edit.
- Acceptance: installs are identical when repeated; interruption at any step recovers; hostile paths are refused.
- Requirements: R-004, R-005, R-006, R-015
- Main risk: recovery correctness.
- Status: done

## S4 Add form components
- Outcome: icon button, label, text input, checkbox, switch and select work on three targets.
- Acceptance: each passes its scenario by pointer and keyboard; manifests state real support.
- Requirements: R-004, R-007
- Main risk: select, and text entry in RUNE and QML.
- Status: done

## S5 Add surfaces and overlays
- Outcome: separator, card, sidebar, dialog and toast complete the set of 12.
- Acceptance: dialog focus rules hold on three targets; toast announces and expires on a controlled clock (real time on QML).
- Requirements: R-007, R-017
- Main risk: overlay focus in QML and RUNE.
- Status: done

## S6 Find components within a budget
- Outcome: an agent finds the right component and reads only what it needs.
- Acceptance: the fixed query set ranks correctly; the smallest budget keeps critical constraints.
- Requirements: R-008
- Main risk: low; the registry is small.
- Status: done

## S7 Compose the settings application
- Outcome: one specification generates a working settings application on three targets.
- Acceptance: each builds without edits; the full flow works by keyboard; user files survive regeneration.
- Requirements: R-009, R-017
- Main risk: the specification grows. Its limits are in ADR 0006.
- Status: done

## S8 Detect defects and guide repair
- Outcome: an agent finds and fixes seeded defects from `validate` output alone.
- Acceptance: every seeded defect is found on three targets, or its check is reported unsupported; the clean application has no findings.
- Requirements: R-010
- Main risk: false positives on intentional layers.
- Status: todo

## S9 Deliver reviewable evidence
- Outcome: a human decides from one offline HTML file.
- Acceptance: unchecked items are as visible as failures; changes make approvals stale; hostile text stays text.
- Requirements: R-011, R-015
- Main risk: a report too long to read.
- Status: todo

## S10 Serve agents through MCP and skills
- Outcome: an agent completes the settings task on each target with no human UI code.
- Acceptance: a recorded run per target; sandbox tests pass; CLI and MCP agree.
- Requirements: R-012, R-013, R-015
- Main risk: confinement on kernels without Landlock.
- Status: todo

## S11 Measure against ordinary workflows
- Outcome: published numbers show whether ANUI helps.
- Acceptance: raw results, failures and limitations are included; graders are independent of ANUI.
- Requirements: R-014
- Main risk: cost. Trials need spending approval. Method in [BENCHMARK.md](BENCHMARK.md).
- Status: todo

**The MVP is complete when S1 to S11 are done.**
