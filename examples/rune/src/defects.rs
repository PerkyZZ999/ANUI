//! Faults on purpose, one per check. `anui validate` must find each of them.

use crate::State;
use crate::anui::button::Button;
use crate::anui::card::card;
use crate::anui::theme::Tokens;
use rune::tok::TextStyle;
use rune::{Color, El, col, el, row, text};

const LONG: &str = "Unsaved changes in appearance, notifications, keyboard shortcuts, connected accounts and privacy";

pub fn show(name: &str, t: &Tokens) -> Option<El> {
    let body = |s: &str| text(s).key("culprit").font(t.text_body).color(t.color_text);
    let button = |id: &str, label: &str| Button::new(t, id, label).on_press(|_: &mut State| {}).build();
    Some(match name {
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
        "defect-tokens" => {
            body("Off the palette").font(TextStyle::new(15.0, 400.0).lh(20.0)).color(Color::srgb(0xFFC0CB))
        }
        _ => return None,
    })
}
