//! RUNE source: a state struct, a view function, and calls into the person's handler module.

use super::*;
use std::fmt::Write;

pub fn generate(spec: &Spec, dir: &str) -> Composition {
    let ty = format!("{}State", pascal(&spec.id));
    let g = Gen { spec, ty: ty.clone() };
    let nodes = spec.nodes();
    let has = |c: &str| nodes.iter().any(|n| n.component() == c);
    let body = g.element(&spec.root);
    let overlays: String = nodes.iter().filter_map(|n| g.overlay(n)).collect();

    let mut fields = String::new();
    let mut defaults = String::new();
    for (k, v) in &spec.state {
        let (kind, first) = match (v, g.kind(k)) {
            (StateValue::Boolean(b), _) => ("bool", b.to_string()),
            (StateValue::String(s), Kind::Edit) => ("TextEdit", format!("TextEdit::new({s:?})")),
            (_, Kind::Toast) => ("ToastState", "ToastState::default()".into()),
            (StateValue::String(s), Kind::Plain) => ("String", format!("{s:?}.into()")),
        };
        let _ = writeln!(fields, "    pub {}: {kind},", snake(k));
        let _ = writeln!(defaults, "            {}: {first},", snake(k));
    }
    let mut consts = String::new();
    for n in &nodes {
        if n.component() == "select" {
            let _ = writeln!(fields, "    pub {}_open: SelectState,", snake(&n.id));
            let _ = writeln!(defaults, "            {}_open: SelectState::default(),", snake(&n.id));
        }
        if let Some(items) = n.props.values().find_map(options) {
            let sidebar = n.component() == "sidebar";
            let kind = if sidebar { "SidebarItem" } else { "(&str, &str)" };
            let _ = writeln!(consts, "const {}: [{kind}; {}] = [", constant(n), items.len());
            for o in &items {
                let icon = o
                    .icon
                    .as_ref()
                    .filter(|_| sidebar)
                    .map(|i| format!(", IconName::{}", pascal(i)))
                    .unwrap_or_default();
                let _ = writeln!(consts, "    ({:?}, {:?}{icon}),", o.value, o.label);
            }
            consts.push_str("];\n\n");
        }
    }

    let text = format!("{body}{overlays}");
    // Imports, in the order rustfmt would give them.
    let mut uses: Vec<String> = vec![];
    if !spec.handlers.is_empty() {
        uses.push(format!("use crate::{} as on;", snake(&spec.id)));
    }
    for c in spec.components() {
        let module = snake(&c);
        let names = match c.as_str() {
            "button" | "icon-button" if text.contains(&format!("{module}::Variant")) => {
                format!("{{self, {}}}", pascal(&c))
            }
            "sidebar" => "{SidebarItem, sidebar}".into(),
            "toast" => "{Kind, ToastState, toast}".into(),
            "label" => "label_for".into(),
            "card" => "card".into(),
            "separator" => {
                uses.push("use super::separator;".into());
                continue;
            }
            _ => pascal(&c),
        };
        uses.push(format!("use super::{module}::{names};"));
    }
    if has("sidebar") || has("icon-button") {
        uses.push("use super::icon::IconName;".into());
    }
    uses.push("use super::theme::{Density, Theme, Tokens};".into());
    let mut rune: Vec<&str> = vec!["Cx", "El"];
    rune.extend(
        [("TextEdit", has("text-input")), ("Tx", text.contains("&mut Tx") || has("toast"))]
            .iter()
            .filter(|x| x.1)
            .map(|x| x.0),
    );
    rune.extend(["col", "el", "row"].iter().filter(|f| text.contains(&format!("{f}()"))));
    uses.push(format!("use rune::{{{}}};", rune.join(", ")));
    if has("select") {
        uses.push("use rune_headless::SelectState;".into());
    }

    uses.sort_by_key(|u| u.to_lowercase().replace('{', "~"));
    let choose = |state: &Option<String>, kind: &str, other: &str, first: &str| match state {
        Some(s) => format!("if s.{} == {other:?} {{ {kind}::{} }} else {{ {kind}::{first} }}", snake(s), pascal(other)),
        None => format!("{kind}::{first}"),
    };
    let mut out = format!("//! {NOTE}\n\n{}\n\n{consts}pub struct {ty} {{\n{fields}}}\n\n", uses.join("\n"));
    let _ = write!(
        out,
        "impl Default for {ty} {{\n    fn default() -> Self {{\n        {ty} {{\n{defaults}        }}\n    }}\n}}\n\n"
    );
    let mutable = if has("dialog") || has("toast") || has("select") { "mut " } else { "" };
    let cx = if has("select") || spec.adapts() { "cx" } else { "_" };
    let _ = write!(
        out,
        "pub fn view(s: &{ty}, {cx}: &mut Cx<{ty}>) -> El {{\n    let theme = {};\n    let density = {};\n    let t = &Tokens::new(theme, density);\n    let {mutable}layer: Vec<El> = vec![];\n",
        choose(&spec.theme, "Theme", "light", "Dark"),
        choose(&spec.density, "Density", "compact", "Comfortable"),
    );
    if spec.adapts() {
        let _ = writeln!(
            out,
            "    let compact = cx.layout_with({:?}, |r| r[2] < {NARROW}.0).unwrap_or(false);",
            spec.root.id
        );
    }
    let _ = write!(
        out,
        "    let body = {};\n{}    rune_headless::root(body, layer)\n}}\n",
        indent(&body, 4).trim(),
        indent(&overlays, 4)
    );
    let toasts: Vec<_> =
        spec.state.keys().filter(|k| g.kind(k) == Kind::Toast).map(|k| format!("s.{}.poll(now)", snake(k))).collect();
    if !toasts.is_empty() {
        let _ = write!(
            out,
            "\n/// Closes messages when their time is over. Pass it to `AppSpec::poll`.\npub fn poll(s: &mut {ty}, now: f64, _: &mut Tx) -> bool {{\n    {}\n}}\n",
            toasts.join(" | ")
        );
    }

    let folder = dir.rsplit('/').next().unwrap_or(dir);
    let view = format!("{}_view", snake(&spec.id));
    let mut own = format!(
        "//! This file is yours: ANUI created it once and never changes it.\n\nuse crate::{folder}::{view}::{{self, {ty}}};\n"
    );
    let _ = write!(own, "use rune::{};\n\n", if spec.handlers.is_empty() { "AppSpec" } else { "{AppSpec, Tx}" });
    for h in &spec.handlers {
        let _ = write!(own, "pub fn {}(_s: &mut {ty}, _: &mut Tx) {{\n    eprintln!(\"{h}\");\n}}\n\n", snake(h));
    }
    let poll = if toasts.is_empty() { "" } else { "        poll: Some(settings::poll),\n" }
        .replace("settings::", &format!("{view}::"));
    let _ = write!(
        own,
        "pub fn run() {{\n    rune::run(AppSpec {{\n{poll}        ..AppSpec::new({:?}, (800.0, 560.0), {ty}::default, {view}::view)\n    }});\n}}\n",
        spec.title
    );
    let parent = dir.rsplit_once('/').map(|(p, _)| format!("{p}/")).unwrap_or_default();
    let setup = format!("add `mod {0};` to main.rs and call `{0}::run()`", snake(&spec.id));
    Composition { view: (format!("{view}.rs"), out), handlers: (format!("{parent}{}.rs", snake(&spec.id)), own), setup }
}

