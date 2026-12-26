//! The panel of the bell and the toasts.

use crate::app::SteamApp;
use extensions::Action;
use ui::Theme;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The panel under the bell.
pub fn panel(_app: &SteamApp, _bell: &egui::Response, _t: &Theme, _data: &model::Notifications, _actions: &mut Vec<Action>) -> bool {
    false
}

/// The boxes that slide in at the bottom right.
pub fn toasts(_app: &mut SteamApp, _ctx: &egui::Context, _keyboard_inset: f32) -> bool {
    false
}
