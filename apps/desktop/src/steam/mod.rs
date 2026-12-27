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
pub mod effects;
pub mod friends;
mod friends_card;
mod friends_dialogs;
mod friends_menu;
pub mod glyphs;
pub mod group_dialogs;
pub mod launch;
pub mod login;
pub mod menus;
pub mod notifications;
pub mod picker;
pub mod settings_window;
pub mod shell;
pub mod small_mode;
pub mod system_info;
pub mod voice;
pub mod voice_web;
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
    pub voice: voice::State,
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
    voice::follow(app, ctx);
    let steam = ui::steam(&app.prefs.theme);
    if steam {
        voice::questions(app, ctx);
        settings_window::show(app, ctx, actions);
        system_info::show(app, ctx);
        menus::leaving(app, ctx);
    } else if std::mem::take(&mut app.steam.settings.open) {
        // Another theme was chosen in the window: the settings go on as a page.
        actions.push(Action::Navigate { page: "settings".into(), arg: None });
    }
    let shown = steam && app.steam.settings.open && !app.bigpicture.active || app.overlay.shows_page("settings");
    if app.steam.settings.went(shown) {
        // The microphone test does not outlive its page. Without one this does nothing.
        app.client.send(client::Command::Voice(model::voice::VoiceOp::MicTest(model::voice::MicTestOp::Cancel)));
    }
}
