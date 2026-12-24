# Architecture

Status: approved 2026-12-24. Built so far: `contract`, `verify`, `tokens`, `registry`, `install`, `discover`, `compose`, `validate` and `review`. Rationale is in [DECISIONS.md](DECISIONS.md) and the [ADRs](../adr/).

## Components

```mermaid
flowchart LR
  Agent --> CLI["anui CLI"]
  Agent --> MCP["anui mcp"]
  MCP --> JS["Code Mode runner<br/>(child process)"]
  JS -- "validated calls" --> MCP
  CLI --> Core["anui-core"]
  MCP --> Core
  Registry[("Registry<br/>manifests, source, tokens")] --> Core
  Core -- "plan, then apply" --> Project["Consumer project"]
  Core -- "scenario" --> Drivers["React, QML, RUNE drivers"]
  Drivers -- "build and launch" --> Project
  Drivers -- "tree, PNG, results" --> Core
  Core --> Bundle["Review bundle"]
  Human -- "review, approve" --> Bundle
```

| Module in `anui-core` | Owns | Does not know about |
|---|---|---|
| `contract` | Manifest, scenario, tree and envelope types, and their schemas | File system |
| `registry` | Loading, digests, dependency graph, index | Targets' native code |
| `tokens` | DTCG parsing, resolution, contrast, three outputs | Components |
| `install` | Plans, apply, journal, lockfile, merge, undo | Verification |
| `discover` | Search, ranking, context budgets | Installation |
| `compose` | Specification checks and native view generation | Running applications |
| `verify` | Driver processes, normalization, checks, findings | Registry internals |
| `review` | Bundles, hashes, approvals | How checks were produced |

`anui` only parses input and prints results. Every operation is one core function, which keeps the CLI and MCP equal.

## Repository layout

```
crates/anui-core/          all logic
crates/anui/               CLI, MCP server, Code Mode runner
adapters/react/            Playwright driver (Bun)
adapters/qml/              C++ harness (CMake)
registry/components/<id>/  component.json, react/, qml/, rune/
registry/tokens/           DTCG source and resolver
registry/recipes/          settings specification
schemas/                   generated JSON Schemas
examples/{react,qml,rune}/ fixture applications
skills/                    Agent Skills
bench/                     tasks, graders, trial runner
docs/{adr,project}/
```

The RUNE adapter is a mapping inside `verify`, because RUNE applications already carry their own headless driver. `examples/rune` is outside the Cargo workspace: it needs Rust 1.99.1 and its own lockfile. Folders are created when their first file is.

## Data flow

1. The agent searches, then reads context at the level it needs.
2. `add` or `compose` creates a plan. `apply` executes it.
3. `run` builds the project, plays a scenario and stores trees, images and results.
4. `validate` turns those into findings. The agent repairs and repeats.
5. `review` packs the evidence. The human approves, or returns structured change requests.

## Trust boundaries

Registry content, Code Mode programs, project output and human approval are separate zones. See [THREAT_MODEL.md](THREAT_MODEL.md).

## Failure modes

| Failure | Behavior |
|---|---|
| Tool missing or wrong version | `error` with the `doctor` fix; never skipped quietly |
| Driver crashes or hangs | Process group killed; `error`; partial output kept |
| Capability missing on a target | `unsupported` with a reason, shown in the bundle |
| Workspace changed after planning | Apply refuses; the agent plans again |
| Interrupted apply | Rolled back on next start |
| RUNE bump breaks the contract suite | Keep the previous pin and report it |
| Software and GPU rendering differ | Baselines record the renderer; no comparison across renderers |

## Test strategy

**Tested:** token resolution, dependency graphs, plans, merging, recovery, path and digest checks, sandbox limits, report escaping, ranking on a fixed query set, and one scenario per component and target.

**Golden files** cover generated tokens and source, because that output is the product. They change only by reviewed regeneration.

**Not tested:** upstream framework behavior, simple wiring, markup details, and similarity between targets.

Each check must be able to fail. Each test is broken once on purpose when written, and every validation rule has a seeded defect and a clean case.

**CI** (Linux, on each change, jobs in parallel):

| Job | Runs |
|---|---|
| core | Format, Clippy, unit and integration tests, stale schema and index check, `cargo-deny` |
| react | Typecheck, build, scenarios, axe |
| qml | `qmllint`, harness build, scenarios with the software renderer |
| rune | Build at the pinned revision, scenarios |
| security | Installation and sandbox boundary tests, offline |

CI jobs hold no secrets and pin actions by commit. The RUNE job needs caching: the spike's Cargo home was 655 MB and its build output about 1 GB. Failures upload evidence. A weekly job tries the newest RUNE commit and reports only; it never changes the pin. Windows and macOS follow after the MVP.

## Agent skills

| Skill | Use when | Must end with |
|---|---|---|
| `anui-discover` | Choosing components for an interface | IDs, rationale and known limitations |
| `anui-implement` | Adding or composing UI | An applied plan and a passing build |
| `anui-verify` | UI was changed or looks wrong | Findings resolved, or listed as unsupported |
| `anui-theme` | Changing colors, density or type | Token diff and contrast results |
| `anui-review` | Work is ready for a human | A bundle path and an honest list of what was not checked |

- Each `SKILL.md` holds triggers, exact commands, decision rules, stop conditions and evidence rules. Per-target detail goes in `references/`.
- Skills never repeat component data; they tell the agent to query it, so they cannot drift.
- Skills teach stopping: after two failed attempts at the same repair, report instead of trying again.
- `llms.txt` is generated from the registry.

## Human review workflow

1. The human states intent, which is stored with the task.
2. The agent works in the loop. It asks only for dependency changes, project commands not yet allowed, or conflicts in edited files.
3. The human opens one HTML file. Failures and unchecked items come first, then screenshots, then the diff.
4. The human approves in a terminal, or requests changes tied to elements.
5. Any later change makes the approval stale, and the next bundle shows only what differs since the last review.

## Operability

- **Configuration:** `anui.json`; flags override it. No global configuration.
- **Secrets:** none needed or read.
- **Logging:** stderr, plus one local JSONL file for each run in `.anui/runs/`. No telemetry.
- **Rollback:** see [the table](THREAT_MODEL.md#rollback).

## Locked decisions applied

- D-004: `examples/rune` and the RUNE dependency in manifests use the exact revision. No other part of ANUI refers to RUNE code.
