# ADR 0004: Target adapters

Status: accepted (D-010), 2026-12-24

## Context
The three targets have different languages, build systems and test tools. RUNE changes hundreds of times a week. ANUI needs one way to ask "what does this render, and does it work?"

## Decision
**Process boundary.** ANUI starts a driver, passes a scenario as JSON and reads results from an output folder. No UI framework is linked into ANUI.

| Target | Driver | Uses |
|---|---|---|
| React | Bun or Node script in `adapters/react` | Playwright: Chromium's accessibility tree through CDP, DOM geometry, screenshots, axe-core |
| QML | C++ program in `adapters/qml` | `QQuickView`, `QAccessible`, `QQuickItem` geometry, `QTest` input, software renderer |
| RUNE | The application's own debug binary | `--script`, `--tree-at`, `--snap`, `--at` |

**Scenario.** An ordered list of steps: `click`, `key`, `type`, `wait`, `snapshot`, `expect`. The starting theme is a scenario field; switching it at runtime is done through the interface, as a user would. Elements are addressed by stable ID only, never by coordinates.

**Normalized node**

| Field | React | QML | RUNE |
|---|---|---|---|
| `id` | `data-anui-id` | `objectName` | `test_id`, else `key` |
| `role`, `name`, `states` | Chromium accessibility tree | `QAccessible` | `accessibility` tree |
| `bounds` | Border box | Item rectangle in scene | `rect` |
| `ink` | Text range | `boundingRect()` | `inkBounds` |
| `focusable`, `actions` | DOM and role | `QAccessible` | `elements`, `actions` |
| `native` | Untouched target data | Same | Same |

Bounds are logical pixels from the window's top left corner. IDs are unique in a tree; duplicates are an error.

**Capabilities.** Each driver answers `capabilities` with `supported`, `partial` or `unsupported` and a reason for each check. A check that is not supported yields `unsupported`, never `pass`. A missing tool or crash yields `error`.

**Fixtures.** 640x400 logical pixels, scale 1 (RUNE needs this set explicitly, since its default capture is 2), Inter, `en-US`, reduced motion, and a fixed theme.

## Alternatives
- **Link RUNE as a library.** Each upstream change could break ANUI's build and would force its toolchain on the core.
- **Drive everything through AT-SPI.** It needs a desktop session, is Linux-only and lacks ink bounds.
- **`qmltestrunner` only.** It reports pass or fail, not a tree.

## Consequences
Each run pays process startup cost. RUNE writes every tree in one run, but each image needs its own run. React needs Playwright and a browser, which `doctor` reports and never downloads by itself.

## Reopen if
Startup dominates run time, or RUNE removes its headless flags.

## Notes from S1
Playwright's `ariaSnapshotJSON` was dropped because its nodes do not say which `data-anui-id` they belong to. Chromium's full accessibility tree carries DOM node IDs, so roles and names join to elements exactly.
