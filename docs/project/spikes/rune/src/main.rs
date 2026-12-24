//! DISPOSABLE spike: one button, one status, themed card, seeded overflow.
use rune::tok::type_;
use rune::{AppSpec, Color, Cx, El, col, el, text};
use rune_headless::Button;

#[derive(Default)]
struct State { light: bool, saved: bool, defect: bool }

fn view(s: &State, _: &mut Cx<State>) -> El {
    let (canvas, surface, fg) = if s.light { (0xFAFAFA, 0xFFFFFF, 0x17181C) } else { (0x0C0D10, 0x15171C, 0xF4F4F5) };
    let c = |h: u32| Color::srgb(h);
    let msg = if s.defect { "Unsaved changes in appearance, notifications and keyboard shortcuts" } else if s.saved { "Saved" } else { "Unsaved changes" };
    let save = Button::new(
        el().key("save").w_full().h(36.0).radius(6.0).fill(c(0x4169E1)).center()
            .focus_ring(2.0, 2.0, c(0x4169E1))
            .child(text("Save changes").key("save-label").color(c(0xFFFFFF))),
    ).label("Save changes").on_press(|s: &mut State| s.saved = true).build();
    let card = col().key("card").role("group").label("Preferences").w(320.0).padding(16.0).gap(16.0).radius(8.0).fill(c(surface))
        .child(text("Preferences").key("title").role("heading").font(type_::TITLE).color(c(fg)))
        .child(text(msg).key("status").role("status").nowrap().color(c(fg)))
        .child(save);
    col().key("root").w_full().h_full().center().fill(c(canvas)).child(card)
}

fn main() {
    rune::run(AppSpec::<State> {
        scenes: &[("light", |s| s.light = true), ("defect", |s| s.defect = true)],
        ..AppSpec::new("ANUI spike", (640.0, 400.0), State::default, view)
    });
}
