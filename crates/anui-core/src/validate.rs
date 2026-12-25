//! Judge what a scenario showed: layout, contrast, names, focus and token use. Every finding says
//! where, how much, and what to try.

use crate::contract::*;
use crate::install::token_source;
use crate::project::Project;
use crate::tokens::{self, Rgba, Value, contrast};
use crate::verify::{self, RunReport};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Check {
    /// Something sticks out of its container or the window.
    Overflow,
    /// Text is cut off.
    Clipping,
    /// Two things that should be apart cover each other.
    Overlap,
    /// Text is too faint for WCAG 2 AA.
    Contrast,
    /// A control has no role or accessible name.
    Name,
    /// The Tab key misses a control, or jumps backward.
    FocusOrder,
    /// Focus cannot be seen.
    FocusVisible,
    /// A color or text size that is not a design token.
    Tokens,
    /// axe-core rules, for React.
    AxeRules,
    /// The image differs from the accepted one.
    Baseline,
}

impl Check {
    pub const ALL: [Check; 10] = [
        Check::Overflow,
        Check::Clipping,
        Check::Overlap,
        Check::Contrast,
        Check::Name,
        Check::FocusOrder,
        Check::FocusVisible,
        Check::Tokens,
        Check::AxeRules,
        Check::Baseline,
    ];

