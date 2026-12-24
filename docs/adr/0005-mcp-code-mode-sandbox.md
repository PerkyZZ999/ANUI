# ADR 0005: MCP and Code Mode sandbox

Status: accepted (D-011), 2026-12-24

## Context
Code Mode lets an agent write a short program against a typed SDK, so many steps cost one call. It is a server design pattern, not a protocol feature. The program may be influenced by hostile text, so it must not gain any power the tools did not intend.

## Decision
**Protocol.** MCP 2026-07-28 over stdio, through `rmcp` 3.17, which also serves earlier revisions. No HTTP, tasks, sampling or roots.

**Three tools**

| Tool | Effect |
|---|---|
| `search` | Finds components, recipes and SDK functions. Read-only |
| `execute` | Runs a JavaScript program against the `anui` SDK. Can read, verify and create plans. Cannot change files the user owns |
| `apply` | Applies one plan by digest. Marked destructive so clients can ask the user |

Verification output goes to `.anui/runs/`. Verification builds and starts the user's project, so `execute` allows it only when `anui.json` enables it.

**Runner.** A hidden mode of the `anui` binary, started per call as a child process:
- QuickJS through `rquickjs` 0.15, without its OS or standard library modules.
- One JSON message channel to the parent. Every call is validated in the parent.
- Defaults: 5 s of script time, excluding host calls; 64 MiB; 256 KiB stack; 100 host calls; 64 KiB of output, truncated with a notice.
- Empty environment, no inherited files. Landlock and seccomp on Linux.
- Cancel and timeout kill the process group. Each call is logged locally.

**Parity.** Both the CLI and the SDK call the same `anui-core` functions, and tests compare their results.

## Evidence
The spike stopped an endless loop, a memory bomb, deep recursion and a slow regular expression, and found no host globals. The human's ExileForge project uses this same runner structure.

Since S10, tests cover the real runner on Linux: nine runaway programs are stopped and the server keeps working; a process with the runner's restrictions cannot read, list, write, connect, start a process or start a thread; plans change no file; and the CLI and programs return equal results on three targets.

Differences from the plan: seccomp uses a list of 19 allowed system calls instead of a list of forbidden ones. A cancelled program stops at once, but a build or scenario it has already started runs to its own time limit.

## Alternatives
- **In-process QuickJS.** Simpler, but QuickJS is C code; a memory bug would hit the process holding workspace access.
- **`boa_engine`.** Pure Rust, but younger. A fallback if the C dependency becomes a problem.
- **Wasmtime with QuickJS inside.** Stronger and portable isolation at a much larger dependency cost. The upgrade path if untrusted third parties ever submit programs.
- **Deno or Node with permission flags.** Another runtime to install, with a wider surface.
- **Many small tools.** Every definition costs context in every session.

A set of conventional MCP tools is **not** planned. The specifications ask for one if client support differs, but these are ordinary tools that need no special support, and the CLI covers clients without MCP.

## Reopen if
The benchmark shows agents failing at `execute`, or a sandbox escape is found.
