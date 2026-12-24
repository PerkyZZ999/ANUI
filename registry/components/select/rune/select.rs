use super::icon::{IconName, icon};
use super::theme::Tokens;
use rune::{Cx, El, ScrollSpec, Tx, col, row, text};
use rune_headless::{SelectOption, SelectState};

/// The application owns the open state, a `rune_headless::SelectState`.
pub struct Select<'a> {
    t: &'a Tokens,
    id: String,
    value: String,
    disabled: bool,
    inner: rune_headless::Select,
}

impl<'a> Select<'a> {
    /// `id` names the trigger; options get `<id>-option-<value>`. `label` is the accessible name.
    /// `options` holds pairs of value and visible text.
    pub fn new<S: 'static>(
        t: &'a Tokens,
        id: impl Into<String>,
        label: impl Into<String>,
        options: &[(&str, &str)],
        value: impl Into<String>,
        open: &SelectState,
        lens: impl for<'s> Fn(&'s mut S) -> &'s mut SelectState + Clone + 'static,
    ) -> Self {
        let (id, value) = (id.into(), value.into());
        let inner = rune_headless::Select::new(id.clone())
            .label(label.into())
            .options(options.iter().map(|(v, l)| SelectOption::new(*v, *l)))
            .current(Some(value.as_str()))
            .press_on_return(true)
            .open_state(open, lens);
        Select { t, id, value, disabled: false, inner }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change<S: 'static>(mut self, f: impl Fn(&mut S, &str, &mut Tx) + Clone + 'static) -> Self {
        self.inner = self.inner.on_choose(f);
        self
    }

    /// `layer` collects popups; pass it to `rune_headless::root` with the view.
    pub fn build<S: 'static>(self, cx: &mut Cx<S>, layer: &mut Vec<El>) -> El {
        let t = self.t.clone();
        // As wide as the trigger was in the last layout.
        let width = cx.layout_size(&format!("{}-trigger", self.inner.key())).map_or(0.0, |s| s[0]);
        let shown = self.inner.resolve_current_label().unwrap_or_default();
        let mut trigger = row()
            .test_id(self.id)
            .w_full()
            .h(t.size_control)
            .px(t.space_md)
            .radius(t.radius_md)
            .items_center()
            .justify_between()
            .fill(t.color_control)
            .border(1.0, t.color_control_border)
            .focus_ring(t.focus_width, t.focus_offset, t.color_focus)
            .child(text(shown).font(t.text_body).color(t.color_text).a11y_hidden())
            .child(icon(&t, IconName::ChevronDown, t.color_text));
        trigger = if self.disabled { trigger.opacity(0.5) } else { trigger.hover_fill(t.color_control_hover) };
        let surface = col()
            .test_id(format!("{}-listbox", self.inner.key()))
            .min_w(width)
            .padding(t.space_xs)
            .radius(t.radius_md)
            .fill(t.color_surface_raised)
            .border(1.0, t.color_control_border);
        let surface = t.shadow_overlay.iter().fold(surface, |s, shadow| s.box_shadow(*shadow));
        let value = self.value;
        // A long list scrolls instead of leaving the window.
        let rows = col().key("rows").w_full().shrink().min_h(0.0).scroll(ScrollSpec::default());
        self.inner
            .rows_container(rows)
            .disabled(self.disabled)
            .trigger(trigger)
            .surface(surface)
            .render_option(move |o| {
                let mut r = row()
                    .w_full()
                    .h(t.size_control)
                    .px(t.space_sm)
                    .gap(t.space_sm)
                    .radius(t.radius_sm)
                    .items_center()
                    .justify_between()
                    .hover_fill(t.color_selected)
                    .focus_ring(t.focus_width, -t.focus_width, t.color_focus)
                    .child(text(o.label).font(t.text_body).color(t.color_text).a11y_hidden());
                if o.id == value {
                    r = r.child(icon(&t, IconName::Check, t.color_text));
                }
                r
            })
            .build(layer)
    }
}
