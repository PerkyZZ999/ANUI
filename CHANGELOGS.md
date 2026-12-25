# Changelog

Newest first. Each entry is one slice of the [roadmap](docs/project/ROADMAP.md).

## Unreleased

### No false alarms behind an open dialog (2026-12-25)

**Fixed**
- `anui validate` reported the controls behind an open modal dialog as faults if the dialog had no ID: on React as unnamed, never reached by Tab and covered, on RUNE as covered. QML was not affected, because Qt names its popups itself.
- The same happened behind a dialog with the role `alertdialog`, even with an ID.
- A closed dialog that stays in the tree but is not visible no longer hides the page from the checks.
- A React test screen could fail on a busy computer, because its message disappeared after three seconds.

**Changed**
- On React and RUNE, an open modal dialog without an ID is in the tree as `(dialog without an ID)`. Its own text, colors and size are checked too. On QML it has the name Qt gives it, such as `Popup`.

### Audit task with a real agent (2026-12-25)

**Measured**
- Two runs with Claude Opus 5.6, one without ANUI and one with it. Both repaired all nine faults and passed 12 of 12 checks. No benefit from ANUI is visible, and the task is too easy for this model. Numbers and limits are in the [benchmark notes](docs/project/BENCHMARK.md).

**Known gaps**
- `anui validate` reports the controls behind an open dialog as faults if the dialog has no ID. Repaired in the entry above.

### No false alarms about content that scrolls (2026-12-25)

**Fixed**
- `anui validate` reported content below the edge of a scrolling area as leaving the window, unless that area had an ID. Now it also knows areas without one, and web pages that scroll as a whole. The same content is no longer reported as covering what stands below the area.
- **QML:** text that a scrolling area without an ID cuts off at the side was not reported.

**Changed**
- Elements in a tree have a new optional field, `scrollArea`: the bounds of the closest scrolling area without an ID.

**Known gaps**
- In an area that scrolls, a message or popup beyond the top or bottom of the window is taken for scrolled content, even if it stays in place when the area scrolls.

### Three gaps in `anui validate` (2026-12-25)

**Changed**
- The keyboard checks replay a scenario's steps and walk the view it ends in, for example one behind a click. The first view is walked too if it has controls that the last one lacks. Before, only the first view was walked.
- Tab that goes to the left within a row is reported, not only Tab that goes up.
- A message (`status` or `alert`) that covers a control is reported as `overlap`.
- `tokens` is `not_run` in a project that neither has ANUI's theme nor names its own tokens. Before, it reported every color.
- A walk that cannot finish is `not_run` and says why. Controls without an ID no longer make it end too early.

**Fixed**
- **QML:** Tab never reached the "Dismiss" button of a toast, because Qt keeps Tab out of popups. The toast is now an ordinary item above the page, and no longer a `Popup`. The new keyboard check found this.
- **React:** a snapshot could miss a message that was on screen, because the accessibility rules ran before the image was taken. Scrolling with the keyboard could still be moving when the next step ran.

**Known gaps**
- Layouts that read from right to left would be reported for going left.

### A harder benchmark task (2026-12-25)

**Added**
- Benchmark task `audit`, React only: a larger application with nine faults that come from how its parts work together. The brief does not say where they are. Its grader is tested with the untouched project and with two different solutions.

**Known gaps**
- `anui validate` finds four to six of the nine faults. It does not walk the focus in views behind a click, reports colors in projects without ANUI's theme, and does not see a message on top of a control. See [BENCHMARK](docs/project/BENCHMARK.md).

### Bun 1.5 and the pilot (2026-12-24)

**Added**
- `bun lint` checks our TypeScript, including rules that need types, such as promises nobody waits for. It runs in CI.
- `bunfig.toml` in each of our Bun projects turns install scripts off and refuses packages younger than three days.
- First results of a real agent, two runs, in [BENCHMARK](docs/project/BENCHMARK.md). They do not show whether ANUI helps.

**Changed**
- `bun check` replaces `tsc` for the React adapter and the benchmark, which no longer install TypeScript. The React example keeps `tsc`, because projects that use ANUI have it.
- The skill `anui-verify` says how to prepare a project that does not use ANUI yet.

**Fixed**
- When ANUI was stopped or killed during a check, the program under test kept running, and on React a browser with it. Now they end with ANUI. Tested on Linux only.

### Narrow windows (2026-12-24)

