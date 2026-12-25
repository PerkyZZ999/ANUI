# Validation

### 2026-12-24 Gate 0, Intake
- Result: pass
- Evidence: the folder held only `docs/PROJECT_BRIEF.md` and `docs/PROJECT_SPECIFICATIONS.md`; both read in full and unchanged. Not a git repository. `STATE.md` records profile, goal and next action.
- Follow-up: none

### 2026-12-24 Spike, React
- Result: pass
- Evidence: `node check.mjs`, exit 0. Repeat hash equal, tree with bounds, Tab and Space, click, theme, seeded overflow found, no axe violations. `spikes/evidence/react.json`.
- Follow-up: ran on headless shell 1255 because build 1260 is not installed. The first run failed for that reason.

### 2026-12-24 Spike, QML
- Result: pass
- Evidence: harness exit 0; `qmltestrunner` 6 passed, 0 failed, with no display variables. `spikes/evidence/qml.json`.
- Follow-up: the first harness missed the seeded defect; fixed by separating item and ink rectangles. GPU rendering not tested.

### 2026-12-24 Spike, RUNE at `fe9b5cf`
- Result: pass
- Evidence: built offline in a sandbox; three identical render hashes; tap, Tab with Enter, and Space each changed the state; overflow in `warnings`. `spikes/evidence/rune-*.json`.
- Follow-up: upstream tests fail at this commit. Runtime theme change not tested.

### 2026-12-24 Spike, Code Mode engine and search
- Result: pass
- Evidence: four resource attacks stopped, no host globals, FTS5 query correct. `spikes/evidence/sandbox.txt`.
- Follow-up: ran in-process. Child process, Landlock and seccomp are untested design.

### 2026-12-24 Gate 2, Discovery
- Result: pass, go-with-conditions
- Evidence: five risks with mitigations in `BRIEF.md`; sources and labels in `CAPABILITIES.md`; no show-stopper found.
- Follow-up: conditions listed in `BRIEF.md`

### 2026-12-24 Gates 1, 3, 4 and 5
- Result: pass
- Evidence: the human answered "Approve, start S1" to the combined checkpoint, which locks the proposed decisions. They supplied the GitHub repository and asked for an autonomous build with one commit per slice.
- Follow-up: none

### 2026-12-24 Planning artifacts
- Result: pass
- Evidence: all relative links and anchors resolve; every cited ID exists; all 17 requirements map to a slice and to work items; 127 work items are 25 words or fewer. The saved React, QML and RUNE spikes were rebuilt from fresh copies and gave identical output.
- Follow-up: none

### 2026-12-24 Slice S1
- Result: pass locally; CI result recorded with S2
- Evidence: format and Clippy clean; 10 unit tests; target tests `react`, `qml` and `rune` pass. Each also proves that a button without a handler fails and that a missing element stops the run. `cargo deny check` clean.
- Finding: Qt buttons ignore Enter. Fixed in the QML component.
- Incident: installing Playwright's browser removed build 1255, which a global install used. It was restored and checked. `doctor` now recommends `PLAYWRIGHT_SKIP_BROWSER_GC=1`.

### 2026-12-24 First CI run
- Result: fail, then fixed in S2
- Evidence: `core` and `qml` passed. `react` failed on a type error that had not been checked locally. `rune` passed its scenarios, then failed on a `cargo deny` flag. Run 51652559863.
- Follow-up: `scripts/check.sh` now runs the same checks locally.

### 2026-12-24 Slice S2
- Result: pass locally
- Evidence: `scripts/check.sh` passes for `core`, `react`, `qml` and `rune`. 16 unit tests, golden files for three outputs, 120 contrast checks. The theme scenario switches color at runtime by pointer and keyboard on each target.
- Finding: unprefixed Tailwind names would have altered consumer projects; names are now prefixed.

### 2026-12-24 Slice S3
- Result: pass locally
- Evidence: `scripts/check.sh` passes for all four jobs; 32 unit tests, plus one that keeps the examples equal to the registry. The recovery test stops at every step of an apply, interrupts the recovery too, and compares the files.
- Tests that can fail: 15 deliberate faults were put into the path, digest, merge, recovery, process and contrast code. 14 were caught. The survivor led to a new test for interrupted recovery, which now catches it.
- Finding: the project lock could outlive its owner when another thread started a process. It is now released explicitly.
- CI on S2: `core`, `react` and `qml` passed; `rune` lacked `rustfmt`, added here.

### 2026-12-24 Slice S4
- Result: pass locally
- Evidence: eight scenarios on three targets. All pass, except `text-input` on QML, which is `unsupported` for one state that its manifest declares.
- Decision check: Base UI passed for checkbox, switch and select, so D-003 stands.
- Found by looking at images, not by assertions: the RUNE list was narrower than its trigger, and a QML switch was captured in motion. Both fixed.
- Found by scenarios: closed popups stay in React's DOM, Qt reports a switch as a check box, and Qt's arrows change a closed combo box.

