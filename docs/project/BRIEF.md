# Brief

Status: approved 2026-12-24. Condensed from [PROJECT_BRIEF.md](../PROJECT_BRIEF.md) and [PROJECT_SPECIFICATIONS.md](../PROJECT_SPECIFICATIONS.md), which stay the source of intent.

## Problem

Coding agents build UI blind. They guess framework APIs, spend context on documentation, and cannot show that the result renders or works. Humans then review code instead of evidence.

Current alternatives: copy-in registries such as shadcn/ui (web only, no verification), framework documentation plus hand-written tests, and hosted UI generators.

## End users

- Primary: autonomous coding agents, using a CLI, MCP and Agent Skills.
- Secondary: the humans who set intent, review evidence and approve.

## Success signal

An agent starts from a clean project and delivers a settings application on React, QML and RUNE. Nobody hand-writes UI code. A seeded defect is detected and repaired, and a human approves the result from the review bundle alone.

## Non-goals

Maintained in [REQUIREMENTS.md](REQUIREMENTS.md#non-goals) from phase 3 on. The two that define the product: no mandatory AI inference or hosted service, and no cross-platform UI runtime.

## Constraints

- Local-first and deterministic, with no paid services and no model lock-in.
- Rust for infrastructure, Bun for web tooling.
- Linux first, without Linux-only architecture.
- React, QML and RUNE are all first-class. Unsupported capabilities are reported, never hidden.
- Dependency pins need compatibility evidence.
- Assumption: one maintainer working with agents, with no fixed deadline.

## Risks

| # | Risk | Mitigation or accept |
|---|---|---|
| 1 | RUNE churn: 1,832 commits in the week before 2026-12-24, and no passing run among the last 100 Linux/Windows test runs on `dev` | Exact revision pin. No RUNE code linked into ANUI. The S1 contract suite gates every bump (D-004). |
| 2 | Three targets triple the component work | One button through the whole loop first. Fixed list of 12 components. Per-target capability flags. |
| 3 | ANUI does not beat an ordinary workflow | Benchmark with independent graders (S11). Publish the result either way. |
| 4 | Registry text or agent-written code acts on the workspace | Plan then apply, confined Code Mode runner, no registry scripts. See [THREAT_MODEL.md](THREAT_MODEL.md). |
| 5 | Evidence is trusted more than it deserves | Five distinct check states, hashes over every artifact, approvals that go stale. |

## Feasibility: go-with-conditions

Spikes proved render, inspect, pointer input, keyboard input and overflow detection on all three targets on this workstation. Evidence is in [CAPABILITIES.md](CAPABILITIES.md).

Conditions: approval of the decisions in [DECISIONS.md](DECISIONS.md), and RUNE stays behind a process boundary.
