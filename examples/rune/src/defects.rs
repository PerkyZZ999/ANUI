//! Faults on purpose, one per check. `anui validate` must find each of them.

use crate::State;
use crate::anui::button::Button;
use crate::anui::card::card;
use crate::anui::theme::Tokens;
use rune::tok::TextStyle;
use rune::{Color, El, ScrollSpec, col, el, row, text};

const LONG: &str = "Unsaved changes in appearance, notifications, keyboard shortcuts, connected accounts and privacy";

pub fn show(s: &State, t: &Tokens) -> Option<El> {
    let body = |s: &str| text(s).key("culprit").font(t.text_body).color(t.color_text);
    let button = |id: &str, label: &str| Button::new(t, id, label).on_press(|_: &mut State| {}).build();
    Some(match s.fixture.as_str() {
        "defect-overflow" => el().w(320.0).child(card(t, "card", "Preferences", [body(LONG).nowrap()])),
        "defect-clipping" => body(LONG).truncate().w(160.0),
        "defect-overlap" => {
            row().child(button("first", "First action")).child(button("culprit", "Second action").ml(-40.0))
        }
        "defect-contrast" => body("Last saved an hour ago").color(t.color_control_border),
        "defect-name" => rune_headless::Button::new(
            el().key("culprit").size(36.0, 36.0).radius(t.radius_md).fill(t.color_accent).focus_ring(
                2.0,
                2.0,
                t.color_focus,
            ),
        )
        .on_press(|_: &mut State| {})
        .build(),
        "defect-focus-order" => col()
            .h(100.0)
            .child(button("read-last", "Continue").absolute(0.0, 60.0))
            .child(button("culprit", "Back").absolute(0.0, 0.0)),
        // The fault is only in the view behind the button.
        "defect-focus-later" if s.count == 0 => {
            Button::new(t, "open", "Edit").on_press(|s: &mut State| s.count += 1).build()
        }
        "defect-focus-later" => col()
            .h(40.0)
            .child(button("read-last", "Save").absolute(100.0, 0.0))
            .child(button("culprit", "Cancel").absolute(0.0, 0.0)),
        "defect-focus-visible" => row().gap(t.space_lg).child(button("fine", "Fine")).child(
            rune_headless::Button::new(
                el().key("culprit")
                    .h(t.size_control)
                    .px(t.space_lg)
                    .center()
                    .radius(t.radius_md)
                    .fill(t.color_accent)
                    .focus_ring(0.0, 0.0, Color::TRANSPARENT)
                    .child(text("No ring").font(t.text_label).color(t.color_on_accent)),
            )
            .label("No ring")
            .on_press(|_: &mut State| {})
            .build(),
        ),
        "defect-message" => {
            let message =
                el().key("culprit").role("status").label("Saved").padding(t.space_sm).fill(t.color_surface_raised);
            let words = text("Saved").font(t.text_body).color(t.color_text);
            col().h(60.0).child(button("save", "Save changes")).child(message.child(words).absolute(12.0, 12.0))
        }
        // The scrolling area has no ID. The end of the line is lost beside it.
        "defect-scroll-wide" => col()
            .size(160.0, 60.0)
            .scroll(ScrollSpec::default())
            .child(body("Connected accounts and privacy settings").nowrap().h(200.0)),
        "defect-tokens" => {
            body("Off the palette").font(TextStyle::new(15.0, 400.0).lh(20.0)).color(Color::srgb(0xFFC0CB))
        }
        _ => return None,
    })
}
