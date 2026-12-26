//! Signing in: name and password, QR code, codes, the account chooser and the
//! splash while a saved account signs in.

use crate::app::SteamApp;
use egui::Ui;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The whole sign-in window, in place of `login::show`.
pub fn show(_app: &mut SteamApp, _ui: &mut Ui) -> bool {
    false
}
