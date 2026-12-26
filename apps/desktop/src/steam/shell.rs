//! The main window around the pages: title row, tabs, address bar, bottom bar.

use crate::app::SteamApp;
use egui::Ui;
use extensions::Action;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The whole main window, in place of `shell::show_with_theme`.
pub fn show(_app: &mut SteamApp, _ui: &mut Ui, _actions: &mut Vec<Action>) -> bool {
    false
}
