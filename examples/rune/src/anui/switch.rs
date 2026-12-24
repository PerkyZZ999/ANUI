use super::theme::Tokens;
use rune::{El, IntoPressHandler, TxHandler, el};

pub struct Switch<'a> {
    t: &'a Tokens,
    id: String,
    label: String,
    checked: bool,
    disabled: bool,
    on_toggle: Option<TxHandler>,
}

impl<'a> Switch<'a> {
    /// `label` is the accessible name. Show the same text in a label.
    pub fn new(t: &'a Tokens, id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Switch { t, id: id.into(), label: label.into(), checked, disabled: false, on_toggle: None }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_toggle<M>(mut self, handler: impl IntoPressHandler<M>) -> Self {
        self.on_toggle = Some(handler.into_tx_handler());
        self
    }

    pub fn build(self) -> El {
        let t = self.t;
        let (track, edge, knob) = if self.checked {
            (t.color_accent, t.color_accent, t.color_on_accent)
        } else {
            (t.color_control, t.color_control_border, t.color_control_border)
        };
        let mut face = el()
            .key(self.id)
            .size(36.0, 20.0)
            .radius(10.0)
            .fill(track)
            .border(1.0, edge)
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus)
            .child(el().size(14.0, 14.0).radius(7.0).fill(knob).absolute(if self.checked { 19.0 } else { 3.0 }, 3.0));
        if self.disabled {
            face = face.opacity(0.5);
        }
        let mut control =
            rune_headless::Switch::new(self.checked, face).label(self.label).disabled(self.disabled).press_on_return(false);
        if let Some(handler) = self.on_toggle {
            control = control.on_toggle_handler(handler);
        }
        control.build()
    }
}
