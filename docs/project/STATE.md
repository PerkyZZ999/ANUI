# Project state
- **Profile:** product
- **Phase:** 6 (Implement)
- **Status:** active
- **Goal / success signal:** An agent builds a settings application on React, QML and RUNE without human UI code, repairs a seeded defect, and a human approves from the review bundle.
- **Current slice:** S11 Measure agent experience
- **Last updated:** 2026-12-24

## Open loops
- The human has not tried the review prompt yet: `anui review create`, then `anui review approve` in a terminal.
- Composed views adapt to narrow windows, not to short ones: below about 300 px of height they run out of the window at the bottom, on all targets.
- An agent that did not build ANUI has not used it yet. The pilot would be the first.

## Blockers
- W-126 and W-127 run paid agents. They need the human's approval of a spending limit.

## Next action
- W-126: the runner is ready for a real agent. After approval, a person starts the pilot with their own login (command in `bench/README.md`). Then record the results.
