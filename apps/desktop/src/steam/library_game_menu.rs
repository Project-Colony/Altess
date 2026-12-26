//! The menu of a game: right click on a row or a cover, and the cog of its page.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// Opens on a right click on `resp`. The choice goes to `Library::menu_request`.
    pub(crate) fn steam_game_menu(&mut self, _t: &Theme, _ctx: &Ctx, _resp: &egui::Response, _id: AppId, _installed: bool, _running: bool) -> bool {
        false
    }
}

/// The menu of a non-Steam game. `None`: not drawn. `Some` holds the entry
/// that was picked, if any.
pub(crate) fn custom_menu(_t: &Theme, _ctx: &Ctx, _resp: &egui::Response, _game: &CustomGame) -> Option<Option<MenuAct>> {
    None
}