**Added**
- `compact` on the sidebar shows only the icons. The text stays as accessible name and tool tip.
- Views from `anui compose` fit windows down to 360 px wide on all targets: the sidebar becomes compact below 640 px, unless the specification sets `compact`.
- Scenario `settings-narrow`, 360 px wide. It is part of the tests of every target.

**Changed**
- `width` in a specification is now the width an item has when there is room. Before, it was fixed, and items ran out of narrow windows.
- **RUNE:** `sidebar(..)` has a new argument `compact` after `value`. Existing calls need `false` there.

### Review against agent skills (2026-12-24)

The project was checked against about 40 published agent skills for Rust, React, Qt, RUNE, MCP, accessibility, security and CI.

**Security**
- QML components show text exactly as given. Before, Qt read text such as `<b>` or `<img src=...>` as markup, which can load images from the network.

**Added**
- Dialogs scroll their content when the window is too small. The title, the close button and the actions stay in sight.
- `anui validate` reports dialogs, lists and messages that leave the window. Content that scrolls is no longer mistaken for content that is cut off.
- Scenarios for a long list, a long dialog, a long message and text that looks like markup.
- `bun audit` runs in CI beside `cargo deny`, and Clippy refuses `unwrap()` outside tests.

**Fixed**
- Select lists longer than the window ran out of it on all targets, so the last options could not be reached with the pointer.
- Long messages in a toast ran out of the window on QML and now wrap on RUNE too.
- QML buttons and checkboxes lost each `&` in their accessible name.
- The QML focus ring was drawn wrong around anything but a rectangle.
- A click on an element outside the window now fails on every target. Before, QML clicked where no person could.
- The QML tree reports the text a person sees, not its source.

### S11: Measure agent experience (in progress)

**Added**
- Three benchmark tasks for each target, and graders that use nothing from ANUI.
- A self-test for the graders: untouched projects must fail exactly where they should, and finished ones must pass, including two built without ANUI.
- A trial runner that gives every trial a new sandbox and grades in another. It has only a free fake agent; running real ones needs approval.

**Fixed**
- "Reset" in the settings recipe emptied the display name instead of restoring it. The new graders found this.

### S10: Serve agents through MCP and skills (2026-12-24)

**Added**
- `anui mcp` serves three tools over stdio: `search`, `execute` and `apply`. It speaks the MCP revisions from 2024-11-05 to 2026-07-28.
- `execute` runs a short JavaScript program against 12 SDK functions, so many steps cost one call. Programs can read, plan and verify, but not change the project's files.
- Programs run in a separate process without files, network, environment or the right to start anything, with limits on time, memory, calls and output. On Linux, seccomp and Landlock enforce this.
- Five skills for agents, `llms.txt`, and TypeScript declarations in `schemas/anui-sdk.d.ts`, generated from the Rust types.
- `"mcp": { "verify": true }` in `anui.json` lets programs build and start the project. It is off by default.
- A composition plan says how to show the generated view.

**Changed**
- Scenarios no longer need a `fixture`, so an ordinary application can be verified as it is.
- `anui compose <recipe>` copies the recipe as part of the plan. Before, it wrote the file at once.

### S9: Deliver reviewable evidence (2026-12-24)

**Added**
- `anui review create` validates scenarios and packs the result into one offline HTML page: the request, faults, what was not checked, images, the source diff, every step, and where it was measured.
- `anui review approve` and `anui review request` record a person's decision. They work only at a terminal, so an agent cannot use them by accident.
- `anui review status` tells an agent whether the work is approved, needs changes, or is stale. Any change to the source or the evidence ends an approval.
- Runs record startup time and memory where the target reports them.

### S8: Detect defects and guide repair (2026-12-24)

**Added**
- `anui validate` checks overflow, clipping, overlap, contrast, accessible names, Tab order, visible focus and token use, plus axe-core rules on React. Each finding names the element, the measurement, the likely source line and a first repair.
- Images can be compared with accepted ones: `--accept-baseline`.
- Eight seeded defects on each target. Tests require that all are found, and that the settings application has none.

**Changed**
- An application is built once, and its scenarios are played in parallel.

**Fixed**
- The RUNE adapter now sees text that spills out of its box. RUNE's own `inkBounds` hides it.

### S7: Compose the settings application (2026-12-24)

