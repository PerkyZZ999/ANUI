//! RUNE adapter. RUNE applications carry a headless driver in debug builds, so this file only
//! translates: scenario to timed script, element tree to normalized nodes.

use super::process::Job;
use super::*;
use serde_json::json;
use std::collections::BTreeMap;

pub fn commands(_: &Project) -> Vec<String> {
    vec![
        "cargo build --locked --offline".into(),
        "<binary> --script <script> --tree-at <times>".into(),
        "<binary> --script <script> --snap <image>".into(),
    ]
}

pub fn build(project: &Project, dir: &Path) -> Result<PathBuf> {
    let messages = dir.join("build.jsonl");
    let mut job = Job::new("cargo", &project.root, dir.join("build.log"))
        .args(["build", "--locked", "--offline", "--message-format=json-render-diagnostics"])
        .timeout(900);
    job.stdout = Some(messages.clone());
    job.run().map_err(|mut e| {
        if e.0[0].message.contains("--offline") {
            e.0[0].remediation = Some("run `cargo fetch --locked` in the project, then try again".into());
        }
        e
    })?;
    let text = std::fs::read_to_string(&messages).context("io.read", messages.display())?;
    let wanted = project.config.app.bin.as_deref();
    let bins: Vec<PathBuf> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|m| wanted.is_none_or(|w| m["target"]["name"] == w))
        .filter_map(|m| Some(PathBuf::from(m["executable"].as_str()?)))
        .collect();
    match bins.as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(Diagnostic::new("project.entry", format!("expected one binary, found {}", bins.len()))
            .subject("Cargo.toml")
            .fix("set `app.bin` in anui.json")
            .into()),
    }
}

/// Seconds to let an action finish before the next one or a capture.
const SETTLE: f64 = 0.3;

struct Script {
    events: Vec<Value>,
    /// Step index and time of each observation.
    captures: Vec<(usize, f64)>,
    /// Time just before each click, to tell a missing element from a failed run.
    clicks: Vec<(usize, f64, String)>,
}

/// `keys` maps an ANUI ID to RUNE's own key, for elements where they differ.
fn script(steps: &[Step], keys: &BTreeMap<String, String>) -> Script {
    let mut s = Script { events: vec![], captures: vec![], clicks: vec![] };
    let mut t = SETTLE;
    for (i, step) in steps.iter().enumerate() {
        match step {
            Step::Snapshot(_) | Step::Expect(_) => {
                s.captures.push((i, t));
                continue;
            }
            Step::Click(id) => {
                s.clicks.push((i, t, id.clone()));
                s.events.push(json!({ "t": t + 0.05, "type": "tap", "key": keys.get(id).unwrap_or(id) }));
            }
            Step::Key(k) => {
                let (name, shift) = match k.as_str() {
                    "Shift+Tab" => ("Tab", true),
                    "Space" => (" ", false),
                    k => (k, false),
                };
                s.events.push(json!({ "t": t + 0.05, "type": "key", "name": name, "shift": shift }));
            }
            Step::Type(text) => {
                s.events.push(json!({ "t": t + 0.05, "type": "type", "text": text, "every": 0.01 }));
                t += text.chars().count() as f64 * 0.01;
            }
            Step::Wait(ms) => t += f64::from(*ms) / 1000.0,
        }
        t += SETTLE;
    }
    s
}

pub fn drive(project: &Project, app: &Path, scenario: &Scenario, dir: &Path) -> Result<Session> {
    let mut keys = BTreeMap::new();
    loop {
        // An ID set with `test_id` hides a different key, and scripts need the key. It is only
        // known once the element was seen, so learn it from the trees and play again.
        let known = keys.len();
        let session = play(project, app, scenario, dir, &mut keys)?;
        if keys.len() == known {
            return Ok(session);
        }
    }
}

