//! The panel of the filter button.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// What is in the panel.
    pub(crate) fn steam_filter_panel(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &Ctx) -> bool {
        false
    }
}