    /// Why a target cannot run this check.
    pub fn unsupported(self, target: Target) -> Option<&'static str> {
        match (self, target) {
            (Check::AxeRules, Target::Qml | Target::Rune) => {
                Some("axe-core reads web pages only; ANUI's own checks still ran")
            }
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Finding {
    pub check: Check,
    /// ID of the element at fault.
    pub element: String,
    pub scenario: String,
    pub snapshot: String,
    /// What is wrong, with the measurement.
    pub message: String,
    /// What to try first.
    pub repair: String,
    /// Where the element's ID appears in the project, as `file:line`, most likely place first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CheckReport {
    pub check: Check,
    pub status: Status,
    /// Findings, or the reason it did not run.
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Validation {
    pub schema_version: u32,
    pub target: Target,
    pub status: Status,
    pub checks: Vec<CheckReport>,
    pub findings: Vec<Finding>,
    pub runs: Vec<RunReport>,
}

/// Most stops of the Tab walk. A view with more controls is reported as only partly walked.
const MAX_STOPS: usize = 40;

/// Play the scenarios, walk through each fixture with the Tab key, and check everything seen.
pub fn validate(project: &Project, scenarios: &[Scenario], accept_baseline: bool) -> Result<Validation> {
    let target = project.config.target;
    let set = tokens::load(&token_source(project)?)?;
    let palette = Palette::new(&set);
    let themed = project.config.tokens.is_some()
        || tokens::emit(&set, target).iter().any(|f| project.root.join(project.config.dir()).join(f.path).is_file());
    let mut findings: Vec<Finding> = vec![];
    let mut runs = vec![];
    let mut baseline = (0, 0); // compared, missing
    let mut walk_gap = None;
    let app = verify::build(project)?;
    let played =
        verify::parallel(scenarios, |s| Ok((verify::play(project, &app, s, true)?, tab_walk(project, &app, s)?)))?;
    for (scenario, (report, walk)) in scenarios.iter().zip(played) {
        let mut add = |snapshot: &str, list: Vec<(Check, String, String, String)>| {
            findings.extend(list.into_iter().map(|(check, element, message, repair)| Finding {
                check,
                sources: vec![],
                element,
                scenario: scenario.id.clone(),
                snapshot: snapshot.into(),
                message,
                repair,
            }));
        };
        for s in &report.snapshots {
            let tree: Tree = read_json(&project.root.join(&s.tree))?;
            let mut faults = inspect(&tree, &palette);
            faults.retain(|f| themed || f.0 != Check::Tokens);
            add(&s.name, faults);
            add(
                &s.name,
                s.rules
                    .iter()
                    .map(|r| (Check::AxeRules, r.element.clone(), format!("{}: {}", r.rule, r.message), r.help.clone()))
                    .collect(),
            );
            match compare_baseline(project, scenario, s, accept_baseline)? {
                Baseline::Missing => baseline.1 += 1,
                Baseline::Same => baseline.0 += 1,
                Baseline::Different(message) => {
                    baseline.0 += 1;
                    let repair =
                        "look at both images; if the new one is right, run again with --accept-baseline".to_string();
                    add(
                        &s.name,
                        vec![(
                            Check::Baseline,
                            tree.roots.first().map_or(String::new(), |r| r.id.clone()),
                            message,
                            repair,
                        )],
                    );
                }
            }
        }
        walk_gap = walk_gap.or(walk.gap);
        add("tab-walk", walk.findings);
        runs.push(report);
    }

    // The same fault in several snapshots is one fault.
    let mut seen = BTreeSet::new();
    findings.retain(|f| seen.insert((f.check, f.element.clone(), f.scenario.clone())));
    let sources = SourceIndex::read(project);
    for f in &mut findings {
        f.sources = sources.find(&f.element);
    }

    let snapshots: usize = runs.iter().map(|r| r.snapshots.len()).sum();
    let checks: Vec<_> = Check::ALL
        .into_iter()
        .map(|check| {
            let count = findings.iter().filter(|f| f.check == check).count();
            let walk = matches!(check, Check::FocusOrder | Check::FocusVisible);
            let (status, detail) = if let Some(why) = check.unsupported(target) {
                (Status::Unsupported, why.to_string())
            } else if count > 0 {
                (Status::Fail, format!("{count} found"))
            } else if check == Check::Baseline && baseline.0 == 0 {
                (Status::NotRun, "no accepted images yet; run with --accept-baseline once they look right".into())
            } else if check == Check::Baseline && baseline.1 > 0 {
                (Status::NotRun, format!("{} images have no accepted version", baseline.1))
            } else if check == Check::Tokens && !themed {
                let why =
                    "this project does not use ANUI's theme; add a component, or name your own `tokens` in anui.json";
                (Status::NotRun, why.into())
            } else if !walk && snapshots == 0 {
                (Status::NotRun, "the scenarios take no snapshot".into())
            } else if let Some(gap) = walk_gap.as_ref().filter(|_| walk) {
                (Status::NotRun, gap.clone())
            } else {
                (Status::Pass, String::new())
            };
            CheckReport { check, status, detail }
        })
        .collect();
    // No shortcuts: a check that did not run keeps the summary from saying `pass`.
    let status = Status::combine(checks.iter().map(|c| c.status).chain(runs.iter().map(|r| r.status)));
    Ok(Validation { schema_version: SCHEMA_VERSION, target, status, checks, findings, runs })
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read_to_string(path).context("io.read", path.display())?;
    serde_json::from_str(&text).context("io.read", path.display())
}

type Raw = (Check, String, String, String);

/// Colors and text sizes of every theme.
struct Palette {
    colors: BTreeSet<[u8; 4]>,
    sizes: Vec<f64>,
}

impl Palette {
    fn new(set: &tokens::TokenSet) -> Self {
        let all = set.base.iter().chain(set.axes.iter().flat_map(|a| a.variants.iter().flat_map(|v| &v.1)));
        let mut p = Palette { colors: BTreeSet::new(), sizes: vec![] };
        for t in all {
            match &t.value {
                Value::Color(c) => {
                    p.colors.insert(c.0);
                }
                Value::Typography(s) => p.sizes.push(s.size),
                _ => {}
            }
        }
        p
    }

    /// Exact, or one step off, because targets convert colors with floating point numbers.
    fn has(&self, c: Rgba) -> bool {
        self.colors.iter().any(|t| t.iter().zip(c.0).all(|(a, b)| a.abs_diff(b) <= 1))
    }
}

/// Things that cover others on purpose.
fn is_layer(n: &Node) -> bool {
    ["dialog", "alertdialog", "listbox", "status", "alert", "tooltip", "menu"].contains(&n.role.as_str())
}

/// Checks that need one tree only.
fn inspect(tree: &Tree, palette: &Palette) -> Vec<Raw> {
    let mut out = vec![];
    let window = [0.0, 0.0, f64::from(tree.viewport.width), f64::from(tree.viewport.height)];
    let roots = front(tree);
    for root in &roots {
        let top = Around { container: None, clip: None, moved: false, background: None };
        visit(root, top, window, palette, &mut out);
    }
    overlaps(&roots, &mut out);
    out
}

/// What can be used now. While a dialog is open, everything behind it is dimmed and out of reach.
fn front(tree: &Tree) -> Vec<&Node> {
    // One that stays in the tree while it is closed is not visible.
    match tree.walk().filter(|n| n.visible && ["dialog", "alertdialog"].contains(&n.role.as_str())).last() {
        Some(d) => vec![d],
        None => tree.roots.iter().collect(),
    }
}

#[derive(Clone, Copy)]
struct Around<'a> {
    /// Name and bounds of what should hold the element, and whether it scrolls.
    container: Option<(&'a str, [f64; 4], bool)>,
    /// Bounds of the nearest ancestor that hides what sticks out.
    clip: Option<[f64; 4]>,
    /// Something around it scrolls or clips, so a layer in it may be out of the window for now.
    moved: bool,
    background: Option<Rgba>,
}

fn visit<'a>(n: &'a Node, mut around: Around<'a>, window: [f64; 4], palette: &Palette, out: &mut Vec<Raw>) {
    if !n.visible {
        return;
    }
    if let Some(area) = n.scroll_area {
        // A page that scrolls as a whole is as large as the window, and nothing else cuts it off.
        let page = area == window;
        around.container = Some((if page { "the window" } else { "the scrolling area around it" }, area, true));
        around.clip = (!page).then_some(area).or(around.clip);
        around.moved = true;
    }
    // What a clipping element does not show cannot stick out.
    // Above and below, text is measured with its line spacing, which is empty.
    let leading = 0.25 * n.font_size.unwrap_or(0.0);
    let ink = n.ink.filter(|_| !n.clips).map(|[x, y, w, h]| {
        let leading = leading.min(h / 2.0);
        [x, y + leading, w, (h - 2.0 * leading).max(1.0)]
    });
    let shown = ink.map_or(n.bounds, |ink| union(n.bounds, ink));
    // Layers leave their container on purpose, but not the window.
    let container = around.container.filter(|_| !is_layer(n));
    let inside = container.map_or(("the window", window), |(name, bounds, _)| (name, bounds));
    let mut beyond = excess(shown, inside.1);
    // What scrolls can be reached. A layer inside a clipping element may be scrolled out of the window.
    if container.is_some_and(|(.., scrolls)| scrolls) || is_layer(n) && around.moved {
        (beyond[1], beyond[3]) = (0.0, 0.0);
    }
    let own_ink = ink.map_or([0.0; 4], |ink| excess(ink, n.bounds));
    if let Some((side, by)) = worst(beyond) {
        let message = format!("`{}` extends {by:.0} px beyond the {side} of `{}`", n.id, inside.0);
        if around.clip.is_some_and(|c| excess(shown, c).iter().any(|e| *e > SLACK)) {
            out.push((
                Check::Clipping,
                n.id.clone(),
                format!("{message}, where it is cut off"),
                "make the container larger, or let it scroll and make sure the rest can be reached".into(),
            ));
        } else {
            let repair = match (n.ink.is_some(), side) {
                _ if is_layer(n) => "limit its size to the window, and let its content scroll",
                (true, "left" | "right") => {
                    "let the text wrap, shorten it, or give it a width; in a row, let it shrink"
                }
                (_, "left" | "right") => "remove the fixed width, or let the item shrink",
                _ => "let the container grow with its content, or let it scroll",
            };
            out.push((Check::Overflow, n.id.clone(), message, repair.into()));
        }
    } else if let Some((side, by)) = worst(own_ink) {
        out.push((
            Check::Overflow,
            n.id.clone(),
            format!("the text of `{}` paints {by:.0} px beyond its {side} edge", n.id),
            "let the text wrap, or make the element larger".into(),
        ));
    }
    if n.truncated {
        out.push((
            Check::Clipping,
            n.id.clone(),
            format!("the text of `{}` is cut off", n.id),
            "let it wrap, give it more space, or shorten it".into(),
        ));
    }

    let color = |c: &Option<String>| c.as_deref().and_then(Rgba::parse);
    if let Some(bg) = color(&n.background) {
        around.background = Some(around.background.map_or(bg, |under| bg.over(under)));
        if !palette.has(bg) {
            let hex = n.background.as_deref().unwrap_or_default();
            out.push((
                Check::Tokens,
                n.id.clone(),
                format!("the fill {hex} of `{}` is not a token", n.id),
                "use a color from the theme".into(),
            ));
        }
    }
    if let (Some(ink), true) = (color(&n.color), n.text.is_some()) {
        if !palette.has(ink) {
            let hex = n.color.as_deref().unwrap_or_default();
            out.push((
                Check::Tokens,
                n.id.clone(),
                format!("the text color {hex} of `{}` is not a token", n.id),
                "use a color from the theme".into(),
            ));
        }
        if let Some(size) = n.font_size.filter(|s| palette.sizes.iter().all(|t| (t - s).abs() > 0.1)) {
            out.push((
                Check::Tokens,
                n.id.clone(),
                format!("the text size {size} of `{}` is not a token", n.id),
                "use a text style from the theme".into(),
            ));
        }
        // WCAG exempts disabled controls.
        if let Some(bg) = around.background.filter(|_| !n.states.contains("disabled")) {
            let ratio = contrast(ink, bg);
            let min = if n.font_size.unwrap_or(0.0) >= 24.0 { 3.0 } else { 4.5 };
            if ratio < min {
                out.push((
                    Check::Contrast,
                    n.id.clone(),
                    format!(
                        "the text of `{}` has a contrast of {:.2}:1, below {min}:1",
                        n.id,
                        (ratio * 100.0).floor() / 100.0
                    ),
                    "use `text`, `text-muted` or another token made for this background".into(),
                ));
            }
        }
    }
    if n.focusable && !n.states.contains("disabled") {
        let what = match (n.role.as_str(), n.name.trim()) {
            ("none" | "", _) => Some("has no role, so assistive technology cannot say what it is"),
            (_, "") => Some("has no accessible name"),
            _ => None,
        };
        if let Some(what) = what {
            out.push((
                Check::Name,
                n.id.clone(),
                format!("`{}` can be focused but {what}", n.id),
                "give it a label; for an icon-only control, use icon-button".into(),
            ));
        }
    }

    around.container = Some((&n.id, n.bounds, n.scrolls));
    if n.clips {
        (around.clip, around.moved) = (Some(n.bounds), true);
    }
    for c in &n.children {
        visit(c, around, window, palette, out);
    }
}

/// Rounding differences between a target's layout and its paint.
const SLACK: f64 = 1.0;

/// How far `a` sticks out of `b`: left, top, right, bottom.
fn excess(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [b[0] - a[0], b[1] - a[1], a[0] + a[2] - b[0] - b[2], a[1] + a[3] - b[1] - b[3]]
}

fn worst(e: [f64; 4]) -> Option<(&'static str, f64)> {
    let sides = ["left", "top", "right", "bottom"];
    let all = sides.into_iter().zip(e).filter(|(_, by)| *by > SLACK);
    all.max_by(|a, b| a.1.total_cmp(&b.1))
}

fn union(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    [x, y, (a[0] + a[2]).max(b[0] + b[2]) - x, (a[1] + a[3]).max(b[1] + b[3]) - y]
}

/// The part that both cover. Its size is zero or less if they are apart.
fn common(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    let (x, y) = (a[0].max(b[0]), a[1].max(b[1]));
    [x, y, (a[0] + a[2]).min(b[0] + b[2]) - x, (a[1] + a[3]).min(b[1] + b[3]) - y]
}

/// Controls and texts that cover each other without one containing the other.
fn overlaps(roots: &[&Node], out: &mut Vec<Raw>) {
    type Shown<'a> = (&'a Node, Vec<&'a str>, [f64; 4]);
    fn collect<'a>(n: &'a Node, clip: Option<[f64; 4]>, path: &mut Vec<&'a str>, all: &mut Vec<Shown<'a>>) {
        if !n.visible || is_layer(n) && !path.is_empty() {
            return;
        }
        path.push(&n.id);
        let within = |b: [f64; 4]| clip.map_or(b, |c| common(b, c));
        let clip = n.scroll_area.map(within).or(clip);
        if n.focusable || n.text.is_some() {
            // Text only takes the space it paints; its box may be much wider.
            let area = if n.focusable { n.bounds } else { n.ink.unwrap_or(n.bounds) };
            all.push((n, path.clone(), clip.map_or(area, |c| common(area, c))));
        }
        let clip = if n.clips { Some(clip.map_or(n.bounds, |c| common(n.bounds, c))) } else { clip };
        n.children.iter().for_each(|c| collect(c, clip, path, all));
        path.pop();
    }
    let mut all = vec![];
    roots.iter().filter(|r| roots.len() == 1 || !is_layer(r)).for_each(|r| collect(r, None, &mut vec![], &mut all));
    for (i, (a, path_a, x)) in all.iter().enumerate() {
        for (b, path_b, y) in &all[i + 1..] {
            if path_a.contains(&b.id.as_str()) || path_b.contains(&a.id.as_str()) {
                continue;
            }
            let [.., w, h] = common(*x, *y);
            if w > SLACK && h > SLACK {
                out.push((
                    Check::Overlap,
                    b.id.clone(),
                    format!("`{}` covers {w:.0}x{h:.0} px of `{}`", b.id, a.id),
                    "remove absolute positions or negative margins, or add a gap; if one is meant to float, make it a dialog, select or toast".into(),
                ));
            }
        }
    }
    // Popups that a person opened close again. A message comes by itself, and stays in the way.
    for m in roots.iter().flat_map(|r| r.walk()).filter(|n| n.visible && ["status", "alert"].contains(&n.role.as_str()))
    {
        // Its box may be a wide invisible frame, so only what it paints counts.
        let painted: Vec<[f64; 4]> = m
            .walk()
            .filter(|n| n.visible)
            .filter_map(|n| if n.background.is_some() { Some(n.bounds) } else { n.ink })
            .collect();
        let covered: Vec<String> = all
            .iter()
            .filter(|(c, path, _)| c.focusable && !path.contains(&m.id.as_str()) && c.walk().all(|n| n.id != m.id))
            .filter(|(.., area)| {
                painted.iter().any(|p| {
                    let [.., w, h] = common(*area, *p);
                    w > SLACK && h > SLACK
                })
            })
            .map(|(c, ..)| format!("`{}`", c.id))
            .collect();
        if !covered.is_empty() {
            out.push((
                Check::Overlap,
                m.id.clone(),
                format!("the message `{}` covers {}, so a click there misses", m.id, covered.join(", ")),
                "show messages where no control is, or keep room for them".into(),
            ));
        }
    }
}

struct Walk {
    findings: Vec<Raw>,
    /// Why part of the walk is missing.
    gap: Option<String>,
}

/// What Tab should reach in a view. Arrow keys move inside lists and menus.
fn tab_stops(tree: &Tree) -> Vec<&Node> {
    fn collect<'a>(n: &'a Node, out: &mut Vec<&'a Node>) {
        if n.visible && !["listbox", "menu"].contains(&n.role.as_str()) {
            if n.focusable && !n.states.contains("disabled") {
                out.push(n);
            }
            n.children.iter().for_each(|c| collect(c, out));
        }
    }
    let mut out = vec![];
    front(tree).into_iter().for_each(|r| collect(r, &mut out));
    out
}

