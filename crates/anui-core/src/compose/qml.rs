//! QML source: a view whose properties are the state and whose signals are the handlers.

use super::*;

pub fn generate(spec: &Spec, dir: &str) -> Composition {
    let name = pascal(&spec.id);
    let mut lines = vec![format!("id: view\nobjectName: {}\n", js(&format!("{}-view", spec.id)))];
    let state: String = spec
        .state
        .iter()
        .map(|(k, v)| match v {
            StateValue::Boolean(b) => format!("property bool {k}: {b}\n"),
            StateValue::String(s) => format!("property string {k}: {}\n", js(s)),
        })
        .collect();
    lines.push(state);
    if !spec.handlers.is_empty() {
        lines.push(spec.handlers.iter().map(|h| format!("signal {h}\n")).collect());
    }
    lines.push("color: Theme.colorCanvas\n".into());
    let mut start = String::new();
    let mut changes = String::new();
    for (what, s) in [("theme", &spec.theme), ("density", &spec.density)] {
        if let Some(s) = s {
            start += &format!("    Theme.{what} = {s};\n");
            changes += &format!("on{}Changed: Theme.{what} = {s}\n", pascal(s));
        }
    }
    for n in spec.nodes().iter().filter(|n| n.component() == "dialog") {
        if let Some(Bound::State(s)) = n.prop("open") {
            let d = reference(n);
            changes += &format!("on{}Changed: {s} ? {d}.open() : {d}.close()\n", pascal(s));
        }
    }
    if !start.is_empty() {
        changes += &format!("Component.onCompleted: {{\n{start}}}\n");
    }
    if !changes.is_empty() {
        lines.push(changes);
    }
    let body = item(spec, &spec.root, Parent::View);
    let overlays: String = spec
        .nodes()
        .iter()
        .filter(|n| ["dialog", "toast"].contains(&n.component()))
        .map(|n| item(spec, n, Parent::View))
        .collect();
    let text = format!(
        "// {NOTE}\nimport QtQuick\nimport QtQuick.Layouts\n\nRectangle {{\n{}\n{}{}}}\n",
        indent(&lines.join("\n"), 4),
        indent(&body, 4),
        indent(&overlays, 4)
    );

    let own: String = spec.handlers.iter().map(|h| format!("    on{}: console.info(\"{h}\")\n", pascal(h))).collect();
    let own = format!(
        "import QtQuick\nimport {} as Anui\n\n// This file is yours: ANUI created it once and never changes it.\nAnui.{name}View {{\n{own}}}\n",
        js(dir)
    );
    let setup = format!("put `{name} {{ anchors.fill: parent }}` into the main window");
    Composition { view: (format!("{name}View.qml"), text), handlers: (format!("{name}.qml"), own), setup }
}

/// What the item sits in, because that decides how it gets its size.
#[derive(Clone, Copy, PartialEq)]
enum Parent {
    /// The view itself: fill it.
    View,
    /// A row or column layout.
    Layout,
    /// A plain column, as inside a card.
    Column,
}

/// QML ID of a node.
fn reference(n: &Node) -> String {
    format!("{}Item", camel(&n.id))
}

fn actions(list: &[Action]) -> String {
    let steps: Vec<_> = list
        .iter()
        .map(|a| match a {
            Action::Set { state, to: StateValue::Boolean(b) } => format!("view.{state} = {b};"),
            Action::Set { state, to: StateValue::String(s) } => format!("view.{state} = {};", js(s)),
            Action::Call(h) => format!("view.{h}();"),
        })
        .collect();
    match steps.as_slice() {
        [one] => one.trim_end_matches(';').to_string(),
        many => format!("{{\n{}}}", indent(&many.join("\n"), 4)),
    }
}

fn block(kind: &str, lines: &[String], inner: &str) -> String {
    let head = indent(&lines.join("\n"), 4);
    let gap = if inner.is_empty() || head.is_empty() { "" } else { "\n" };
    format!("{kind} {{\n{head}{gap}{}}}\n", indent(inner, 4))
}

/// Lines that size an item. `fills` is for items that are as wide as their column.
fn size(n: &Node, parent: Parent, fills: bool) -> Vec<String> {
    let mut out = vec![];
    match (parent, n.width) {
        (Parent::View, _) => out.push("anchors.fill: parent".into()),
        (Parent::Layout, Some(w)) => {
            // At most this width, and less when the row has no room.
            out.push("Layout.fillWidth: true".into());
            out.push(format!("Layout.preferredWidth: {w}"));
            out.push(format!("Layout.maximumWidth: {w}"));
        }
        (Parent::Column, Some(w)) => out.push(format!("width: Math.min({w}, parent.width)")),
        (Parent::Layout, None) => {
            if fills || n.grow {
                out.push("Layout.fillWidth: true".into());
            }
            if n.grow {
                out.push("Layout.fillHeight: true".into());
            }
        }
        (Parent::Column, None) if fills => out.push("width: parent.width".into()),
        _ => {}
    }
    out
}

