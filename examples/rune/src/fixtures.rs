use crate::State;
use crate::anui::button::{Button, Variant};
use crate::anui::checkbox::Checkbox;
use crate::anui::icon::IconName;
use crate::anui::icon_button::{self, IconButton};
use crate::anui::label::label_for;
use crate::anui::select::Select;
use crate::anui::switch::Switch;
use crate::anui::text_input::TextInput;
use crate::anui::theme::{Theme, Tokens};
use rune::{Cx, El, Tx, text};

const LANGUAGES: [(&str, &str); 3] = [("en", "English"), ("fr", "French"), ("de", "German")];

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
        other => vec![status(format!("Unknown fixture {other}"))],
    }
}
