//! The home page of the library: what's new, the shelves and all games.

use super::*;

// ---------- what is kept ----------

/// How the games of a shelf or of a collection are sorted, in the order of Steam's list.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub(super) enum Order {
    #[default]
    Name,
    Friends,
    Achievements,
    Hours,
    Played,
    Released,
    Added,
    Size,
    Metacritic,
    Reviews,
}

/// What a shelf shows.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
enum Show {
    Favorites,
    /// One of the player's collections, by [`collection_key`].
    Collection(String),
    /// The player's own games, and those of the rest of the family.
    Mine,
    Family,
    Uncategorized,
    All,
    Recent,
    /// The collections themselves.
    Collections,
    Soundtracks,
}

#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
struct Shelf {
    /// Different for every shelf; two shelves may show the same.
    id: u32,
    /// Nothing until the player has chosen.
    show: Option<Show>,
    order: Order,
    /// All rows, not only the first one.
    open: bool,
}

/// What these views keep between two starts.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(in crate::builtin::library) struct Saved {
    shelves: Vec<Shelf>,
    /// No events and announcements in "What's New".
    updates_only: bool,
    /// How much news of a game the player wants, from -2 to 2. Not in the list: 0.
    interest: BTreeMap<AppId, i8>,
    /// Posts the player took away, by their id.
    removed: BTreeSet<String>,
    /// The order of the page of a collection. Steam has one for all of them.
    pub(super) order: Order,
}

impl Default for Saved {
    /// Steam's own shelves, without "Play Next", for which Aurora has no data.
    fn default() -> Self {
        let recent = Shelf { id: 1, show: Some(Show::Recent), ..Default::default() };
        let all = Shelf { id: 2, show: Some(Show::All), open: true, ..Default::default() };
        Self { shelves: vec![recent, all], updates_only: false, interest: BTreeMap::new(), removed: BTreeSet::new(), order: Order::Name }
    }
}

impl Saved {
    /// A collection was deleted, and its shelves with it.
    pub(in crate::builtin::library) fn forget_collection(&mut self, key: &str) {
        self.shelves.retain(|s| !matches!(&s.show, Some(Show::Collection(k)) if k == key));
    }
}

/// What these views remember between frames.
#[derive(Default)]
pub(in crate::builtin::library) struct State {
    pub(in crate::builtin::library) saved: Saved,
}

impl Library {
    /// The home page.
    pub(crate) fn steam_home(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }

    /// "Update News" of the View menu.
    pub(crate) fn steam_news(&mut self, _ui: &mut Ui, _t: &Theme, _ctx: &mut Ctx) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_home_page_is_kept_and_a_file_of_another_version_does_no_harm() {
        use extensions::Extension as _;
        let mut library = Library::default();
        library.favorites.insert(620);
        library.steam.home.saved.shelves[0].show = Some(Show::Family);
        let file = library.save().unwrap();
        let mut again = Library::default();
        again.load(&file);
        assert_eq!(again.steam.home.saved, library.steam.home.saved);
        // A kind of shelf that this version does not know.
        again.load(&file.replace("\"Family\"", "\"PlayNext\""));
        assert_eq!(again.steam.home.saved, Saved::default());
        assert!(again.favorites.contains(&620), "the rest is read");
        again.load(r#"{"favorites":[7]}"#);
        assert_eq!(again.steam.home.saved.shelves.len(), 2, "a file from before the Steam interface");
    }
}
