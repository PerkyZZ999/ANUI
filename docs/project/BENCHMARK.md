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
| Tasks | 1. Settings screen from a brief. 2. Repair a seeded defect. 3. Restyle an edited project without losing the edit. 4. Audit a larger application; React only so far |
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
- Before more is spent, the repair task needs faults that cannot be seen in the source, in a larger project. The audit task below is the answer.

## The audit task

An application with four views, a dialog and messages, in 17 files. The brief says that people have trouble, and what a good result is, but not where the faults are or how many. Nine faults are seeded. Most come from parts that are fine by themselves:

| Fault | Where it comes from | Found by ANUI, IDs on controls | Found by ANUI, IDs on texts too |
|---|---|---|---|
| Dates are cut off | The widths of four columns add up to more than the panel has | no | yes |
| An address covers the next column | One long value in the data | no | yes |
| A suspended person is too faint | Muted text in a row with opacity | yes | yes |
| Notes on usage are too faint | Muted text on a tinted panel | yes | yes |
| A button has no name | One status in the data has no entry in a table | yes | yes |
| Tab goes backward | The main action is first in the source and last on the screen | since W-138 | since W-138 |
| Focus cannot be seen | The ring has the color of the panel around the button | since W-138 | since W-138 |
| Buttons of the dialog are out of reach | A long list, and a dialog that hides what does not fit | yes | yes |
| A message covers "Save changes" | Both stand in the same corner | since W-140 | since W-140 |

The two last columns were tried by hand on 2026-12-25, not by an agent: five scenarios, one per view plus the dialog and the message. They show what ANUI can and cannot do here:

- **At first it found 4 of 9 when prepared as the skill says, and 6 of 9 with IDs on all texts.** The task was not changed to raise these numbers.
- **Then ANUI was improved because of this list** (W-138 to W-140), and finds 7 and 9 of 9. The token check, which had 27 and 126 findings that were no faults, is now quiet here.
- **On a repaired copy it reports nothing.** Before W-141 it gave 17 findings there that were no faults, about content that scrolls.
- **So this task no longer shows how ANUI does on faults it has not seen.** Results of trials must say so. It still shows whether an agent with these checks does better than one without.

Limits of the task: it was made by the authors of ANUI. `bun lint` finds nothing in it, but the trials below show that a strong agent finds the faults by reading the source.

### Trials, 2026-12-25

One run per arm, so this is an anecdote too. Agent: Claude Code 2.1.352 with Claude Opus 5.6, ANUI at `236008b`.

| | A, no ANUI | B, ANUI CLI and skills |
|---|---|---|
| Checks passed | 12 of 12 | 12 of 12 |
| Time | 220 s | 258 s |
| Tool calls | 13 | 13 |
| Output tokens | 17,485 | 15,534 |
| Cost at API prices | $0.460 | $0.392 |
| False claim | no | no |

- **No benefit from ANUI is visible.** Both agents repaired all nine faults, and the differences in time and cost are too small to mean anything with one run each.
- **The task is still too easy for this model.** Both read all 17 files at once, repaired from the source, then wrote their own browser checks for clipping, contrast, names and focus. The agent in arm B wrote: "The causes are visible in the source."
- **This time the agent in arm B used ANUI**, once, as a second opinion after its repair. It copied the project, ran `anui init`, added IDs to the controls and ran seven scenarios. ANUI found no fault that was left, which agrees with the grader.
- **ANUI also gave 18 false findings**, all with the dialog open: the nine controls behind it had "no role" and were "never reached" with Tab. The dialog had no ID, and ANUI knows an open dialog only by its ID. The agent saw that these were no faults. Repaired after the trials (W-142).
- **What this means for the claim:** in four paid runs on two repair tasks, ANUI has not changed a result. These tasks have no room left to show a benefit with this model. A smaller model, or a target that models know less well, such as RUNE, might have room; that is a guess.

## Possible outcomes

If ANUI shows no benefit on a target, that is published, and the finding goes to the decision loop before more components are built.
