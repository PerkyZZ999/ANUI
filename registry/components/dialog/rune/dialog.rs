use super::icon::IconName;
use super::icon_button::IconButton;
use super::theme::Tokens;
use rune::{El, IntoPressHandler, ScrollSpec, TxHandler, col, el, row, text};

pub struct Dialog<'a> {
    t: &'a Tokens,
    id: String,
    title: String,
    description: String,
    content: Vec<El>,
    actions: Vec<El>,
    on_close: TxHandler,
}

impl<'a> Dialog<'a> {
    /// `on_close` runs for Escape, a click outside and the close button.
    pub fn new<M>(
        t: &'a Tokens,
        id: impl Into<String>,
        title: impl Into<String>,
        on_close: impl IntoPressHandler<M>,
    ) -> Self {
        Dialog {
            t,
            id: id.into(),
            title: title.into(),
            description: String::new(),
            content: vec![],
            actions: vec![],
            on_close: on_close.into_tx_handler(),
        }
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    pub fn child(mut self, child: El) -> Self {
        self.content.push(child);
        self
    }

    /// Button at the end. Add the safe choice first: it gets the focus when nothing precedes it.
    pub fn action(mut self, button: El) -> Self {
        self.actions.push(button);
        self
    }

    /// Adds the dialog to `layer` while `open`. Focus returns to the element with the ID `trigger`.
    pub fn build(self, open: bool, trigger: &str, layer: &mut Vec<El>) {
        if !open {
            return;
        }
        let t = self.t;
        let (id, close) = (self.id, self.on_close);
        let mut head = col().w_full().pr(t.size_control).gap(t.space_sm).child(
            text(self.title.clone())
                .key(format!("{id}-title"))
                .role("heading")
                .font(t.text_title)
                .color(t.color_text)
                .wrap(),
        );
        if !self.description.is_empty() {
            let line = text(self.description.clone()).key(format!("{id}-description"));
            head = head.child(line.font(t.text_body).color(t.color_text_muted).wrap());
        }
        let mut panel = col()
            .w(420.0)
            .max_w_frac(0.95)
            .max_h_frac(0.92)
            .padding(t.space_xl)
            .gap(t.space_lg)
            .radius(t.radius_lg)
            .fill(t.color_surface_raised)
            .border(1.0, t.color_border)
            .child(head);
        if !self.content.is_empty() {
            // Only the content scrolls. The padding leaves room for focus rings, which would be cut off.
            let content = col().w_full().padding(t.space_xs).gap(t.space_lg).children(self.content);
            let view = col().key(format!("{id}-content")).mx(-t.space_xs).my(-t.space_xs);
            panel = panel.child(view.shrink().min_h(0.0).scroll(ScrollSpec::default()).child(content));
        }
        if !self.actions.is_empty() {
            panel = panel.child(row().w_full().justify_end().gap(t.space_sm).children(self.actions));
        }
        // Last in the Tab order, so that the content gets the focus first.
        let x = IconButton::new(t, format!("{id}-close"), IconName::X, "Close").on_press(close.clone()).build();
        panel = panel.child(el().pin(None, Some(t.space_lg), Some(t.space_lg), None).child(x));
        let panel = t.shadow_overlay.iter().fold(panel, |p, shadow| p.box_shadow(*shadow));
        rune_headless::Dialog::new(id.clone())
            .content_key(id)
            .open(true)
            .label(self.title)
            .description(self.description)
            .focus_return(trigger)
            .scrim(el().fill(t.color_scrim))
            .content(panel)
            .on_close_handler(close)
            .build(layer);
    }
}
