//! React source: a controlled view, and a component with the state that the person owns.

use super::*;

pub fn generate(spec: &Spec, dir: &str) -> Composition {
    let name = pascal(&spec.id);
    let mut body = element(spec, &spec.root);
    let effects: Vec<_> = [("theme", &spec.theme), ("density", &spec.density)]
        .into_iter()
        .filter_map(|(what, s)| s.as_ref().map(|s| (what, s)))
        .collect();
    let overlays = overlays(spec);
    if !overlays.is_empty() {
        body = format!("<>\n{}{}</>", indent(&body, 2), indent(&overlays.join("\n"), 2));
    }

    let mut out = format!("// {NOTE}\n");
    let adapts = spec.adapts();
    let hooks: Vec<_> = [("useEffect", !effects.is_empty()), ("useSyncExternalStore", adapts)]
        .iter()
        .filter(|h| h.1)
        .map(|h| h.0)
        .collect();
    if !hooks.is_empty() {
        out += &format!("import {{ {} }} from 'react'\n", hooks.join(", "));
    }
    for c in spec.components() {
        out += &format!("import {{ {} }} from './{c}.tsx'\n", pascal(&c));
    }
    out += &format!("\nexport type {name}State = {{\n");
    for (k, v) in &spec.state {
        out += &format!("  {k}: {}\n", if matches!(v, StateValue::Boolean(_)) { "boolean" } else { "string" });
    }
    out += &format!("}}\n\nexport const initialState: {name}State = {{\n");
    for (k, v) in &spec.state {
        out += &format!("  {k}: {},\n", value(v));
    }
    out += &format!("}}\n\nexport type {name}Update = (change: Partial<{name}State>) => void\n");
    out += &format!("export type {name}Handlers = {{\n");
    for h in &spec.handlers {
        out += &format!("  {h}: (state: {name}State, update: {name}Update) => void\n");
    }
    out += &format!(
        "}}\n\nexport type {name}ViewProps = {{ state: {name}State; update: {name}Update; handlers: {name}Handlers }}\n\n"
    );
    if adapts {
        out += &format!(
            "const narrow = window.matchMedia('(width < {NARROW}px)')\nconst onNarrow = (changed: () => void) => {{\n  narrow.addEventListener('change', changed)\n  return () => narrow.removeEventListener('change', changed)\n}}\n\n"
        );
    }
    let handlers = if spec.handlers.is_empty() { "" } else { ", handlers" };
    out += &format!("export function {name}View({{ state, update{handlers} }}: {name}ViewProps) {{\n");
    if adapts {
        out += "  const compact = useSyncExternalStore(onNarrow, () => narrow.matches)\n";
    }
    for (what, s) in effects {
        out += &format!(
            "  useEffect(() => {{\n    document.documentElement.dataset.{what} = state.{s}\n  }}, [state.{s}])\n"
        );
    }
    out += &format!("  return (\n{}  )\n}}\n", indent(&body, 4));

    let mut own = "import { useCallback, useState } from 'react'\n".to_string();
    // The handlers file sits next to the ANUI folder.
    let folder = dir.rsplit('/').next().unwrap_or(dir);
    own += &format!(
        "import {{ initialState, {name}View, type {name}Handlers, type {name}State }} from './{folder}/{}-view.tsx'\n\n",
        spec.id
    );
    own += &format!(
        "// This file is yours: ANUI created it once and never changes it.\nconst handlers: {name}Handlers = {{\n"
    );
    for h in &spec.handlers {
        own += &format!("  {h}(state) {{\n    console.info('{h}', state)\n  }},\n");
    }
    own += &format!(
        "}}\n\nexport function {name}() {{\n  const [state, setState] = useState(initialState)\n  const update = useCallback((change: Partial<{name}State>) => setState((s) => ({{ ...s, ...change }})), [])\n  return <{name}View state={{state}} update={{update}} handlers={{handlers}} />\n}}\n"
    );
    let parent = dir.rsplit_once('/').map(|(p, _)| format!("{p}/")).unwrap_or_default();
    let setup = format!("render `<{name} />` from `{parent}{}.tsx`", spec.id);
    Composition {
        view: (format!("{}-view.tsx", spec.id), out),
        handlers: (format!("{parent}{}.tsx", spec.id), own),
        setup,
    }
}

