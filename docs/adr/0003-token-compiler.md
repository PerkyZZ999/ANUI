# ADR 0003: Token compiler

Status: accepted (D-009), 2026-12-24

## Context
One token source must feed CSS, QML and Rust with identical meaning. DTCG 2025.10 is stable for both the file format and theme resolution. It is a Community Group specification, not a W3C standard.

## Decision
- Source files follow DTCG Format 2025.10. Themes use the Resolver module, with modifiers for color mode and density.
- Supported types: color, dimension, duration, number, font family, font weight, cubic Bézier, shadow and typography. Any other type is an error that names the token.
- Supported references: `{group.token}`, JSON Pointer `$ref` and group `$extends`. Cycles are errors.
- Three layers: primitive, semantic, component. Components may not use primitives directly.
- Written in Rust, inside `anui-core`.

| Target | Output |
|---|---|
| React | `theme.css`: CSS variables per theme, and a Tailwind 4 `@theme inline` mapping |
| QML | `Theme.qml` singleton and `qmldir` |
| RUNE | `theme.rs`: a `Tokens` struct built from a theme and a density |

- Tailwind names carry the prefix `anui-`. Unprefixed names such as `--spacing-md` would change a project's own `max-w-md`.
- Each token may depend on one modifier only, which keeps every output a list of differences.
- Output order follows the source path, numbers have one format, and nothing includes a timestamp.
- Contrast pairs are declared under an ANUI key in `$extensions` and checked in every theme.
- Add `accent-text` and `control-border`, because the brief's accent and border colors are too faint for text and input outlines ([measurements](../project/CAPABILITIES.md#palette-check)).

## Alternatives
- **Style Dictionary 5.8** (Apache-2.0). Mature, but it would put a JavaScript runtime under the Rust core, and the QML and RUNE outputs would still be ours to write.
- **CSS as the source.** It favors one target.
- **A private format.** It loses compatibility for no gain.

## Consequences
ANUI maintains a small DTCG implementation. Border, gradient, stroke style and transition tokens are rejected until something needs them.

## Reopen if
The subset grows to most of the specification, or a mature Rust implementation appears.
