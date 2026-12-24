//! The functions a Code Mode program can call. Each one builds the same command the CLI parses, so
//! both give the same results. TypeScript declarations come from the same Rust types.

use crate::commands::{self, *};
use crate::{Command, Outcome};
use anui_core::contract::Context;
use anui_core::install::{Plan, txn};
use anui_core::project::Project;
use anui_core::{Diagnostic, Error, Result, Status, discover, review, validate};
use schemars::{JsonSchema, SchemaGenerator};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::fmt::Write;
use std::path::Path;
use std::sync::LazyLock;

pub struct Function {
    pub name: &'static str,
    pub doc: &'static str,
    /// Object schema of the only argument.
    args: Value,
    result: Value,
    /// Builds and starts the project's own code.
    runs_project: bool,
    command: Box<dyn Fn(Value) -> serde_json::Result<Command> + Send + Sync>,
}

struct Sdk {
    functions: Vec<Function>,
    /// Named types that arguments and results refer to.
    types: Map<String, Value>,
}

static SDK: LazyLock<Sdk> = LazyLock::new(|| {
    let mut types = SchemaGenerator::default();
    let functions = vec![
        function::<SearchArgs, SearchResult>(
            &mut types,
            "search",
            "Find components by what they are for.",
            Command::Search,
        ),
        function::<ContextArgs, discover::ContextPack>(
            &mut types,
            "context",
            "Read about components within a byte budget. `text` holds the answer.",
            Command::Context,
        ),
        function::<AddArgs, Plan>(
            &mut types,
            "add",
            "Plan the installation of components. Changes nothing; `digest` goes to the `apply` tool.",
            Command::Add,
        ),
        function::<UpdateArgs, Plan>(
            &mut types,
            "update",
            "Plan moving everything installed to the registry's version.",
            Command::Update,
        ),
        function::<ComposeArgs, Plan>(
            &mut types,
            "compose",
            "Plan native source for a view from a *.ui.json file or a recipe such as `settings`.",
            Command::Compose,
        ),
        function::<Nothing, DiffResult>(&mut types, "diff", "Show local edits to installed files.", |_| Command::Diff),
        function::<Nothing, ThemeResult>(&mut types, "theme", "Check the design tokens and their contrast.", |_| {
            Command::Theme(ThemeArgs::default())
        }),
        function::<DoctorArgs, DoctorResult>(
            &mut types,
            "doctor",
            "Check that the tools for each target work.",
            Command::Doctor,
        ),
        Function {
            runs_project: true,
            ..function::<RunArgs, RunResult>(
                &mut types,
                "run",
                "Play scenario files and return every step, image and tree.",
                Command::Run,
            )
        },
        Function {
            runs_project: true,
            ..function::<ValidateArgs, validate::Validation>(
                &mut types,
                "validate",
                "Play scenario files, then look for faults in layout, contrast, names, focus and token use.",
                Command::Validate,
            )
        },
        Function {
            runs_project: true,
            ..function::<ReviewArgs, ReviewResult>(
                &mut types,
                "reviewCreate",
                "Validate and pack one page of evidence for a person.",
                |a| Command::Review(ReviewCommand::Create(a)),
            )
        },
        function::<Nothing, review::ReviewStatus>(
            &mut types,
            "reviewStatus",
            "Read the person's decision and change requests.",
            |_| Command::Review(ReviewCommand::Status),
        ),
    ];
    Sdk { functions, types: types.take_definitions(true) }
});

fn function<A: DeserializeOwned + JsonSchema + 'static, R: JsonSchema>(
    types: &mut SchemaGenerator,
    name: &'static str,
    doc: &'static str,
    command: fn(A) -> Command,
) -> Function {
    // Arguments are written out in place; results refer to named types.
    let args = SchemaGenerator::default().into_root_schema_for::<A>().to_value();
    if let Some(defs) = args.get("$defs").and_then(Value::as_object) {
        types.definitions_mut().extend(defs.clone());
    }
    let result = types.subschema_for::<R>().to_value();
    let command = Box::new(move |v| serde_json::from_value(v).map(command));
    Function { name, doc, args, result, runs_project: false, command }
}

