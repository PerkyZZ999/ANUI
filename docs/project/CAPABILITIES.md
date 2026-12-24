# Target capabilities

Checked 2026-12-24 on one machine: CachyOS (kernel 7.4), 16 threads, Rust 1.100.1, Bun 1.5.0, Node 26.15.1, Qt 6.12.1.

- **Ran**: executed in a [spike](spikes/README.md); output is in `spikes/evidence/`.
- **Docs**: stated by upstream documentation or source, not executed.
- **Untested**: no evidence either way.

## Matrix

| Capability | React | QML | RUNE |
|---|---|---|---|
| Version tested | React 19.3.1, Tailwind 4.3.5, Vite 8.4.6, TypeScript 7.1.2, Playwright 1.66.1 | Qt 6.12.1, Controls Basic | `fe9b5cf` (latest `dev`), Rust 1.99.1 |
| License | MIT; TypeScript and Playwright Apache-2.0 | LGPLv3, GPLv3 or commercial, per module | MIT |
| Headless without display | **Ran**: Chromium headless shell | **Ran**: `offscreen` platform, software renderer | **Ran**: `--snap`, inside a sandbox with no network or display |
| Repeat render identical | **Ran**: same hash twice | **Ran**: same pixels twice | **Ran**: same hash three times, sandboxed and not |
| Tree with roles and bounds | **Ran**: `ariaSnapshotJSON({boxes})` | **Ran**: custom C++ harness over `QAccessible` and `QQuickItem` | **Ran**: `--tree` (elements and accessibility) |
| Stable element ID | `data-anui-id` | `objectName` | `.key()` |
| Pointer input | **Ran** | **Ran**: `QTest::mouseClick` | **Ran**: `--script` `tap` |
| Keyboard input | **Ran**: Tab, Space | **Ran**: Tab, Space | **Ran**: Tab, Enter, Space |
| Theme change at runtime | **Ran** | **Ran** | **Ran** (S2) |
| Seeded overflow found | **Ran**: DOM ranges | **Ran**: item and ink rectangles | **Ran**: natively in `warnings`. Its ink rectangles are clamped to the box |
| Accessibility rules engine | **Ran**: axe-core 4.14.1, no violations | None found; ANUI rules only | None found; ANUI rules only |
| Headless behavior library | **Docs**: Base UI 1.10.0, Radix 1.9.1 | **Docs**: Qt Quick Controls | **Ran**: `rune-headless` Button; **Docs**: Dialog, Select, Switch, Checkbox, Toast |
| Select, text entry | **Ran** (S4) | **Ran** (S4) | **Ran** (S4) |
| Invalid state of a field | **Ran** (S4) | **Unsupported**: Qt has no such state | **Ran** (S4) |
| Dialog, toast, focus trap | **Ran** (S5) | **Ran** (S5) | **Ran** (S5) |
| Modal state of a dialog | **Ran** (S5) | **Unsupported**: Qt has no such state | **Ran** (S5) |
| Controlled clock | **Ran** (S5) | Real time only | **Ran** (S5) |
| GPU rendering path | Untested | Untested: offscreen used the software renderer | Untested |
| Windows and macOS | Untested | Untested | **Docs**; upstream tests failing on both |

![Spike renders: React, QML, RUNE; clean above, seeded defect below](spikes/evidence/compare.png)

## What the spikes changed in the design

1. **Fonts must be fixtures.** With no font specified, the targets drew three different typefaces and sizes. ANUI bundles Inter (OFL) for fixtures.
2. **QML has two rectangles.** `boundingRect()` on a text item is the painted text, not the item box. The first detector missed the seeded defect because of it. The normalized tree carries `bounds` and `ink`.
3. **QML text is absent from the accessibility tree** unless it sets `Accessible.role`. Every QML text component must set it.
4. **QML coordinates differ by source.** Accessibility bounds were offset by 2 px from scene bounds. ANUI uses scene bounds only.
5. **QML type names are generated** (`Button_QMLTYPE_1`), so they cannot be identifiers.
6. **RUNE key names are exact.** `Tab` and `Enter` work, Space is `" "`, and `space` exits with code 2. The adapter owns this mapping.
7. **Playwright wants a matching browser.** The npm package 1.66.1 expects headless shell build 1260; this machine has 1255. The spike ran on 1255 through an explicit path.