/// Walk the view the scenario ends in, and the first one if it has controls that the last one lacks.
fn tab_walk(project: &Project, app: &verify::App, scenario: &Scenario) -> Result<Walk> {
    let look = |name: &str| Step::Snapshot(name.into());
    // Snapshots and expectations stay in, because each waits until the view is still.
    let rename =
        |(i, s): (usize, &Step)| if let Step::Snapshot(_) = s { look(&format!("step-{i}")) } else { s.clone() };
    let acts = scenario.steps.iter().any(|s| !matches!(s, Step::Snapshot(_) | Step::Expect(_)));
    let moves: Vec<Step> = scenario.steps.iter().enumerate().filter(|_| acts).map(rename).collect();
    let mut steps = vec![look("first")];
    if !moves.is_empty() {
        steps.extend(moves.iter().cloned().chain([look("last")]));
    }
    let short = scenario.id.chars().take(50).collect::<String>();
    let probe = Scenario { id: format!("{}-focus", short.trim_end_matches('-')), steps, ..scenario.clone() };
    let seen = verify::play(project, app, &probe, false)?;
    let trees: Vec<Tree> =
        seen.snapshots.iter().map(|s| read_json(&project.root.join(&s.tree))).collect::<Result<_>>()?;
    let mut out = Walk { findings: vec![], gap: None };
    let (Some(first), last) = (trees.first(), trees.get(snapshots(&moves) + 1)) else {
        out.gap = Some(format!("the first view of `{}` could not be read", scenario.id));
        return Ok(out);
    };
    if last.is_none() && !moves.is_empty() {
        out.gap = Some(format!("the steps of `{}` did not finish, so its last view was not visited", scenario.id));
    }
    if last.is_none_or(|l| tab_stops(first).iter().any(|n| tab_stops(l).iter().all(|m| m.id != n.id))) {
        walk_view(project, app, &probe, &[], first, &mut out)?;
    }
    if let Some(last) = last {
        walk_view(project, app, &Scenario { id: format!("{}-end", probe.id), ..probe }, &moves, last, &mut out)?;
    }
    Ok(out)
}

