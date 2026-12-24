# ANUI — Technical specifications

Status: proposed architecture for planning and validation, not an implemented API.

## 1. Architecture and boundaries
Use a Rust workspace with shared domain types and services. CLI and MCP are thin transports over the same core; adapters isolate framework-specific operations. Registry artifacts are versioned immutable inputs; installed source belongs to the consuming project. No AI dependency in generated applications. Use Bun for web tooling, React/TypeScript/Tailwind for web, Qt 6/QML for desktop and pinned RUNE for Rust-native UI. Select exact versions after compatibility spikes.

Proposed layout:
```
crates/{core,registry,tokens,discovery,composition,cli,mcp,verification,bench}/
crates/adapters/{react,qml,rune}/
registry/{components,recipes,archetypes,themes}/
schemas/
apps/{docs,review-studio}/
examples/{react,qml,rune}/
skills/
tests/{contracts,integration,fixtures,visual}/
docs/{architecture,adr,planning}/
```
Avoid premature crate fragmentation; consolidate until boundaries are proven.

## 2. Registry and contracts
Use versioned JSON Schema contracts. Each component has stable ID, version, intent, aliases, category, props/types/defaults, slots, events, states, variants, accessibility expectations, constraints, dependencies, relationships, supported targets, per-target API mappings, files and hashes, license/provenance, test fixtures, performance guidance and known limitations. Explicitly mark unsupported capabilities. Separate semantic contract from native implementation; validate both against tests. Registry index is generated from canonical manifests, not hand-maintained duplicates.

Installation: resolve dependency DAG, detect cycles/conflicts, pin versions and content digests, generate a plan and diff, reject path traversal and unsafe symlinks, stage writes, apply atomically where possible with rollback journal. Maintain project lockfile and installed file hashes. Updates use three-way diff or conflict reporting; never silently overwrite local edits. No implicit package scripts or network access in offline mode. Require explicit authorization for external commands and dependency changes.

## 3. Tokens and visual system
DTCG-compatible JSON source with primitive, semantic and component aliases; validate types, cycles, missing references and contrast where applicable. Compile deterministically to CSS variables/Tailwind mappings, QML singleton/module and Rust/RUNE token definitions. Themes: dark, light, configurable accent, density, typography, spacing, radius, elevation, motion and focus. Account for DPI, font metrics and target-specific rendering differences. Use Lucide where compatible, with licensing and attribution verified. Golden tests cover generated outputs and theme resolution.

## 4. Discovery and context
Start with SQLite FTS or equivalent local index plus typed relationship edges (depends_on, composes_with, alternative_to, used_in, incompatible_with). Rank by intent, target support, requirements and compatibility; return rationale and limitations. Do not require embeddings or a graph service. Optional semantic retrieval may be evaluated later. Progressive disclosure: L0 summary; L1 selection; L2 implementation; L3 edge cases/performance; L4 full source/tests. Support byte/token budgets, pagination, stable IDs, dependency deduplication and target filtering. Report truncation; never hide critical constraints. Token estimates must identify tokenizer or approximation.

## 5. CLI and MCP
Proposed CLI name `anui` (availability unverified). Commands: init, search, inspect, context, list, add, update, diff, doctor, theme, compose, preview, inspect-ui, interact, validate, test, review, bench. Machine output uses versioned JSON envelopes with request ID, status, result, diagnostics, artifacts and remediation; stdout for data, stderr for logs. Stable exit codes, --json, --dry-run, --offline, --non-interactive, explicit workspace and target. No prompts in automation mode; fail with actionable diagnostics when required input is missing.

MCP Code Mode: expose compact discovery and execution entry points with typed SDK and generated API reference. Prefer a bounded sandbox or constrained interpreter, not unrestricted eval. No ambient filesystem, shell, secrets or network; capability-scoped operations, resource/time limits, cancellation, audit trail, validated arguments and outputs. Registry text is untrusted data, not agent instructions. Mutations use plan/apply and approval policy. If client support differs, provide a minimal conventional MCP fallback and CLI parity. Verify protocol and sandbox choices in an ADR before implementation.