## RUNE pin

The human chose the latest available commit on 2026-12-24: `fe9b5cfd5409a32d66958d3ecad4645197ae2c75`.

- **Works here:** fetched as an ordinary git dependency, built offline and sandboxed in about 50 s on 16 threads, and passed the spike.
- **Upstream tests fail:** all five Linux shards fail at this commit. The Linux failures I read covered shader archives, codec manifests, text decoration layout and allocation counts. None is an API the spike used, but the text layout failure could matter later.
- **It is not a bad day:** 94 of the last 100 Linux/Windows runs on `dev` failed and 6 were cancelled. The last success was `2c23e0a` on 2026-12-07. Upstream `check` and `clippy` pass.
- **Git only:** the README describes crates.io snapshots, but `rune-ui` does not exist there.
- **No upstream fixes from us:** the project takes issues, not pull requests. `dev` is never rewritten, so a pinned commit stays fetchable.

**`rune-kit` reuse: no.** It carries its own token schema, which would compete with ANUI tokens. Build on `rune` plus `rune-headless`, which has no visual style, and read `rune-kit` as a reference.

## Other foundations

| Subject | Finding | Source |
|---|---|---|
| Qt licensing | GPL-only modules include Qt Graphs, Quick 3D, Quick Timeline, Virtual Keyboard, Lottie and the QML Compiler. ANUI must not use them. | [Qt licensing](https://doc.qt.io/qt-6/licensing.html) |
| Qt software renderer | No `ShaderEffect` or particles. MVP components must avoid both. | [Software adaptation](https://doc.qt.io/qt-6/qtquick-visualcanvas-adaptations-software.html) |
| MCP | Current revision is 2026-07-28: stateless, no handshake; Roots, Sampling and Logging are deprecated. | [Changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog) |
| MCP Rust SDK | `rmcp` 3.17.0, Apache-2.0, implements 2026-07-28 and earlier revisions. | [rust-sdk](https://github.com/modelcontextprotocol/rust-sdk) |
| Code Mode | A server design pattern, not part of MCP. Its tools are ordinary tools, so any client works. | [Cloudflare](https://blog.cloudflare.com/code-mode-mcp/) |
| Code Mode engine | **Ran**: `rquickjs` 0.15 stopped an endless loop, a memory bomb, deep recursion and a slow regex, and exposed no host globals. | `spikes/evidence/sandbox.txt` |
| Search | **Ran**: SQLite FTS5 through bundled `rusqlite` 0.44. | `spikes/evidence/sandbox.txt` |
| DTCG | Format and Resolver 2025.10 are stable. The newer draft says not to implement it. | [Format](https://www.designtokens.org/tr/2025.10/format/), [Resolver](https://www.designtokens.org/tr/2025.10/resolver/) |
| Agent Skills | `name` and `description` required; body under 500 lines; references one level deep. `skills-ref validate` checks it. | [Specification](https://agentskills.io/specification) |
| Skills over MCP | Official extension, but client support is sparse. Not used in the MVP. | [Matrix](https://modelcontextprotocol.io/extensions/client-matrix) |
| Lucide | 1.96.0, ISC, with some icons under Feather's MIT notice. Both notices must ship. | [License](https://github.com/lucide-icons/lucide/blob/main/LICENSE) |
| Name | npm `anui` is taken (1.0.0, 2017). On crates.io, `anui`, `anui-cli` and `anui-core` do not exist. Trademark and domains unchecked. | npm and crates.io APIs |

## Palette check

WCAG 2 contrast of the brief's dark defaults:

| Pair | Ratio | Result |
|---|---|---|
| Text on canvas / surface | 17.7 / 16.3 | Pass |
| White on accent | 4.85 | Pass AA |
| `#F4F4F5` on accent | 4.41 | Below 4.5; use white |
| Accent as text on canvas / surface | 4.0 / 3.7 | Below 4.5; needs a lighter `accent-text` token |
| Border on surface / canvas | 1.2 / 1.3 | Fine as decoration; below 3.0 for input and checkbox outlines, which need a `control-border` token |

The palette stands. Two semantic tokens are added.