pub fn functions() -> &'static [Function] {
    &SDK.functions
}

/// Run one call from a program. Everything about it is untrusted.
pub fn call(name: &str, args: &str, workspace: &Path) -> Result<Outcome> {
    let f = functions()
        .iter()
        .find(|f| f.name == name)
        .ok_or_else(|| Diagnostic::new("sdk.unknown", "no such function").subject(name))?;
    let args: Value = serde_json::from_str(args).context("sdk.arguments", name)?;
    let Some(given) = args.as_object() else {
        return Err(Diagnostic::new("sdk.arguments", "pass one object").subject(name).fix(f.signature()).into());
    };
    let known = f.args.get("properties").and_then(Value::as_object);
    let unknown: Vec<_> = given
        .keys()
        .filter(|k| !known.is_some_and(|p| p.contains_key(*k)))
        .map(|k| Diagnostic::new("sdk.arguments", format!("no argument `{k}`")).subject(name).fix(f.signature()))
        .collect();
    if !unknown.is_empty() {
        return Err(Error(unknown));
    }
    // The CLI may read any file a person names. A program stays inside the project.
    for path in given.get("scenarios").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str) {
        txn::resolve(workspace, path)?;
    }
    if f.runs_project && !Project::open(workspace)?.config.mcp.verify {
        return Err(Diagnostic::new(
            "mcp.verify_disabled",
            "this builds and starts the project's own code, which is not allowed yet",
        )
        .subject(name)
        .fix("ask the person to put \"mcp\": { \"verify\": true } into anui.json, or use the command line")
        .into());
    }
    let command = (f.command)(args)
        .map_err(|e| Diagnostic::new("sdk.arguments", e.to_string()).subject(name).fix(f.signature()))?;
    commands::dispatch(command, workspace)
}

impl Function {
    /// `anui.search({ query?: string, limit?: number })`
    pub fn signature(&self) -> String {
        // Named types mean nothing here, and those of arguments are short lists of words.
        let named = self.args.get("$defs").and_then(Value::as_object).into_iter().flatten();
        let args = named.fold(ts(&self.args, false), |s, (name, def)| {
            let word = if s.contains(&format!("{name}[]")) { format!("({})", ts(def, false)) } else { ts(def, false) };
            s.replace(name.as_str(), &word)
        });
        format!("anui.{}({})", self.name, if args == "{}" { "" } else { &args })
    }

    fn declaration(&self) -> String {
        let optional = self.args.get("required").is_none_or(|r| r.as_array().is_none_or(Vec::is_empty));
        let args = match ts(&self.args, false).as_str() {
            "{}" => String::new(),
            a => format!("args{}: {a}", if optional { "?" } else { "" }),
        };
        format!("{}({args}): Envelope<{}>", self.name, ts(&self.result, false))
    }

    /// Declarations of every type this function mentions, directly or not.
    pub fn types(&self) -> String {
        let mut names = BTreeSet::new();
        let mut todo = vec![&self.args, &self.result];
        while let Some(v) = todo.pop() {
            match v {
                Value::Object(o) => {
                    if let Some(name) = o.get("$ref").and_then(Value::as_str).map(last)
                        && names.insert(name.to_string())
                    {
                        todo.extend(SDK.types.get(name));
                    }
                    // The definitions themselves are only used through references.
                    todo.extend(o.iter().filter(|(k, _)| *k != "$defs").map(|(_, v)| v));
                }
                Value::Array(a) => todo.extend(a),
                _ => {}
            }
        }
        names.iter().map(|n| format!("type {n} = {}\n", ts(&SDK.types[n], false))).collect()
    }
}

/// One line per function, short enough to be part of a tool's description.
pub fn reference() -> String {
    functions().iter().fold(String::new(), |s, f| s + &format!("{}\n  {}\n", f.signature(), f.doc))
}

const ENVELOPE: &str = "/** Every function returns this. Only `pass` means that everything was checked and is right. */
export type Envelope<T> = {
  status: 'pass' | 'unsupported' | 'not_run' | 'fail' | 'error'
  /** `null` when `status` is `error`. */
  result: T
  diagnostics: { code: string; message: string; subject?: string; remediation?: string }[]
  /** Files that were written, relative to the project. */
  artifacts: string[]
}
";

