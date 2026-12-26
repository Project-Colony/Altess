//! The interface of the Steam desktop client. It is drawn when the active
//! theme sets `widget_style = "steam"`; every other theme keeps Aurora's own.
//!
//! A drawing function that has a version here hands over in its first lines:
//! `if ui::steam(t) && self.steam_home(ui, t, ctx) { return; }`. The new
//! function returns `false` as long as it draws nothing, and the old one goes
//! on. A new function must therefore never call the old one it stands for.
//!
//! The controls are in `ui::steam_style`. A view that needs the private state
//! of a built-in page is a child module of that page and is declared there:
//! `library.rs` with `library_*.rs`, `properties.rs`, `downloads.rs`,
//! `settings_pages.rs` with the pages beside it, `storage.rs` and `update.rs`.
//! The others are declared below.

use crate::app::SteamApp;
use extensions::Action;

pub mod chat;
pub mod cover;
pub mod friends;
pub mod glyphs;
pub mod launch;
pub mod login;
pub mod menus;
pub mod notifications;
pub mod settings_window;
pub mod shell;
pub mod small_mode;
pub mod web_style;

/// What the views remember between frames, one structure per file.
/// It is the field `steam` of [`SteamApp`].
#[derive(Default)]
#[allow(dead_code)] // each view reads its own part once it is written
pub struct State {
    pub shell: shell::State,
    pub menus: menus::State,
    pub notifications: notifications::State,
    pub settings: settings_window::State,
    pub friends: friends::State,
    pub chat: chat::State,
    pub login: login::State,
    pub launch: launch::State,
    pub small_mode: small_mode::State,
}

/// A time of the day in seconds: "2:44", in English "2:44 AM".
pub fn clock(time: u64) -> String {
    let (h, m) = (time / 3600 % 24, time / 60 % 60);
    if i18n::language() == i18n::Lang::English {
        format!("{}:{m:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" })
    } else {
        format!("{h}:{m:02}")
    }
}

/// The views that have a window of their own, and the questions that can come
/// up over every page. Called on every frame, also while the main window is
/// hidden in the tray.
pub fn windows(app: &mut SteamApp, ctx: &egui::Context, actions: &mut Vec<Action>) {
    if ui::steam(&app.prefs.theme) {
        settings_window::show(app, ctx, actions);
        menus::leaving(app, ctx);
    } else if std::mem::take(&mut app.steam.settings.open) {
        // Another theme was chosen in the window: the settings go on as a page.
        actions.push(Action::Navigate { page: "settings".into(), arg: None });
    }
}

/// Seconds between the clock of this computer and UTC.
pub fn clock_offset(now: u64) -> i64 {
    let (clock, _) = crate::bigpicture::system::local_clock_hm();
    let minutes = clock.split_once(':').and_then(|(h, m)| Some(h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?));
    let ahead = minutes.map_or(0, |m| m - (now / 60 % 1440) as i64);
    // Time zones go from 12 hours behind to 14 hours ahead, in quarters of an hour.
    let ahead = if ahead <= -720 { ahead + 1440 } else if ahead > 840 { ahead - 1440 } else { ahead };
    (ahead as f64 / 15.0).round() as i64 * 900
}
