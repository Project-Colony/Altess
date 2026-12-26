//! The notice that a new version is ready. A child module of `updater`.

use super::*;

/// In place of `updater::window`.
pub(super) fn window(_app: &mut SteamApp, _ctx: &egui::Context) -> bool {
    false
}