/// How a text value is stored, which depends on what shows it.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Plain,
    Edit,
    Toast,
}

fn constant(n: &Node) -> String {
    format!("{}_OPTIONS", snake(&n.id).to_uppercase())
}

/// `first` with method calls below it, or on one line when that fits.
fn chain(first: String, calls: Vec<String>) -> String {
    let line = format!("{first}{}", calls.concat());
    if line.len() <= 90 && !line.contains('\n') {
        return line;
    }
    calls.iter().fold(first, |s, c| s + "\n" + indent(c, 4).trim_end())
}

struct Gen<'a> {
    spec: &'a Spec,
    ty: String,
}

impl Gen<'_> {
    fn kind(&self, state: &str) -> Kind {
        if self.spec.bound_to(state, "text-input", "value").is_some() {
            Kind::Edit
        } else if self.spec.bound_to(state, "toast", "message").is_some() {
            Kind::Toast
        } else {
            Kind::Plain
        }
    }

    fn set(&self, state: &str, to: &StateValue) -> String {
        let field = format!("s.{}", snake(state));
        match (to, self.kind(state)) {
            (StateValue::Boolean(b), _) => format!("{field} = {b};"),
            (StateValue::String(v), Kind::Plain) => format!("{field} = {v:?}.into();"),
            (StateValue::String(v), Kind::Edit) => format!("{field} = TextEdit::new({v:?});"),
            (StateValue::String(v), Kind::Toast) if v.is_empty() => format!("{field}.dismiss();"),
            (StateValue::String(v), Kind::Toast) => {
                let node = self.spec.bound_to(state, "toast", "message").expect("the kind says so");
                let kind = pascal(node.text("kind").unwrap_or("info"));
                let seconds = node.props.get("duration").and_then(Value::as_f64).unwrap_or(5000.0) / 1000.0;
                format!("{field}.show(tx, {v:?}, Kind::{kind}, {seconds:?});")
            }
        }
    }

    fn actions(&self, list: &[Action]) -> String {
        let steps: Vec<_> = list
            .iter()
            .map(|a| match a {
                Action::Set { state, to } => self.set(state, to),
                Action::Call(h) => format!("on::{}(s, tx);", snake(h)),
            })
            .collect();
        let tx = if steps.iter().any(|s| s.contains("tx")) { ", tx: &mut Tx" } else { "" };
        let ty = &self.ty;
        match steps.as_slice() {
            [one] => format!("|s: &mut {ty}{tx}| {}", one.trim_end_matches(';')),
            many => format!("|s: &mut {ty}{tx}| {{\n{}}}", indent(&many.join("\n"), 4)),
        }
    }

    fn state(&self, n: &Node, prop: &str) -> String {
        match n.prop(prop) {
            Some(Bound::State(s)) => snake(s),
            _ => String::new(),
        }
    }

    fn element(&self, n: &Node) -> String {
        let Some(l) = &n.layout else { return self.component(n) };
        let root = n.id == self.spec.root.id;
        let first = if l.kind == LayoutKind::Row { "row()" } else { "col()" }.to_string();
        let mut calls = vec![format!(".key({:?})", n.id)];
        calls.push(if n.grow { ".grow(1.0).min_w(0.0)".into() } else { ".w_full()".into() });
        if root {
            calls.push(".h_full()".into());
            calls.push(".fill(t.color_canvas)".into());
        }
        if let Some(g) = l.gap.name() {
            calls.push(format!(".gap(t.space_{g})"));
        }
        if let Some(p) = l.padding.name() {
            calls.push(format!(".padding(t.space_{p})"));
        }
        if l.center {
            calls.push(".items_center()".into());
        }
        if l.between {
            calls.push(".justify_between()".into());
        }
        if l.kind == LayoutKind::Pages {
            let state = snake(l.state.as_deref().unwrap_or_default());
            let arms: String = n
                .children
                .iter()
                .map(|c| format!("{:?} => {},\n", c.page.as_deref().unwrap_or_default(), self.element(c)))
                .collect();
            calls.push(format!(".child(match s.{state}.as_str() {{\n{}    _ => col(),\n}})", indent(&arms, 4)));
        } else {
            calls.extend(
                n.children.iter().filter(|c| self.overlay(c).is_none()).map(|c| wrap(".child(", &self.element(c))),
            );
        }
        chain(first, calls)
    }

    fn component(&self, n: &Node) -> String {
        let (id, ty) = (&n.id, &self.ty);
        let text = |p: &str| format!("{:?}", n.text(p).unwrap_or_default());
        let bound = |p: &str| self.state(n, p);
        let mut calls = vec![];
        let press = n.on.get("press").map(|a| wrap(".on_press(", &self.actions(a)));
        let disabled = n.props.get("disabled").filter(|v| **v == true).map(|_| ".disabled(true)".to_string());
        let first = match n.component() {
            "button" => {
                calls.extend(n.text("variant").map(|v| format!(".variant(button::Variant::{})", pascal(v))));
                calls.extend(disabled.into_iter().chain(press));
                calls.push(".build()".into());
                format!("Button::new(t, {id:?}, {})", text("label"))
            }
            "icon-button" => {
                calls.extend(n.text("variant").map(|v| format!(".variant(icon_button::Variant::{})", pascal(v))));
                calls.extend(disabled.into_iter().chain(press));
                calls.push(".build()".into());
                format!(
                    "IconButton::new(t, {id:?}, IconName::{}, {})",
                    pascal(n.text("icon").unwrap_or_default()),
                    text("label")
                )
            }
            "label" => {
                format!("label_for(t, {id:?}, {}, {})", text("text"), self.activate(n.text("for").unwrap_or_default()))
            }
            c @ ("checkbox" | "switch") => {
                let s = bound("checked");
                calls.extend(disabled);
                calls.push(format!(".on_toggle(|s: &mut {ty}| s.{s} = !s.{s})"));
                calls.push(".build()".into());
                format!("{}::new(t, {id:?}, {}, s.{s})", pascal(c), text("label"))
            }
            "text-input" => {
                let s = bound("value");
                calls.extend(n.text("placeholder").map(|p| format!(".placeholder({p:?})")));
                calls.extend(n.text("error").map(|p| format!(".error(Some({p:?}))")));
                calls.extend(disabled);
                calls.push(".build()".into());
                format!("TextInput::new(t, {id:?}, {}, &s.{s}, |s: &mut {ty}| &mut s.{s})", text("label"))
            }
            "select" => {
                let (s, open) = (bound("value"), format!("{}_open", snake(id)));
                calls.extend(disabled);
                calls.push(format!(".on_change(|s: &mut {ty}, value, _| s.{s} = value.into())"));
                calls.push(".build(cx, &mut layer)".into());
                format!(
                    "Select::new(t, {id:?}, {}, &{}, &s.{s}, &s.{open}, |s: &mut {ty}| &mut s.{open})",
                    text("label"),
                    constant(n)
                )
            }
            "separator" => format!("separator::{}(t, {id:?})", n.text("orientation").unwrap_or("horizontal")),
            "card" => {
                let children: String = n.children.iter().map(|c| self.element(c) + ",\n").collect();
                format!("card(t, {id:?}, {}, [\n{}])", text("title"), indent(&children, 4))
            }
            "sidebar" => {
                let s = bound("value");
                let compact = match n.props.get("compact") {
                    Some(v) => v.to_string(),
                    None => "compact".into(),
                };
                format!(
                    "sidebar(t, {id:?}, {}, &{}, &s.{s}, {compact}, |s: &mut {ty}, value, _| s.{s} = value.into())",
                    text("label"),
                    constant(n)
                )
            }
            other => unreachable!("{other} is an overlay or was refused by check"),
        };
        if n.grow {
            calls.push(".grow(1.0)".into());
        }
        let out = chain(first, calls);
        match n.width {
            Some(w) => chain(format!("el().w({w}.0).shrink().min_w(0.0)"), vec![wrap(".child(", &out)]),
            None => out,
        }
    }

    /// What clicking a label does to its control.
    fn activate(&self, control: &str) -> String {
        let nodes = self.spec.nodes();
        let ty = &self.ty;
        match nodes.iter().find(|n| n.id == control) {
            Some(c) if ["checkbox", "switch"].contains(&c.component()) => {
                let s = self.state(c, "checked");
                format!("|s: &mut {ty}| s.{s} = !s.{s}")
            }
            Some(c) if c.component() == "select" => {
                format!("|_: &mut {ty}, tx: &mut Tx| tx.focus(\"{control}-trigger\", false)")
            }
            _ => format!("|_: &mut {ty}, tx: &mut Tx| tx.focus({control:?}, false)"),
        }
    }

    /// Dialogs and toasts go into the layer above the view.
    fn overlay(&self, n: &Node) -> Option<String> {
        let (id, ty) = (&n.id, &self.ty);
        match n.component() {
            "dialog" => {
                let s = self.state(n, "open");
                let mut calls: Vec<_> =
                    n.text("description").map(|d| format!(".description({d:?})")).into_iter().collect();
                calls.extend(n.children.iter().map(|c| wrap(".child(", &self.element(c))));
                calls
                    .extend(n.slots.get("actions").into_iter().flatten().map(|c| wrap(".action(", &self.component(c))));
                // Focus goes back to whatever opens this dialog.
                let opens =
                    |a: &Action| matches!(a, Action::Set { state, to: StateValue::Boolean(true) } if snake(state) == s);
                let nodes = self.spec.nodes();
                let trigger = nodes.iter().find(|n| n.on.values().flatten().any(opens)).map_or("", |n| n.id.as_str());
                calls.push(format!(".build(s.{s}, {trigger:?}, &mut layer);"));
                let title = n.text("title").unwrap_or_default();
                Some(chain(format!("Dialog::new(t, {id:?}, {title:?}, |s: &mut {ty}| s.{s} = false)"), calls) + "\n")
            }
            "toast" => {
                let s = self.state(n, "message");
                Some(format!("toast(t, {id:?}, &s.{s}, |s: &mut {ty}| &mut s.{s}, &mut layer);\n"))
            }
            _ => None,
        }
    }
}

fn wrap(open: &str, inner: &str) -> String {
    if inner.contains('\n') && !inner.starts_with('|') && !inner.starts_with("card(") {
        format!("{open}\n{})", indent(inner, 4))
    } else {
        format!("{open}{inner})")
    }
}
