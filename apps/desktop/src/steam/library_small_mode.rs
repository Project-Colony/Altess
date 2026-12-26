//! The list of games of Small Mode.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// In place of `Library::show_small_mode`, dialogs included.
    pub(crate) fn steam_small_mode(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