fn snapshots(steps: &[Step]) -> usize {
    steps.iter().filter(|s| matches!(s, Step::Snapshot(_))).count()
}

/// Press Tab until the focus comes around, and compare the stops with what can be focused.
fn walk_view(
    project: &Project,
    app: &verify::App,
    scenario: &Scenario,
    moves: &[Step],
    view: &Tree,
    out: &mut Walk,
) -> Result<()> {
    let wanted = tab_stops(view);
    let Some(home) = wanted.first() else { return Ok(()) };
    // A group with arrow keys, such as a sidebar, has one stop for all its items.
    let group = |id: &str| {
        let owner = view.walk().find(|n| n.children.iter().any(|c| c.id == id && c.role == "tab"));
        owner.map(|o| o.id.clone()).unwrap_or(id.to_string())
    };
    // One more shows that the focus moves on. Browsers also have a stop outside of the page.
    let mut stops = (wanted.len() + 2).min(MAX_STOPS);
    let (report, trees, whole) = loop {
        let mut steps = [moves, &[Step::Snapshot("stop-0".into())]].concat();
        for i in 1..=stops {
            steps.extend([Step::Key("Tab".into()), Step::Snapshot(format!("stop-{i}"))]);
        }
        let report = verify::play(project, app, &Scenario { steps, ..scenario.clone() }, false)?;
        let shots = &report.snapshots[snapshots(moves).min(report.snapshots.len())..];
        let trees: Vec<Tree> = shots.iter().map(|s| read_json(&project.root.join(&s.tree))).collect::<Result<_>>()?;
        let ids: Vec<&str> = trees.iter().filter_map(|t| t.walk().find(|n| n.focused)).map(|n| n.id.as_str()).collect();
        let reached: BTreeSet<String> = ids.iter().map(|id| group(id)).collect();
        let around = ids.iter().collect::<BTreeSet<_>>().len() < ids.len();
        let whole = around || wanted.iter().all(|n| reached.contains(&group(&n.id)));
        // Controls without an ID take stops that nobody counted.
        if whole || stops == MAX_STOPS || trees.len() <= stops {
            break (report, trees, whole);
        }
        stops = MAX_STOPS;
    };
    let focused: Vec<Option<&Node>> = trees.iter().map(|t| t.walk().find(|n| n.focused)).collect();
    let reached: BTreeSet<String> = focused.iter().flatten().map(|n| group(&n.id)).collect();
    if whole {
        // What disappears during the walk, such as a message, cannot be missed.
        let left: BTreeSet<&str> =
            trees.last().map(tab_stops).unwrap_or_default().iter().map(|n| n.id.as_str()).collect();
        for n in wanted.iter().filter(|n| left.contains(n.id.as_str()) && !reached.contains(&group(&n.id))) {
            out.findings.push((
                Check::FocusOrder,
                n.id.clone(),
                format!("Tab never reaches `{}`", n.id),
                "check for a focus trap before it, and that it takes part in the Tab order".into(),
            ));
        }
    } else {
        out.gap =
            Some(format!("the Tab walk of `{}` ended after {} stops", scenario.id, trees.len().saturating_sub(1)));
    }
    let mut visited = BTreeSet::new();
    for (i, pair) in focused.windows(2).enumerate() {
        let (Some(a), Some(b)) = (pair[0], pair[1]) else { continue };
        visited.insert(a.id.clone());
        // Coming around to the start is no jump.
        if visited.contains(&b.id) {
            break;
        }
        // After other steps the walk may begin in the middle, and come around to a new control.
        if !moves.is_empty() && group(&b.id) == group(&home.id) {
            continue;
        }
        if let Some(way) = backward(a.bounds, b.bounds) {
            out.findings.push((
                Check::FocusOrder,
                b.id.clone(),
                format!("Tab goes from `{}` {way} to `{}`, against the reading order (stop {})", a.id, b.id, i + 1),
                "put the elements in the order in which they are read, and do not reorder them visually".into(),
            ));
        }
    }

    let image = |i: usize| Image::read(&project.root.join(&report.snapshots[snapshots(moves) + i].image));
    let mut checked = BTreeSet::new();
    for i in 1..focused.len() {
        let Some(n) = focused[i].filter(|n| checked.insert(n.id.clone())) else { continue };
        // Compare with a neighboring stop where something else has the focus.
        let other =
            [i - 1, i + 1].into_iter().find(|j| focused.get(*j).is_some_and(|f| f.is_none_or(|m| m.id != n.id)));
        let Some(other) = other else { continue };
        let around = [n.bounds[0] - 6.0, n.bounds[1] - 6.0, n.bounds[2] + 12.0, n.bounds[3] + 12.0];
        if image(i)?.differing(&image(other)?, Some(around))? < 8 {
            out.findings.push((
                Check::FocusVisible,
                n.id.clone(),
                format!("`{}` looks the same with and without focus", n.id),
                "show a focus ring that stands out from what is around it, and do not remove outlines".into(),
            ));
        }
    }
    Ok(())
}

