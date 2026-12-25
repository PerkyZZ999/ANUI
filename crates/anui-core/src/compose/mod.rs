//! One specification to idiomatic source on each target. One way only: the generated view can be
//! generated again, and the person's handlers live in a separate file that is never touched.

mod qml;
mod react;
mod rune;

use crate::contract::*;
use crate::project::{check_slug, check_version};
use crate::registry::{Manifest, PropType, Registry, Support};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

/// Contents of a `*.ui.json` file.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Spec {
    pub schema_version: u32,
    /// Names the generated files, for example `settings`.
    pub id: String,
    /// Window title.
    pub title: String,
    /// Values the interface reads and changes, with their first value.
    #[serde(default)]
    pub state: BTreeMap<String, StateValue>,
    /// Functions the person writes. The view calls them by name.
    #[serde(default)]
    pub handlers: Vec<String>,
    /// State value that chooses `dark` or `light`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// State value that chooses `comfortable` or `compact`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub density: Option<String>,
    pub root: Node,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum StateValue {
    Boolean(bool),
    String(String),
}

/// Either a `component` or a `layout`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Node {
    /// Stable ID. It becomes the element's ID on every target.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub component: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<Layout>,
    /// Literal values, or `{ "state": "<name>" }` to read and update a state value.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub props: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub on: BTreeMap<String, Vec<Action>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Node>,
    /// Content of named slots other than the main one.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub slots: BTreeMap<String, Vec<Node>>,
    /// Inside `pages`: the state value that shows this child.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    /// Width in logical pixels. The item gets narrower when there is no room for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub width: Option<u32>,
    /// Take the free space.
    #[serde(default)]
    pub grow: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Layout {
    pub kind: LayoutKind,
    #[serde(default)]
    pub gap: Space,
    #[serde(default)]
    pub padding: Space,
    /// Push the children to both ends.
    #[serde(default)]
    pub between: bool,
    /// Center the children across the direction.
    #[serde(default)]
    pub center: bool,
    /// For `pages`: the state value that chooses the child.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum LayoutKind {
    Row,
    Column,
    /// Shows the one child whose `page` equals a state value.
    Pages,
}

/// Spacing tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Space {
    #[default]
    None,
    Xs,
    Sm,
    Md,
    Lg,
    Xl,
}

impl Space {
    fn name(self) -> Option<&'static str> {
        Some(match self {
            Space::None => return None,
            Space::Xs => "xs",
            Space::Sm => "sm",
            Space::Md => "md",
            Space::Lg => "lg",
            Space::Xl => "xl",
        })
    }
}

/// What an event does, in order. There are no expressions.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub enum Action {
    /// Give a state value a fixed new value.
    Set { state: String, to: StateValue },
    /// Call one of the person's handlers. It sees what the steps before it have set.
    Call(String),
}

/// A prop after checking.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Bound<'a> {
    Literal(&'a Value),
    State(&'a str),
}

impl Node {
    fn prop(&self, name: &str) -> Option<Bound<'_>> {
        self.props.get(name).map(|v| state_ref(v).map_or(Bound::Literal(v), Bound::State))
    }
    fn text(&self, name: &str) -> Option<&str> {
        self.props.get(name).and_then(Value::as_str)
    }
    fn component(&self) -> &str {
        self.component.as_deref().unwrap_or_default()
    }
    fn walk<'a>(&'a self, out: &mut Vec<&'a Node>) {
        out.push(self);
        self.children.iter().chain(self.slots.values().flatten()).for_each(|c| c.walk(out));
    }
}

fn state_ref(v: &Value) -> Option<&str> {
    let o = v.as_object().filter(|o| o.len() == 1)?;
    o.get("state")?.as_str()
}

impl Spec {
    pub fn parse(text: &str, at: &str) -> Result<Spec> {
        let spec: Spec = serde_json::from_str(text).context("compose.invalid", at)?;
        check_version(spec.schema_version, at)?;
        Ok(spec)
    }

