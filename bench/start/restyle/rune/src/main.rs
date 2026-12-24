mod anui;

use anui::button::{Button, Variant};
use anui::card::card;
use anui::checkbox::Checkbox;
use anui::theme::{Density, Theme, Tokens};
use rune::{AppSpec, Cx, El, col, row, text};

struct Release {
    notify: bool,
    message: String,
}

fn view(s: &Release, _: &mut Cx<Release>) -> El {
    let t = &Tokens::new(Theme::Dark, Density::Comfortable);
    let actions = row()
        .gap(t.space_sm)
        .child(
            Button::new(t, "publish", "Publish")
                .variant(Variant::Primary)
                .on_press(|s: &mut Release| s.message = "Published".into())
                .build(),
        )
        .child(Button::new(t, "preview", "Preview").on_press(|s: &mut Release| s.message = "Preview opened".into()).build());
    let notify = Checkbox::new(t, "notify", "Notify everyone", s.notify)
        .on_toggle(|s: &mut Release| s.notify = !s.notify)
        .build();
    let message = text(s.message.clone()).key("message").role("status").font(t.text_body).color(t.color_text);
    let content = col()
        .key("view")
        .w_full()
        .h_full()
        .padding(t.space_xl)
        .fill(t.color_canvas)
        .child(card(t, "release", "Release 2.4", [notify, actions, message]));
    rune_headless::root(content, vec![])
}

fn main() {
    rune::run(AppSpec::new(
        "Release",
        (800.0, 560.0),
        || Release { notify: true, message: String::new() },
        view,
    ));
}
