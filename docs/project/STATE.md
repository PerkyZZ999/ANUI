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
- An agent that did not build ANUI had it in the pilot and chose not to use it. Whether ANUI helps is unknown.

## Blockers
- W-127 runs paid agents. It needs the human's approval of a spending limit.

## Next action
- Ask the human: first close the gaps that the audit task showed in ANUI (W-138 to W-140), or first run the audit task with a real agent (W-127, needs approval). See [BENCHMARK](BENCHMARK.md).