fn item(spec: &Spec, n: &Node, parent: Parent) -> String {
    let Some(l) = &n.layout else { return component(spec, n, parent) };
    let mut lines = vec![format!("objectName: {}", js(&n.id))];
    lines.extend(size(n, parent, true));
    if let Some(p) = n.page.as_ref() {
        lines.push(page_line(spec, n, p));
    }
    let margins = l.padding.name().map(|p| format!("Theme.space{}", pascal(p)));
    let gap = l.gap.name().map_or("0".into(), |g| format!("Theme.space{}", pascal(g)));
    let kids = |p: Parent| -> String {
        let shown: Vec<_> = n
            .children
            .iter()
            .filter(|c| !["dialog", "toast"].contains(&c.component()))
            .map(|c| item(spec, c, p))
            .collect();
        shown.join("")
    };
    // Padding needs a wrapper, because layouts have no inner margin.
    if l.kind == LayoutKind::Pages {
        return block(
            "ColumnLayout",
            &lines.into_iter().chain(["spacing: 0".into()]).collect::<Vec<_>>(),
            &kids(Parent::Layout),
        );
    }
    let kind = if l.kind == LayoutKind::Row { "RowLayout" } else { "ColumnLayout" };
    let mut inner = kids(Parent::Layout);
    if l.kind == LayoutKind::Row && l.between {
        // An empty item between two children takes the free space.
        let shown: Vec<_> = n.children.iter().map(|c| item(spec, c, Parent::Layout)).collect();
        inner = shown.join("Item {\n    Layout.fillWidth: true\n}\n");
    } else if l.kind == LayoutKind::Row && !n.children.iter().any(|c| c.grow) {
        inner += "Item {\n    Layout.fillWidth: true\n}\n";
    } else if l.kind == LayoutKind::Column
        && !n.children.iter().any(|c| c.grow)
        && (n.grow || n.page.is_some() || parent == Parent::View)
    {
        inner += "Item {\n    Layout.fillHeight: true\n}\n";
    }
    match margins {
        None => {
            lines.push(format!("spacing: {gap}"));
            block(kind, &lines, &inner)
        }
        Some(m) => {
            let content = block(
                kind,
                &["anchors.fill: parent".into(), format!("anchors.margins: {m}"), format!("spacing: {gap}")],
                &inner,
            );
            block("Item", &lines, &content)
        }
    }
}

fn page_line(spec: &Spec, n: &Node, page: &str) -> String {
    let nodes = spec.nodes();
    let owner = nodes.iter().find(|p| p.children.iter().any(|c| c.id == n.id));
    let state = owner.and_then(|p| p.layout.as_ref()?.state.clone()).unwrap_or_default();
    format!("visible: view.{state} === {}", js(page))
}

fn component(spec: &Spec, n: &Node, parent: Parent) -> String {
    let id = n.component();
    let overlay = ["dialog", "toast"].contains(&id);
    let labelled = spec.nodes().iter().any(|o| o.component() == "label" && o.text("for") == Some(&n.id));
    let mut lines = vec![];
    if labelled || id == "dialog" {
        lines.push(format!("id: {}\n", reference(n)));
    }
    lines.push(format!("objectName: {}", js(&n.id)));
    if !overlay {
        lines.extend(size(n, parent, ["text-input", "select", "separator", "card"].contains(&id)));
        if id == "sidebar" {
            lines.push("Layout.fillHeight: true".into());
        }
        if follows_width(n) {
            lines.push(format!("compact: view.width < {NARROW}"));
        }
    }
    if let Some(p) = &n.page {
        lines.push(page_line(spec, n, p));
    }
    for (name, v) in &n.props {
        match (id, name.as_str(), n.prop(name)) {
            ("button" | "checkbox", "label", _) => lines.push(format!("text: {v}")),
            ("icon-button", "icon", _) => lines.push(format!("iconName: {v}")),
            ("text-input", "placeholder", _) => lines.push(format!("placeholderText: {v}")),
            ("separator", "orientation", _) => {
                if v == "vertical" {
                    lines.push("orientation: Qt.Vertical".into());
                }
            }
            ("label", "for", _) => {
                let nodes = spec.nodes();
                let control = nodes.iter().find(|c| Some(c.id.as_str()) == v.as_str());
                lines.push(format!("control: {}", control.map(|c| reference(c)).unwrap_or_default()));
            }
            (_, "disabled", _) => lines.push(format!("enabled: {}", v != &Value::Bool(true))),
            (_, "open", _) => {
                if let Some(Bound::State(s)) = n.prop("open") {
                    lines.push(format!("onClosed: view.{s} = false"));
                }
            }
            (_, _, Some(Bound::State(s))) => {
                let (native, change) = match (id, name.as_str()) {
                    (_, "checked") => ("checked", format!("onToggled: view.{s} = checked")),
                    ("text-input", _) => ("text", format!("onTextEdited: view.{s} = text")),
                    (_, "value") => ("value", format!("onValueSelected: value => view.{s} = value")),
                    _ => ("message", format!("onDismissed: view.{s} = \"\"")),
                };
                lines.push(format!("{native}: view.{s}"));
                lines.push(change);
            }
            _ if v.is_array() => {
                let items: Vec<_> = options(v)
                    .unwrap_or_default()
                    .iter()
                    .map(|o| {
                        let icon = o.icon.as_ref().map(|i| format!(", icon: {}", js(i))).unwrap_or_default();
                        format!("    {{ value: {}, label: {}{icon} }}", js(&o.value), js(&o.label))
                    })
                    .collect();
                lines.push(format!("{name}: [\n{}\n]", items.join(",\n")));
            }
            _ => lines.push(format!("{name}: {v}")),
        }
    }
    if let Some(list) = n.on.get("press") {
        lines.push(format!("onClicked: {}", actions(list)));
    }
    if let Some(list) = n.slots.get("actions") {
        let buttons: Vec<_> = list.iter().map(|c| component(spec, c, Parent::Column).trim_end().to_string()).collect();
        lines.push(format!("actions: [\n{}]", indent(&buttons.join(",\n"), 4)));
    }
    let inner: String = n.children.iter().map(|c| item(spec, c, Parent::Column)).collect();
    // QtQuick has a TextInput of its own.
    let kind = if id == "text-input" { "TextField".into() } else { pascal(id) };
    block(&kind, &lines, &inner)
}