fn value(v: &StateValue) -> String {
    match v {
        StateValue::Boolean(b) => b.to_string(),
        StateValue::String(s) => js(s),
    }
}

fn overlays(spec: &Spec) -> Vec<String> {
    let nodes = spec.nodes();
    nodes.iter().filter(|n| ["dialog", "toast"].contains(&n.component())).map(|n| component(spec, n)).collect()
}

/// An event's actions as an arrow function. React shows new state only in the next render, so a
/// handler gets the values that earlier steps have set, as it would on the other targets.
fn actions(list: &[Action]) -> String {
    let mut sets: Vec<String> = vec![];
    let mut calls = vec![];
    for a in list {
        match a {
            Action::Set { state, to } => sets.push(format!("{state}: {}", value(to))),
            Action::Call(h) if sets.is_empty() => calls.push(format!("handlers.{h}(state, update)")),
            Action::Call(h) => calls.push(format!("handlers.{h}({{ ...state, {} }}, update)", sets.join(", "))),
        }
    }
    let mut steps = calls;
    if !sets.is_empty() {
        steps.insert(0, format!("update({{ {} }})", sets.join(", ")));
    }
    if let [one] = steps.as_slice() {
        return format!("() => {one}");
    }
    format!("() => {{\n{}}}", indent(&steps.join("\n"), 2))
}

/// Text between tags. Characters with a meaning in JSX need a string expression.
fn jsx_text(s: &str) -> String {
    let plain =
        s.chars().all(|c| c.is_alphanumeric() || " .,:;!?'()%/+-".contains(c)) && s.trim() == s && !s.is_empty();
    if plain { s.into() } else { format!("{{{}}}", js(s)) }
}

fn element(spec: &Spec, n: &Node) -> String {
    let Some(l) = &n.layout else { return component(spec, n) };
    let children = |list: &[Node]| -> String {
        list.iter().filter(|c| !["dialog", "toast"].contains(&c.component())).map(|c| element(spec, c) + "\n").collect()
    };
    if l.kind == LayoutKind::Pages {
        let state = l.state.as_deref().unwrap_or_default();
        let pages: String = n
            .children
            .iter()
            .map(|c| {
                let page = js(c.page.as_deref().unwrap_or_default());
                format!("{{state.{state} === {page} && (\n{})}}\n", indent(&element(spec, c), 2))
            })
            .collect();
        return tag(
            "div",
            &[format!("data-anui-id={}", js(&n.id)), format!("className=\"flex min-w-0 flex-col {}\"", size(n, l))],
            &pages,
        );
    }
    let mut class = vec![if l.kind == LayoutKind::Row { "flex" } else { "flex flex-col" }.to_string()];
    let align = match (l.kind, l.center) {
        (_, true) => "items-center",
        (LayoutKind::Row, _) => "items-stretch",
        _ => "items-start",
    };
    class.push(align.into());
    if l.between {
        class.push("justify-between".into());
    }
    class.push(size(n, l));
    if n.id == spec.root.id {
        class.push("h-screen bg-anui-canvas font-anui-sans text-anui-body text-anui-text".into());
    }
    class.retain(|c| !c.is_empty());
    let name = if n.id == spec.root.id { "main" } else { "div" };
    tag(
        name,
        &[format!("data-anui-id={}", js(&n.id)), format!("className=\"{}\"", class.join(" "))],
        &children(&n.children),
    )
}