    fn nodes(&self) -> Vec<&Node> {
        let mut out = vec![];
        self.root.walk(&mut out);
        out
    }

    /// Components the generated source imports.
    pub fn components(&self) -> BTreeSet<String> {
        self.nodes().into_iter().filter_map(|n| n.component.clone()).collect()
    }

    /// A sidebar whose `compact` follows the width of the window.
    fn adapts(&self) -> bool {
        self.nodes().iter().any(|n| follows_width(n))
    }

    /// The node bound to a state value through this component and prop.
    fn bound_to(&self, state: &str, component: &str, prop: &str) -> Option<&Node> {
        self.nodes().into_iter().find(|n| n.component() == component && n.prop(prop) == Some(Bound::State(state)))
    }
}

fn follows_width(n: &Node) -> bool {
    n.component() == "sidebar" && !n.props.contains_key("compact")
}

/// Components each generator can write. The registry may have more.
const KNOWN: [&str; 12] = [
    "button",
    "icon-button",
    "label",
    "checkbox",
    "switch",
    "text-input",
    "select",
    "separator",
    "card",
    "sidebar",
    "dialog",
    "toast",
];

/// Below this window width a sidebar shows only its icons, unless the specification sets `compact`.
const NARROW: u32 = 640;

/// Everything wrong with a specification for one target. Nothing is approximated.
pub fn check(spec: &Spec, registry: &Registry, target: Target) -> Result<()> {
    let mut bad = vec![];
    let mut fail = |code: &str, at: &str, message: String| bad.push(Diagnostic::new(code, message).subject(at));
    let mut names: Vec<&String> = spec.state.keys().chain(&spec.handlers).collect();
    if let Err(e) = check_slug(&spec.id) {
        fail("compose.invalid", "id", e.0[0].message.clone());
    }
    names.sort();
    for pair in names.windows(2).filter(|p| p[0] == p[1]) {
        fail("compose.invalid", pair[0], "used for both a state value and a handler, or twice".into());
    }
    for n in names {
        let ok = n.starts_with(|c: char| c.is_ascii_lowercase()) && n.chars().all(|c| c.is_ascii_alphanumeric());
        if !ok || RESERVED.contains(&n.as_str()) {
            fail(
                "compose.invalid",
                n,
                "names of state values and handlers are camelCase words, and not reserved".into(),
            );
        }
    }
    for (what, name) in [("theme", &spec.theme), ("density", &spec.density)] {
        if name.as_ref().is_some_and(|n| !matches!(spec.state.get(n), Some(StateValue::String(_)))) {
            fail("compose.state", what, "must name a text state value".into());
        }
    }

    let nodes = spec.nodes();
    let mut ids = BTreeSet::new();
    for n in &nodes {
        let at = n.id.as_str();
        if check_slug(at).is_err() || !ids.insert(at) {
            fail("compose.invalid", at, "every node needs a unique ID of lowercase letters, digits and hyphens".into());
        }
        for a in n.on.values().flatten() {
            match a {
                Action::Set { state, to } => match spec.state.get(state) {
                    None => fail("compose.state", at, format!("no state value `{state}`")),
                    Some(v) if std::mem::discriminant(v) != std::mem::discriminant(to) => {
                        fail("compose.state", at, format!("`{state}` cannot be set to a value of another type"));
                    }
                    _ => {}
                },
                Action::Call(h) if !spec.handlers.contains(h) => {
                    fail("compose.handler", at, format!("no handler `{h}`; add it to `handlers`"))
                }
                Action::Call(_) => {}
            }
        }
        match (&n.component, &n.layout) {
            (Some(id), None) => {
                if !KNOWN.contains(&id.as_str()) {
                    fail(
                        "compose.unsupported",
                        at,
                        format!("`{id}` cannot be composed; use one of {}", KNOWN.join(", ")),
                    );
                    continue;
                }
                check_component(spec, n, &registry.manifest(id)?, target, &mut fail);
            }
            (None, Some(l)) => {
                if !n.props.is_empty() || !n.on.is_empty() || !n.slots.is_empty() {
                    fail("compose.invalid", at, "a layout has only children".into());
                }
                let pages = l.kind == LayoutKind::Pages;
                if pages != l.state.as_ref().is_some_and(|s| matches!(spec.state.get(s), Some(StateValue::String(_)))) {
                    fail("compose.state", at, "`pages`, and only `pages`, names a text state value".into());
                }
                for c in &n.children {
                    if pages != c.page.is_some() {
                        fail(
                            "compose.invalid",
                            &c.id,
                            "`page` belongs to every child of `pages`, and nowhere else".into(),
                        );
                    }
                }
            }
            _ => fail("compose.invalid", at, "a node is either a component or a layout".into()),
        }
    }
    // These keep more than the text on some targets, so nothing else can share the value.
    for (component, prop) in [("text-input", "value"), ("toast", "message")] {
        for n in nodes.iter().filter(|n| n.component() == component) {
            let Some(Bound::State(s)) = n.prop(prop) else { continue };
            let uses = nodes.iter().flat_map(|n| n.props.values()).filter(|v| state_ref(v) == Some(s)).count();
            if uses > 1 || spec.theme.as_deref() == Some(s) || spec.density.as_deref() == Some(s) {
                fail(
                    "compose.state",
                    &n.id,
                    format!("`{s}` belongs to this {component} alone; use another state value elsewhere"),
                );
            }
        }
    }
    // A label points at a control in the same view.
    for n in nodes.iter().filter(|n| n.component() == "label") {
        let control = n.text("for").and_then(|id| nodes.iter().find(|c| c.id == id));
        if !control.is_some_and(|c| ["text-input", "select", "switch", "checkbox"].contains(&c.component())) {
            fail("compose.invalid", &n.id, "`for` must be the ID of a form control in this specification".into());
        }
    }
    if bad.is_empty() { Ok(()) } else { Err(Error(bad)) }
}

