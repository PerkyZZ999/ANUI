use super::theme::Tokens;
use rune::{El, TextEdit, Tx, col, text};
use rune_headless::text_field::TextField;

/// Single-line field. The application owns the `TextEdit`.
pub struct TextInput<'a> {
    t: &'a Tokens,
    id: String,
    edit: &'a TextEdit,
    label: String,
    placeholder: String,
    error: Option<String>,
    disabled: bool,
    wire: Box<dyn FnOnce(TextField) -> TextField + 'a>,
}

impl<'a> TextInput<'a> {
    /// `label` is the accessible name. `lens` finds the `TextEdit` in the application's state.
    pub fn new<S: 'static>(
        t: &'a Tokens,
        id: impl Into<String>,
        label: impl Into<String>,
        edit: &'a TextEdit,
        lens: impl for<'s> Fn(&'s mut S) -> &'s mut TextEdit + 'static,
    ) -> Self {
        TextInput {
            t,
            id: id.into(),
            edit,
            label: label.into(),
            placeholder: String::new(),
            error: None,
            disabled: false,
            wire: Box::new(move |f| f.on_edit(lens)),
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Shown below the field, announced, and marks the field as invalid.
    pub fn error(mut self, error: Option<impl Into<String>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &mut Tx) + 'static) -> Self {
        let wire = self.wire;
        self.wire = Box::new(move |field| wire(field).on_change(f));
        self
    }

    pub fn build(self) -> El {
        let t = self.t;
        let edge = if self.error.is_some() { t.color_danger_text } else { t.color_control_border };
        let field = TextField::input(self.edit, t.text_body)
            .key(self.id.clone())
            .label(self.label)
            .placeholder(self.placeholder, t.color_text_muted)
            .invalid(self.error.is_some())
            .error_opt(self.error.clone())
            .disabled(self.disabled);
        let mut input = (self.wire)(field)
            .build()
            .w_full()
            .h(t.size_control)
            .px(t.space_md)
            .py((t.size_control - t.text_body.line_height) / 2.0)
            .radius(t.radius_md)
            .fill(t.color_control)
            .border(1.0, edge)
            .color(t.color_text)
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus);
        if self.disabled {
            input = input.opacity(0.5);
        }
        let mut out = col().w_full().gap(t.space_xs).child(input);
        if let Some(error) = self.error {
            let message = text(error).key(format!("{}-error", self.id)).role("alert").wrap();
            out = out.child(TextField::error_live_region(message.font(t.text_caption).color(t.color_danger_text)));
        }
        out
    }
}
