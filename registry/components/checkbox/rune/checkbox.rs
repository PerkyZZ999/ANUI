use super::icon::{IconName, icon};
use super::theme::Tokens;
use rune::{El, IntoPressHandler, TxHandler, el, row, text};

pub struct Checkbox<'a> {
    t: &'a Tokens,
    id: String,
    label: String,
    checked: bool,
    disabled: bool,
    on_toggle: Option<TxHandler>,
}

impl<'a> Checkbox<'a> {
    /// `label` is the visible text next to the box, and the accessible name.
    pub fn new(t: &'a Tokens, id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Checkbox { t, id: id.into(), label: label.into(), checked, disabled: false, on_toggle: None }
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
        let mut mark = el()
            .size(t.size_indicator, t.size_indicator)
            .radius(t.radius_sm)
            .center()
            .fill(if self.checked { t.color_accent } else { t.color_control })
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus);
        mark = if self.checked {
            mark.child(icon(t, IconName::Check, t.color_on_accent).size(12.0, 12.0))
        } else {
            mark.border(1.0, t.color_control_border)
        };
        let mut face = row()
            .key(self.id)
            .h(t.size_control)
            .gap(t.space_sm)
            .items_center()
            .self_start()
            .child(mark)
            .child(text(self.label.clone()).font(t.text_body).color(t.color_text).a11y_hidden());
        if self.disabled {
            face = face.opacity(0.5);
        }
        // Space only, as on the web. Enter stays free for submitting a form.
        let mut control =
            rune_headless::Checkbox::new(self.checked, face).label(self.label).disabled(self.disabled);
        if let Some(handler) = self.on_toggle {
            control = control.on_toggle_handler(handler);
        }
        control.build()
    }
}