fn play(
    project: &Project,
    app: &Path,
    scenario: &Scenario,
    dir: &Path,
    keys: &mut BTreeMap<String, String>,
) -> Result<Session> {
    let s = script(&scenario.steps, keys);
    let script_path = dir.join("script.json");
    write_json(&script_path, &s.events)?;
    let job = |log: String| {
        Job::new(app, &project.root, dir.join(log))
            .args(["--size", &format!("{}x{}", scenario.viewport.width, scenario.viewport.height)])
            .args([
                "--scale",
                "1",
                "--theme",
                scenario.theme.name(),
                "--prefer",
                "reduce-motion",
                "--settle",
                "--script",
            ])
            .args([&script_path])
            .env("ANUI_FIXTURE", scenario.fixture.clone().unwrap_or_default())
            .env("ANUI_THEME", scenario.theme.name())
    };

    // One run writes every tree; each image needs its own.
    let mut times: Vec<f64> = s.captures.iter().map(|c| c.1).chain(s.clicks.iter().map(|c| c.1)).collect();
    times.sort_by(f64::total_cmp);
    times.dedup();
    let list: Vec<_> = times.iter().map(|t| format!("{t:.3}")).collect();
    let tree_path = dir.join("rune.json");
    let ran = job("driver.log".into())
        .args(["--tree".as_ref(), tree_path.as_os_str()])
        .args(["--tree-at", &list.join(",")])
        .run();
    let tree_at = |t: f64| -> Result<Option<Value>> {
        let i = times.iter().position(|x| *x == t).expect("time was planned");
        let path = dir.join(format!("rune.{i}.json"));
        if !path.is_file() {
            return Ok(None);
        }
        let text = std::fs::read_to_string(&path).context("io.read", path.display())?;
        serde_json::from_str(&text).map(Some).context("adapter.protocol", path.display())
    };

    let mut session = Session {
        environment: json!({ "renderer": "rune headless", "scale": 1, "startupMs": "not reported by RUNE" }),
        ..Default::default()
    };
    for (step, t, id) in &s.clicks {
        let Some(tree) = tree_at(*t)? else { break };
        let elements = tree["elements"].as_array().into_iter().flatten();
        let Some(found) = elements.into_iter().find(|e| identity(e) == Some(id)) else {
            session.stopped = Some(Stopped { step: *step, message: format!("cannot click `{id}`: no such element") });
            break;
        };
        let [x, y, w, h] = rect(&found["rect"]).unwrap_or_default();
        let (x, y) = (x + w / 2.0, y + h / 2.0);
        let window = scenario.viewport;
        if x < 0.0 || y < 0.0 || x >= f64::from(window.width) || y >= f64::from(window.height) {
            let message = format!("cannot click `{id}`: it is outside the window");
            session.stopped = Some(Stopped { step: *step, message });
            break;
        }
        let key = found["key"].as_str().unwrap_or(id);
        if keys.get(id).map_or(id.as_str(), String::as_str) != key {
            keys.insert(id.clone(), key.into());
            return Ok(session);
        }
    }
    let end = session.stopped.as_ref().map_or(usize::MAX, |s| s.step);
    if session.stopped.is_none() {
        session.environment["peakMemoryMb"] = ran?.into();
    }
    for (step, t) in s.captures.iter().filter(|c| c.0 < end) {
        let tree = tree_at(*t)?
            .ok_or_else(|| Diagnostic::new("adapter.protocol", format!("RUNE wrote no tree for step {step}")))?;
        session.captures.push(Capture { step: *step, roots: normalize(&tree), rules: vec![] });
        if let Step::Snapshot(name) = &scenario.steps[*step] {
            job(format!("{name}.log"))
                .args(["--at", &format!("{t:.3}"), "--snap"])
                .args([dir.join(format!("{name}.png"))])
                .run()?;
        }
    }
    Ok(session)
}

/// The ID ANUI uses for an element: its test ID, or else its key.
/// Keys that `rune-headless` gives to its own scaffolding are left out.
fn identity(e: &Value) -> Option<&str> {
    let id = e["testId"].as_str().or(e["key"].as_str())?;
    (!["kit-root", "reveal", "rows"].contains(&id) && !id.ends_with("-scrim")).then_some(id)
}

