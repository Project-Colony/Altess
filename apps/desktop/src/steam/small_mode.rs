//! The window of Small Mode. `library_small_mode.rs` draws the list in it.

use crate::app::SteamApp;
use egui::Ui;
use extensions::Action;

/// The window at first, and the smallest one.
pub const FIRST_SIZE: [f32; 2] = [400.0, 800.0];
pub const LEAST_SIZE: [f32; 2] = [230.0, 100.0];

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The whole window, in place of `shell::show_small_mode`.
pub fn show(_app: &mut SteamApp, _ui: &mut Ui, _actions: &mut Vec<Action>) -> bool {
    false
}