/// How a step from `a` to `b` goes against the reading order: up in a column, or left in a row.
// shortcut: layouts that read from right to left are reported too; add the direction to the tree when one is needed.
fn backward(a: [f64; 4], b: [f64; 4]) -> Option<&'static str> {
    let same_column = b[0] < a[0] + a[2] && a[0] < b[0] + b[2];
    // A tall neighbor, such as a list next to a form, is another column and not the same row.
    let holds = |a: [f64; 4], b: [f64; 4]| (a[1]..=a[1] + a[3]).contains(&(b[1] + b[3] / 2.0));
    if same_column && b[1] + b[3] <= a[1] + SLACK {
        Some("up")
    } else if b[0] + b[2] <= a[0] + SLACK && holds(a, b) && holds(b, a) {
        Some("left")
    } else {
        None
    }
}

/// 8-bit RGBA image.
struct Image {
    width: usize,
    height: usize,
    data: Vec<u8>,
}

impl Image {
    fn read(path: &Path) -> Result<Image> {
        let file = std::fs::File::open(path).context("io.read", path.display())?;
        let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
        decoder.set_transformations(png::Transformations::normalize_to_color8() | png::Transformations::ALPHA);
        let mut reader = decoder.read_info().context("image.invalid", path.display())?;
        let size =
            reader.output_buffer_size().ok_or_else(|| Diagnostic::new("image.invalid", "the image is too large"))?;
        let mut data = vec![0; size];
        let info = reader.next_frame(&mut data).context("image.invalid", path.display())?;
        data.truncate(info.buffer_size());
        if info.color_type == png::ColorType::GrayscaleAlpha {
            data = data.as_chunks::<2>().0.iter().flat_map(|[v, a]| [*v, *v, *v, *a]).collect();
        }
        Ok(Image { width: info.width as usize, height: info.height as usize, data })
    }