**Added**
- `anui compose` generates native source for a view from one specification. `anui compose settings` starts from a bundled recipe that uses all 12 components.
- The generated view can be generated again. The handlers file belongs to you, and ANUI never changes it after creating it.
- A specification is checked against the component contracts first. Every mistake is named, and nothing is written.
- One scenario proves the settings application on React, QML and RUNE: theme, density, sections, dialog, reset and messages, mostly by keyboard.

**Changed**
- The QML text input is called `TextField`, because Qt Quick has its own `TextInput`.

### S6: Find components within a budget (2026-12-24)

**Added**
- `anui search` finds components by what they are for. Results give the reason, the rules, the gaps on the chosen target, and alternatives. It works offline.
- `anui context` describes components at five levels of detail within a byte budget. Rules and target gaps are never cut; anything left out is listed, with the way to continue.

### S5: Add surfaces and overlays (2026-12-24)

**Added**
- Separator, card, sidebar, dialog and toast. The planned set of 12 components is complete on React, QML and RUNE.
- Dialogs keep the focus inside, close on Escape, and return the focus. The same scenario proves it on each target.
- The `wait` step moves a controlled clock on React and RUNE, so timeouts are exact.

**Known limits**
- Qt Quick cannot tell assistive technology that a dialog is modal, so the QML dialog is marked `partial`.

### S4: Add form components (2026-12-24)

**Added**
- Icon button, label, checkbox, switch, text input and select for React, QML and RUNE, plus a shared icon component with 11 Lucide icons.
- Manifests list the IDs of a component's inner parts, such as `<id>-option-<value>`.
- A state that a platform cannot express is reported as `unsupported`. QML has no invalid state for assistive technology, so its text input is marked `partial`.
- Tests require a scenario for every component, and accept a gap only where the manifest admits it.

**Changed**
- Qt 6.12 is required, for `Accessible.expanded`.
- The QML harness waits until the image stops changing, so no snapshot shows half an animation. The QML theme follows the system's reduced-motion setting.
- RUNE elements can use `test_id` when their key is fixed by `rune-headless`.

**Fixed**
- Installing a second component in a RUNE project listed `mod.rs` as a module.

### S3: Install and update safely (2026-12-24)

**Added**
- A component registry in `registry/components`, with one manifest per component and a generated index of digests. Button is the first component.
- `anui init`, `add`, `update` and `apply`. A plan shows every change and has a digest; `apply` refuses it once anything has changed.
- `anui diff` shows local edits. `anui undo` reverses the last apply, unless a file changed since.
- Updates merge with local edits, or report a conflict and write nothing.
- Interrupted changes roll back on the next start.
- `anui theme --eject` copies the tokens into a project that wants its own.
- `--allow-deps` edits `package.json` or `Cargo.toml`. ANUI prints the install command and never runs it.

**Changed**
- `anui update` generates the theme file. `anui theme` only checks tokens.
- The example applications are ordinary ANUI projects, and a test keeps them equal to the registry.

### S2: Share tokens and switch themes (2026-12-24)

**Added**
- One DTCG 2025.10 token source with dark and light themes and two densities, in `registry/tokens`.
- `anui theme` checks the tokens and generates CSS with a Tailwind 4 mapping, a QML singleton, or a Rust module.
- 120 contrast checks across every theme. A theme that fails is not written.
- Runtime theme switching in the three example applications, with a scenario that checks the resulting colors.
- `scripts/check.sh` runs every CI check locally, in parallel.

**Changed**
- Button is now a real component with `primary`, `secondary`, `ghost` and `danger` variants, built only from tokens.
- Scenarios can check `color` and `background`.

**Fixed**
- CI: a type error in the React example, and a `cargo deny` flag that newer versions moved.

### S1: Verify one button on three targets (2026-12-24)

**Added**
- `anui run` plays one scenario on React, QML and RUNE without a display. It uses real pointer and keyboard input and stores images, normalized element trees and a report.
- `anui doctor` checks the tools of each target and prints the fix for each problem.
- `anui schema` writes JSON Schemas for the envelope, project file, scenario and tree.
- `--json` prints one versioned envelope. Five check states and stable exit codes.
- Child processes run with a time limit, an environment allowlist and no surviving children.
- Example applications for the three targets, with Inter as the shared font.
- Linux CI with one job per target, dependency and license checks.

**Known limits**
- Linux only. Rendering uses software renderers.
- RUNE needs one extra process for each stored image.

### Planning (2026-12-24)

- Requirements, architecture, seven ADRs, threat model, capability matrix, roadmap and work items, approved by the project owner.
