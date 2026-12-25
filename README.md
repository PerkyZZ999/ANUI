# ANUI

**Agent-native UI infrastructure. Built for agents. Reviewed by humans.**

ANUI helps coding agents build interfaces they can prove work. It renders an application without a display, reads its element tree, drives it with real pointer and keyboard input, and reports exactly what passed, what failed and what was never checked. It covers React, Qt Quick/QML and [RUNE](https://github.com/anomalyco/rune).

It runs locally. It needs no AI service, adds no runtime to your application, and leaves plain source in your project.

> **Status: early development.** On all three targets, agents can find and install twelve components, generate a settings application from one specification, verify it, and hand the evidence to a person. An MCP server and skills are included. Whether they help an agent is not known yet: the benchmark has only had a pilot of two runs. See the [roadmap](docs/project/ROADMAP.md) and [changelog](CHANGELOGS.md).

## Try it

You need Rust through rustup, plus the tools of each target you want to use. Linux is the only tested system.

```bash
cargo build
target/debug/anui doctor
```

`doctor` lists what is missing and how to install it. For React, install the packages first:

```bash
(cd adapters/react && bun install --ignore-scripts --frozen-lockfile)
(cd examples/react && bun install --ignore-scripts --frozen-lockfile)
```

Then play a scenario:

```bash
target/debug/anui run scenarios/button.json --workspace examples/react
```

To look for faults as well, use `validate` in place of `run`. Images, trees and `report.json` are written to `examples/react/.anui/runs/button/`. Add `--json` for one machine-readable result. For RUNE, run `cargo fetch --locked` in `examples/rune` once.

## Add components to a project

In an existing React, QML or RUNE project:

```bash
anui init --target react
anui search confirm before deleting
anui context dialog
anui add dialog
```

`context` gives an agent what it needs to use a component, within a byte budget. `add` prints a plan with a digest and changes nothing. `anui apply <digest>` carries it out. The source is then yours to edit: `anui update` merges registry changes into your edits, or reports a conflict and writes nothing. `anui undo` reverses the last apply.

## Compose a view

```bash
anui compose settings
```

This copies a settings specification into your project and plans native source for it: a view that ANUI can generate again, and a handlers file that is yours. Edit `settings.ui.json` and run `anui compose settings.ui.json` to change the view.

## Review

```bash
anui review create --intent "Build a settings screen" scenarios/settings.json
```

Open the printed page in a browser. Then decide in a terminal:

```bash
anui review approve
```

```bash
anui review request "save: use the primary button" "theme@light: the border is too faint"
```

`anui review status` shows the decision. It becomes `stale` as soon as the source or the evidence changes. An approval is a record, not a signature: another program running as you could write the same file.

## Use it from an agent

Add the server to your MCP client, with the path to your project:

```json
{ "mcpServers": { "anui": { "command": "anui", "args": ["mcp", "--workspace", "/path/to/project"] } } }
```

It has three tools. `search` finds components, `execute` runs a short program that reads, plans and verifies, and `apply` writes one plan. Programs may start your project's code only after you put `"mcp": { "verify": true }` into `anui.json`. Every call is logged in `.anui/mcp.jsonl`.

Without MCP, the command line does the same. [Skills](skills) teach an agent the workflow, and [`llms.txt`](llms.txt) lists everything.

Programs are confined by the operating system on Linux only. Elsewhere they run in a separate process inside QuickJS, without further protection.

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Every check passed |
| 1 | A check failed |
| 2 | Wrong command line |
| 3 | ANUI could not run the check |
| 4 | Something was unsupported or not reached |

## Documentation

- [Architecture](docs/project/ARCHITECTURE.md) and [decisions](docs/project/DECISIONS.md)
- [What each target can do](docs/project/CAPABILITIES.md)
- [Threat model](docs/project/THREAT_MODEL.md)
- [AGENTS.md](AGENTS.md), for agents working on this repository

## License

ANUI is licensed under either the [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) license, at your option. Component source in [`registry`](registry/LICENSE) is MIT-0, so installed components need no notice. The bundled Inter font keeps its [OFL license](assets/fonts/LICENSE.txt).
