# ANUI — Agent-native UI Infrastructure

**Built for agents. Reviewed by humans.**

Status: greenfield planning baseline · December 2026

## Vision
ANUI is an open-source, local-first UI engineering infrastructure whose primary consumers are autonomous coding agents. It enables agents to discover, compose, install, implement, render, inspect, test, repair and maintain high-quality interfaces. Humans define intent, review evidence, approve decisions and retain ownership of readable native source code. ANUI is not an AI website generator, a hosted inference service or a mandatory cross-platform UI runtime.

## Product goals
- Make successful UI implementation predictable, context-efficient and verifiable for agents.
- Share semantic component contracts, design tokens and recipes across React, Qt Quick/QML and RUNE while preserving idiomatic target-specific code.
- Deliver source-owned components with reproducible installation, safe updates and transparent provenance.
- Close the implementation loop with deterministic rendering, inspection, interaction and validation; let the consuming agent assess subjective visual quality.
- Give humans a review-first experience with previews, diffs, evidence and structured feedback rather than requiring manual UI authoring.
- Measure Agent Experience (AX) against ordinary framework workflows using reproducible benchmarks.

## Audience and responsibilities
Primary: coding agents using CLI, MCP Code Mode, structured contracts and Agent Skills. Secondary: humans acting as product owners, creative directors, reviewers and maintainers. Humans must remain able to read and edit source, but hand-authoring ergonomics are not the primary optimization target. Agents operate within authorized workspaces; approval policies govern consequential changes.

## Supported targets
| Target | Role | Foundation |
|---|---|---|
| React | Web | React, TypeScript, Tailwind CSS 4, accessible primitives where appropriate |
| QML | Native desktop | Qt 6 / Qt Quick, Rust integration where useful |
| RUNE | Rust-native UI | anomalyco/rune, pinned tested revision; evaluate rune-kit reuse |

All three are first-class targets; capability parity is explicit, not assumed. RUNE is pre-release and must be isolated behind an adapter. Validate actual toolchain versions and supported operating systems before locking dependencies.

## Product pillars
1. Rust core and source registry: versioned contracts, dependency resolution, provenance, transactional installation.
2. Shared design system: DTCG-compatible tokens, themes, native target exports.
3. Knowledge graph: semantic relationships, use cases, alternatives, constraints and recipes.
4. Agent gateway: CLI, MCP Code Mode, progressive context retrieval and Agent Skills.
5. Composition: optional structured UI specification compiled into idiomatic native source.
6. Verification: target adapters for render, inspect, interact, validate and compare.
7. Review Studio: human-facing evidence, source diffs, screenshots, feedback and approval.
8. UIBench: reproducible AX, correctness and performance evaluation.

## Design direction
Default visual theme: obsidian/charcoal with restrained royal blue (#4169E1), canvas #0C0D10, surface #15171C, border #242730, text #F4F4F5. Provide light mode, semantic status colors, focus indicators, accessible contrast, density and motion preferences. Favor progressive disclosure, desktop-grade information density, clear hierarchy and restrained motion. Treat these as initial defaults, not hardcoded component colors.

## MVP: one complete vertical slice
Build a settings application archetype in all three targets using approximately 12 components: button, icon button, text input, label, checkbox, switch, select, separator, card, sidebar, dialog and toast. Prove discovery, dependency resolution, installation, composition, build, headless rendering, tree inspection, scripted interaction, validation, repair guidance and human review evidence. Start with a minimal end-to-end spike before broadening the registry. Include keyboard navigation, theme switching and a deliberately seeded layout defect. Do not claim parity until tests pass on each target.

## Non-goals for MVP
No mandatory LLM, hosted service, vector database, universal runtime interpreter, drag-and-drop designer, hundreds of components, or full mobile certification. No automatic arbitrary code execution from registry metadata. Do not fork frameworks unless a documented blocker justifies it. Do not require humans to write UI code to use the normal workflow.

## Success criteria
A coding agent can discover the right components, install them into a clean project, generate a settings interface, render and inspect it, exercise interactions, detect seeded defects and deliver reviewable evidence for each target. Repeated clean installations are reproducible; local edits are not silently overwritten. Benchmarks report actual outcomes, token usage where available, elapsed time, interventions and failures rather than invented metrics.

## References
- https://github.com/anomalyco/rune
- https://ui.shadcn.com/
- https://www.designtokens.org/
- https://doc.qt.io/qt-6/qtquick-index.html
- https://modelcontextprotocol.io/
- https://agentskills.io/
- https://blog.cloudflare.com/code-mode/
- https://github.com/PerkyZZ999/greenfield-project-workflow

Name ANUI is selected by the project owner; trademark, domain and package availability have not been checked. License and distribution policy remain planning decisions.
