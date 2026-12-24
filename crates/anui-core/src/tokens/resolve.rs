//! DTCG 2025.10 resolver document, merging, group extension and references.

use super::{ContrastPair, EXTENSION, PRIVATE_GROUP, Token, value};
use crate::contract::{Context, Diagnostic, Error, Result};
use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

pub struct Modifier {
    pub name: String,
    pub default: String,
    pub contexts: Vec<(String, Vec<Json>)>,
}

enum Order {
    Set(Vec<Json>),
    Modifier(usize),
}

pub struct Resolver {
    order: Vec<Order>,
    pub modifiers: Vec<Modifier>,
    pub contrast: Vec<ContrastPair>,
}

fn bad(message: impl Into<String>, at: impl Into<String>) -> Error {
    Diagnostic::new("tokens.resolver", message).subject(at).into()
}

impl Resolver {
    pub fn load(path: &Path) -> Result<Resolver> {
        let doc = read_json(path)?;
        let dir = path.parent().unwrap_or(Path::new("."));
        if doc["version"] != "2025.10" {
            return Err(bad("version must be `2025.10`", path.display().to_string()));
        }
        let sources = |v: &Json, at: &str| -> Result<Vec<Json>> {
            let list = v.as_array().ok_or_else(|| bad("expected an array of sources", at))?;
            let mut out = vec![];
            for s in list {
                match s["$ref"].as_str() {
                    None => out.push(s.clone()),
                    Some(r) if r.starts_with('#') => {
                        // The specification lets sources point at sets only, and sets do not nest here.
                        let set = r.strip_prefix("#/sets/").map(|n| &doc["sets"][n]["sources"]);
                        let inner =
                            set.and_then(Json::as_array).ok_or_else(|| bad(format!("`{r}` is not a set"), at))?;
                        for s in inner {
                            let r = s["$ref"].as_str();
                            if r.is_some_and(|r| r.starts_with('#')) {
                                return Err(bad("a referenced set must not reference other sets", at));
                            }
                            out.push(r.map_or(Ok(s.clone()), |r| read_json(&dir.join(safe(r, at)?)))?);
                        }
                    }
                    Some(r) => out.push(read_json(&dir.join(safe(r, at)?))?),
                }
            }
            Ok(out)
        };

        let mut order = vec![];
        let mut modifiers: Vec<Modifier> = vec![];
        for (i, item) in doc["resolutionOrder"].as_array().into_iter().flatten().enumerate() {
            let at = format!("resolutionOrder[{i}]");
            let (kind, name, body) = match item["$ref"].as_str() {
                Some(r) => {
                    let mut parts = r.trim_start_matches("#/").splitn(2, '/');
                    let (group, name) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
                    let body = doc
                        .get(group)
                        .and_then(|g| g.get(name))
                        .ok_or_else(|| bad(format!("`{r}` does not exist"), &at))?;
                    (group.trim_end_matches('s').to_string(), name.to_string(), body)
                }
                None => {
                    let text =
                        |k: &str| item[k].as_str().map(String::from).ok_or_else(|| bad(format!("missing `{k}`"), &at));
                    (text("type")?, text("name")?, item)
                }
            };
            match kind.as_str() {
                "set" => order.push(Order::Set(sources(&body["sources"], &at)?)),
                "modifier" => {
                    let contexts = body["contexts"].as_object().filter(|c| !c.is_empty());
                    let contexts = contexts.ok_or_else(|| bad("a modifier needs contexts", &name))?;
                    let contexts = contexts
                        .iter()
                        .map(|(c, v)| Ok((c.clone(), sources(v, &format!("{name}.{c}"))?)))
                        .collect::<Result<Vec<_>>>()?;
                    let default =
                        body["default"].as_str().ok_or_else(|| bad("ANUI needs a `default` context", &name))?;
                    if !contexts.iter().any(|(c, _)| c == default) {
                        return Err(bad(format!("default `{default}` is not a context"), &name));
                    }
                    if modifiers.iter().any(|m| m.name == name) {
                        return Err(bad("used twice in resolutionOrder", &name));
                    }
                    order.push(Order::Modifier(modifiers.len()));
                    modifiers.push(Modifier { name, default: default.into(), contexts });
                }
                other => return Err(bad(format!("unknown kind `{other}`"), &at)),
            }
        }
        if order.is_empty() {
            return Err(bad("resolutionOrder is missing or empty", path.display().to_string()));
        }
        let contrast = match doc["$extensions"][EXTENSION].get("contrast") {
            Some(c) => serde_json::from_value(c.clone()).context("tokens.contrast", path.display())?,
            None => vec![],
        };
        Ok(Resolver { order, modifiers, contrast })
    }

    pub fn defaults(&self) -> BTreeMap<String, String> {
        self.modifiers.iter().map(|m| (m.name.clone(), m.default.clone())).collect()
    }