/// The complete declaration file.
pub fn declarations() -> String {
    let mut out = format!("// Generated by `anui schema` from the Rust types. Do not edit.\n\n{ENVELOPE}\n");
    for (name, schema) in &SDK.types {
        let _ = writeln!(out, "{}export type {name} = {}\n", comment(schema, 0), ts(schema, true));
    }
    out += "/** Available in programs that run through the MCP tool `execute`. */\nexport interface Anui {\n";
    for f in functions() {
        let _ = writeln!(out, "  /** {} */\n  {}", f.doc, f.declaration());
    }
    out + "}\n\ndeclare global {\n  const anui: Anui\n}\n"
}

fn last(reference: &str) -> &str {
    reference.rsplit('/').next().unwrap_or(reference)
}

fn comment(schema: &Value, indent: usize) -> String {
    let Some(text) = schema.get("description").and_then(Value::as_str) else { return String::new() };
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ").replace("*/", "* /");
    format!("{}/** {text} */\n", " ".repeat(indent))
}

/// A JSON Schema as a TypeScript type. `docs` spreads objects over lines with comments.
fn ts(schema: &Value, docs: bool) -> String {
    let Some(o) = schema.as_object() else { return "unknown".into() };
    let union = |list: Vec<String>| {
        let mut seen = BTreeSet::new();
        list.into_iter().filter(|t| seen.insert(t.clone())).collect::<Vec<_>>().join(" | ")
    };
    if let Some(r) = o.get("$ref").and_then(Value::as_str) {
        return last(r).into();
    }
    if let Some(c) = o.get("const") {
        return c.to_string();
    }
    if let Some(e) = o.get("enum").and_then(Value::as_array) {
        return union(e.iter().map(Value::to_string).collect());
    }
    if let Some(any) = ["oneOf", "anyOf"].iter().find_map(|k| o.get(*k)?.as_array()) {
        return union(any.iter().map(|s| ts(s, false)).collect());
    }
    let kinds: Vec<&str> = match o.get("type") {
        Some(Value::String(s)) => vec![s],
        Some(Value::Array(a)) => a.iter().filter_map(Value::as_str).collect(),
        _ => return "unknown".into(),
    };
    union(
        kinds
            .into_iter()
            .map(|k| match k {
                "string" => "string".into(),
                "integer" | "number" => "number".into(),
                "boolean" => "boolean".into(),
                "null" => "null".into(),
                "array" => {
                    let item = o.get("items").map_or("unknown".into(), |i| ts(i, false));
                    if item.contains(" | ") { format!("({item})[]") } else { format!("{item}[]") }
                }
                _ => object(o, docs),
            })
            .collect(),
    )
}

fn object(o: &Map<String, Value>, docs: bool) -> String {
    let Some(props) = o.get("properties").and_then(Value::as_object) else {
        return match o.get("additionalProperties") {
            Some(v) if v.is_object() => format!("Record<string, {}>", ts(v, false)),
            Some(Value::Bool(false)) => "{}".into(),
            _ => {
                if o.contains_key("title") && !o.contains_key("additionalProperties") {
                    "{}".into()
                } else {
                    "Record<string, unknown>".into()
                }
            }
        };
    };
    let required: BTreeSet<&str> =
        o.get("required").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect();
    let field = |(k, v): (&String, &Value)| {
        format!("{k}{}: {}", if required.contains(k.as_str()) { "" } else { "?" }, ts(v, false))
    };
    if props.is_empty() {
        return "{}".into();
    }
    if docs {
        let lines: String = props.iter().map(|p| format!("{}  {}\n", comment(p.1, 2), field(p))).collect();
        return format!("{{\n{lines}}}");
    }
    format!("{{ {} }}", props.iter().map(field).collect::<Vec<_>>().join(", "))
}

impl Outcome {
    pub fn from_error(Error(diagnostics): Error) -> Self {
        Outcome { status: Status::Error, result: Value::Null, diagnostics, artifacts: vec![], text: String::new() }
    }
}
