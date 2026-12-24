mod anui;
mod defects;
mod fixtures;
mod settings;

use anui::theme::{Density, Theme, Tokens};
use anui::toast::ToastState;
use rune::{AppSpec, Cx, El, TextEdit, col};
use rune_headless::SelectState;

pub struct State {
    fixture: String,
    theme: Theme,
    count: u32,
    on: bool,
    name: TextEdit,
    email: TextEdit,
    locked: TextEdit,
    language: String,
    language_open: SelectState,
    locked_open: SelectState,
    year: String,
    section: String,
    confirm: bool,
    result: &'static str,
    saved: ToastState,
}

fn init() -> State {
    let light = std::env::var("ANUI_THEME").is_ok_and(|t| t == "light");
    State {
        fixture: std::env::var("ANUI_FIXTURE").unwrap_or("button".into()),
        theme: if light { Theme::Light } else { Theme::Dark },
        count: 0,
        on: false,
        name: TextEdit::new(""),
        email: TextEdit::new("ada"),
        locked: TextEdit::new("Fixed"),
        language: "en".into(),
        language_open: SelectState::default(),
        locked_open: SelectState::default(),
        year: "2000".into(),
        section: "look".into(),
        confirm: false,
        result: "Waiting",
        saved: ToastState::default(),
    }
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let t = &Tokens::new(s.theme, Density::Comfortable);
    let root = col().key("root").w_full().h_full().padding(t.space_xl).gap(t.space_lg).fill(t.color_canvas);
    let mut layer = vec![];
    let body = fixtures::show(s, t, cx, &mut layer).into_iter().fold(root, El::child);
    rune_headless::root(body, layer)
}

fn main() {
    if std::env::var("ANUI_FIXTURE").is_ok_and(|f| f == "settings") {
        return settings::run();
    }
    rune::run(AppSpec {
        poll: Some(|s: &mut State, now, _| s.saved.poll(now)),
        ..AppSpec::new("ANUI example", (640.0, 400.0), init, view)
    });
}