    /// Pixels that differ by more than anti-aliasing noise, in the whole image or one area.
    fn differing(&self, other: &Image, area: Option<[f64; 4]>) -> Result<usize> {
        if (self.width, self.height) != (other.width, other.height) {
            return Err(Diagnostic::new(
                "image.size",
                format!("{}x{} against {}x{}", self.width, self.height, other.width, other.height),
            )
            .into());
        }
        let [x, y, w, h] = area.unwrap_or([0.0, 0.0, self.width as f64, self.height as f64]);
        let range = |from: f64, len: f64, max: usize| {
            (from.max(0.0) as usize).min(max)..((from + len).max(0.0) as usize).min(max)
        };
        let mut count = 0;
        for row in range(y, h, self.height) {
            for col in range(x, w, self.width) {
                let i = (row * self.width + col) * 4;
                count +=
                    usize::from(self.data[i..i + 4].iter().zip(&other.data[i..i + 4]).any(|(a, b)| a.abs_diff(*b) > 8));
            }
        }
        Ok(count)
    }
}

enum Baseline {
    Missing,
    Same,
    Different(String),
}

/// Share of pixels that may differ from an accepted image.
const TOLERANCE: f64 = 0.001;

fn compare_baseline(project: &Project, scenario: &Scenario, s: &verify::Snapshot, accept: bool) -> Result<Baseline> {
    let new = project.root.join(&s.image);
    let dir = project.root.join(".anui/baselines").join(&scenario.id);
    let old = dir.join(format!("{}.png", s.name));
    if accept {
        std::fs::create_dir_all(&dir).context("io.write", dir.display())?;
        std::fs::copy(&new, &old).context("io.write", old.display())?;
        return Ok(Baseline::Same);
    }
    if !old.is_file() {
        return Ok(Baseline::Missing);
    }
    let (a, b) = (Image::read(&old)?, Image::read(&new)?);
    if (a.width, a.height) != (b.width, b.height) {
        return Ok(Baseline::Different(format!(
            "the image is {}x{}, the accepted one {}x{}",
            b.width, b.height, a.width, a.height
        )));
    }
    let share = a.differing(&b, None)? as f64 / (a.width * a.height) as f64;
    if share <= TOLERANCE {
        return Ok(Baseline::Same);
    }
    Ok(Baseline::Different(format!(
        "{:.2}% of the pixels differ from the accepted image (allowed: {:.1}%)",
        share * 100.0,
        TOLERANCE * 100.0
    )))
}

/// Where IDs appear in the project's own files.
struct SourceIndex {
    files: Vec<(String, String)>,
}

