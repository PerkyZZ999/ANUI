//! `anui`: parses input, calls one core function, prints the result.

mod commands;
mod execute;
mod mcp;
mod runner;
mod sdk;

use anui_core::contract::SCHEMA_VERSION;
use anui_core::{Diagnostic, Envelope, Status};
use clap::{Args, Parser, Subcommand};
use serde_json::Value;
use std::path::PathBuf;
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "anui", version, about = "Agent-native UI infrastructure. Built for agents. Reviewed by humans.")]
#[command(
    after_help = "Exit codes: 0 pass, 1 checks failed, 2 wrong usage, 3 could not run, 4 incomplete or unsupported."
)]
struct Cli {
    #[command(flatten)]
    global: Global,
    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct Global {
    /// Print one JSON envelope on stdout; logs stay on stderr.
    #[arg(long, global = true)]
    json: bool,
    /// Project folder that contains anui.json.
    #[arg(long, global = true, default_value = ".")]
    workspace: PathBuf,
}

#[derive(Subcommand)]
pub enum Command {
    /// Create anui.json in an existing project.
    Init(commands::InitArgs),
    /// Find components by what they are for. Works offline.
    Search(commands::SearchArgs),
    /// Read about components within a byte budget.
    Context(commands::ContextArgs),
    /// Plan the installation of components. Nothing changes until `apply`.
    Add(commands::AddArgs),
    /// Plan moving every installed component to the registry's version.
    Update(commands::UpdateArgs),
    /// Plan native source for a view from one specification.
    Compose(commands::ComposeArgs),
    /// Apply a plan by its digest.
    Apply(commands::ApplyArgs),
    /// Show local edits to installed files.
    Diff,
    /// Reverse the last applied plan.
    Undo,
    /// Check that the tools for each target are installed and work.
    Doctor(commands::DoctorArgs),
    /// Play a scenario against the project and store images, trees and results.
    Run(commands::RunArgs),
    /// Check the design tokens, or copy them into the project. `update` rebuilds the theme file.
    Theme(commands::ThemeArgs),
    /// Play scenarios, then look for faults in layout, contrast, names, focus and token use.
    Validate(commands::ValidateArgs),
    /// Pack evidence for a person, and record or read their decision.
    #[command(subcommand)]
    Review(commands::ReviewCommand),
    /// Serve agents over the Model Context Protocol on stdin and stdout.
    Mcp,
    /// Write the JSON Schemas and the registry index, or check that they are current.
    Schema(commands::SchemaArgs),
}

impl Command {
    fn name(&self) -> &'static str {
        match self {
            Command::Init(_) => "init",
            Command::Search(_) => "search",
            Command::Context(_) => "context",
            Command::Add(_) => "add",
            Command::Update(_) => "update",
            Command::Compose(_) => "compose",
            Command::Apply(_) => "apply",
            Command::Diff => "diff",
            Command::Undo => "undo",
            Command::Doctor(_) => "doctor",
            Command::Run(_) => "run",
            Command::Schema(_) => "schema",
            Command::Validate(_) => "validate",
            Command::Review(_) => "review",
            Command::Theme(_) => "theme",
            Command::Mcp => "mcp",
        }
    }
}

/// What a command returns before it is wrapped in an envelope.
pub struct Outcome {
    pub status: Status,
    pub result: Value,
    pub diagnostics: Vec<Diagnostic>,
    pub artifacts: Vec<String>,
    /// Text for people, printed without `--json`.
    pub text: String,
}

impl Outcome {
    pub fn new(status: Status, result: impl serde::Serialize, text: String) -> Self {
        let result = serde_json::to_value(result).expect("results serialize");
        Outcome { status, result, diagnostics: vec![], artifacts: vec![], text }
    }

    pub fn envelope(self, command: &str) -> Envelope {
        Envelope {
            schema_version: SCHEMA_VERSION,
            request_id: request_id(),
            command: command.into(),
            status: self.status,
            result: self.result,
            diagnostics: self.diagnostics,
            artifacts: self.artifacts,
        }
    }
}

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some(runner::ARGUMENT) {
        return runner::main();
    }
    let cli = Cli::parse();
    let name = cli.command.name();
    let serves = matches!(cli.command, Command::Mcp);
    let outcome = commands::dispatch(cli.command, &cli.global.workspace).unwrap_or_else(Outcome::from_error);
    let code = outcome.status.exit_code();
    if serves && outcome.status == Status::Pass {
        // Stdout belongs to the protocol.
        return ExitCode::SUCCESS;
    }
    if cli.global.json {
        println!("{}", serde_json::to_string(&outcome.envelope(name)).expect("envelopes serialize"));
    } else {
        if !outcome.text.is_empty() {
            println!("{}", outcome.text.trim_end());
        }
        for d in &outcome.diagnostics {
            let subject = d.subject.as_deref().map(|s| format!(" [{s}]")).unwrap_or_default();
            eprintln!("{}{subject}: {}", d.code, d.message);
            if let Some(fix) = &d.remediation {
                eprintln!("  fix: {fix}");
            }
        }
        println!("{name}: {}", outcome.status);
    }
    ExitCode::from(code)
}

/// Unique enough to match a result with its log line on one machine.
fn request_id() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    format!("{:x}-{:x}", nanos, std::process::id())
}
