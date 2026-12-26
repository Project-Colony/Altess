//! Moving, backing up and restoring a game. A child module of
//! `builtin::storage_ui`.

use super::*;

impl StorageDialog {
    /// `None`: not drawn. `Some` holds what `StorageDialog::show` returns:
    /// whether the dialog stays open.
    pub(crate) fn steam_show(&mut self, _ui: &Ui, _t: &Theme, _ctx: &mut Ctx, _salt: &str) -> Option<bool> {
        None
    }
}
