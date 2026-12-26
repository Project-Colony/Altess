//! The questions about friends: nicknames, categories, removing, blocking.

use crate::app::SteamApp;
use client::{Client, Command, LaunchArgs, State as Steam};
use egui::{Id, Key, ScrollArea, Ui};
use i18n::t;
use model::{AppId, Relationship, SteamId};
use std::collections::BTreeSet;
use ui::steam_style::{self as s, Look, hex};
use ui::widgets::{self as w, EditMenu};

#[derive(Clone, Debug, PartialEq)]
pub enum Dialog {
    Nickname { id: SteamId, text: String },
    /// Remove a friend, or take back an invitation.
    Remove(SteamId),
    Block { id: SteamId, block: bool },
    /// Ignore all these requests.
    IgnoreAll(Vec<SteamId>),
    /// The server that a friend plays on.
    Server { name: String, game: AppId, addr: String },
    /// The categories that a friend is in.
    Categorize { id: SteamId, on: BTreeSet<i32> },
    /// A category, or a new one.
    Category { id: Option<i32>, name: String, members: BTreeSet<SteamId>, filter: String },
}

impl Dialog {
    /// The categories of a friend. Without any, the first one is made.
    pub fn categorize(state: &Steam, id: SteamId) -> Self {
        if state.friend_categories.is_empty() {
            return Self::new_category(Some(id));
        }
        Self::Categorize { id, on: state.friend_categories.iter().filter(|c| c.members.contains(&id)).map(|c| c.id).collect() }
    }

    pub fn new_category(first: Option<SteamId>) -> Self {
        Self::Category { id: None, name: String::new(), members: first.into_iter().collect(), filter: String::new() }
    }

    pub fn edit(state: &Steam, id: i32) -> Option<Self> {
        let c = state.friend_categories.iter().find(|c| c.id == id)?;
        Some(Self::Category { id: Some(id), name: c.name.clone(), members: c.members.iter().copied().collect(), filter: String::new() })
    }
}

/// What a frame of a dialog leads to.
enum Next {
    Stay,
    Close,
    /// Another one in its place.
    Open(Dialog),
}

/// Shows the dialog that is open, in the window it was opened from.
pub fn show(app: &mut SteamApp, ctx: &egui::Context) {
    let Some((window, mut dialog)) = app.steam.friends.dialog.take() else { return };
    if window != ctx.viewport_id() {
        app.steam.friends.dialog = Some((window, dialog));
        return;
    }
    // It fits in a window of 226 points.
    let width = (ctx.content_rect().width() - 64.0).clamp(170.0, 420.0);
    let modal = w::modal(ctx, Id::unique("steam-friend-dialog")).show(ctx, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 8.0;
        contents(ui, &app.state, &app.client, &app.local, &mut dialog)
    });
    let next = if modal.should_close() { Next::Close } else { modal.inner };
    app.steam.friends.dialog = match next {
        Next::Close => None,
        Next::Stay => Some((window, dialog)),
        Next::Open(other) => Some((window, other)),
    };
}

