//! Machine contract shared by every command: envelope, statuses, scenarios and trees.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const SCHEMA_VERSION: u32 = 1;

/// Outcome of a check. Only `Pass` counts as passing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    // Ordered by severity, so the maximum of a set is its summary.
    Pass,
    Unsupported,
    NotRun,
    Fail,
    Error,
}

impl Status {
    /// Summary of many checks. No checks at all is `NotRun`, never `Pass`.
    pub fn combine(all: impl IntoIterator<Item = Status>) -> Status {
        all.into_iter().max().unwrap_or(Status::NotRun)
    }

    /// Process exit code. Code 2 is reserved for command line usage errors.
    pub fn exit_code(self) -> u8 {
        match self {
            Status::Pass => 0,
            Status::Fail => 1,
            Status::Error => 3,
            Status::Unsupported | Status::NotRun => 4,
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Status::Pass => "pass",
            Status::Unsupported => "unsupported",
            Status::NotRun => "not_run",
            Status::Fail => "fail",
            Status::Error => "error",
        })
    }
}

/// A problem with enough detail to act on.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Diagnostic {
    /// Stable machine code, for example `project.missing`.
    pub code: String,
    pub message: String,
    /// File, token path or element the problem is about.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subject: Option<String>,
    /// What to do next.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remediation: Option<String>,
}

impl Diagnostic {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.into(), message: message.into(), subject: None, remediation: None }
    }
    pub fn subject(mut self, subject: impl Into<String>) -> Self {
        self.subject = Some(subject.into());
        self
    }
    pub fn fix(mut self, remediation: impl Into<String>) -> Self {
        self.remediation = Some(remediation.into());
        self
    }
}

/// An operation that could not be carried out. The boxed list is never empty.
#[derive(Clone, Debug)]
pub struct Error(pub Vec<Diagnostic>);

pub type Result<T> = std::result::Result<T, Error>;

impl From<Diagnostic> for Error {
    fn from(d: Diagnostic) -> Self {
        Error(vec![d])
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, d) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str("; ")?;
            }
            write!(f, "{}: {}", d.code, d.message)?;
        }
        Ok(())
    }
}

impl std::error::Error for Error {}

/// Attach a code and a subject to an I/O or parse failure.
pub trait Context<T> {
    fn context(self, code: &str, subject: impl fmt::Display) -> Result<T>;
}

impl<T, E: fmt::Display> Context<T> for std::result::Result<T, E> {
    fn context(self, code: &str, subject: impl fmt::Display) -> Result<T> {
        self.map_err(|e| Diagnostic::new(code, e.to_string()).subject(subject.to_string()).into())
    }
}

/// The only thing a command writes to stdout with `--json`.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Envelope {
    pub schema_version: u32,
    pub request_id: String,
    pub command: String,
    pub status: Status,
    #[serde(default)]
    pub result: Value,
    #[serde(default)]
    pub diagnostics: Vec<Diagnostic>,
    /// Paths of files the command produced.
    #[serde(default)]
    pub artifacts: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    React,
    Qml,
    Rune,
}

impl Target {
    pub const ALL: [Target; 3] = [Target::React, Target::Qml, Target::Rune];
    pub fn name(self) -> &'static str {
        match self {
            Target::React => "react",
            Target::Qml => "qml",
            Target::Rune => "rune",
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl std::str::FromStr for Target {
    type Err = String;
    fn from_str(s: &str) -> std::result::Result<Self, String> {
        Target::ALL.into_iter().find(|t| t.name() == s).ok_or(format!("unknown target `{s}`; use react, qml or rune"))
    }
}

/// A scripted session: what to open, what to do, what must be true.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Scenario {
    pub schema_version: u32,
    pub id: String,
    /// What an application with several fixtures should show. Omit it for an ordinary application.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fixture: Option<String>,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub viewport: Viewport,
    pub steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn name(self) -> &'static str {
        match self {
            ThemeMode::Dark => "dark",
            ThemeMode::Light => "light",
        }
    }
}

/// Logical pixels. Scale is always 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Viewport {
    pub width: u32,
    pub height: u32,
}

