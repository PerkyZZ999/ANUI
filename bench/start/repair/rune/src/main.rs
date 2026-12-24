use rune::tok::TextStyle;
use rune::{AppSpec, Color, Cx, El, TextEdit, col, el, row, text};
use rune_headless::Button;
use rune_headless::text_field::TextField;

struct Profile {
    name: TextEdit,
    message: String,
}

fn view(s: &Profile, _: &mut Cx<Profile>) -> El {
    let body = TextStyle::new(14.0, 400.0).lh(20.0);
    let ink = Color::srgb(0x111827);
    let ring = Color::srgb(0x1d4ed8);
    let write = |t: &str| text(t).font(body).color(ink);

    let save = Button::new(
        el().key("save")
            .h(36.0)
            .px(16.0)
            .center()
            .radius(4.0)
            .fill(Color::srgb(0x1d4ed8))
            .focus_ring(0.0, 0.0, Color::TRANSPARENT)
            .child(text("Save profile").font(body).color(Color::srgb(0xffffff))),
    )
    .label("Save profile")
    .on_press(|s: &mut Profile| s.message = "Profile saved".into())
    .build();

    let delete = Button::new(
        el().key("delete")
            .size(36.0, 36.0)
            .center()
            .radius(4.0)
            .border(1.0, Color::srgb(0x6b7280))
            .focus_ring(2.0, 2.0, ring)
            .child(el().size(14.0, 2.0).fill(ink)),
    )
    .on_press(|s: &mut Profile| s.message = "Profile deleted".into())
    .build();

    let name = TextField::input(&s.name, body)
        .key("name")
        .label("Display name")
        .on_edit(|s: &mut Profile| &mut s.name)
        .build()
        .w(288.0)
        .h(36.0)
        .px(12.0)
        .py(8.0)
        .radius(4.0)
        .border(1.0, Color::srgb(0x6b7280))
        .color(ink)
        .focus_ring(2.0, 2.0, ring);

    let content = col()
        .key("profile")
        .w_full()
        .h_full()
        .padding(32.0)
        .gap(16.0)
        .fill(Color::srgb(0xffffff))
        .child(text("Profile").font(TextStyle::new(20.0, 600.0).lh(28.0)).color(ink))
        .child(
            write("Your profile is visible to everyone in the workspace, including guests who were invited to a single project, until you choose to hide it.").nowrap(),
        )
        .child(write("Display name"))
        .child(name)
        .child(row().gap(12.0).child(save).child(delete))
        .child(text("Last saved an hour ago").font(body).color(Color::srgb(0xd1d5db)))
        .child(write(&s.message).key("message").role("status"));
    rune_headless::root(content, vec![])
}

fn main() {
    rune::run(AppSpec::new(
        "Profile",
        (800.0, 560.0),
        || Profile { name: TextEdit::new("Ada Lovelace"), message: String::new() },
        view,
    ));
}
