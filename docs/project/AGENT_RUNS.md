# Agent runs

Records of an agent completing a task with ANUI. These are demonstrations, not a benchmark: see [BENCHMARK](BENCHMARK.md).

## 2026-12-24: settings screen from a clean project (W-122)

**Task.** Build a settings screen with appearance, notifications and account sections, verify it, and prepare a review.

**Agent.** Claude Opus 5.6, the same agent that built ANUI. It knew the project, so this run says that the path works, not that a new agent finds it.

**Start.** The smallest working project per target: a Vite page that says "Hello", an empty QML `Item`, and an empty RUNE `main`. No ANUI files. No edits to generated source were allowed.

| | React | QML | RUNE |
|---|---|---|---|
| Tool calls until applied | 3 | 3 | 3 |
| Bytes returned by those calls | 4,237 | 4,026 | 4,271 |
| Lines written by hand in the main file | 4 | 5 | 5 |
| Scenario steps passed | 51 of 51 | 51 of 51 | 51 of 51 |
| Faults found | 0 | 0 | 0 |
| Not checked | baseline | axe rules, baseline | axe rules, baseline |
| Build and validate | 6.4 s | 14.6 s | 14.6 s |

The scenario was the existing one from this repository without its fixture name. The agent set `mcp.verify` itself, as the owner of these throwaway projects.

**What the run changed in ANUI**
- `apply` returned about 60 KB of diffs that the agent had already read. It now returns 2 KB.
- Nothing said how to show a generated view. Plans now do.
- Scenarios demanded a `fixture`, which an ordinary application does not have. It is optional now.