### 2026-12-24 Slice S5
- Result: pass locally
- Evidence: 13 scenarios on three targets. All pass, except `text-input` and `dialog` on QML, each `unsupported` for one state that the manifest declares.
- CI on S3: all four jobs passed.

### 2026-12-24 Slice S6
- Result: pass locally
- Evidence: 16 everyday queries each find the expected component first. A small budget keeps every rule, lists what it left out, and following the pages returns each section once.
- Measured: a search takes about 5 ms. Native usage of all 12 components is 9.6 KB for React; with full source it is 27 KB.

### 2026-12-24 Slice S7
- Result: pass locally
- Evidence: the settings scenario (51 steps) passes on three targets from one specification, with no edits to generated source. 13 kinds of mistake are refused on every target. Regeneration keeps the handlers file and reports edited views.
- Found by building the output: Qt Quick's own `TextInput` hid ANUI's, so the QML component is now `TextField`.

### 2026-12-24 Slice S8
- Result: pass locally
- Evidence: all eight seeded defects are found on the right element on React, QML and RUNE. No finding in the settings application or in any of the 14 other scenarios, on any target.
- Found by the seeded defects: RUNE reports spilled text only as a warning, so the first version missed it. The capability matrix claimed otherwise and is corrected.
- Limits: spacing is not compared with tokens, because no target exposes gaps. Baselines are compared on one machine only and are not part of CI. No agent has repaired a defect yet; S10 tests that.
- Time: all checks for all targets take about 25 s on this machine.

### 2026-12-24 Slice S9
- Result: pass locally
- Evidence: bundles were made for the settings application on three targets. Hostile text in every field appears as text. Five kinds of later change turn an approval stale, and old evidence cannot be approved again. Bundles hold no absolute path and no value of an environment variable, checked on every target.
- The page was opened in Chromium in light and dark, and at 390 px width: no scripts, no requests, no sideways scrolling.
- Measured differently per target: React reports script memory only, QML and RUNE the peak memory of the process, and RUNE reports no startup time. The numbers are not comparable between targets.
- Not tested: the terminal prompt of `anui review approve`. Only a person should answer it, so only the logic behind it has tests.

### 2026-12-24 Slice S10
- Result: pass locally
- Evidence: 7 tests talk to the built server over the real protocol, in the oldest and the newest supported style. They passed four times in a row. All five skills pass `agentskills validate`. The TypeScript declarations compile. The settings task was completed from clean projects on three targets: [AGENT_RUNS](AGENT_RUNS.md).
- Found by tests: `anui schema` refused to run after a component was edited, because it read the old index first.
- Not tested: confinement on macOS and Windows, where there is none beyond QuickJS; ARM processors; a real MCP client application; an agent that did not build ANUI.

### 2026-12-24 Slice S11, part 1 (W-123 to W-125)
- Result: pass locally. No agent has been measured.
- Evidence: 20 self-tests of the graders on three targets. Untouched projects fail exactly the seeded checks. Finished ones pass, including settings screens for React and QML that use nothing from ANUI. Trials with a fake agent ran through sandbox, grading and summary, and a false claim of success was flagged.
- Found by the self-test: two faults in the graders. One clicked at 0,0 whenever a coordinate had a fraction; the other did not see painted text in RUNE. Both would have made wrong results look right.
- Found by the graders in ANUI: "Reset" in the settings recipe emptied the display name.
- Not done: W-126 and W-127, which cost money.

### 2026-12-24 Review against agent skills (W-128 to W-132)
- Result: pass locally
- Method: 514 installed skills were listed, about 40 fit the project. Their bundled checkers and two installed scanners ran offline, and the components were read against their rules. Each suspected fault was reproduced before it was fixed.
- Evidence: the four new scenarios fail with the old components on every target and pass with the new ones. Before the fix, `anui validate` found none of these faults, and two QML runs passed by clicking outside the window.
- Not adopted, with reasons:
  - `[patch.crates-io]` entries for RUNE: the README of our revision says that none are needed.
  - Prefixes on the MCP tool names: the names come from the specification, and clients already add the server's name.
  - About 700 pedantic Clippy hints and the QML ordering rules: matters of style, no fault behind them.
  - Two React warnings: one is a label that does wrap its control, the other is a seeded defect.
- Known limit: the generated settings view does not adapt to a window 480 px wide. ANUI reports it on all three targets.
- Not covered: tool tips on QML. The headless window never keeps the pointer over a button long enough. The new one was looked at once by forcing it open.

### 2026-12-24 Narrow windows (W-133, W-134)
- Result: pass locally
- Evidence: before the change, `anui validate` found the settings view running out of a 480 px window on every target. Now it finds nothing at 480 and 360 px, and the images were looked at. At 800 px nothing changed.
- Not covered: short windows, and tool tips on the compact sidebar in QML, which do not appear in a headless window.

