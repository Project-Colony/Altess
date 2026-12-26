//! The settings in a window of their own. `settings_pages.rs` draws what is in it.

use crate::app::SteamApp;
use extensions::Action;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// Called on every frame, see [`super::windows`].
pub fn show(_app: &mut SteamApp, _ctx: &egui::Context, _actions: &mut Vec<Action>) {}
