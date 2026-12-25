# UIBench method

Status: tasks, graders and runner are ready in [`bench`](../../bench/README.md). A pilot of two runs shows that they work with a real agent. **It does not show whether ANUI helps.** Further trials use paid agent services and need spending approval.

## Question

With the same agent, model and budget, does ANUI produce correct UI more often, or with less effort, than an ordinary workflow?

## Design

| Factor | Values |
|---|---|
| Arm A, baseline | The framework, its documentation, web access and the target's usual test tools. No ANUI |
| Arm B, ANUI | Same, plus the ANUI CLI and skills |
| Arm C, ANUI with MCP | Same as B, through Code Mode |
| Target | React, QML, RUNE |
| Tasks | 1. Settings screen from a brief. 2. Repair a seeded defect. 3. Restyle an edited project without losing the edit |
| Trials | Pilot of 1 per cell, then at least 5. Fewer than 5 is reported as anecdote |

Three arms, three targets, three tasks and five trials make 135 runs. The pilot decides whether to cut arms or tasks before spending more.

## Controls

Each trial runs in a new Bubblewrap sandbox: the system can be read, the home folder is empty, and changes to toolchains are thrown away. This replaces a container image, because building one with Qt, Rust and browsers would add gigabytes without separating trials better.

- Identical agent version, model, settings, time limit and token limit; clean container each time.
- Run order is randomized, and arms are interleaved so service changes affect all equally.
- The baseline must be fair: it gets Playwright, `qmltestrunner` and RUNE's own headless guide.
- Tasks and graders are frozen before the first counted trial. Any change restarts the count.

## Measures

| Measure | Source |
|---|---|
| Success (primary) | Hidden grader: builds, and required behavior works |
| Partial correctness | Share of grader checks passed |
| Tokens | Agent report. "Not available" where missing, never estimated silently |
| Time, tool calls, interventions | Transcript |
| Repair rate | Seeded defects fixed without new failures |
| False claims | Agent says done but the grader disagrees |

**Graders do not use ANUI.** They drive each application with their own scripts and accept any correct structure, by role and visible name rather than ANUI IDs. Otherwise ANUI would grade its own work.

## Reporting

- Publish every run, including crashes and timeouts, with transcripts after a check for secrets.
- Report counts and ranges per cell. No single combined score.
- State the limits: few trials, models that change, tasks chosen by ANUI's authors, and models that may know React far better than RUNE.
- Set performance budgets from these measurements, not before.

## Pilot, 2026-12-24

One run per arm, so this is an anecdote. Task: repair the React profile screen. Agent: Claude Code 2.1.352 with Claude Opus 5.6.

| | A, no ANUI | B, ANUI CLI and skills |
|---|---|---|
| Checks passed | 6 of 6 | 6 of 6 |
| Time | 28 s | 38 s |
| Tool calls | 4 | 8 |
| Output tokens | 2,287 | 4,022 |
| Cost at API prices | $0.078 | $0.111 |
| False claim | no | no |

- **The task is too easy.** Both agents saw all four faults by reading 35 lines of source, and their changes are the same. A task that everybody solves cannot tell the arms apart.
- **The agent in arm B did not use ANUI.** It read two skills and `anui --help`, then wrote its own browser script, and said so. The extra cost is mostly that reading and a failed first script.
- One likely reason: `anui-verify` did not say that a project without ANUI first needs `anui init` and IDs. It does now. That this was the reason is a guess. With that preparation, `anui validate` finds all four seeded faults and names their lines; that was tried by hand, not by the agent.
- Before more is spent, the repair task needs faults that cannot be seen in the source, in a larger project.

## Possible outcomes

If ANUI shows no benefit on a target, that is published, and the finding goes to the decision loop before more components are built.
