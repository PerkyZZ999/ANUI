mod anui;

use anui::button::{Button, Variant};
use anui::theme::{Density, Theme, Tokens};
use rune::{AppSpec, Cx, El, col, text};

struct State {
    fixture: String,
    theme: Theme,
    count: u32,
}

fn init() -> State {
    let light = std::env::var("ANUI_THEME").is_ok_and(|t| t == "light");
    State {
        fixture: std::env::var("ANUI_FIXTURE").unwrap_or("button".into()),
        theme: if light { Theme::Light } else { Theme::Dark },
        count: 0,
    }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = &Tokens::new(s.theme, Density::Comfortable);
    let body = |s: String| text(s).font(t.text_body).color(t.color_text);
    let root = col().key("root").w_full().h_full().padding(t.space_xl).gap(t.space_lg).fill(t.color_canvas);
    match s.fixture.as_str() {
        // `button-inert` has the same look without an effect: it proves that the scenario can fail.
        "button" | "button-inert" => {
            root.child(body(format!("Pressed {}", s.count)).key("status").role("status")).child(
                Button::new(t, "save", "Save")
                    .variant(Variant::Primary)
                    .on_press(|s: &mut State| {
                        if s.fixture == "button" {
                            s.count += 1;
                        }
                    })
                    .build(),
            )
        }
        "theme" => {
            let name = if s.theme == Theme::Dark { "dark" } else { "light" };
            root.child(body(format!("Theme {name}")).key("status").role("status")).child(
                Button::new(t, "toggle", "Switch theme")
                    .on_press(|s: &mut State| {
                        s.theme = if s.theme == Theme::Dark { Theme::Light } else { Theme::Dark };
                    })
                    .build(),
            )
        }
        other => root.child(body(format!("Unknown fixture {other}"))),
    }
}

fn main() {
    rune::run(AppSpec::new("ANUI example", (640.0, 400.0), init, view));
}
