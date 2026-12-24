use super::theme::Tokens;
use rune::{El, IntoPressHandler, text};

/// Text that names a control. Give the control the same accessible name.
pub fn label(t: &Tokens, id: impl Into<String>, content: impl Into<String>) -> El {
    text(content.into()).key(id.into()).role("label").font(t.text_label).color(t.color_text)
}

/// A label that also activates its control when clicked. Pass what the control's own press does.
pub fn label_for<M>(
    t: &Tokens,
    id: impl Into<String>,
    content: impl Into<String>,
    activate: impl IntoPressHandler<M>,
) -> El {
    label(t, id, content).on_press(activate).focusable(false)
}