fn size(n: &Node, l: &Layout) -> String {
    let mut c = vec![];
    if let Some(g) = l.gap.name() {
        c.push(format!("gap-anui-{g}"));
    }
    if let Some(p) = l.padding.name() {
        c.push(format!("p-anui-{p}"));
    }
    c.push(if n.grow { "min-w-0 flex-1".into() } else { "w-full".into() });
    c.join(" ")
}

fn component(spec: &Spec, n: &Node) -> String {
    let id = n.component();
    let mut attrs = vec![format!("id={}", js(&n.id))];
    let mut inner = String::new();
    for (name, v) in &n.props {
        match (id, name.as_str(), n.prop(name)) {
            ("button", "label", _) | ("label", "text", _) => inner = jsx_text(v.as_str().unwrap_or_default()) + "\n",
            ("label", "for", _) => attrs.push(format!("htmlFor={v}")),
            (_, _, Some(Bound::State(s))) => {
                attrs.push(format!("{name}={{state.{s}}}"));
                let change = match (id, name.as_str()) {
                    (_, "checked") => format!("onCheckedChange={{({s}) => update({{ {s} }})}}"),
                    ("text-input", _) => format!("onChange={{(e) => update({{ {s}: e.target.value }})}}"),
                    (_, "value") => format!("onValueChange={{({s}) => update({{ {s} }})}}"),
                    (_, "open") => format!("onOpenChange={{({s}) => update({{ {s} }})}}"),
                    _ => format!("onDismiss={{() => update({{ {s}: '' }})}}"),
                };
                attrs.push(change);
            }
            _ if v.is_string() => attrs.push(format!("{name}={v}")),
            _ if v.is_array() => {
                let items = options(v).unwrap_or_default();
                let items = items.iter().map(|o| {
                    let icon = o.icon.as_ref().map(|i| format!(", icon: {}", js(i))).unwrap_or_default();
                    format!("  {{ value: {}, label: {}{icon} }},\n", js(&o.value), js(&o.label))
                });
                attrs.push(format!("{name}={{[\n{}]}}", items.collect::<String>()));
            }
            _ => attrs.push(format!("{name}={{{v}}}")),
        }
    }
    if follows_width(n) {
        attrs.push("compact={compact}".into());
    }
    if let Some(list) = n.on.get("press") {
        attrs.push(format!("onClick={{{}}}", actions(list)));
    }
    if let Some(list) = n.slots.get("actions") {
        let buttons: String = list.iter().map(|c| component(spec, c) + "\n").collect();
        attrs.push(format!("actions={{\n  <>\n{}  </>\n}}", indent(&buttons, 4)));
    }
    if n.grow && id == "card" {
        attrs.push("className=\"flex-1\"".into());
    } else if id == "card" {
        attrs.push("className=\"w-full\"".into());
    }
    inner += &n.children.iter().map(|c| element(spec, c) + "\n").collect::<String>();
    let out = tag(&pascal(id), &attrs, &inner);
    match n.width {
        Some(w) => format!("<div className=\"w-[{w}px] min-w-0\">\n{}</div>", indent(&out, 2)),
        None => out,
    }
}

/// Attributes on one line when they fit, otherwise one per line.
fn tag(name: &str, attrs: &[String], inner: &str) -> String {
    let line = format!("<{name} {}", attrs.join(" "));
    let open = if line.len() <= 110 && !line.contains('\n') {
        line
    } else {
        format!("<{name}\n{}", indent(&attrs.join("\n"), 2)).trim_end().to_string() + "\n"
    };
    let space = if open.ends_with('\n') { "" } else { " " };
    if inner.is_empty() {
        return format!("{open}{space}/>");
    }
    if !inner.trim_end().contains('\n')
        && open.len() + inner.len() < 110
        && !open.ends_with('\n')
        && !inner.starts_with('<')
    {
        return format!("{open}>{}</{name}>", inner.trim_end());
    }
    format!("{open}>\n{}</{name}>", indent(inner, 2))
}
