---
name: anui-theme
description: Change the colors, spacing, corners, text styles or density of ANUI components through design tokens for React, QML and RUNE. Use for a brand color, a dark or light theme, a compact layout, or when a contrast check fails.
license: MIT OR Apache-2.0
---

# Change the theme

1. Copy the tokens into the project once:

   ```bash
   anui theme --eject
   ```

2. Edit the files in `anui-tokens/`. They follow the DTCG format.
   - Change a value in `primitive.tokens.json` to change it everywhere.
   - Change a reference in the other files to change one role, such as `color.accent`.
   - A color needs `components` and a matching `hex`.

3. Check the contrast of every pair in every theme:

   ```bash
   anui theme
   ```

   Repair failing pairs by changing one of the two colors. Never lower a required ratio.

4. Rebuild the theme file, review the plan, and apply it:

   ```bash
   anui update
   ```

5. Verify a view in both themes (`anui-verify`) and look at the images.

## Rules

- Never edit the generated theme file (`theme.css`, `Theme.qml`, `theme.rs`).
- Components use roles such as `accent` or `text-muted`, never `primitive` values.
- Text on a new background needs a new pair in the contrast list of the resolver file.
