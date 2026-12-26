//! The friends list, its menus and the small windows about one friend.

use crate::app::SteamApp;
use extensions::Action;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The window with the list, in place of `friends_window::show`.
pub fn show(_app: &mut SteamApp, _ctx: &egui::Context, _actions: &mut Vec<Action>) -> bool {
    false
}

/// Nickname, server details, removing and blocking a friend.
pub fn dialogs(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}
