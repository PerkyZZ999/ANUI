# ADR 0006: Composition specification

Status: accepted (D-012), 2026-12-24

## Context
An agent can write native code directly. A shared specification helps when the same screen is needed on three targets, but a general one becomes the universal UI runtime that ANUI rules out.

## Decision
- Optional. Nothing else in ANUI requires it.
- One JSON document: nodes with `id`, `component`, `props`, `slots`, `children`, `layout`, `state` references and `events` by handler name.
- Layout has only row, column, pages, gap, padding, width, grow and alignment. `pages` shows the child that a state value names, which a settings screen cannot do without.
- No expressions, conditions, loops or raw code. State references are plain names; events name a handler that the user writes.
- Everything is checked against the component contracts before any file is written. An unsupported item is an error with its path.
- One-way. Output is a generated view file and, on first run only, a handlers file:

| File | Owner | On regeneration |
|---|---|---|
| View (`SettingsView.*`) | Generator | Replaced through a normal plan; if edited, reported as a conflict |
| Handlers and state (`settings_handlers.*`) | User | Never touched |

- Node IDs become native stable IDs, so findings map back to the specification.

## Alternatives
- **No specification in the MVP.** Agents write three applications by hand. This is less code, but the brief requires proving composition. S7 can be dropped cleanly if you prefer this.
- **Round-trip editing.** General source-to-specification conversion is not reliable.
- **A runtime interpreter.** Explicitly out of scope.

## Consequences
Screens with real logic outgrow the specification quickly. That is intended: the generated source is then edited as normal code.

## Left out so far
A breakpoint and target extensions were planned. The settings application needed neither, so they wait for a view that does.

## Reopen if
The benchmark shows no gain over direct native code, in which case remove it, or a second archetype cannot be expressed.