/// RUNE's accessibility names for roles that ARIA spells differently.
fn role_name(role: &str) -> &str {
    match role {
        "combo-box" => "combobox",
        "list-box" => "listbox",
        "list-box-option" => "option",
        "check-box" => "checkbox",
        "tab-list" => "tablist",
        "text-input" | "text-field" | "text-box" => "textbox",
        "splitter" => "separator",
        other => other,
    }
}

fn rect(v: &Value) -> Option<[f64; 4]> {
    let mut out = [0.0; 4];
    let a = v.as_array().filter(|a| a.len() == 4)?;
    for (o, x) in out.iter_mut().zip(a) {
        *o = x.as_f64()?;
    }
    Some(out)
}

/// `inner` fills most of `outer`.
fn covers(inner: [f64; 4], outer: [f64; 4]) -> bool {
    inner[2] * inner[3] >= 0.8 * outer[2] * outer[3]
}

fn union(a: Option<[f64; 4]>, b: [f64; 4]) -> [f64; 4] {
    let Some(a) = a else { return b };
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
}

/// Turn RUNE's flat element list into nested nodes. Elements with a key are nodes; text in
/// elements without a key belongs to the nearest keyed ancestor.
fn normalize(tree: &Value) -> Vec<Node> {
    let mut a11y = BTreeMap::new();
    let mut stack = vec![&tree["accessibility"]];
    // A scrolling area without a key has no path here, only its bounds.
    let mut views = vec![];
    // Neither has an open modal dialog without a key.
    let mut dialogs = vec![];
    while let Some(v) = stack.pop() {
        if v["role"] == "scroll-view" {
            views.extend(rect(&v["bounds"]));
        }
        let modal = v["states"].as_array().is_some_and(|s| s.iter().any(|x| x == "modal"));
        if modal && v["key"].is_null() {
            dialogs.extend(rect(&v["bounds"]).map(|r| (r, v)));
        }
        if let Some(k) = v["key"].as_str() {
            a11y.insert(k, v);
        }
        stack.extend(v["children"].as_array().into_iter().flatten());
    }

    // `inkBounds` never exceeds the box. RUNE reports the rest as a warning: `overflow: <path> <n>pt …`.
    let spill: BTreeMap<&str, f64> = tree["warnings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|w| {
            let mut words = w.as_str()?.strip_prefix("overflow: ")?.split(' ');
            let (path, by) = (words.next()?, words.next()?.strip_suffix("pt")?);
            w.as_str()?.ends_with("past its box").then_some((path, by.parse().ok()?))
        })
        .collect();

    // (path, parent, node) in document order.
    let mut nodes: Vec<(String, Option<usize>, Node)> = vec![];
    // Scrolling areas without an ID, in the same order.
    let mut areas: Vec<(&str, [f64; 4])> = vec![];
    for e in tree["elements"].as_array().into_iter().flatten() {
        let path = e["path"].as_str().unwrap_or_default();
        let owner = nodes
            .iter()
            .enumerate()
            .filter(|(_, (p, ..))| path.strip_prefix(p.as_str()).is_some_and(|r| r.starts_with('/')))
            .max_by_key(|(_, (p, ..))| p.len())
            .map(|(i, _)| i);
        let within = |p: &str| path.strip_prefix(p).is_some_and(|r| r.starts_with('/'));
        // Areas around the owner itself do not count.
        let depth = owner.map_or(0, |i| nodes[i].0.len());
        let area = areas.iter().rev().find(|(p, _)| p.len() > depth && within(p)).map(|a| a.1);
        let text = e["text"].as_str().filter(|t| !t.is_empty());
        let fill = e["fill"].as_str().filter(|c| !c.ends_with("00")).map(String::from);
        let same = |r: &[f64; 4], v: &[f64; 4]| r.iter().zip(v).all(|(a, b)| (a - b).abs() <= 1.0);
        let place = rect(&e["rect"]).unwrap_or_default();
        let dialog = dialogs.iter().position(|(r, _)| identity(e).is_none() && same(&place, r));
        // The outermost element with these bounds is the dialog. The others are inside it.
        let dialog = dialog.map(|i| (NAMELESS_DIALOG, dialogs.remove(i).1));
        let known = identity(e).map(|id| (id, a11y.get(e["key"].as_str().unwrap_or(id)).copied()));
        let index = if let Some((id, a)) = known.or(dialog.map(|(id, v)| (id, Some(v)))) {
            let a = a.unwrap_or(&Value::Null);
            let has = |s: &str| e[s] == true || a["states"].as_array().is_some_and(|v| v.iter().any(|x| x == s));
            let states = ["checked", "disabled", "expanded", "selected", "invalid", "readonly", "modal"];
            nodes.push((
                path.into(),
                owner,
                Node {
                    id: id.into(),
                    role: role_name(a["role"].as_str().or(e["role"].as_str()).unwrap_or("none")).into(),
                    name: a["name"].as_str().or(e["label"].as_str()).unwrap_or_default().into(),
                    value: a["value"].as_str().map(String::from),
                    bounds: rect(&e["rect"]).unwrap_or_default(),
                    states: states.into_iter().filter(|s| has(s)).map(String::from).collect(),
                    visible: e["opacity"].as_f64().unwrap_or(1.0) > 0.0,
                    focusable: e["focusable"] == true && e["disabled"] != true,
                    focused: e["focused"] == true,
                    clips: e["clips"] == true,
                    scrolls: a["role"] == "scroll-view",
                    scroll_area: area,
                    native: json!({ "path": path }),
                    ..Default::default()
                },
            ));
            Some(nodes.len() - 1)
        } else {
            if let Some(r) = rect(&e["rect"]).filter(|r| e["clips"] == true && views.iter().any(|v| same(r, v))) {
                areas.push((path, r));
            }
            owner
        };
        let Some(node) = index.map(|i| &mut nodes[i].2) else { continue };
        // An inner shape, such as the box of a checkbox, is not what the text stands on.
        if node.background.is_none() && covers(rect(&e["rect"]).unwrap_or_default(), node.bounds) {
            node.background = fill;
        }
        if let Some(t) = text {
            node.text = Some(node.text.take().map_or(t.to_string(), |old| format!("{old} {t}")));
            node.color = e["color"].as_str().map(String::from);
            node.font_size = e["textStyle"]["size"].as_f64();
            node.truncated |= e["textCut"] == true;
            if let Some(mut r) = rect(&e["inkBounds"]) {
                r[2] += spill.get(path).unwrap_or(&0.0);
                // Lines that are scrolled out of sight are not painted.
                if let Some([_, y, _, h]) = area.filter(|_| identity(e).is_none()) {
                    let top = r[1].max(y);
                    (r[1], r[3]) = (top, (r[1] + r[3]).min(y + h) - top);
                }
                if r[3] > 0.0 {
                    node.ink = Some(union(node.ink, r));
                }
            }
        }
    }

    // Children come after their parents, so folding from the end builds the tree.
    let mut roots = vec![];
    while let Some((_, parent, mut node)) = nodes.pop() {
        node.children.reverse();
        match parent {
            Some(p) => nodes[p].2.children.push(node),
            None => roots.push(node),
        }
    }
    roots.reverse();
    roots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scenario_key_has_a_rune_name() {
        // Names RUNE accepts, checked against fe9b5cf. It exits with code 2 on any other.
        let known = [
            "Tab",
            "Enter",
            " ",
            "Escape",
            "ArrowUp",
            "ArrowDown",
            "ArrowLeft",
            "ArrowRight",
            "Home",
            "End",
            "Backspace",
        ];
        for k in KEYS {
            let s = script(&[Step::Key(k.into())], &BTreeMap::new());
            assert!(known.contains(&s.events[0]["name"].as_str().unwrap()), "{k}");
            assert_eq!(s.events[0]["shift"], k == "Shift+Tab");
        }
    }

    #[test]
    fn captures_see_the_action_before_them_and_not_the_one_after() {
        let s = script(
            &[
                Step::Click("a".into()),
                Step::Snapshot("x".into()),
                Step::Type("hello".into()),
                Step::Snapshot("y".into()),
            ],
            &BTreeMap::new(),
        );
        let t = |i: usize| s.events[i]["t"].as_f64().unwrap();
        assert!(t(0) < s.captures[0].1 && s.captures[0].1 < t(1) && t(1) + 0.05 < s.captures[1].1);
    }

    #[test]
    fn a_scrolling_area_without_a_key_is_told_by_its_bounds() {
        let line = |path: &str, y: f64| json!({ "path": path, "rect": [0.0, y, 50.0, 20.0], "text": "x", "inkBounds": [0.0, y, 50.0, 20.0] });
        let mut below = line("root/#0/a", 90.0);
        below["key"] = "a".into();
        let tree = json!({
            "elements": [
                { "path": "root", "key": "root", "rect": [0, 0, 100, 100] },
                { "path": "root/#0", "rect": [0, 10, 100, 50], "clips": true },
                below, line("root/#0/#1", 50.0), line("root/#0/#2", 110.0),
                { "path": "root/b", "key": "b", "rect": [0, 60, 50, 20] }
            ],
            "accessibility": { "children": [{ "role": "scroll-view", "bounds": [0, 10, 100, 50] }] }
        });
        let root = &normalize(&tree)[0];
        let areas: Vec<_> = root.children.iter().map(|n| n.scroll_area).collect();
        assert_eq!(areas, [Some([0.0, 10.0, 100.0, 50.0]), None]);
        // Half of the first line shows, and nothing of the second.
        assert_eq!(root.ink, Some([0.0, 50.0, 50.0, 10.0]));
    }

    #[test]
    fn an_open_dialog_without_a_key_is_in_the_tree() {
        let tree = json!({
            "elements": [
                { "path": "root", "key": "root", "rect": [0, 0, 100, 100] },
                { "path": "layer", "rect": [0, 0, 100, 100] },
                { "path": "layer/#0", "rect": [10, 10, 50, 50], "text": "Sure?" },
                { "path": "layer/#0/#0", "rect": [10, 10, 50, 50] },
                { "path": "layer/#0/#0/yes", "key": "yes", "rect": [20, 20, 20, 20] }
            ],
            "accessibility": { "children": [
                { "role": "dialog", "name": "Delete?", "states": ["modal"], "bounds": [10, 10, 50, 50] }
            ] }
        });
        let roots = normalize(&tree);
        let seen: Vec<_> = roots.iter().map(|n| (n.id.as_str(), n.children.len())).collect();
        assert_eq!(seen, [("root", 0), (NAMELESS_DIALOG, 1)]);
        let dialog = &roots[1];
        assert_eq!((dialog.role.as_str(), dialog.name.as_str()), ("dialog", "Delete?"));
        assert!(dialog.states.contains("modal") && dialog.text.as_deref() == Some("Sure?"));
    }

    #[test]
    fn text_without_a_key_belongs_to_its_keyed_ancestor() {
        let tree = json!({
            "elements": [
                { "path": "root", "key": "root", "rect": [0, 0, 100, 100], "fill": "#0c0d10ff" },
                { "path": "root/save", "key": "save", "rect": [10, 10, 80, 20], "focusable": true, "fill": "#4169e1ff" },
                { "path": "root/save/0", "rect": [20, 12, 40, 16], "text": "Save", "color": "#ffffffff", "inkBounds": [20, 12, 40, 16], "fill": "#00000000" },
                { "path": "root/saved", "key": "saved", "rect": [10, 40, 80, 20] }
            ],
            "warnings": ["overflow: root/save/0 12.5pt unwrapped text past its box", "overflow: root 3.0pt past its parent"],
            "accessibility": { "children": [{ "key": "save", "role": "button", "name": "Save", "states": ["disabled"] }] }
        });
        let roots = normalize(&tree);
        assert_eq!(roots.len(), 1);
        let ids: Vec<_> = roots[0].children.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, ["save", "saved"]);
        let save = &roots[0].children[0];
        assert_eq!(
            (save.role.as_str(), save.text.as_deref(), save.ink),
            ("button", Some("Save"), Some([20.0, 12.0, 52.5, 16.0]))
        );
        assert!(save.states.contains("disabled") && save.background.as_deref() == Some("#4169e1ff"));
    }
}
