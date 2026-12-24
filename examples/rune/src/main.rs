mod button;

use button::button;
use rune::tok::TextStyle;
use rune::{AppSpec, Color, Cx, El, col, text};

const BODY: TextStyle = TextStyle::new(14.0, 400.0);

struct State {
    fixture: String,
    count: u32,
}

fn init() -> State {
    State { fixture: std::env::var("ANUI_FIXTURE").unwrap_or("button".into()), count: 0 }
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let root = col().key("root").w_full().h_full().padding(24.0).gap(16.0).fill(Color::srgb(0x0C0D10));
    let ink = Color::srgb(0xF4F4F5);
    match s.fixture.as_str() {
        // `button-inert` has the same look without an effect: it proves that the scenario can fail.
        "button" | "button-inert" => root
            .child(text(format!("Pressed {}", s.count)).key("status").role("status").font(BODY).color(ink))
            .child(button("save", "Save", |s: &mut State| {
                if s.fixture == "button" {
                    s.count += 1;
                }
            })),
        other => root.child(text(format!("Unknown fixture {other}")).color(ink)),
    }
}

fn main() {
    rune::run(AppSpec::new("ANUI example", (640.0, 400.0), init, view));
}