impl SourceIndex {
    fn read(project: &Project) -> SourceIndex {
        let mut files = vec![];
        let mut todo: Vec<PathBuf> = vec![project.root.clone()];
        while let Some(dir) = todo.pop() {
            for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let (path, name) = (e.path(), e.file_name().to_string_lossy().into_owned());
                if e.file_type().is_ok_and(|t| t.is_dir()) {
                    if !name.starts_with('.') && !["node_modules", "target", "dist", "build"].contains(&name.as_str()) {
                        todo.push(path);
                    }
                } else if [".tsx", ".jsx", ".qml", ".rs", ".ui.json"].iter().any(|x| name.ends_with(x))
                    && let Ok(text) = std::fs::read_to_string(&path)
                {
                    files.push((project.relative(&path), text));
                }
            }
        }
        // A specification is the place to change; installed components are the last place to look.
        let dir = format!("{}/", project.config.dir());
        files.sort_by_key(|(p, _)| (!p.ends_with(".ui.json"), p.starts_with(&dir), p.clone()));
        SourceIndex { files }
    }

    /// At most three places. IDs are unique in a view, but a project may have several views.
    fn find(&self, id: &str) -> Vec<String> {
        // Inner parts, such as `email-error`, belong to the component named by the first part.
        let mut candidate = id;
        loop {
            let quoted = [format!("\"{candidate}\""), format!("'{candidate}'")];
            let places = self.files.iter().flat_map(|(path, text)| {
                let lines = text.lines().enumerate().filter(|(_, l)| quoted.iter().any(|q| l.contains(q)));
                lines.map(move |(i, _)| format!("{path}:{}", i + 1))
            });
            let found: Vec<_> = places.take(3).collect();
            if !found.is_empty() {
                return found;
            }
            match candidate.rsplit_once('-') {
                Some((shorter, _)) => candidate = shorter,
                None => return vec![],
            }
        }
    }
}

