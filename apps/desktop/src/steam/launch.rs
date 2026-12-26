//! Small windows of the client: a game that starts, a product key, the
//! question before exiting.

use crate::app::SteamApp;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// "Launching…", in place of `launch_popup::show`.
pub fn popup(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}

/// "Activate a Product on Steam".
pub fn activate_dialog(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}

/// The question before exiting while something downloads.
pub fn exit_dialog(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}
