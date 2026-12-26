//! The page of a game.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// A game of the account, installed or not.
    pub(crate) fn steam_game_page(&mut self, _id: AppId, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// A non-Steam game, by its place in `Library::custom`.
    pub(crate) fn steam_custom_page(&mut self, _index: usize, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// A post of the activity feed, opened.
    pub(crate) fn steam_reader(&mut self, _ui: &mut Ui, _t: &Theme) -> bool {
        false
    }
}
