# DISPOSABLE spikes (2026-12-24)

Throwaway feasibility code. Not production code and not a template: do not import, copy or extend it without human review. Delete this folder once slice S1 has real adapters.

One scenario per target: a themed card, a status text and a Save button, plus a seeded overflow. Results are interpreted in [../CAPABILITIES.md](../CAPABILITIES.md).

| Folder | Reproduce (from that folder) |
|---|---|
| `react` | `bun install --ignore-scripts && bunx vite build && SPIKE_CHROMIUM=<headless shell path> node check.mjs` |
| `qml` | `cmake -G Ninja -B build && ninja -C build && QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software ./build/harness` |
| `rune` | `cargo build`, then `anui-spike-rune --snap a.png --tree a.json --settle`, or `--script tab.json --tree b.json --at 1.0` |
| `sandbox` | `cargo run` |

Raw outputs are in `evidence/`. In `compare.png` the columns are React, QML and RUNE; the rows are clean and seeded defect. QML's defect frame is light because its harness had already switched theme.
