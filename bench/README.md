# UIBench

Tasks, graders and a runner for the question in [BENCHMARK](../docs/project/BENCHMARK.md): does ANUI help an agent build correct UI? **No agent has been measured yet.**

| Part | Content |
|---|---|
| `tasks` | The briefs an agent gets. `common.md` and one file per target are added to each |
| `start` | The project an agent starts with |
| `grade.ts`, `drivers` | The graders. They use nothing from ANUI: elements are found by role and visible name, clicks go to coordinates, colors come from pixels |
| `reference` | Finished solutions, some built without ANUI, to test the graders with |
| `selftest.ts` | Checks that untouched projects fail exactly where they should, and finished ones pass |
| `trial.ts` | Runs an agent in a new sandbox for each trial, and grades the result in another |

## Use

Needs Linux, Bubblewrap 0.11 or newer, and the tools of the targets. Install and build once:

```bash
(cd bench && bun install --ignore-scripts --frozen-lockfile)
```

```bash
cargo build --release
```

Test the graders:

```bash
bun bench/selftest.ts react
```

Test the runner with the fake agent:

```bash
bun bench/trial.ts --tasks repair --targets react
```

Results go to `bench/results`: the prompt, the transcript, the changes, the grade and a summary. Results are never overwritten.

## Before a real agent runs

The runner has only a fake agent, so nothing here can spend money. Adding a real one means:

1. A person approves the most that all runs together may cost.
2. `trial.ts` gets the agent's command, its limit per run, and network access. Its credential must be passed by name and removed from the transcript.
3. Tokens, cost and tool calls are read from the agent's own report, or stay "not available".
4. A pilot of one trial per cell comes first. Then tasks and graders are frozen.

## Known limits

- The graders were tested against a solution without ANUI for React and QML, but not for RUNE. A correct RUNE program with an unusual structure might be graded too low.
- The tasks were chosen by the authors of ANUI. The settings task matches a recipe that ANUI ships, which favors ANUI. The repair task uses no ANUI component.
- "Legible" and "visible focus" are judged from pixels. That catches the seeded faults, not every possible one.
