# ADR 0001: Registry contracts

Status: accepted (D-007), 2026-12-24

## Context
Agents need one predictable description of each component, while each target keeps its own native code. The description must be checkable, or it becomes documentation that drifts.

## Decision
- Each component is a folder: `registry/components/<id>/component.json` plus `react/`, `qml/` and `rune/` source.
- The manifest separates two parts:
  - **Contract**, shared by targets: `id`, `version`, `intent`, `aliases`, `category`, `props`, `slots`, `events`, `states`, `variants`, `accessibility`, `constraints`, `relationships`, `limitations`.
  - **Targets**, one entry each: `status` (`supported`, `partial`, `unsupported`), `files`, `api` mapping from contract names to native names, `dependencies`, `unsupported` items with reasons, and the scenario that proves it.
- Rust types are the source. `anui schema` writes JSON Schema 2020-12 files, which are committed; CI fails if they are stale.
- `registry/index.json` is generated from the manifests and holds the SHA-256 of every file. Manifests stay free of generated data.
- Every manifest must mention all three targets, and each target must map or exclude every prop, slot and event.
- Unknown fields are errors. No field can hold a command, script, hook or URL to fetch.
- Relationships are typed: `depends_on`, `composes_with`, `alternative_to`, `used_in`, `incompatible_with`. Only `depends_on` affects installation. Cycles are errors.
- Every file carries `schemaVersion`. A reader accepts its own major version only.

## Alternatives
- **shadcn registry format.** It covers files and dependencies, but has no props, states, target mapping, hashes or capability status. An exporter could come later.
- **Hand-written schema.** It would drift from the code that reads it.
- **One manifest per target.** It duplicates intent, which then diverges.

## Consequences
A contract change touches all three targets on purpose. The rejection of unknown fields means older ANUI versions refuse newer manifests instead of guessing.

## Reopen if
A fourth target does not fit the split, or outside authors need extension fields.