fn contents(ui: &mut Ui, state: &Steam, client: &Client, local: &local::LocalState, dialog: &mut Dialog) -> Next {
    let name = |id: SteamId| state.persona(id).display_name();
    let enter = ui.input(|i| i.key_pressed(Key::Enter));
    match dialog {
        Dialog::Nickname { id, text } => {
            let has = state.persona(*id).nickname.is_some_and(|n| !n.is_empty());
            s::dialog_title(ui, if has { t!("Change Nickname") } else { t!("Add Nickname") }, false);
            s::dialog_text(ui, if has { t!("Change the nickname you've selected for this friend.") } else { t!("Add a persistent nickname to keep track of this friend.") });
            let field = s::input(ui, text, t!("Enter a nickname"), ui.available_width(), false).with_edit_menu();
            w::autofocus(&field, true);
            let picked = choice(ui, (t!("OK"), Look::Blue, true));
            if picked == Some(true) || enter {
                let nickname = Some(text.trim().to_owned()).filter(|n| !n.is_empty());
                client.send(Command::SetNickname { steam_id: *id, nickname });
                return Next::Close;
            }
            closes(picked)
        }
        Dialog::Remove(id) => {
            let sent = state.friends.get(id) == Some(&Relationship::RequestInitiator);
            let title = if sent { t!("Cancel Invitation") } else { t!("Remove as Friend") };
            s::dialog_title(ui, title, true);
            let text = if sent { t!("Are you sure you want to cancel your invitation to {name}?", name = name(*id)) } else { t!("Are you sure you want to remove {name} from your friends list?", name = name(*id)) };
            s::dialog_text(ui, &text);
            confirm(ui, (if sent { t!("Confirm") } else { title }, Look::Red, true), || client.send(Command::RemoveFriend { steam_id: *id }))
        }
        Dialog::Block { id, block } => {
            let title = if *block { t!("Block All Communication") } else { t!("Unblock All Communication") };
            s::dialog_title(ui, title, *block);
            let text = if *block {
                t!("Are you sure you want to block all communication with {name}? You won't be able to send or receive direct messages, won't receive notifications about incoming messages, invites, etc.", name = name(*id))
            } else {
                t!("Are you sure you want to allow communication with {name} again?", name = name(*id))
            };
            s::dialog_text(ui, &text);
            confirm(ui, (title, if *block { Look::Red } else { Look::Blue }, true), || client.send(Command::BlockFriend { steam_id: *id, block: *block }))
        }
        Dialog::IgnoreAll(ids) => {
            s::dialog_title(ui, t!("Ignore All Friend Requests"), true);
            s::dialog_text(ui, t!("Are you sure you want to ignore all pending friend requests?"));
            confirm(ui, (t!("Confirm"), Look::Red, true), || ids.iter().for_each(|id| client.send(Command::RemoveFriend { steam_id: *id })))
        }
        Dialog::Server { name, game, addr } => server(ui, state, client, local, name, *game, addr),
        Dialog::Categorize { id, on } => {
            s::dialog_title(ui, &format!("{} {}", t!("MANAGE CATEGORIES FOR"), name(*id)), false);
            s::field_title(ui, t!("CATEGORIES"));
            ScrollArea::vertical().max_height((ui.ctx().content_rect().height() - 330.0).clamp(80.0, 300.0)).show(ui, |ui| {
                for c in &state.friend_categories {
                    let mut checked = on.contains(&c.id);
                    if s::check(ui, &mut checked, &c.name).changed() && !on.remove(&c.id) {
                        on.insert(c.id);
                    }
                }
            });
            if s::button(ui, t!("ADD NEW CATEGORY"), Look::Grey).clicked() {
                return Next::Open(Dialog::new_category(Some(*id)));
            }
            let picked = choice(ui, (t!("OK"), Look::Blue, true));
            if picked == Some(true) {
                for c in &state.friend_categories {
                    let (is, was) = (on.contains(&c.id), c.members.contains(id));
                    if is != was {
                        let (add, remove) = if is { (vec![*id], vec![]) } else { (vec![], vec![*id]) };
                        client.send(Command::EditFriendCategory { id: c.id, name: c.name.clone(), add, remove });
                    }
                }
            }
            closes(picked)
        }
        Dialog::Category { id, name, members, filter } => {
            s::dialog_title(ui, if id.is_some() { t!("Manage Category") } else { t!("Create Category") }, false);
            let field = s::field(ui, t!("Category Name"), name, false).with_edit_menu();
            w::autofocus(&field, true);
            s::field_title(ui, t!("Friends in Category"));
            s::search(ui, filter, t!("Search Friends"), ui.available_width(), 32.0);
            ScrollArea::vertical().auto_shrink([false, true]).max_height((ui.ctx().content_rect().height() - 390.0).clamp(80.0, 260.0)).show(ui, |ui| {
                for (friend, persona) in state.friend_refs() {
                    let Some(p) = persona.filter(|p| model::contains_ignore_case(&p.name, filter.trim()) || p.nickname.as_deref().is_some_and(|n| model::contains_ignore_case(n, filter.trim()))) else { continue };
                    let mut checked = members.contains(&friend);
                    if s::check(ui, &mut checked, p.display_name()).changed() && !members.remove(&friend) {
                        members.insert(friend);
                    }
                }
            });
            let ready = !name.trim().is_empty();
            let picked = choice(ui, (t!("OK"), Look::Blue, ready));
            if picked == Some(true) || (enter && ready && field.lost_focus()) {
                let name = name.trim().to_owned();
                client.send(match id.and_then(|id| state.friend_categories.iter().find(|c| c.id == id)) {
                    Some(c) => Command::EditFriendCategory {
                        id: c.id,
                        name,
                        add: members.iter().copied().filter(|m| !c.members.contains(m)).collect(),
                        remove: c.members.iter().copied().filter(|m| !members.contains(m)).collect(),
                    },
                    None => Command::CreateFriendCategory { name, friends: members.iter().copied().collect() },
                });
                return Next::Close;
            }
            closes(picked)
        }
    }
}

