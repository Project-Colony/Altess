//! What the title row, the tabs and the bottom bar open: the five top menus,
//! the lists under the tabs, the account menu and "Add a Game".

use crate::app::SteamApp;
use extensions::Action;
use model::Persona;
use ui::Theme;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// The menu of the account button.
pub fn account(_app: &mut SteamApp, _button: &egui::Response, _t: &Theme, _me: &Persona, _actions: &mut Vec<Action>) -> bool {
    false
}
