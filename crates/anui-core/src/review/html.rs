//! The review page: one file, no scripts, nothing loaded from anywhere.

use super::Bundle;
use crate::contract::{Status, Step};
use std::collections::BTreeMap;
use std::fmt::Write;

/// Every text from outside passes through here.
fn esc(s: &str) -> String {
    s.chars().fold(String::with_capacity(s.len()), |mut out, c| {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            // Control characters could hide or reorder text.
            c if (c.is_control() && c != '\n' && c != '\t')
                || ('\u{202a}'..='\u{202e}').contains(&c)
                || ('\u{2066}'..='\u{2069}').contains(&c) =>
            {
                let _ = write!(out, "\\u{{{:x}}}", c as u32);
            }
            c => out.push(c),
        }
        out
    })
}

fn base64(bytes: &[u8]) -> String {
    const SET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len() * 4 / 3 + 4);
    for c in bytes.chunks(3) {
        let n = u32::from(c[0]) << 16 | u32::from(*c.get(1).unwrap_or(&0)) << 8 | u32::from(*c.get(2).unwrap_or(&0));
        for i in 0..4 {
            out.push(if i <= c.len() { SET[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' });
        }
    }
    out
}

const STYLE: &str = "
:root{--canvas:#fafafa;--surface:#fff;--border:#d9dbe1;--text:#15171c;--muted:#565c69;--accent:#2c49ad;--pass:#1d7a46;--fail:#a92828;--warn:#8a5a00}
@media(prefers-color-scheme:dark){:root{--canvas:#0c0d10;--surface:#15171c;--border:#242730;--text:#f4f4f5;--muted:#a6abb8;--accent:#8ba3f0;--pass:#6fcf97;--fail:#f08a8a;--warn:#e8b75a}}
*{box-sizing:border-box}
body{margin:0;background:var(--canvas);color:var(--text);font:15px/1.5 Inter,system-ui,sans-serif}
main{max-width:1080px;margin:0 auto;padding:40px 24px 80px}
h1{font-size:26px;line-height:1.3;margin:0 0 8px;text-wrap:balance}
h2{font-size:18px;margin:44px 0 12px}
h3{font-size:15px;margin:24px 0 8px}
p{margin:0 0 12px;max-width:72ch}
.muted{color:var(--muted)}
.verdict{display:flex;flex-wrap:wrap;gap:8px 28px;margin:20px 0 0;padding:16px 20px;background:var(--surface);border:1px solid var(--border);border-radius:10px}
.verdict div{min-width:90px}
.verdict b{display:block;font-size:22px;font-variant-numeric:tabular-nums}
.pass{color:var(--pass)}.fail,.error{color:var(--fail)}.unsupported,.not_run{color:var(--warn)}
table{border-collapse:collapse;width:100%}
th,td{text-align:left;vertical-align:top;padding:7px 14px 7px 0;border-bottom:1px solid var(--border)}
th{color:var(--muted);font-weight:500}
.scroll{overflow-x:auto}
code,pre{font:13px/1.5 ui-monospace,SFMono-Regular,Menlo,monospace}
code{overflow-wrap:anywhere}
.finding{padding:14px 0;border-bottom:1px solid var(--border)}
.finding p{margin:2px 0}
.shots{display:grid;grid-template-columns:repeat(auto-fill,minmax(min(100%,420px),1fr));gap:20px}
figure{margin:0}
figure img{display:block;width:100%;height:auto;border:1px solid var(--border);border-radius:6px}
figcaption{margin-top:6px;color:var(--muted)}
details{margin:10px 0}
summary{cursor:pointer}
summary:focus-visible{outline:2px solid var(--accent);outline-offset:3px}
pre{margin:8px 0;padding:12px;overflow-x:auto;background:var(--surface);border:1px solid var(--border);border-radius:6px}
.add{color:var(--pass)}.del{color:var(--fail)}.hunk{color:var(--muted)}
";

pub fn render(b: &Bundle, images: &BTreeMap<String, Vec<u8>>, patch: &str) -> String {
    let v = &b.validation;
    let steps = || v.runs.iter().flat_map(|r| &r.steps);
    let count =
        |s: Status| v.checks.iter().filter(|c| c.status == s).count() + steps().filter(|x| x.status == s).count();
    let mut h = String::new();
    let title = format!("Review: {}", b.intent.lines().next().unwrap_or_default());
    let _ = write!(
        h,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\">\n\
         <title>{}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n<main>\n",
        esc(&title)
    );

    // What was asked, and the verdict in one line that never claims more than was checked.
    let _ = writeln!(h, "<h1>{}</h1>", esc(&b.intent));
    let _ = writeln!(h, "<p class=\"muted\">{} · {} · ANUI {}</p>", v.target, esc(&b.created), esc(&b.anui));
    let faults = v.findings.len() + steps().filter(|s| matches!(s.status, Status::Fail | Status::Error)).count();
    let open: Vec<_> = v.checks.iter().filter(|c| matches!(c.status, Status::Unsupported | Status::NotRun)).collect();
    let open_steps = steps().filter(|s| matches!(s.status, Status::Unsupported | Status::NotRun)).count();
    let line = match (faults, open.len() + open_steps) {
        (0, 0) => "All checks passed.".to_string(),
        (0, n) => format!(
            "No faults were found, but {n} {} not carried out.",
            if n == 1 { "check was" } else { "checks were" }
        ),
        (n, _) => format!("{n} {} open.", if n == 1 { "fault is" } else { "faults are" }),
    };
    let _ = writeln!(h, "<p>{line}</p>\n<div class=\"verdict\">");
    for (s, name) in [
        (Status::Pass, "passed"),
        (Status::Fail, "failed"),
        (Status::Error, "errors"),
        (Status::Unsupported, "unsupported"),
        (Status::NotRun, "not run"),
    ] {
        let n = count(s);
        let class = if n > 0 { s.to_string() } else { "muted".into() };
        let _ = writeln!(h, "<div><b class=\"{class}\">{n}</b>{name}</div>");
    }
    let (added, removed) = b.changed_files.iter().fold((0, 0), |t, f| (t.0 + f.added, t.1 + f.removed));
    let _ = writeln!(h, "<div><b>{}</b>files changed, +{added} −{removed}</div>\n</div>", b.changed_files.len());

    if faults > 0 {
        h.push_str("<h2>Faults</h2>\n");
        for f in &v.findings {
            let _ = writeln!(
                h,
                "<div class=\"finding\"><p class=\"fail\">{}</p><p>{}</p>",
                esc(&f.message),
                esc(&f.repair)
            );
            let at = if f.sources.is_empty() { String::new() } else { format!(" · {}", f.sources.join(" or ")) };
            let _ = writeln!(h, "<p class=\"muted\">{} / {}{}</p></div>", esc(&f.scenario), esc(&f.snapshot), esc(&at));
        }
        for r in &v.runs {
            for s in r.steps.iter().filter(|s| matches!(s.status, Status::Fail | Status::Error)) {
                let _ = writeln!(
                    h,
                    "<div class=\"finding\"><p class=\"fail\">{}</p><p class=\"muted\">{}, step {}</p></div>",
                    esc(&s.problems.join("; ")),
                    esc(&r.scenario),
                    s.index
                );
            }
        }
    }
    if !open.is_empty() || open_steps > 0 {
        h.push_str("<h2>Not checked</h2>\n<div class=\"scroll\"><table>\n");
        for c in &open {
            let name = serde_json::to_value(c.check).expect("checks serialize");
            let _ = writeln!(
                h,
                "<tr><td>{}</td><td class=\"{}\">{}</td><td>{}</td></tr>",
                esc(&words(name.as_str().unwrap_or_default())),
                c.status,
                words(&c.status.to_string()),
                esc(&c.detail)
            );
        }
        for r in &v.runs {
            for s in r.steps.iter().filter(|s| matches!(s.status, Status::Unsupported | Status::NotRun)) {
                let why = if s.problems.is_empty() {
                    "an earlier step stopped the scenario".into()
                } else {
                    s.problems.join("; ")
                };
                let _ = writeln!(
                    h,
                    "<tr><td>{}, step {}</td><td class=\"{}\">{}</td><td>{}</td></tr>",
                    esc(&r.scenario),
                    s.index,
                    s.status,
                    words(&s.status.to_string()),
                    esc(&why)
                );
            }
        }
        h.push_str("</table></div>\n");
    }

    h.push_str("<h2>What it looks like</h2>\n");
    for r in &v.runs {
        if r.snapshots.is_empty() {
            continue;
        }
        let _ = writeln!(h, "<h3>{}</h3>\n<div class=\"shots\">", esc(&r.scenario));
        for s in &r.snapshots {
            let data = images.get(&s.image).map(|i| base64(i)).unwrap_or_default();
            let _ = writeln!(
                h,
                "<figure><img alt=\"{0}: {1}\" src=\"data:image/png;base64,{data}\"><figcaption>{1}</figcaption></figure>",
                esc(&r.scenario),
                esc(&words(&s.name))
            );
        }
        h.push_str("</div>\n");
    }

    h.push_str("<h2>What changed</h2>\n");
    match &b.no_diff {
        Some(why) => {
            let _ = writeln!(h, "<p class=\"unsupported\">No diff: {}.</p>", esc(why));
        }
        None if patch.is_empty() => h.push_str("<p>Nothing, compared with the last revision.</p>\n"),
        None => {
            let _ = writeln!(
                h,
                "<p class=\"muted\">Since {}.</p>",
                esc(b.since.as_deref().map_or("", |s| &s[..s.len().min(12)]))
            );
            // Keep the page usable; the whole patch is in the bundle.
            const LIMIT: usize = 4000;
            for (name, body) in files(patch) {
                let info = b.changed_files.iter().find(|f| f.path == name);
                let _ = writeln!(
                    h,
                    "<details><summary><code>{}</code> <span class=\"add\">+{}</span> <span class=\"del\">−{}</span></summary>\n<pre>",
                    esc(name),
                    info.map_or(0, |f| f.added),
                    info.map_or(0, |f| f.removed)
                );
                for l in body.iter().take(LIMIT) {
                    let class = match l.as_bytes().first() {
                        Some(b'+') => "add",
                        Some(b'-') => "del",
                        Some(b'@') => "hunk",
                        _ => {
                            let _ = writeln!(h, "{}", esc(l));
                            continue;
                        }
                    };
                    let _ = writeln!(h, "<span class=\"{class}\">{}</span>", esc(l));
                }
                if body.len() > LIMIT {
                    let _ = writeln!(
                        h,
                        "<span class=\"hunk\">{} more lines are in changes.patch</span>",
                        body.len() - LIMIT
                    );
                }
                h.push_str("</pre></details>\n");
            }
        }
    }

    h.push_str("<h2>What was checked</h2>\n<div class=\"scroll\"><table>\n<tr><th>Check</th><th>Result</th></tr>\n");
    for c in &v.checks {
        let name = serde_json::to_value(c.check).expect("checks serialize");
        let _ = writeln!(
            h,
            "<tr><td>{}</td><td class=\"{}\">{}</td></tr>",
            esc(&words(name.as_str().unwrap_or_default())),
            c.status,
            words(&c.status.to_string())
        );
    }
    h.push_str("</table></div>\n");
    for r in &v.runs {
        let _ = writeln!(
            h,
            "<details><summary>{}: {} steps, {}</summary>\n<div class=\"scroll\"><table>",
            esc(&r.scenario),
            r.steps.len(),
            words(&r.status.to_string())
        );
        for s in &r.steps {
            let _ = writeln!(
                h,
                "<tr><td>{}</td><td>{}</td><td class=\"{}\">{}</td></tr>",
                s.index,
                esc(&describe(&s.step)),
                s.status,
                words(&s.status.to_string())
            );
        }
        h.push_str("</table></div></details>\n");
    }

    h.push_str("<h2>Where it was measured</h2>\n<div class=\"scroll\"><table>\n");
    let mut row = |k: &str, v: String| {
        let _ = writeln!(h, "<tr><td>{}</td><td><code>{}</code></td></tr>", esc(&words(k)), esc(&v));
    };
    let plain = |v: &serde_json::Value| v.as_str().map_or(v.to_string(), String::from);
    for (k, val) in b.machine.as_object().into_iter().flatten().filter(|(_, v)| !v.is_null()) {
        row(k, plain(val));
    }
    if let Some(r) = v.runs.first() {
        for (k, val) in r.environment.as_object().into_iter().flatten() {
            row(k, plain(val));
        }
        row("build", format!("{} ms", r.build_ms));
    }
    for r in &v.runs {
        row(&format!("{} played in", r.scenario), format!("{} ms", r.run_ms));
    }
    row("source digest", b.source.clone());
    row("registry digest", b.registry.clone());
    h.push_str("</table></div>\n<h2>Decide</h2>\n<p>Run one of these yourself, in the project folder. Any later change to the source or to this evidence cancels the decision.</p>\n");
    h.push_str("<pre>anui review approve\nanui review request \"element-id: what should change\"</pre>\n</main>\n</body>\n</html>\n");
    h
}

/// `focus_order` or `tab-walk` as words.
fn words(s: &str) -> String {
    s.replace(['_', '-'], " ")
}

/// A step in plain language.
fn describe(s: &Step) -> String {
    match s {
        Step::Click(id) => format!("Click {id}"),
        Step::Key(k) => format!("Press {k}"),
        Step::Type(t) => format!("Type “{t}”"),
        Step::Wait(ms) => format!("Wait {ms} ms"),
        Step::Snapshot(n) => format!("Take the image {n}"),
        Step::Expect(e) => {
            let mut v = serde_json::to_value(e).expect("expectations serialize");
            let o = v.as_object_mut().expect("expectations are objects");
            o.shift_remove("id");
            let parts: Vec<_> = o
                .iter()
                .map(|(k, v)| format!("{k} {}", v.as_str().map_or(v.to_string(), |s| format!("“{s}”"))))
                .collect();
            format!("Expect {}: {}", e.id, if parts.is_empty() { "exists".into() } else { parts.join(", ") })
        }
    }
}

/// The patch, one entry per file, without its header lines.
fn files(patch: &str) -> Vec<(&str, Vec<&str>)> {
    let mut out: Vec<(&str, Vec<&str>)> = vec![];
    let mut old = "";
    for l in patch.lines() {
        if l.starts_with("diff --git ") || l.starts_with("index ") {
            continue;
        }
        if let Some(p) = l.strip_prefix("--- ") {
            old = p;
        } else if let Some(p) = l.strip_prefix("+++ ") {
            let p = if p == "/dev/null" { old } else { p };
            out.push((p.strip_prefix("a/").or(p.strip_prefix("b/")).unwrap_or(p), vec![]));
        } else if let Some(f) = out.last_mut() {
            f.1.push(l);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_known_values() {
        for (raw, want) in [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foobar", "Zm9vYmFy")] {
            assert_eq!(base64(raw.as_bytes()), want);
        }
    }
}
