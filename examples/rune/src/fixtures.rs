use crate::State;
use crate::anui::button::{Button, Variant};
use crate::anui::card::card;
use crate::anui::checkbox::Checkbox;
use crate::anui::dialog::Dialog;
use crate::anui::icon::IconName;
use crate::anui::icon_button::{self, IconButton};
use crate::anui::label::label_for;
use crate::anui::select::Select;
use crate::anui::separator;
use crate::anui::sidebar::{SidebarItem, sidebar};
use crate::anui::switch::Switch;
use crate::anui::text_input::TextInput;
use crate::anui::theme::{Theme, Tokens};
use crate::anui::toast::{Kind, toast};
use rune::{Cx, El, ScrollSpec, Tx, col, el, row, text};

const LANGUAGES: [(&str, &str); 3] = [("en", "English"), ("fr", "French"), ("de", "German")];

const SECTIONS: [SidebarItem; 3] = [
    ("look", "Appearance", IconName::Palette),
    ("alerts", "Notifications", IconName::Bell),
    ("account", "Account", IconName::User),
];

pub fn show(s: &State, t: &Tokens, cx: &mut Cx<State>, layer: &mut Vec<El>) -> Vec<El> {
    let status = |s: String| text(s).key("status").role("status").font(t.text_body).color(t.color_text);
    let on = if s.on { "on" } else { "off" };
    let flip = |s: &mut State| s.on = !s.on;
    match s.fixture.as_str() {
        "button" => vec![
            status(format!("Pressed {}", s.count)),
            Button::new(t, "save", "Save").variant(Variant::Primary).on_press(|s: &mut State| s.count += 1).build(),
        ],
        // Same look without a handler: proves that the button scenario can fail.
        "button-inert" => vec![
            status(format!("Pressed {}", s.count)),
            Button::new(t, "save", "Save").variant(Variant::Primary).build(),
        ],
        "theme" => vec![
            status(format!("Theme {}", if s.theme == Theme::Dark { "dark" } else { "light" })),
            Button::new(t, "toggle", "Switch theme")
                .on_press(|s: &mut State| s.theme = if s.theme == Theme::Dark { Theme::Light } else { Theme::Dark })
                .build(),
        ],
        "icon-button" => vec![
            status(format!("Pressed {}", s.count)),
            IconButton::new(t, "close", IconName::X, "Close")
                .variant(icon_button::Variant::Secondary)
                .on_press(|s: &mut State| s.count += 1)
                .build(),
            IconButton::new(t, "off", IconName::Settings, "Settings")
                .disabled(true)
                .on_press(|s: &mut State| s.count = 100)
                .build(),
        ],
        "label" => vec![
            status(format!("{}, sounds {on}", s.name.text)),
            label_for(t, "name-label", "Name", |_: &mut State, tx: &mut Tx| tx.focus("name", false)),
            TextInput::new(t, "name", "Name", &s.name, |s: &mut State| &mut s.name).build(),
            label_for(t, "sounds-label", "Sounds", flip),
            Switch::new(t, "sounds", "Sounds", s.on).on_toggle(flip).build(),
        ],
        "checkbox" => vec![
            status(format!("Updates {on}")),
            Checkbox::new(t, "updates", "Send updates", s.on).on_toggle(flip).build(),
            Checkbox::new(t, "locked", "Required notices", true).disabled(true).on_toggle(flip).build(),
        ],
        "switch" => vec![
            status(format!("Sounds {on}")),
            Switch::new(t, "sounds", "Sounds", s.on).on_toggle(flip).build(),
            Switch::new(t, "locked", "Security alerts", true).disabled(true).on_toggle(flip).build(),
        ],
        "text-input" => vec![
            status(format!("Hello {}", s.name.text)),
            TextInput::new(t, "name", "Name", &s.name, |s: &mut State| &mut s.name).placeholder("Your name").build(),
            TextInput::new(t, "email", "Email", &s.email, |s: &mut State| &mut s.email)
                .error(Some("Enter a full address, such as ada@example.com"))
                .build(),
            TextInput::new(t, "locked", "Account", &s.locked, |s: &mut State| &mut s.locked).disabled(true).build(),
        ],
        "select" => vec![
            status(format!("Language {}", s.language)),
            Select::new(t, "language", "Language", &LANGUAGES, &s.language, &s.language_open, |s: &mut State| {
                &mut s.language_open
            })
            .on_change(|s: &mut State, value, _| s.language = value.into())
            .build(cx, layer),
            Select::new(t, "locked", "Region", &LANGUAGES, "en", &s.locked_open, |s: &mut State| &mut s.locked_open)
                .disabled(true)
                .build(cx, layer),
        ],
        // More options than fit in the window.
        "select-long" => {
            let years: Vec<_> = (2000..2040).map(|y| (y.to_string(), format!("Year {y}"))).collect();
            let options: Vec<_> = years.iter().map(|(v, l)| (v.as_str(), l.as_str())).collect();
            vec![
                status(format!("Year {}", s.year)),
                Select::new(t, "year", "Year", &options, &s.year, &s.language_open, |s: &mut State| {
                    &mut s.language_open
                })
                .on_change(|s: &mut State, value, _| s.year = value.into())
                .build(cx, layer),
            ]
        }
        "separator" => vec![
            status("Above".into()),
            separator::horizontal(t, "line"),
            row()
                .h(40.0)
                .gap(t.space_lg)
                .child(text("Left").font(t.text_body).color(t.color_text))
                .child(separator::vertical(t, "divider"))
                .child(text("Right").font(t.text_body).color(t.color_text)),
        ],
        "card" => vec![card(
            t,
            "profile",
            "Profile",
            [
                status(format!("Pressed {}", s.count)),
                Button::new(t, "edit", "Edit").on_press(|s: &mut State| s.count += 1).build(),
            ],
        )],
        "sidebar" => vec![
            row()
                .grow(1.0)
                .w_full()
                .gap(t.space_lg)
                .child(sidebar(
                    t,
                    "nav",
                    "Settings sections",
                    &SECTIONS,
                    &s.section,
                    false,
                    |s: &mut State, value, _| s.section = value.into(),
                ))
                .child(
                    col()
                        .child(status(format!("Section {}", s.section)))
                        .child(Button::new(t, "after", "After").on_press(|_: &mut State| {}).build()),
                ),
        ],
        "dialog" => {
            let close = |result: &'static str| {
                move |s: &mut State| {
                    s.confirm = false;
                    s.result = result;
                }
            };
            Dialog::new(t, "confirm", "Delete project?", close("Closed"))
                .description("All 12 files are removed. This cannot be undone.")
                .action(Button::new(t, "cancel", "Cancel").on_press(close("Closed")).build())
                .action(Button::new(t, "delete", "Delete").variant(Variant::Danger).on_press(close("Deleted")).build())
                .build(s.confirm, "open", layer);
            vec![
                status(s.result.into()),
                Button::new(t, "open", "Delete project").on_press(|s: &mut State| s.confirm = true).build(),
            ]
        }
        // RUNE's own modal, without an ID. It covers the controls behind it.
        "dialog-plain" => {
            let close = |s: &mut State| s.confirm = false;
            let sheet = row().padding(t.space_xl).gap(t.space_sm).fill(t.color_surface_raised);
            let sheet = sheet
                .child(Button::new(t, "cancel", "Cancel").on_press(close).build())
                .child(Button::new(t, "delete", "Delete").variant(Variant::Danger).on_press(close).build());
            if s.confirm {
                let sheet = sheet.role("dialog").label("Delete files?").modal(true, close);
                layer.push(el().pin(Some(0.0), Some(0.0), None, None).child(sheet));
            }
            vec![
                status("Two files".into()),
                Button::new(t, "open", "Delete files").on_press(|s: &mut State| s.confirm = true).build(),
                Button::new(t, "other", "Rename").on_press(|_: &mut State| {}).build(),
            ]
        }
        // Taller than the window.
        "dialog-long" => {
            let accept = |s: &mut State| {
                s.confirm = false;
                s.result = "Accepted";
            };
            (1..=30)
                .map(|i| {
                    text(format!("Paragraph {i}")).key(format!("paragraph-{i}")).font(t.text_body).color(t.color_text)
                })
                .fold(Dialog::new(t, "terms", "Terms", |s: &mut State| s.confirm = false), Dialog::child)
                .action(Button::new(t, "accept", "Accept").on_press(accept).build())
                .build(s.confirm, "open", layer);
            vec![
                status(s.result.into()),
                Button::new(t, "open", "Read terms").on_press(|s: &mut State| s.confirm = true).build(),
            ]
        }
        // Text from users may look like markup. It must appear as typed.
        "plain-text" => {
            const MARKUP: &str = "<b>Ada</b> &amp; co";
            vec![card(
                t,
                "card",
                MARKUP,
                [
                    label_for(t, "label", MARKUP, |_: &mut State, tx: &mut Tx| tx.focus("field", false)),
                    TextInput::new(t, "field", "Name", &s.name, |s: &mut State| &mut s.name)
                        .error(Some(MARKUP))
                        .build(),
                    Button::new(t, "button", MARKUP).build(),
                    Checkbox::new(t, "box", MARKUP, s.on).on_toggle(flip).build(),
                ],
            )]
        }
        // The scrolling area has no ID, and neither has half of its text.
        "scroll-area" => {
            let line = |s: String| text(s).font(t.text_body).color(t.color_text);
            let area = col().size(240.0, 100.0).scroll(ScrollSpec::default());
            let area = area.child(Button::new(t, "first", "First").on_press(|_: &mut State| {}).build());
            let area = (1..=12).fold(area, |a, i| a.child(line(format!("Line {i}")).key(format!("line-{i}"))));
            vec![
                (1..=12).fold(area, |a, _| a.child(line("More".into()))),
                Button::new(t, "after", "After").on_press(|_: &mut State| {}).build(),
            ]
        }
        // The page itself scrolls.
        "scroll-page" => {
            let page = col().w_full().shrink().min_h(0.0).scroll(ScrollSpec::default());
            let page = page.child(Button::new(t, "first", "First").on_press(|_: &mut State| {}).build());
            let line = |i: i32| text(format!("Line {i}")).key(format!("line-{i}")).font(t.text_body);
            vec![(1..=30).fold(page, |p, i| p.child(line(i).color(t.color_text))).child(status("Saved".into()))]
        }
        // The long text is wider than the window without a line break.
        "toast" | "toast-long" => {
            let long = s.fixture == "toast-long";
            let message =
                if long { "Your settings are saved on this device. ".repeat(4) } else { "Settings saved".into() };
            let message = message.trim().to_string();
            toast(t, "saved", &s.saved, |s: &mut State| &mut s.saved, layer);
            vec![
                Button::new(t, "save", "Save")
                    .variant(Variant::Primary)
                    .on_press(move |s: &mut State, tx: &mut Tx| s.saved.show(tx, message.clone(), Kind::Success, 3.0))
                    .build(),
            ]
        }
        other => vec![crate::defects::show(s, t).unwrap_or_else(|| status(format!("Unknown fixture {other}")))],
    }
}
