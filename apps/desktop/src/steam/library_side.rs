//! The left column of the library, and the split between it and the page.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// The column and the page beside it, in place of the two panels of
    /// `Library::page`. The page is one of the functions that `Library::page`
    /// calls in its central panel, chosen the same way. The first point of
    /// `ui` is the line over the page, #24282f, which the column does not have.
    pub(crate) fn steam_page(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// What is in the column.
    pub(crate) fn steam_sidebar(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