impl Default for Viewport {
    fn default() -> Self {
        Self { width: 640, height: 400 }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Step {
    /// Press and release the pointer on an element, by ID.
    Click(String),
    /// Press one key: a name from [`KEYS`] or a single printable character.
    Key(String),
    /// Send text to the focused element.
    Type(String),
    /// Let time pass, in milliseconds.
    Wait(u32),
    /// Save an image and a tree under this name.
    Snapshot(String),
    /// Compare one element with what it should be.
    Expect(Expect),
}

pub const KEYS: [&str; 12] = [
    "Tab",
    "Shift+Tab",
    "Enter",
    "Space",
    "Escape",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Home",
    "End",
    "Backspace",
];

/// Every given field must match. An absent field is not checked.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Expect {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exists: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focused: Option<bool>,
    /// `#rrggbbaa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// `#rrggbbaa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    /// State names mapped to whether they must be present.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub states: BTreeMap<String, bool>,
}

/// One element, in the same terms on every target. Bounds are `[x, y, width, height]` in
/// logical pixels from the top left corner of the window.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Node {
    pub id: String,
    /// ARIA role name, or `none` when the element has no semantics.
    pub role: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Text this element paints itself, without its children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub bounds: [f64; 4],
    /// Area covered by the element's own painted text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ink: Option<[f64; 4]>,
    /// `checked`, `disabled`, `expanded`, `selected`, `invalid`, `readonly`, `modal`.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub states: BTreeSet<String>,
    pub visible: bool,
    pub focusable: bool,
    pub focused: bool,
    /// The element hides what its children paint outside its bounds.
    #[serde(default)]
    pub clips: bool,
    /// The element scrolls up and down, so children above or below its bounds can be reached.
    #[serde(default)]
    pub scrolls: bool,
    /// Bounds of the closest scrolling area around the element, if that area is inside the parent
    /// and has no ID of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scroll_area: Option<[f64; 4]>,
    /// The element's text was shortened with an ellipsis or cut.
    #[serde(default)]
    pub truncated: bool,
    /// Text color as `#rrggbbaa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// Fill color as `#rrggbbaa`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
    /// Target data with no shared meaning, passed through unchanged.
    #[serde(default, skip_serializing_if = "Value::is_null")]
    pub native: Value,
}

/// Stands for the ID of an open modal dialog that has none, so that a tree always shows it.
pub const NAMELESS_DIALOG: &str = "(dialog without an ID)";

impl Node {
    /// This node and all descendants, parents first.
    pub fn walk(&self) -> impl Iterator<Item = &Node> {
        let mut stack = vec![self];
        std::iter::from_fn(move || {
            let n = stack.pop()?;
            stack.extend(n.children.iter().rev());
            Some(n)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Tree {
    pub schema_version: u32,
    pub target: Target,
    pub viewport: Viewport,
    pub roots: Vec<Node>,
}

impl Tree {
    pub fn walk(&self) -> impl Iterator<Item = &Node> {
        self.roots.iter().flat_map(Node::walk)
    }
    pub fn find(&self, id: &str) -> Option<&Node> {
        self.walk().find(|n| n.id == id)
    }
    /// IDs must be present and unique, or findings would point at the wrong element.
    pub fn check_ids(&self) -> Result<()> {
        let mut seen = BTreeSet::new();
        let bad: Vec<_> = self
            .walk()
            .filter(|n| n.id.is_empty() || !seen.insert(n.id.as_str()))
            .map(|n| {
                Diagnostic::new("tree.duplicate_id", format!("element ID `{}` is empty or used twice", n.id))
                    .subject(n.id.clone())
                    .fix("give each element a unique stable ID")
            })
            .collect();
        if bad.is_empty() { Ok(()) } else { Err(Error(bad)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pass_combines_to_pass() {
        for s in [Status::Unsupported, Status::NotRun, Status::Fail, Status::Error] {
            let all = Status::combine([Status::Pass, s, Status::Pass]);
            assert_eq!(all, s);
            assert_ne!(all.exit_code(), 0);
        }
        assert_eq!(Status::combine([]), Status::NotRun);
        assert_eq!(Status::combine([Status::Pass, Status::Pass]), Status::Pass);
        assert_eq!(Status::combine([Status::Unsupported, Status::Fail]), Status::Fail);
    }

    #[test]
    fn duplicate_ids_are_rejected_at_any_depth() {
        let leaf = |id: &str| Node { id: id.into(), role: "button".into(), ..Default::default() };
        let mut root = leaf("root");
        root.children = vec![leaf("a"), Node { children: vec![leaf("save")], ..leaf("b") }];
        let mut tree =
            Tree { schema_version: 1, target: Target::Qml, viewport: Viewport::default(), roots: vec![root] };
        assert!(tree.check_ids().is_ok());
        tree.roots.push(leaf("save"));
        assert_eq!(tree.check_ids().unwrap_err().0[0].subject.as_deref(), Some("save"));
    }

    #[test]
    fn unknown_scenario_fields_are_errors() {
        let bad = r#"{"schemaVersion":1,"id":"x","fixture":"x","steps":[{"expect":{"id":"a","txt":"typo"}}]}"#;
        assert!(serde_json::from_str::<Scenario>(bad).is_err());
    }
}
