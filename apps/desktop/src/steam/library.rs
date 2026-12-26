//! The library in the Steam interface: a child module of `builtin::library`,
//! so that its views reach the private state and the helpers of the library.
//! Each view is a file of its own with its own [`State`].

use super::*;

#[path = "library_collections.rs"]
mod collections;
#[path = "library_dialogs.rs"]
mod dialogs;
#[path = "library_filter.rs"]
mod filter;
#[path = "library_game.rs"]
mod game;
#[path = "library_game_menu.rs"]
mod game_menu;
#[path = "library_home.rs"]
mod home;
#[path = "library_side.rs"]
mod side;
#[path = "settings_library.rs"]
mod settings;
#[path = "library_small_mode.rs"]
mod small_mode;

pub(super) use game_menu::custom_menu;
pub(super) use side::Kept;

/// What the views remember between frames, one structure per file.
/// It is the field `steam` of [`Library`].
#[derive(Default)]
#[allow(dead_code)] // each view reads its own part once it is written
pub(super) struct State {
    /// What the column keeps across restarts, see `Saved::steam`.
    pub(super) kept: Kept,
    side: side::State,
    filter: filter::State,
    home: home::State,
    collections: collections::State,
    game: game::State,
    game_menu: game_menu::State,
    dialogs: dialogs::State,
    small_mode: small_mode::State,
}

/// What the views keep across restarts, as another version of Aurora may have
/// written it. What this one cannot read becomes the default, and the rest of
/// the library's file is kept.
pub(super) fn lenient<'de, D: serde::Deserializer<'de>, T: serde::de::DeserializeOwned + Default>(from: D) -> Result<T, D::Error> {
    Ok(serde_json::from_value(serde_json::Value::deserialize(from)?).unwrap_or_default())
}
