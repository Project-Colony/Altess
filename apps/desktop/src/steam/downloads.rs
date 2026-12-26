//! The downloads page. A child module of `builtin::downloads`.

use super::*;

/// What this view remembers between frames.
#[derive(Default)]
pub(super) struct State {}

impl Downloads {
    /// The page. Limits and speeds are already up to date.
    pub(crate) fn steam_page(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
