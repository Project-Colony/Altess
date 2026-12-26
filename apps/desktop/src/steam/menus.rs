//! What the title row, the tabs and the bottom bar open: the five top menus,
//! the lists under the tabs, the account menu and "Add a Game". `shell.rs`
//! opens and closes them; here is what they hold.

use crate::app::SteamApp;
use crate::builtin::community_home;
use client::{Client, Command, Link};
use egui::Ui;
use extensions::Action;
use i18n::t;
use model::{Persona, PersonaState, SteamId};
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

/// The two entries that end the session.
///
/// shortcut: they do the same, and the saved sign-in of the account stays.
/// Steam forgets it on "Sign Out" and asks before. In Aurora the cross on the
/// account in the sign-in window forgets it.
fn leave(ui: &mut Ui, client: &Client, sign_out: &str) {
    if item(ui, t!("Change Account…")) | item(ui, sign_out) {
        client.send(Command::LogOut);
    }
}

/// The first menu, named "Steam" in Steam.
pub fn client(app: &mut SteamApp, ui: &mut Ui, actions: &mut Vec<Action>) {
    leave(ui, &app.client, t!("Sign Out…"));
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
    page(ui, actions, t!("Add a Friend…"), "community", Some("add"));
    page(ui, actions, t!("Edit Profile Name/Avatar…"), "profile", Some("edit"));
    s::menu_line(ui);
    // Steam's four states, with a tick at the present one. It has no "Busy".
    let now = app.state.me().map(|p| p.state).unwrap_or_default();
    for state in [PersonaState::Online, PersonaState::Away, PersonaState::Invisible, PersonaState::Offline] {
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
    web(ui, t!("Manage Gifts and Guest Passes…"), &format!("https://steamcommunity.com/profiles/{}/inventory/#pending_gifts", app.state.steam_id));
    page(ui, actions, t!("Add a Non-Steam Game to My Library…"), "library", Some("add"));
}

/// Steam also has a system report, system information and a test of its
/// runtime here. Aurora has none of the three.
pub fn help(ui: &mut Ui, actions: &mut Vec<Action>) {
    page(ui, actions, t!("Steam Support|steam"), "support", None);
    s::menu_line(ui);
    web(ui, t!("Privacy Policy"), "https://store.steampowered.com/privacy_agreement/");
    web(ui, t!("Legal Information"), "https://store.steampowered.com/legal/");
    web(ui, t!("Steam Subscriber Agreement"), "https://store.steampowered.com/subscriber_agreement/");
    s::menu_line(ui);
    page(ui, actions, t!("About Aurora"), "settings", Some("about"));
}

/// Whether there is a list under a tab, by the page of the tab.
pub fn has_tab_list(tab: &str) -> bool {
    matches!(tab, "store" | "library" | community_home::PAGE | "profile")
}

/// The list under a tab. What Aurora has no page for opens on the web.
pub fn tab_list(me: SteamId, tab: &str, ui: &mut Ui, actions: &mut Vec<Action>) {
    let mut open = |ui: &mut Ui, label: &str, target: &str, arg: Option<&str>| page(ui, actions, label, target, arg);
    match tab {
        "store" => {
            open(ui, t!("Featured|steam"), "store", None);
            open(ui, t!("Discovery Queue"), "store", Some("discovery"));
            open(ui, t!("Wishlist"), "store", Some("wishlist"));
            web(ui, t!("Personal Calendar"), "https://store.steampowered.com/personalcalendar");
            open(ui, t!("Points Shop|steam"), "store", Some("points"));
            web(ui, t!("News"), "https://store.steampowered.com/news/");
            web(ui, t!("Charts"), "https://store.steampowered.com/charts/");
        }
        "library" => {
            open(ui, t!("Home|steam"), "library", None);
            open(ui, t!("Collections|steam"), "library", Some("collections"));
            s::menu_line(ui);
            open(ui, t!("Downloads"), "downloads", None);
        }
        community_home::PAGE => {
            open(ui, t!("Home|steam"), community_home::PAGE, None);
            open(ui, t!("Discussions|steam"), community_home::PAGE, Some("discussions"));
            open(ui, t!("Workshop|steam"), "workshop", None);
            open(ui, t!("Market"), "inventory", Some("listings"));
            open(ui, t!("Broadcasts|steam"), community_home::PAGE, Some("broadcasts"));
        }
        "profile" => {
            open(ui, t!("Activity"), community_home::PAGE, Some("friends"));
            open(ui, t!("Profile"), "profile", None);
            open(ui, t!("Friends|steam"), "community", Some("friends"));
            open(ui, t!("Groups|steam"), "profile", Some("groups"));
            open(ui, t!("Content"), "user_files", Some(&format!("{me}/screenshots")));
            open(ui, t!("Badges"), "profile", Some("badges"));
            open(ui, t!("Inventory"), "inventory", None);
            web(ui, t!("Steam Replay|steam"), "https://store.steampowered.com/replay/");
        }
        _ => {}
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
pub fn account(app: &mut SteamApp, button: &egui::Response, _t: &Theme, _me: &Persona, actions: &mut Vec<Action>) -> bool {
    s::menu_under(button, 0, |ui| account_entries(ui, &app.state, &app.client, actions));
    true
}

fn account_entries(ui: &mut Ui, state: &client::State, client: &Client, actions: &mut Vec<Action>) {
    page(ui, actions, t!("View My Profile"), "profile", None);
    if s::menu_value(ui, t!("Account Details:"), &state.account).clicked() {
        actions.push(Action::Navigate { page: "settings".into(), arg: Some("account-details".into()) });
        ui.close();
    }
    web(ui, t!("Store Preferences"), "https://store.steampowered.com/account/preferences/");
    // Steam opens the page that adds funds to it.
    if s::menu_value(ui, t!("View My Wallet"), &money(state)).clicked() {
        crate::links::open_http("https://store.steampowered.com/steamaccount/addfunds");
        ui.close();
    }
    s::menu_line(ui);
    leave(ui, client, t!("Sign Out of Account…"));
}

/// What is in the wallet, and what Steam has not released yet.
fn money(state: &client::State) -> String {
    let Some((balance, currency)) = state.wallet else { return String::new() };
    let amount = model::format_money(balance, currency);
    match state.wallet_pending {
        0 => amount,
        pending => t!("{amount} ({pending} pending)", amount = amount, pending = model::format_money(pending, currency)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Rect, Shape, vec2};

    /// The texts that `add` paints, from top to bottom.
    fn texts(mut add: impl FnMut(&mut Ui)) -> Vec<String> {
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        Theme { widget_style: ui::WidgetStyle::Steam, ..Theme::nevko() }.apply(&ctx);
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 600.0));
        let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ui| add(ui));
        out.textures_delta.clear();
        out.shapes.iter().filter_map(|s| if let Shape::Text(t) = &s.shape { Some(t.galley.text().to_owned()) } else { None }).collect()
    }

    #[test]
    fn the_lists_under_the_tabs_are_those_of_steam() {
        let list = |tab: &str| texts(|ui| tab_list(1, tab, ui, &mut Vec::new())).join(", ");
        assert_eq!(list("store"), "Featured, Discovery Queue, Wishlist, Personal Calendar, Points Shop, News, Charts");
        assert_eq!(list("library"), "Home, Collections, Downloads");
        assert_eq!(list(community_home::PAGE), "Home, Discussions, Workshop, Market, Broadcasts");
        assert_eq!(list("profile"), "Activity, Profile, Friends, Groups, Content, Badges, Inventory, Steam Replay");
        assert!(["store", "library", community_home::PAGE, "profile"].into_iter().all(has_tab_list) && !has_tab_list("plugins"));
    }

    #[test]
    fn the_account_menu_tells_what_is_in_the_wallet() {
        let client = Client::from_sender(tokio::sync::mpsc::unbounded_channel().0);
        let mut state = client::State { account: "demo".into(), wallet: Some((1234, 1)), wallet_pending: 250, ..Default::default() };
        let shown = |state: &client::State| texts(|ui| account_entries(ui, state, &client, &mut Vec::new()));
        assert_eq!(shown(&state), [
            "View My Profile", "Account Details:demo", "Store Preferences", "View My Wallet$12.34 ($2.50 pending)",
            "Change Account…", "Sign Out of Account…",
        ]);
        state.wallet_pending = 0;
        assert_eq!(shown(&state)[3], "View My Wallet$12.34");
        state.wallet = None;
        assert_eq!(money(&state), "");
    }
}
