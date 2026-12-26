//! The settings: the list at the left and the pages. A child module of
//! `builtin::settings`.

use super::*;

/// What these views remembers between frames.
#[derive(Default)]
pub(super) struct State {}

impl Settings {
    /// The list and the page that is open.
    pub(crate) fn steam_page(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
