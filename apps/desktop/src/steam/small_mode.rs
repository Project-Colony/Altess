//! The window of Small Mode. `library_small_mode.rs` draws the list in it.

use crate::app::SteamApp;
use egui::Ui;
use extensions::Action;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The whole window, in place of `shell::show_small_mode`.
pub fn show(_app: &mut SteamApp, _ui: &mut Ui, _actions: &mut Vec<Action>) -> bool {
    false
}
