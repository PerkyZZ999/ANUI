use rune::tok::TextStyle;
use rune::{Color, El, el, text};
use rune_headless::Button;

pub fn button<S: 'static>(id: &str, label: &str, on_press: impl Fn(&mut S) + 'static) -> El {
    let accent = Color::srgb(0x4169E1);
    let face = el()
        .key(id.to_string())
        .h(36.0)
        .px(16.0)
        .radius(6.0)
        .self_start()
        .center()
        .fill(accent)
        .focus_ring(2.0, 2.0, accent)
        .child(text(label).font(TextStyle::new(14.0, 500.0)).color(Color::srgb(0xFFFFFF)));
    Button::new(face).label(label).on_press(on_press).build()
}
