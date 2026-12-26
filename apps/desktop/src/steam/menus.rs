//! What the title row, the tabs and the bottom bar open: the five top menus,
//! the lists under the tabs, the account menu and "Add a Game". `shell.rs`
//! opens and closes them; here is what they hold.

use crate::app::SteamApp;
use client::{Command, Link};
use egui::Ui;
use extensions::Action;
use i18n::t;
use model::{Persona, PersonaState};
use ui::Theme;
use ui::steam_style as s;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// An entry of a menu. True when it was picked, which also closes the menu.
fn item(ui: &mut Ui, label: &str) -> bool {
    let picked = s::menu_item(ui, label).clicked();
    if picked {
        ui.close();
    }
    picked
}

/// An entry that opens a page.
fn page(ui: &mut Ui, actions: &mut Vec<Action>, label: &str, page: &str, arg: Option<&str>) {
    if item(ui, label) {
        actions.push(Action::Navigate { page: page.into(), arg: arg.map(String::from) });
    }
}

/// An entry that opens a web page in the browser.
fn web(ui: &mut Ui, label: &str, url: &str) {
    if item(ui, label) {
        crate::links::open_http(url);
    }
}

/// The first menu, named "Steam" in Steam.
pub fn client(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    if item(ui, t!("Change Account…")) {
        app.client.send(Command::LogOut);
    }
    connection(app, ui);
    s::menu_line(ui);
    if item(ui, t!("Check for Aurora updates…")) {
        crate::updater::check(ui.ctx().clone(), true);
    }
    s::menu_line(ui);
    page(ui, actions, t!("Restore game backup…|steam"), "library", Some("restore"));
    s::menu_line(ui);
    page(ui, actions, t!("Settings"), "settings", None);
    s::menu_line(ui);
    if item(ui, t!("Exit")) {
        app.request_exit(ui.ctx());
    }
}

/// Offline mode on or off. Both while Aurora looks for a connection.
fn connection(app: &SteamApp, ui: &mut Ui) {
    if app.state.link != Link::Online && item(ui, t!("Go Online…")) {
        app.client.send(Command::GoOnline);
    }
    if app.state.link != Link::Offline && item(ui, t!("Go Offline…")) {
        app.client.send(Command::GoOffline);
    }
}

pub fn view(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    page(ui, actions, t!("Library"), "library", None);
    page(ui, actions, t!("Hidden Games"), "library", Some("hidden"));
    page(ui, actions, t!("Soundtracks"), "library", Some("soundtracks"));
    page(ui, actions, t!("Downloads"), "downloads", None);
    s::menu_line(ui);
    if item(ui, if app.prefs.small_mode { t!("Large Mode|steam") } else { t!("Small Mode|steam") }) {
        actions.push(Action::ToggleSmallMode);
    }
    if item(ui, t!("Big Picture Mode")) {
        actions.push(Action::EnterBigPicture);
    }
    s::menu_line(ui);
    if item(ui, t!("Friends & Chat|steam")) {
        app.friends_window.open = true;
    }
    page(ui, actions, t!("Players|steam"), "community", Some("players"));
    page(ui, actions, t!("Game Servers"), "servers", None);
    page(ui, actions, t!("Inventory"), "inventory", None);
    page(ui, actions, t!("Update News|steam"), "library", Some("news"));
    s::menu_line(ui);
    page(ui, actions, t!("Screenshots"), "screenshots", None);
}

pub fn friends(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    if item(ui, &t!("View Friends List ({n} Online)", n = app.state.online_friend_count())) {
        app.friends_window.open = true;
    }
    s::menu_line(ui);
    page(ui, actions, t!("Edit Profile Name/Avatar…"), "profile", Some("edit"));
    s::menu_line(ui);
    let now = app.state.me().map(|p| p.state).unwrap_or_default();
    status(app, ui, now);
}

/// The states you can take, with a tick at the present one.
fn status(app: &SteamApp, ui: &mut Ui, now: PersonaState) {
    for state in PersonaState::SELECTABLE {
        let label = if state == PersonaState::Away { t!("Away|steam").to_owned() } else { i18n::tr_dyn(state.label()) };
        if s::menu_check(ui, &label, state == now).clicked() {
            app.client.send(Command::SetPersonaState(state));
            ui.close();
        }
    }
}

pub fn games(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    page(ui, actions, t!("View Games Library"), "library", None);
    s::menu_line(ui);
    if item(ui, t!("Activate a Product on Steam…")) {
        app.activate = Some(Default::default());
    }
    web(ui, t!("Redeem a Steam Wallet Code…"), "https://store.steampowered.com/account/redeemwalletcode");
    page(ui, actions, t!("Add a Non-Steam Game to My Library…"), "library", Some("add"));
}

pub fn help(ui: &mut Ui, actions: &mut Vec<Action>) {
    page(ui, actions, t!("Steam Support|steam"), "support", None);
}

/// The list under a tab, by the page of the tab. False: this tab has none.
pub fn has_tab_list(app: &SteamApp, tab: &str) -> bool {
    !crate::shell::tab_menu_items(app, tab).is_empty()
}

pub fn tab_list(app: &SteamApp, tab: &str, ui: &mut Ui, actions: &mut Vec<Action>) {
    for entry in crate::shell::tab_menu_items(app, tab) {
        match entry {
            Some((_, label, target, arg)) => page(ui, actions, &label, target, arg.as_deref()),
            None => s::menu_line(ui),
        }
    }
}

/// "Add a Game" in the bottom bar.
pub fn add_game(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    page(ui, actions, t!("Add a Non-Steam Game…"), "library", Some("add"));
    if item(ui, t!("Activate a Product on Steam…")) {
        app.activate = Some(Default::default());
    }
    page(ui, actions, t!("Browse the Steam Store for Games…"), "store", None);
}

/// The menu of the account button.
pub fn account(app: &mut SteamApp, button: &egui::Response, _t: &Theme, me: &Persona, actions: &mut Vec<Action>) -> bool {
    s::menu_under(button, 0, |ui| {
        page(ui, actions, t!("View My Profile"), "profile", None);
        page(ui, actions, t!("Settings"), "settings", None);
        s::menu_line(ui);
        status(app, ui, me.state);
        s::menu_line(ui);
        connection(app, ui);
        s::menu_line(ui);
        if item(ui, t!("Sign out of account")) {
            app.client.send(Command::LogOut);
        }
        if item(ui, t!("Exit Aurora")) {
            app.request_exit(ui.ctx());
        }
    });
    true
}
