//! This file is yours: ANUI created it once and never changes it.

use crate::anui::settings_view::{self, SettingsState};
use rune::{AppSpec, Tx};

pub fn save(_s: &mut SettingsState, _: &mut Tx) {
    eprintln!("save");
}

pub fn reset(_s: &mut SettingsState, _: &mut Tx) {
    eprintln!("reset");
}

pub fn run() {
    rune::run(AppSpec {
        poll: Some(settings_view::poll),
        ..AppSpec::new("Settings", (800.0, 560.0), SettingsState::default, settings_view::view)
    });
}