### 2026-12-24 Pilot (W-126)
- Result: pass. The runner works with a real agent. Two runs, both 6 of 6; no conclusion about ANUI. Details and limits: [BENCHMARK](BENCHMARK.md).
- The transcripts were searched for tokens, the home folder and the person's address: none found. They stay local and are not published.

### 2026-12-24 Bun 1.5 (W-135, W-136)
- Result: pass locally: core, three targets and three grader self-tests
- Method: the notes of Bun 1.4 to 1.5 were compared with our code, and candidates were tried on a copy.
- Evidence: an unawaited promise fails the linter; a wrong type in the SDK declarations fails the check; a package that is too young is refused. A driver survived the death of ANUI before the fix and ends after it, in a test and in runs stopped by hand on three targets.
- Not adopted, with reasons:
  - `Bun.WebView` instead of Playwright: it is experimental, uses whichever browser is installed, so images would differ between machines, and may connect to a browser that is already open.
  - `bun fmt`: it would double the length of our TypeScript in places, and it found no fault.
  - `bun test`, `Bun.Image`, `Bun.diff`, `Bun.Archive`: the Rust code and its tests already do this work.
  - `bun build` instead of Vite in the example: projects that use ANUI have Vite.
- Trap: `bun check` skips a `.d.ts` file and still succeeds, unless `--skipLibCheck false` is given.

### 2026-12-25 Audit task (W-137)
- Result: pass locally: grader self-tests on three targets. No agent has tried the task.
- Evidence: the untouched project fails exactly the nine seeded checks and passes the three others. Two solutions that repair the faults in different ways pass all twelve; their images were looked at. The fake agent ran through the sandbox: 3 of 12 without a change, 12 of 12 with a solution.
- Found on the way: three gaps in `anui validate`, now W-138 to W-140.
- Known limits: there is no version for QML and RUNE, and the runner says so. The grader accepts dates that need sideways scrolling. It looks for the seeded faults, not for new ones of another kind.

### 2026-12-25 Three gaps in validate (W-138 to W-140)
- Result: pass locally: core, three targets and three grader self-tests
- Evidence: two new seeded faults per target, a Tab order that is wrong only behind a click and a message on top of a button. The build before this change finds neither on any target; the new one finds both. A project without the theme gets `not_run` for `tokens` and no findings, on every target.
- Tried on the audit task: 7 of 9 faults with IDs on controls (before: 4), 9 of 9 with IDs on texts too (before: 6). On a repaired copy the keyboard and overlap checks report nothing.
- Found on the way: the QML toast could not be dismissed with the keyboard, shown by hand before and after the fix. Two races in the React driver.
- Known limits: views in the middle of a scenario are not walked. The repaired copy got false alarms about content below the window, because its scrolling area has no ID (W-141, fixed below).

### 2026-12-25 Content that scrolls (W-141)
- Result: pass locally: core, three targets and three grader self-tests
- Evidence: two new sound screens and one new seeded fault per target. The build before this change gives false alarms on the screen with a scrolling area on every target, and misses the seeded fault on QML.
- Tried on the audit task: no findings on the repaired copy (before: 17), and none when its page scrolls as a whole (before: 16). On the untouched task still 7 of 9 faults with IDs on controls, and 9 of 9 with IDs on texts too.
- Known limits: in an area that scrolls, a message or popup that stays in place and leaves the window at the top or bottom is not reported.

### 2026-12-25 Trials of the audit task (W-127, in part)
- Result: two paid runs, both 12 of 12. No benefit from ANUI is visible.
- Evidence: grades, transcripts and changes of both runs were read. The run without ANUI never called it; the other ran `anui validate` on seven scenarios after its repair.
- The transcripts were searched for tokens, the home folder and the person's address: none found. They stay local and are not published.
- Found on the way: false findings behind a dialog without an ID (W-142). Reproduced on a repaired copy: 18 findings without an ID on the dialog, none with one. The earlier try by hand missed this because its dialog had an ID. Seen on React; QML and RUNE were not tried.
- Checks after this change: core only, because only documents and one skill changed.
- Known limits: one run per arm, one model, one task that ANUI was improved with.

### 2026-12-25 Open dialogs without an ID (W-142)
- Result: pass locally: core and three targets. The grader self-tests were not run, because they use nothing from ANUI.
- Evidence: one new sound screen per target, with the platform's own dialog over other controls. The build before this change gives five false findings on React and one on RUNE. QML gave none before either.
- Tried on the audit task with the dialog's ID removed: no findings on the repaired copy (before: 18). On the faulty copy the same 10 findings with and without the ID.
- Tried by hand on React: a Base UI dialog without an ID and without `aria-modal` is noticed, and a popover that is not modal hides nothing.
- Found on the way: an older unit test about faults behind a dialog could not fail, because its two texts had the same ID. It can now.
- Found on the way: the first React run failed on `toast-long` while three targets ran at once. The message disappeared just before the click. The screen now shows it for 60 seconds.
- Known limits: a dialog made by hand, without a modal role or state, cannot be told from the page.
