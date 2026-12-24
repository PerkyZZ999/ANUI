use super::theme::Tokens;
use rune::{El, el};

pub fn horizontal(t: &Tokens, id: impl Into<String>) -> El {
    el().key(id.into()).role("separator").w_full().h(1.0).fill(t.color_border)
}

pub fn vertical(t: &Tokens, id: impl Into<String>) -> El {
    el().key(id.into()).role("separator").w(1.0).self_stretch().fill(t.color_border)
}
