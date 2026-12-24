---
name: anui-implement
description: Install ANUI components and build a view with them in a React, QML or RUNE project, by hand or from one specification. Use when adding ANUI to a project, adding or updating its components, or generating a settings screen.
license: MIT OR Apache-2.0
---

# Build a view

## Install

```bash
anui init
anui add button dialog
```

`init` is needed once per project. `add` prints a plan and changes nothing. Read the plan, then apply it by its digest:

```bash
anui apply <digest>
```

- The plan names missing packages. Plan again with `--allow-deps` to have ANUI edit `package.json` or `Cargo.toml`. It never runs a package manager; run the printed command yourself.
- Follow every `setup:` line. Without the theme import, components have no colors.
- `anui undo` reverses the last apply.

With the MCP server, plan in `execute`, for example `return anui.add({ components: ["button"] }).result.digest`, then pass the digest to the `apply` tool.

## Write the view

Use the native API and the example from `anui context`. Then:

- Give every element that matters a stable ID: `id` on ANUI components in React, `data-anui-id` on your own elements, `objectName` in QML, `.key()` in RUNE. IDs are lowercase words with hyphens and unique in the view.
- Use the theme's names for colors, spacing and text. Never write raw colors or sizes.
- Do not edit files in the ANUI folder for a single view. Wrap the component instead. Edits there are kept, but every update has to merge them.

## Or generate it

```bash
anui compose settings
```

This plans a working settings screen with a specification, `settings.ui.json`. Change the specification and compose it again to change the view:

```bash
anui compose settings.ui.json
```

The generated view belongs to ANUI. The handlers file belongs to the project and is never changed again. If a view needs something that a specification cannot say, write it by hand; do not edit the generated view.

Next: `anui-verify`. A view that was not run is not finished.
