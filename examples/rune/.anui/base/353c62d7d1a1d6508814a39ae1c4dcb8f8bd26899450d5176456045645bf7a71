use super::icon::{IconName, icon};
use super::theme::Tokens;
use rune::{Color, El, Orientation, Tx, col, el, row, text};
use rune_headless::{TabItem, Tabs};

/// One destination: value, visible text and icon.
pub type SidebarItem = (&'static str, &'static str, IconName);

/// Items get the ID `<id>-item-<value>`. `label` is the accessible name, such as "Settings sections".
pub fn sidebar<S: 'static>(
    t: &Tokens,
    id: &str,
    label: &str,
    items: &'static [SidebarItem],
    value: &str,
    on_change: impl Fn(&mut S, &str, &mut Tx) + 'static,
) -> El {
    let (theme, prefix) = (t.clone(), id.to_string());
    let list = Tabs::new(id)
        .label(label)
        .orientation(Orientation::Vertical)
        .selected_opt(items.iter().position(|i| i.0 == value))
        .tabs(items.iter().map(|i| TabItem::new(i.0, i.1)))
        .tablist(col().key(id.to_string()).w_full().gap(t.space_xs))
        .render_tab(move |tab| {
            let t = &theme;
            let ink = if tab.selected { t.color_text } else { t.color_text_muted };
            row()
                .key(format!("{prefix}-item-{}", tab.id))
                .w_full()
                .h(t.size_control)
                .px(t.space_sm)
                .gap(t.space_sm)
                .radius(t.radius_md)
                .items_center()
                .fill(if tab.selected { t.color_selected } else { Color::TRANSPARENT })
                .hover_fill(if tab.selected { t.color_selected } else { t.color_control_hover })
                .focus_ring(t.focus_width, -t.focus_width, t.color_focus)
                .child(icon(t, items[tab.index].2, ink))
                .child(text(tab.label).font(t.text_label).color(ink).truncate().a11y_hidden())
        })
        .on_select_tx(move |s: &mut S, _, id, tx| on_change(s, id, tx))
        .build_tablist();
    row()
        .w(192.0)
        .h_full()
        .fill(t.color_surface)
        .child(el().grow(1.0).padding(t.space_sm).child(list))
        .child(el().w(1.0).h_full().fill(t.color_border))
}