    /// Exported tokens for one choice of contexts.
    pub fn tokens(&self, input: &BTreeMap<String, String>) -> Result<Vec<Token>> {
        let mut doc = Json::Object(Map::new());
        for step in &self.order {
            let sources = match step {
                Order::Set(s) => s,
                Order::Modifier(i) => {
                    let m = &self.modifiers[*i];
                    &m.contexts.iter().find(|(c, _)| *c == input[&m.name]).expect("input comes from contexts").1
                }
            };
            sources.iter().for_each(|s| merge(&mut doc, s));
        }
        compile(&doc)
    }
}

/// References to files stay inside the token folder.
fn safe<'a>(r: &'a str, at: &str) -> Result<&'a Path> {
    let p = Path::new(r);
    if r.contains("://") || !p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir)) {
        return Err(bad(format!("`{r}` must be a relative path inside the token folder"), at));
    }
    Ok(p)
}

fn read_json(path: &Path) -> Result<Json> {
    let path: PathBuf = path.into();
    let text = std::fs::read_to_string(&path).context("tokens.missing", path.display())?;
    serde_json::from_str(&text).context("tokens.syntax", path.display())
}

fn is_token(v: &Json) -> bool {
    v.get("$value").is_some()
}

/// Later sources win. A token replaces a token as a whole; groups merge.
fn merge(into: &mut Json, from: &Json) {
    match (into, from) {
        (Json::Object(a), Json::Object(b)) if !b.contains_key("$value") => {
            for (k, v) in b {
                match a.get_mut(k) {
                    Some(old) if !is_token(old) => merge(old, v),
                    _ => {
                        a.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        (a, b) => *a = b.clone(),
    }
}

fn compile(source: &Json) -> Result<Vec<Token>> {
    let mut doc = source.clone();
    let mut stack = vec![];
    extend(&mut doc, source, &mut vec![], &mut stack)?;

    let mut raw = vec![];
    collect(&doc, &mut vec![], None, &mut raw)?;
    let types: BTreeMap<String, Option<String>> = raw.iter().map(|t| (t.path.clone(), t.kind.clone())).collect();
    let mut out = vec![];
    let mut problems = vec![];
    for t in &raw {
        let resolved = resolve_type(&doc, &types, &t.path, &mut vec![])
            .and_then(|kind| Ok((kind, resolve(&doc, &t.value, &mut vec![t.path.clone()])?)))
            .and_then(|(kind, v)| value::parse(&kind, &v, &t.path));
        match resolved {
            Ok(value) if t.path.split('.').next() != Some(PRIVATE_GROUP) => {
                out.push(Token { path: t.path.clone(), value })
            }
            Ok(_) => {}
            Err(e) => problems.extend(e.0),
        }
    }
    if problems.is_empty() { Ok(out) } else { Err(Error(problems)) }
}

/// Replace `$extends` (and its `$ref` spelling on groups) by the target group's content.
fn extend(node: &mut Json, root: &Json, path: &mut Vec<String>, stack: &mut Vec<String>) -> Result<()> {
    if is_token(node) || !node.is_object() {
        return Ok(());
    }
    let at = path.join(".");
    let link = node.get("$extends").or(node.get("$ref")).cloned();
    if let Some(link) = link {
        let text = link.as_str().unwrap_or_default();
        let target = target_path(text).ok_or_else(|| bad(format!("`{text}` is not a reference"), &at))?;
        let name = target.join(".");
        if stack.contains(&name) || at == name || at.starts_with(&format!("{name}.")) {
            return Err(Diagnostic::new("tokens.cycle", format!("{} → {name}", chain(stack, &at))).subject(&at).into());
        }
        let mut base = lookup(root, &target).filter(|t| t.is_object() && !is_token(t)).cloned().ok_or_else(|| {
            Error::from(Diagnostic::new("tokens.reference", format!("group `{name}` does not exist")).subject(&at))
        })?;
        stack.push(name);
        extend(&mut base, root, &mut target.clone(), stack)?;
        stack.pop();
        let mut own = node.clone();
        if let Some(o) = own.as_object_mut() {
            o.shift_remove("$extends");
            o.shift_remove("$ref");
        }
        merge(&mut base, &own);
        *node = base;
    }
    let Some(map) = node.as_object_mut() else { return Ok(()) };
    for (k, child) in map.iter_mut().filter(|(k, _)| !k.starts_with('$') || *k == "$root") {
        path.push(k.clone());
        extend(child, root, path, stack)?;
        path.pop();
    }
    Ok(())
}

struct Raw {
    path: String,
    kind: Option<String>,
    value: Json,
}

fn collect(node: &Json, path: &mut Vec<String>, inherited: Option<&str>, out: &mut Vec<Raw>) -> Result<()> {
    let at = path.join(".");
    let Some(map) = node.as_object() else {
        return Err(Diagnostic::new("tokens.syntax", "expected a group or a token").subject(at).into());
    };
    let own = map.get("$type").and_then(Json::as_str);
    if let Some(value) = map.get("$value") {
        // An alias takes its target's type before its group's type.
        let kind = own.or(if reference(value).is_some() { None } else { inherited });
        out.push(Raw { path: at, kind: kind.map(String::from), value: value.clone() });
        return Ok(());
    }
    for (k, child) in map {
        if k.starts_with('$') && k != "$root" {
            continue;
        }
        if k.contains(['.', '{', '}']) {
            return Err(Diagnostic::new("tokens.syntax", format!("name `{k}` contains a reserved character"))
                .subject(at)
                .into());
        }
        path.push(k.clone());
        collect(child, path, own.or(inherited), out)?;
        path.pop();
    }
    Ok(())
}

/// The reference text if the whole value is one: `"{a.b}"` or `{"$ref": "#/a/b"}`.
fn reference(v: &Json) -> Option<&str> {
    match v {
        Json::String(s) if s.starts_with('{') && s.ends_with('}') => Some(s),
        Json::Object(o) if o.len() == 1 => o.get("$ref")?.as_str(),
        _ => None,
    }
}

/// Path segments of either reference syntax.
fn target_path(r: &str) -> Option<Vec<String>> {
    if let Some(p) = r.strip_prefix("#/") {
        return Some(p.split('/').map(|s| s.replace("~1", "/").replace("~0", "~")).collect());
    }
    let inner = r.strip_prefix('{')?.strip_suffix('}')?;
    (!inner.is_empty()).then(|| inner.split('.').map(String::from).collect())
}

fn lookup<'a>(doc: &'a Json, path: &[String]) -> Option<&'a Json> {
    path.iter().try_fold(doc, |v, k| match v {
        Json::Array(a) => a.get(k.parse::<usize>().ok()?),
        v => v.get(k),
    })
}

fn chain(stack: &[String], last: &str) -> String {
    stack.iter().map(String::as_str).chain([last]).collect::<Vec<_>>().join(" → ")
}

fn missing(r: &str, at: &str) -> Error {
    Diagnostic::new("tokens.reference", format!("`{r}` does not exist"))
        .subject(at)
        .fix("check the spelling, or define the token")
        .into()
}

/// Token path a reference leads to, dropping a trailing `$value` and anything after it.
fn token_of(path: &[String]) -> String {
    path.iter().take_while(|s| *s != "$value").cloned().collect::<Vec<_>>().join(".")
}

fn resolve_type(
    doc: &Json,
    types: &BTreeMap<String, Option<String>>,
    at: &str,
    seen: &mut Vec<String>,
) -> Result<String> {
    if seen.iter().any(|s| s == at) {
        return Err(Diagnostic::new("tokens.cycle", chain(seen, at)).subject(&seen[0]).into());
    }
    if let Some(Some(kind)) = types.get(at) {
        return Ok(kind.clone());
    }
    seen.push(at.into());
    let path: Vec<String> = at.split('.').map(String::from).collect();
    let v = lookup(doc, &path).map(|t| &t["$value"]);
    let Some(r) = v.and_then(reference) else {
        return Err(Diagnostic::new("tokens.type", "the token has no type")
            .subject(at)
            .fix("add `$type` to it or its group")
            .into());
    };
    let target = target_path(r).ok_or_else(|| missing(r, at))?;
    if target.iter().position(|s| s == "$value").is_some_and(|i| i + 1 < target.len()) {
        return Err(Diagnostic::new("tokens.type", "a reference into part of a value needs its own `$type`")
            .subject(at)
            .into());
    }
    let name = token_of(&target);
    if !types.contains_key(&name) {
        return Err(missing(r, at));
    }
    resolve_type(doc, types, &name, seen)
}

/// Replace every reference inside a value. `seen` is the chain of tokens being resolved.
fn resolve(doc: &Json, v: &Json, seen: &mut Vec<String>) -> Result<Json> {
    let at = seen[0].clone();
    if let Some(r) = reference(v) {
        let mut path = target_path(r).ok_or_else(|| missing(r, &at))?;
        let name = token_of(&path);
        if seen.contains(&name) {
            return Err(Diagnostic::new("tokens.cycle", chain(seen, &name)).subject(&at).into());
        }
        if !path.iter().any(|s| s == "$value") {
            path.push("$value".into());
        }
        // A part of a composite may itself sit behind a reference, so resolve the token first.
        let split = path.iter().position(|s| s == "$value").expect("just ensured") + 1;
        let whole = lookup(doc, &path[..split]).ok_or_else(|| missing(r, &at))?;
        seen.push(name);
        let whole = resolve(doc, whole, seen)?;
        seen.pop();
        return lookup(&whole, &path[split..]).cloned().ok_or_else(|| missing(r, &at));
    }
    Ok(match v {
        Json::Array(a) => Json::Array(a.iter().map(|x| resolve(doc, x, seen)).collect::<Result<_>>()?),
        Json::Object(o) => {
            Json::Object(o.iter().map(|(k, x)| Ok((k.clone(), resolve(doc, x, seen)?))).collect::<Result<_>>()?)
        }
        other => other.clone(),
    })
}
