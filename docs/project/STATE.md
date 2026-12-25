# Project state
- **Profile:** product
- **Phase:** 6 (Implement)
- **Status:** active
- **Goal / success signal:** An agent builds a settings application on React, QML and RUNE without human UI code, repairs a seeded defect, and a human approves from the review bundle.
- **Current slice:** S11 Measure agent experience
- **Last updated:** 2026-12-25

## Open loops
- The human has not tried the review prompt yet: `anui review create`, then `anui review approve` in a terminal.
- Composed views adapt to narrow windows, not to short ones: below about 300 px of height they run out of the window at the bottom, on all targets.
- Four paid runs on two repair tasks show no benefit from ANUI: every run passed every check, with and without it. Both tasks are too easy for the model used.
- `anui validate` gives false findings behind an open dialog that has no ID (W-142).

## Blockers
- More trials (W-127) run paid agents. Each round needs the human's approval.

## Next action
- Ask the human: repair W-142, measure where there may be room for a benefit (a smaller model or RUNE), or stop measuring. See [BENCHMARK](BENCHMARK.md).
