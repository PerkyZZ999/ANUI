use super::icon::{IconName, icon};
use super::icon_button::IconButton;
use super::theme::Tokens;
use rune::{El, LiveRegion, Tx, el, row, text};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Info,
    Success,
    Danger,
}

/// Message and timer. The application keeps it, and calls `poll` from `AppSpec::poll`.
#[derive(Clone, Debug, Default)]
pub struct ToastState {
    message: Option<(String, Kind)>,
    left: f64,
    since: Option<f64>,
}

impl ToastState {
    /// Show a message for `seconds`, replacing an earlier one.
    pub fn show(&mut self, tx: &mut Tx, message: impl Into<String>, kind: Kind, seconds: f64) {
        self.message = Some((message.into(), kind));
        self.left = seconds;
        self.since = Some(tx.clock());
        tx.wake_at(tx.clock() + seconds);
    }

    pub fn dismiss(&mut self) {
        *self = ToastState::default();
    }

    /// Closes the toast when its time is over. Returns true if the view changed.
    pub fn poll(&mut self, now: f64) -> bool {
        let over = self.message.is_some() && self.since.is_some_and(|s| now - s >= self.left - 0.001);
        if over {
            self.dismiss();
        }
        over
    }

    /// The time stops while the pointer is on the toast.
    fn hold(&mut self, on: bool, tx: &mut Tx) {
        let now = tx.clock();
        if on {
            self.left -= self.since.take().map_or(0.0, |s| now - s);
        } else if self.message.is_some() {
            self.since = Some(now);
            tx.wake_at(now + self.left);
        }
    }
}

/// Adds the toast to `layer` while it has a message. `lens` finds the state in the application's state.
pub fn toast<S: 'static>(
    t: &Tokens,
    id: &str,
    state: &ToastState,
    lens: impl for<'s> Fn(&'s mut S) -> &'s mut ToastState + Clone + 'static,
    layer: &mut Vec<El>,
) {
    let Some((message, kind)) = state.message.clone() else { return };
    let (name, color, role, live) = match kind {
        Kind::Info => (IconName::Info, t.color_accent_text, "status", LiveRegion::Polite),
        Kind::Success => (IconName::Check, t.color_success_text, "status", LiveRegion::Polite),
        Kind::Danger => (IconName::TriangleAlert, t.color_danger_text, "alert", LiveRegion::Assertive),
    };
    let dismiss = lens.clone();
    let panel = row()
        .max_w(384.0)
        .items_center()
        .gap(t.space_sm)
        .py(t.space_xs)
        .pl(t.space_md)
        .pr(t.space_xs)
        .radius(t.radius_lg)
        .fill(t.color_surface_raised)
        .border(1.0, t.color_border)
        .child(icon(t, name, color))
        .child(text(message.clone()).font(t.text_body).color(t.color_text).wrap().shrink())
        .child(
            IconButton::new(t, format!("{id}-dismiss"), IconName::X, "Dismiss")
                .on_press(move |s: &mut S| dismiss(s).dismiss())
                .build(),
        );
    let panel = t.shadow_overlay.iter().fold(panel, |p, shadow| p.box_shadow(*shadow));
    let panel = rune_headless::toast::Toast::new(id)
        .content(panel)
        .role(role)
        .live_region(live)
        .label(message)
        .on_hover_change(move |s: &mut S, on, tx| lens(s).hold(on, tx))
        .build();
    layer.push(el().pin(None, None, Some(t.space_xl), Some(t.space_xl)).child(panel));
}