fn closes(picked: Option<bool>) -> Next {
    if picked.is_some() { Next::Close } else { Next::Stay }
}

/// "Cancel" beside the button that runs `yes`. It opens with the keyboard on
/// "Cancel", since nothing here can be taken back.
fn confirm(ui: &mut Ui, main: (&str, Look, bool), yes: impl FnOnce()) -> Next {
    let picked = choice(ui, main);
    if picked == Some(true) {
        yes();
    }
    closes(picked)
}

/// The main button and "Cancel", as `dialog_buttons` has them, or one over the
/// other in a window where they do not fit. True for the main one.
fn choice(ui: &mut Ui, (label, look, ready): (&str, Look, bool)) -> Option<bool> {
    let cancel = t!("Cancel");
    let wide = |text: &str| ui.painter().layout_no_wrap(text.to_owned(), w::font(14.0), hex(0)).size().x + 32.0;
    // The title says it too: in the narrowest window a short word will do.
    let label = if wide(label) > ui.available_width() { t!("Confirm") } else { label };
    if wide(label).max(124.0) + 14.0 + wide(cancel).max(124.0) <= ui.available_width() {
        return s::dialog_choice(ui, &[(label, look, ready), (cancel, Look::Grey, true)], None).map(|n| n == 0);
    }
    ui.add_space(8.0);
    let full = ui.available_width();
    let main = ui.add_enabled_ui(ready, |ui| s::button_sized(ui, label, look, 32.0, 13.0, full)).inner.clicked();
    let other = s::button_sized(ui, cancel, Look::Grey, 32.0, 13.0, full).clicked();
    if main { Some(true) } else { other.then_some(false) }
}

