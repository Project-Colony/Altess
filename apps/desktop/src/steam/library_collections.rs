//! The collections, and the lists that look like one: hidden games and soundtracks.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// "Your collections".
    pub(crate) fn steam_collections(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// One collection, by its place in `Library::collections`.
    pub(crate) fn steam_collection(&mut self, _index: usize, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// The games the player has hidden.
    pub(crate) fn steam_hidden_games(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// The soundtracks of the account.
    pub(crate) fn steam_soundtracks(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
