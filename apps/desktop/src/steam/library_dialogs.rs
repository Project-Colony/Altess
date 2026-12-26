//! The dialogs of the library.

use super::*;

/// What these views remember between frames.
#[derive(Default)]
pub(super) struct State {}

impl Library {
    /// A new collection, or a new name for one.
    pub(crate) fn steam_naming_dialog(&mut self, _ui: &mut Ui, _t: &Theme) -> bool {
        false
    }

    /// "Add Non-Steam Game".
    pub(crate) fn steam_add_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// The non-Steam games of the official client.
    pub(crate) fn steam_import_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// "Install".
    pub(crate) fn steam_install_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// "Uninstall".
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn steam_uninstall_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx, _id: AppId, _name: &str, _installed: Option<&InstalledGame>) -> bool {
        false
    }

    /// Two versions of a save, before a game starts.
    pub(crate) fn steam_cloud_conflict_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// The notice before the first start of a game with Steam DRM.
    pub(crate) fn steam_drm_notice(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// Whose copy of a game to use, in a Steam family.
    pub(crate) fn steam_preferred_copy_dialog(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}
