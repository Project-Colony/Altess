//! The Properties window of a game. A child module of `builtin::library_props`.

use super::*;

impl Library {
    /// In place of `Library::properties_window`. Called whatever page the main
    /// window shows.
    pub(crate) fn steam_properties(&mut self, _ui: &Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