## 6. Composition
Optional versioned UI intermediate representation: node IDs, component IDs, typed props, slots, children, layout, responsive constraints, state references, event bindings and target extensions. Validate before generating source; report unsupported features rather than silently approximating. Emit idiomatic native code, deterministic formatting, source mapping and stable identifiers. Do not embed arbitrary executable expressions in untrusted specs. Separate business logic from generated view code. Preserve user-owned edits via explicit regeneration boundaries or patch plans; avoid promising general round-trip conversion. Recipes include settings, dashboard, file manager, editor and agent chat; only settings is required for MVP.

## 7. Verification adapters
Common operations: capabilities, build, launch/headless, render, inspect, interact, collect metrics, teardown. React: Playwright DOM/ARIA, screenshots and scripted interactions. QML: Qt Quick Test and offscreen or virtual display rendering; build an explicit object/geometry inspection harness. RUNE: evaluate native headless PNG, element tree and scripted input APIs against pinned revision. Probe each capability; report unsupported checks and environmental failures separately from passes.

Normalize tree nodes to stable ID, role, name, bounds, state, visibility, focusability and supported actions; preserve target-specific fields. Capture deterministic fixtures with fixed viewport, DPI, fonts, locale, theme, seed and animation policy. Test clipping, overflow, unintended overlap (allow intentional layering), token compliance, contrast, focus order, keyboard interaction and expected state transitions. Visual regression uses target-specific baselines and documented tolerances; cross-target similarity is not pixel identity. Accessibility automation is partial evidence, not certification. Agent vision handles subjective aesthetics; no embedded model required. Performance capture includes build time, startup, frame timing and memory where available, with hardware/environment metadata.

## 8. Review Studio
MVP: generate local HTML or Markdown review bundle containing intent, target/version, source diff, screenshots, tree, validation results, unsupported checks, performance measurements and artifact hashes. Later interactive local web studio: side-by-side diffs, annotations, component/token inspector, structured change requests, approvals tied to exact revision and evidence hash. A new change invalidates stale approvals. Never label unexecuted checks as passing. Human approval is distinct from automated validation.

## 9. Agent Skills
Follow agentskills.io format with SKILL.md and progressive references. Initial skills: discovery, implementation, verification, theming, review handoff; later composition, migration, optimization, accessibility and component authoring. Include precise triggers, commands, decision rules, failure handling and evidence requirements. Provide llms.txt and compact machine API docs; generate indexes from canonical metadata. No agent-specific vendor lock-in.

## 10. Testing and UIBench
Unit tests: schemas, token resolution, dependency graphs, ranking, planning, security boundaries. Integration: clean install/update/conflict/rollback, offline mode, CLI/MCP equivalence, target build and verification. End-to-end: settings archetype with scripted theme change, dialog focus, form state and seeded overflow. Test unsupported capability reporting. CI: formatting, lint, dependency audit, contract checks, target build/test matrix and reproducible artifacts; start Linux-first, expand Windows/macOS with actual runners. Benchmark fixed tasks against ordinary framework workflows using same agent/model, environment and budgets; multiple trials, report success, tokens where observable, tool calls, elapsed time, human interventions, repair rate and correctness. Publish raw results and limitations. Establish budgets from baseline measurements, not arbitrary claims.

## 11. Delivery sequence and gates
- P0: repository preparation, ADRs, threat model, toolchain and target capability spikes. Gate: minimal native render/inspect/interact evidence per target or documented blocker.
- P1: shared contracts/tokens, registry, one button across three targets, transactional CLI. Gate: deterministic install and native build.
- P2: settings vertical slice, discovery/context, MCP sandbox and skills. Gate: agent completes task without manual UI coding.
- P3: verification, seeded defect detection, review bundle and benchmark baseline. Gate: reproducible evidence and explicit unsupported checks.
- P4: interactive Review Studio, broader components, optional richer composition, OS matrix and optimization. Gate: measured benefit and maintainable parity.

## 12. Open decisions and risks
Resolve licensing and upstream reuse, exact dependency pins, RUNE API churn, Qt licensing/distribution, QML headless behavior on Linux/Wayland, MCP execution sandbox, package naming, registry hosting/signing, schema evolution, accessibility capability gaps and cross-platform CI costs. Default to local-first, no paid infrastructure, no mandatory external services. Target the developer's Linux workstation first but avoid Linux-only architecture. Do not silently drop a supported target; document blockers and propose alternatives for owner approval.
