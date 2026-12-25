---
name: anui-verify
description: Prove that a React, QML or RUNE interface works by clicking, typing and tabbing through it without a display, find layout, contrast, focus and naming faults, and repair them. Use after any change to a view, when a UI looks broken, or before saying that UI work is done.
license: MIT OR Apache-2.0
---

# Verify a view

## Prepare a project that does not use ANUI yet

Run `anui init`. Then give each element that you want to click or check an ID of its own: `data-anui-id` in React, `objectName` in QML, `.key()` in RUNE. This works with any code, not only with ANUI components.

## Write a scenario

`scenarios/save.json`:

```json
{
  "schemaVersion": 1,
  "id": "save",
  "steps": [
    { "snapshot": "start" },
    { "expect": { "id": "save", "role": "button", "name": "Save changes" } },
    { "click": "save" },
    { "expect": { "id": "saved", "text": "Settings saved" } },
    { "key": "Tab" }
  ]
}
```

Steps are `click`, `key`, `type`, `wait`, `snapshot` and `expect`. Check roles and names, and use the keyboard as well as the pointer. If the application has fixtures, choose one with `"fixture"`.

While a modal dialog is open, only the dialog is checked. One without an ID is reported as `(dialog without an ID)`. Write one scenario per view or dialog, and end it there: `validate` presses Tab through the view a scenario ends in, and through the first one. Views in between are not walked. End with the message on screen if a view shows one, so that a message on top of a button is found.

Also cover what real data does: a list or dialog longer than the window, a long message, and text that looks like markup (`<b>Ada</b> & co`). To make the window small, add `"viewport": { "width": 360, "height": 560 }`. A click outside the window fails; scroll there first with the keyboard, for example with `End`.

## Run it

```bash
anui validate scenarios/save.json
```

`anui run` plays the scenario only. `validate` also looks for faults. If a tool is missing, `anui doctor` says how to get it.

## Read the result

| Status | Meaning |
|---|---|
| `pass` | Checked and right |
| `fail` | Checked and wrong. Repair it |
| `unsupported` | This target cannot check it. Report it |
| `not_run` | Not checked. Report it, or make it run. `tokens` stays here in a project without ANUI's theme; do not add the theme only for that |
| `error` | The tool or the build failed. Read the message |

Only `pass` is success. **Look at the images** listed under `artifacts`: they show faults that no check covers.

## Repair

1. Start with the first finding. It names the element, the measurement and the likely source line.
2. Change the source, not the scenario. Change an expectation only if the request itself changed.
3. Run `validate` again. If the same finding returns twice, read the component's limits with `anui context <id> --level L3` before trying a third time.

Never accept a baseline image to silence a finding. `--accept-baseline` is for images a person has seen or that you have looked at and can justify.

In MCP, `run` and `validate` need `"mcp": { "verify": true }` in `anui.json`, because they start the project's code. Ask the person; do not set it yourself.

Next: `anui-review`.