/// What the server of a friend answers.
fn server(ui: &mut Ui, state: &Steam, client: &Client, local: &local::LocalState, name: &str, game: AppId, addr: &str) -> Next {
    s::dialog_title(ui, t!("Game Info"), false);
    s::dialog_text(ui, &format!("{} · {name}", state.app_name(game).unwrap_or_default()));
    match state.servers.get(addr) {
        None => s::dialog_text(ui, t!("Asking the server…")),
        Some(Err(e)) => s::dialog_text(ui, e),
        Some(Ok(info)) => {
            let yes = |on: bool| if on { t!("Yes") } else { t!("No") };
            let bots = if info.bots > 0 { format!(" (+{} bots)", info.bots) } else { String::new() };
            let rows = [
                (t!("Name"), info.name.clone()),
                (t!("Map"), info.map.clone()),
                (t!("Players"), format!("{} / {}{bots}", info.players, info.max_players)),
                (t!("Ping"), format!("{} ms", info.ping_ms)),
                (t!("Anti-cheat"), if info.vac { "VAC".to_owned() } else { "—".to_owned() }),
                (t!("Password"), yes(info.password).to_owned()),
                (t!("Address"), addr.to_owned()),
            ];
            egui::Grid::new("friend-server").num_columns(2).spacing(egui::vec2(14.0, 6.0)).show(ui, |ui| {
                for (label, value) in rows {
                    ui.label(w::text(label, 13.0, s::TEXT_DIM));
                    ui.add(egui::Label::new(w::text(value, 13.0, s::TEXT)).truncate());
                    ui.end_row();
                }
            });
        }
    }
    let here = local.games.iter().find(|g| g.app_id == game);
    let labels = [t!("Join Game|steam"), t!("Refresh"), t!("Close")];
    let buttons = [(labels[0], Look::Green, here.is_some()), (labels[1], Look::Grey, true), (labels[2], Look::Grey, true)];
    let picked = if ui.available_width() > 420.0 - 1.0 {
        s::dialog_buttons(ui, &buttons)
    } else {
        let full = ui.available_width();
        ui.add_space(8.0);
        buttons.iter().position(|(label, look, on)| ui.add_enabled_ui(*on, |ui| s::button_sized(ui, label, *look, 32.0, 13.0, full)).inner.clicked())
    };
    match (picked, here) {
        (Some(0), Some(g)) => {
            client.send(Command::Launch { app_id: game, install_dir: g.install_dir.clone(), args: LaunchArgs::connect(format!("+connect {addr}")) });
            Next::Close
        }
        (Some(1), _) => {
            client.send(Command::QueryServer { addr: addr.to_owned() });
            Next::Stay
        }
        (Some(2), _) => Next::Close,
        _ => Next::Stay,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::FriendCategory;

    fn steam() -> Steam {
        Steam {
            friend_categories: vec![FriendCategory { id: 1, name: "Raid".into(), members: vec![7, 8] }, FriendCategory { id: 2, name: "Chess".into(), members: vec![] }],
            ..Default::default()
        }
    }

    #[test]
    fn a_friend_without_any_category_gets_the_first_one() {
        assert_eq!(Dialog::categorize(&Steam::default(), 7), Dialog::new_category(Some(7)));
        assert_eq!(Dialog::categorize(&steam(), 7), Dialog::Categorize { id: 7, on: [1].into() });
        assert_eq!(Dialog::edit(&steam(), 1), Some(Dialog::Category { id: Some(1), name: "Raid".into(), members: [7, 8].into(), filter: String::new() }));
        assert_eq!(Dialog::edit(&steam(), 9), None);
    }

    /// Shows `dialog` and clicks the button with this label.
    fn click(dialog: &mut Dialog, width: f32, label: &str) -> Vec<String> {
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        ui::Theme { widget_style: ui::WidgetStyle::Steam, ..ui::Theme::nevko() }.apply(&ctx);
        let (tx, mut sent) = tokio::sync::mpsc::unbounded_channel();
        let (client, state, local) = (Client::from_sender(tx), steam(), local::LocalState::default());
        let mut at = egui::Pos2::ZERO;
        for step in 0..5 {
            let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            let events = match step {
                2 => vec![egui::Event::PointerMoved(at)],
                3 => vec![button(true)],
                4 => vec![button(false)],
                _ => vec![],
            };
            let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width, 700.0));
            let mut out = ctx.run_ui(egui::RawInput { screen_rect: Some(screen), events, time: Some(step as f64 * 0.1), ..Default::default() }, |ui| {
                ui.set_width(width);
                contents(ui, &state, &client, &local, dialog);
            });
            out.textures_delta.clear();
            let texts = super::super::settings_window::texts(&out.shapes);
            let found = texts.iter().rev().find(|t| t.0 == label).unwrap_or_else(|| panic!("no {label:?} in {texts:?}"));
            assert!(found.1.right() <= width, "{label} ends at {} of {width}", found.1.right());
            at = found.1.center();
        }
        std::iter::from_fn(|| sent.try_recv().ok()).map(|c| format!("{c:?}")).collect()
    }

    #[test]
    fn only_what_changed_goes_to_steam() {
        let mut dialog = Dialog::Categorize { id: 7, on: [2].into() };
        assert_eq!(click(&mut dialog, 372.0, "OK"), [
            "EditFriendCategory { id: 1, name: \"Raid\", add: [], remove: [7] }",
            "EditFriendCategory { id: 2, name: \"Chess\", add: [7], remove: [] }",
        ]);
        let mut dialog = Dialog::Category { id: Some(1), name: " Raids ".into(), members: [8, 9].into(), filter: String::new() };
        assert_eq!(click(&mut dialog, 372.0, "OK"), ["EditFriendCategory { id: 1, name: \"Raids\", add: [9], remove: [7] }"]);
        let mut dialog = Dialog::Category { id: None, name: "New".into(), members: [8].into(), filter: String::new() };
        assert_eq!(click(&mut dialog, 372.0, "Cancel"), Vec::<String>::new());
        assert_eq!(click(&mut dialog, 372.0, "OK"), ["CreateFriendCategory { name: \"New\", friends: [8] }"]);
    }

    #[test]
    fn the_buttons_fit_in_the_narrowest_window() {
        let mut dialog = Dialog::Block { id: 7, block: true };
        assert_eq!(click(&mut dialog, 170.0, "Cancel"), Vec::<String>::new());
        assert_eq!(click(&mut dialog, 170.0, "Confirm"), ["BlockFriend { steam_id: 7, block: true }"]);
    }
}