/// Findings per check, for summaries.
pub fn count(findings: &[Finding]) -> BTreeMap<Check, usize> {
    findings.iter().fold(BTreeMap::new(), |mut m, f| {
        *m.entry(f.check).or_default() += 1;
        m
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, bounds: [f64; 4]) -> Node {
        Node { id: id.into(), role: "group".into(), bounds, visible: true, ..Default::default() }
    }

    fn found(roots: Vec<Node>) -> Vec<(Check, String)> {
        let set = tokens::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../registry/tokens/anui.resolver.json"))
            .unwrap();
        let tree =
            Tree { schema_version: 1, target: Target::React, viewport: Viewport { width: 200, height: 100 }, roots };
        inspect(&tree, &Palette::new(&set)).into_iter().map(|f| (f.0, f.1)).collect()
    }

    fn text(id: &str, bounds: [f64; 4], ink: [f64; 4]) -> Node {
        Node {
            text: Some("x".into()),
            ink: Some(ink),
            color: Some("#f4f4f5ff".into()),
            font_size: Some(14.0),
            ..node(id, bounds)
        }
    }

    fn page(children: Vec<Node>) -> Vec<Node> {
        vec![Node { children, background: Some("#0c0d10ff".into()), ..node("root", [0.0, 0.0, 200.0, 100.0]) }]
    }

    #[test]
    fn layout_faults_are_told_apart_from_intended_layers() {
        let ok = text("a", [0.0, 0.0, 200.0, 20.0], [0.0, 0.0, 50.0, 20.0]);
        assert_eq!(found(page(vec![ok.clone()])), []);
        // Ink beyond the box, although the box itself fits.
        let long = text("a", [0.0, 0.0, 200.0, 20.0], [0.0, 0.0, 260.0, 20.0]);
        assert_eq!(found(page(vec![long.clone()])), [(Check::Overflow, "a".into())]);
        // The same text inside a clipping box is cut off instead.
        let clip = Node { clips: true, children: vec![long], ..node("box", [0.0, 0.0, 200.0, 50.0]) };
        assert_eq!(found(page(vec![clip])), [(Check::Clipping, "a".into())]);

        let over = text("b", [40.0, 5.0, 100.0, 20.0], [40.0, 5.0, 50.0, 20.0]);
        assert_eq!(found(page(vec![ok.clone(), over.clone()])), [(Check::Overlap, "b".into())]);
        // Boxes may cross while the painted texts do not.
        let apart = text("b", [40.0, 5.0, 100.0, 20.0], [80.0, 5.0, 50.0, 20.0]);
        assert_eq!(found(page(vec![ok, apart])), []);
        // A dialog covers the page on purpose, and hides faults behind it.
        let mut roots = page(vec![over.clone(), Node { id: "c".into(), ..over }]);
        roots.push(Node {
            role: "dialog".into(),
            background: Some("#1e2128ff".into()),
            ..node("d", [20.0, 0.0, 100.0, 50.0])
        });
        assert_eq!(found(roots.clone()), []);
        let dialog = roots.pop().unwrap();
        roots.push(Node { role: "alertdialog".into(), ..dialog.clone() });
        assert_eq!(found(roots.clone()), []);
        // One that is closed but still in the tree hides nothing.
        *roots.last_mut().unwrap() = Node { visible: false, ..dialog };
        assert!(!found(roots).is_empty());
        // Not even a dialog may leave the window.
        let mut roots = page(vec![]);
        roots.push(Node { role: "dialog".into(), ..node("d", [20.0, -30.0, 100.0, 160.0]) });
        assert_eq!(found(roots), [(Check::Overflow, "d".into())]);
    }

    #[test]
    fn a_message_must_not_cover_controls() {
        let save = |x: f64| Node {
            focusable: true,
            name: "Save".into(),
            role: "button".into(),
            ..node("save", [x, 60.0, 50.0, 30.0])
        };
        let panel = Node { background: Some("#1e2128ff".into()), ..node("panel", [100.0, 50.0, 90.0, 40.0]) };
        // The frame is as wide as the window, but paints nothing itself.
        let message = Node { role: "status".into(), children: vec![panel], ..node("saved", [0.0, 50.0, 200.0, 40.0]) };
        assert_eq!(found(page(vec![save(120.0), message.clone()])), [(Check::Overlap, "saved".into())]);
        assert_eq!(found(page(vec![save(10.0), message.clone()])), []);
        // Its own button is meant to be there.
        let own = Node { children: vec![save(120.0)], ..message };
        assert_eq!(found(page(vec![own])), []);
    }

    #[test]
    fn backward_steps_are_told_apart_from_a_new_column() {
        let at = |x: f64, y: f64| [x, y, 50.0, 30.0];
        assert_eq!(backward(at(0.0, 60.0), at(0.0, 0.0)), Some("up"));
        assert_eq!(backward(at(100.0, 0.0), at(0.0, 0.0)), Some("left"));
        assert_eq!(backward(at(0.0, 0.0), at(100.0, 0.0)), None);
        assert_eq!(backward(at(100.0, 0.0), at(0.0, 40.0)), None);
        assert_eq!(backward(at(0.0, 60.0), at(100.0, 0.0)), None);
        assert_eq!(backward([100.0, 0.0, 50.0, 300.0], at(0.0, 200.0)), None);
    }

    #[test]
    fn scrolled_content_can_be_reached() {
        let below = text("a", [0.0, 60.0, 200.0, 20.0], [0.0, 60.0, 50.0, 20.0]);
        let button = text("b", [0.0, 60.0, 200.0, 20.0], [0.0, 60.0, 50.0, 20.0]);
        let list = |scrolls| Node {
            clips: true,
            scrolls,
            children: vec![below.clone()],
            ..node("list", [0.0, 0.0, 200.0, 50.0])
        };
        // It covers nothing while it is scrolled out of sight.
        assert_eq!(found(page(vec![list(true), button])), []);
        assert_eq!(found(page(vec![list(false)])), [(Check::Clipping, "a".into())]);

        // The same with a scrolling area that has no ID. Sideways it still cuts things off.
        let area = Some([0.0, 0.0, 100.0, 50.0]);
        let inside = |n: Node| Node { scroll_area: area, ..n };
        let button = text("b", [0.0, 60.0, 100.0, 20.0], [0.0, 60.0, 50.0, 20.0]);
        let far = text("a", [0.0, 300.0, 100.0, 20.0], [0.0, 300.0, 50.0, 20.0]);
        assert_eq!(found(page(vec![inside(far), button])), []);
        let wide = text("a", [0.0, 0.0, 100.0, 20.0], [0.0, 0.0, 150.0, 20.0]);
        assert_eq!(found(page(vec![inside(wide)])), [(Check::Clipping, "a".into())]);

        // A page that scrolls as a whole, with a message at its end. Too wide is still a fault.
        let status = Node { role: "status".into(), ..node("s", [0.0, 380.0, 50.0, 20.0]) };
        let long = |w: f64| Node {
            scroll_area: Some([0.0, 0.0, 200.0, 100.0]),
            children: vec![status.clone()],
            ..node("root", [0.0, 0.0, w, 400.0])
        };
        assert_eq!(found(vec![long(200.0)]), []);
        assert_eq!(found(vec![long(260.0)]), [(Check::Overflow, "root".into())]);
    }

    #[test]
    fn color_faults_use_the_real_background() {
        let faint =
            Node { color: Some("#6b7280ff".into()), ..text("a", [0.0, 0.0, 100.0, 20.0], [0.0, 0.0, 50.0, 20.0]) };
        assert_eq!(found(page(vec![faint.clone()])), [(Check::Contrast, "a".into())]);
        let disabled = Node { states: ["disabled".to_string()].into(), ..faint };
        assert_eq!(found(page(vec![disabled])), []);
        let odd = Node {
            color: Some("#ff00ffff".into()),
            font_size: Some(15.0),
            ..text("a", [0.0, 0.0, 100.0, 20.0], [0.0, 0.0, 50.0, 20.0])
        };
        assert_eq!(found(page(vec![odd])), [(Check::Tokens, "a".into()), (Check::Tokens, "a".into())]);
    }

    #[test]
    fn controls_need_a_role_and_a_name() {
        let b = |role: &str, name: &str| Node {
            role: role.into(),
            name: name.into(),
            focusable: true,
            ..node("b", [0.0, 0.0, 20.0, 20.0])
        };
        assert_eq!(found(page(vec![b("button", "Save")])), []);
        assert_eq!(found(page(vec![b("button", " ")])), [(Check::Name, "b".into())]);
        assert_eq!(found(page(vec![b("none", "Save")])), [(Check::Name, "b".into())]);
    }

    #[test]
    fn images_differ_by_area_and_not_by_noise() {
        let image = |v: u8, dot: Option<u8>| {
            let mut data = [v, v, v, 255].repeat(100);
            if let Some(d) = dot {
                data[4 * 55] = d;
            }
            Image { width: 10, height: 10, data }
        };
        assert_eq!(image(10, None).differing(&image(14, None), None).unwrap(), 0);
        assert_eq!(image(10, None).differing(&image(10, Some(200)), None).unwrap(), 1);
        assert_eq!(image(10, None).differing(&image(10, Some(200)), Some([0.0, 0.0, 5.0, 5.0])).unwrap(), 0);
    }
}
