use super::icon::{IconName, icon};
use super::theme::Tokens;
use rune::{Color, El, IntoPressHandler, TxHandler, el};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    Secondary,
    #[default]
    Ghost,
}

pub struct IconButton<'a> {
    t: &'a Tokens,
    id: String,
    label: String,
    icon: IconName,
    variant: Variant,
    disabled: bool,
    on_press: Option<TxHandler>,
}

impl<'a> IconButton<'a> {
    /// `label` is the accessible name. It is required, because the icon says nothing to a screen reader.
    pub fn new(t: &'a Tokens, id: impl Into<String>, icon: IconName, label: impl Into<String>) -> Self {
        let (id, label) = (id.into(), label.into());
        IconButton { t, id, label, icon, variant: Variant::default(), disabled: false, on_press: None }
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
        let mut face = el()
            .key(self.id)
            .size(t.size_control, t.size_control)
            .radius(t.radius_md)
            .center()
            .fill(if self.variant == Variant::Secondary { t.color_control } else { Color::TRANSPARENT })
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus)
            .child(icon(t, self.icon, t.color_text));
        if self.variant == Variant::Secondary {
            face = face.border(1.0, t.color_control_border);
        }
        face = if self.disabled {
            face.opacity(0.5)
        } else {
            face.hover_fill(t.color_control_hover).help(self.label.clone())
        };
        let mut button = rune_headless::Button::new(face).label(self.label).disabled(self.disabled);
        if let Some(handler) = self.on_press {
            button = button.on_press(handler);
        }
        button.build()
    }
}
