use super::theme::Tokens;
use rune::{Color, El, IntoPressHandler, TxHandler, el, text};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    Primary,
    #[default]
    Secondary,
    Ghost,
    Danger,
}

pub struct Button<'a> {
    t: &'a Tokens,
    id: String,
    label: String,
    variant: Variant,
    disabled: bool,
    on_press: Option<TxHandler>,
}

impl<'a> Button<'a> {
    /// `id` is the stable ID that ANUI uses to find the element.
    pub fn new(t: &'a Tokens, id: impl Into<String>, label: impl Into<String>) -> Self {
        Button { t, id: id.into(), label: label.into(), variant: Variant::default(), disabled: false, on_press: None }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_press = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self) -> El {
        let t = self.t;
        let (fill, hover, ink) = match self.variant {
            Variant::Primary => (t.color_accent, t.color_accent_hover, t.color_on_accent),
            Variant::Secondary => (t.color_control, t.color_control_hover, t.color_text),
            Variant::Ghost => (Color::TRANSPARENT, t.color_control_hover, t.color_text),
            Variant::Danger => (t.color_danger, t.color_danger, t.color_on_accent),
        };
        let mut face = el()
            .key(self.id)
            .h(t.size_control)
            .px(t.space_lg)
            .radius(t.radius_md)
            .self_start()
            .center()
            .fill(fill)
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus)
            .child(text(self.label.clone()).font(t.text_label).color(ink));
        if self.variant == Variant::Secondary {
            face = face.border(1.0, t.color_control_border);
        }
        face = if self.disabled { face.opacity(0.5) } else { face.hover_fill(hover) };
        let mut button = rune_headless::Button::new(face).label(self.label).disabled(self.disabled);
        if let Some(handler) = self.on_press {
            button = button.on_press(handler);
        }
        button.build()
    }
}
