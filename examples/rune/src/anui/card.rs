use super::theme::Tokens;
use rune::{El, col, text};

pub fn card(t: &Tokens, id: &str, title: impl Into<String>, content: impl IntoIterator<Item = El>) -> El {
    let title = title.into();
    col()
        .key(id.to_string())
        .role("group")
        .label(title.clone())
        .w_full()
        .padding(t.space_lg)
        .gap(t.space_lg)
        .radius(t.radius_lg)
        .fill(t.color_surface)
        .border(1.0, t.color_border)
        .child(text(title).key(format!("{id}-title")).role("heading").font(t.text_title).color(t.color_text).wrap())
        .children(content)
}
