# UIBench

Tasks, graders and a runner for the question in [BENCHMARK](../docs/project/BENCHMARK.md): does ANUI help an agent build correct UI? A pilot of two runs is done; it is too small to answer the question.

| Part | Content |
|---|---|
| `tasks` | The briefs an agent gets: `settings`, `repair`, `restyle`, and `audit`, the hard one. `common.md` and one file per target are added to each |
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

## A real agent

**This spends money.** The default is the fake agent. A person must approve the most that all runs together may cost. A pilot of one trial per cell comes first; then tasks and graders are frozen.

```bash
bun bench/trial.ts --tasks repair --targets react --arms A,B --agent claude --budget 3
```

- `--budget` is the most one run may cost, in US dollars. Claude Code checks it between calls, so a run can end slightly above it.
- The login comes from `CLAUDE_CODE_OAUTH_TOKEN` (made with `claude setup-token`) or `ANTHROPIC_API_KEY`. It is passed by name, never as an argument, and removed from everything that is kept.
- The agent has the network, and through it also services on this computer. It cannot see the home folder, and it gets none of your settings, plugins or MCP servers.
- Tokens, cost and tool calls come from the agent's own report. With a subscription, the cost is what the same use would cost through the API.

## Known limits

- The graders were tested against a solution without ANUI for React and QML, but not for RUNE. A correct RUNE program with an unusual structure might be graded too low.
- The tasks were chosen by the authors of ANUI. The settings task matches a recipe that ANUI ships, which favors ANUI. The repair and audit tasks use no ANUI component.
- The audit task exists for React only.
- "Legible" and "visible focus" are judged from pixels. That catches the seeded faults, not every possible one.