/// Words with a meaning in at least one target language or in the generated files.
const RESERVED: [&str; 24] = [
    "state", "update", "handlers", "view", "root", "parent", "data", "children", "visible", "width", "height", "color",
    "enabled", "focus", "type", "match", "loop", "move", "ref", "self", "use", "mod", "delete", "default",
];

fn check_component(spec: &Spec, n: &Node, m: &Manifest, target: Target, fail: &mut dyn FnMut(&str, &str, String)) {
    let at = n.id.as_str();
    let entry = &m.targets[&target];
    if entry.status == Support::Unsupported {
        return fail("compose.unsupported", at, format!("`{}` does not support {target}", m.id));
    }
    for p in m.props.iter().filter(|p| p.required && !n.props.contains_key(&p.name)) {
        fail("compose.prop", at, format!("`{}` needs the prop `{}`: {}", m.id, p.name, p.description));
    }
    for (name, value) in &n.props {
        let Some(p) = m.props.iter().find(|p| p.name == *name) else {
            let known: Vec<_> = m.props.iter().map(|p| p.name.as_str()).collect();
            fail("compose.prop", at, format!("`{}` has no prop `{name}`; it has {}", m.id, known.join(", ")));
            continue;
        };
        if let Some(why) = entry.unsupported.get(name) {
            fail("compose.unsupported", at, format!("`{name}` on {target}: {why}"));
        }
        // Only these change through the component, so only these may be bound.
        let bindable = ["checked", "value", "open", "message"].contains(&name.as_str());
        let ok = match state_ref(value) {
            Some(s) => {
                bindable
                    && match spec.state.get(s) {
                        Some(StateValue::Boolean(_)) => p.kind == PropType::Boolean,
                        Some(StateValue::String(_)) => p.kind == PropType::String,
                        None => false,
                    }
            }
            None if bindable => false,
            None => match p.kind {
                PropType::String => value.is_string(),
                PropType::Boolean => value.is_boolean(),
                PropType::Number => value.as_u64().is_some_and(|n| n <= 600_000),
                PropType::Enum => p.values.iter().any(|v| value == v),
                PropType::Options => options(value)
                    .is_some_and(|o| !o.is_empty() && (m.id != "sidebar" || o.iter().all(|o| o.icon.is_some()))),
            },
        };
        if !ok {
            let want = match p.kind {
                _ if bindable => "a state reference of the same type, `{ \"state\": \"<name>\" }`".to_string(),
                PropType::Enum => p.values.join(", "),
                PropType::Options => "a list of { value, label }, with icon for a sidebar".into(),
                _ => format!("a {:?}", p.kind).to_lowercase(),
            };
            fail("compose.prop", at, format!("`{name}` must be {want}"));
        }
    }
    for event in n.on.keys() {
        if !m.events.iter().any(|e| e.name == *event) {
            fail("compose.event", at, format!("`{}` has no event `{event}`", m.id));
        } else if event != "press" {
            fail("compose.event", at, format!("`{event}` is handled by the bound state value; react to that instead"));
        }
    }
    let slot = |name: &str| m.slots.iter().any(|s| s.name == name);
    if !n.children.is_empty() && !slot("content") {
        fail("compose.slot", at, format!("`{}` takes no children", m.id));
    }
    for s in n.slots.keys().filter(|s| !slot(s) || *s == "content") {
        fail("compose.slot", at, format!("`{}` has no slot `{s}`; the main content goes into `children`", m.id));
    }
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct OptionItem {
    value: String,
    label: String,
    #[serde(default)]
    icon: Option<String>,
}

fn options(v: &Value) -> Option<Vec<OptionItem>> {
    serde_json::from_value::<Vec<OptionItem>>(v.clone()).ok().filter(|o| {
        o.iter().all(|o| check_slug(&o.value).is_ok() && o.icon.as_ref().is_none_or(|i| check_slug(i).is_ok()))
    })
}

/// Generated source.
pub struct Composition {
    /// Path inside the ANUI folder, and content. Owned by the generator.
    pub view: (String, String),
    /// Path in the project, and first content. Owned by the person.
    pub handlers: (String, String),
    /// How to show the view, for the project's main file.
    pub setup: String,
}

pub fn generate(spec: &Spec, target: Target, dir: &str) -> Composition {
    match target {
        Target::React => react::generate(spec, dir),
        Target::Qml => qml::generate(spec, dir),
        Target::Rune => rune::generate(spec, dir),
    }
}

const NOTE: &str = "Generated by `anui compose`. Change the specification, not this file.";

/// `save-button` to `saveButton`.
fn camel(id: &str) -> String {
    let mut parts = id.split('-');
    let first = parts.next().unwrap_or_default().to_string();
    parts.fold(first, |s, p| s + &p[..1].to_uppercase() + &p[1..])
}

fn pascal(id: &str) -> String {
    let c = camel(id);
    c[..1].to_uppercase() + &c[1..]
}

/// `sendUpdates` or `send-updates` to `send_updates`.
fn snake(name: &str) -> String {
    name.chars().fold(String::new(), |mut s, c| {
        match c {
            '-' => s.push('_'),
            c if c.is_ascii_uppercase() => {
                s.push('_');
                s.push(c.to_ascii_lowercase());
            }
            c => s.push(c),
        }
        s
    })
}

/// Text as a JavaScript or QML string.
fn js(s: &str) -> String {
    serde_json::to_string(s).expect("strings serialize")
}

fn indent(text: &str, by: usize) -> String {
    let pad = " ".repeat(by);
    text.lines().map(|l| if l.is_empty() { "\n".to_string() } else { format!("{pad}{l}\n") }).collect()
}

#[cfg(test)]
mod tests;
