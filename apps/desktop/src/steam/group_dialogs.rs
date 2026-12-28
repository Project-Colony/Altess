//! The questions and forms of group chats, in place of `group_chat::modals`:
//! a new chat, invitations, the settings, channels, leaving, kicking and banning.

use super::friends_dialogs::{choice, tick_friends};
use crate::builtin::community::Sender;
use crate::builtin::group_chat::{GroupModal, GroupUiState, parse_invite_code};
use client::{Command, State as Steam};
use egui::{Id, Key, Ui};
use i18n::t;
use model::{ChatGroup, GroupChatId, GroupInviteRef, SteamId, steam_id_to_account};
use ui::steam_style::{self as s, Look};
use ui::widgets::{self as w, EditMenu};

/// How many links and banned people the settings show, as Altess's own do.
const MOST: usize = 6;

pub fn show(ctx: &egui::Context, state: &Steam, client: &impl Sender, ui_state: &mut GroupUiState) -> bool {
    let Some(modal) = &mut ui_state.modal else { return true };
    // It fits in a window of 226 points.
    let width = (ctx.content_rect().width() - 64.0).clamp(170.0, 460.0);
    let shown = w::modal(ctx, Id::unique("group-chat-modal")).show(ctx, |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 8.0;
        contents(ui, state, client, modal)
    });
    if shown.inner || shown.should_close() {
        ui_state.modal = None;
    }
    true
}

/// One frame of a dialog. True when it is done.
fn contents(ui: &mut Ui, state: &Steam, client: &impl Sender, modal: &mut GroupModal) -> bool {
    let me = steam_id_to_account(state.steam_id);
    match modal {
        GroupModal::CreateGroup { name, filter, selected, with } => {
            let mut wanted = false;
            if let Some(friend) = with {
                s::dialog_title(ui, t!("Invite Friends|steam"), false);
                s::dialog_text(ui, &t!("Invite friends to chat with you and {name}", name = state.persona(*friend).display_name()));
            } else {
                s::dialog_title(ui, t!("Create a new chat"), false);
                wanted = text_field(ui, t!("Chat Name"), name);
            }
            s::field_title(ui, t!("Invite to group chat|steam"));
            s::search(ui, filter, t!("Search Friends"), ui.available_width(), 32.0);
            tick_friends(ui, state, filter, selected, |id| Some(id) != *with, 390.0);
            let (named, chosen) = (!name.trim().is_empty(), !selected.is_empty());
            let label = match (named, chosen) {
                (true, true) => t!("Create chat with friends"),
                (false, true) if with.is_none() => t!("Invite Friends|steam"),
                _ => t!("Create chat"),
            };
            let ready = chosen || named;
            answer(ui, (label, Look::Blue, ready), wanted, || {
                let invitees = selected.iter().copied().chain(*with).collect();
                client.send(Command::CreateChatGroup { name: named.then(|| name.trim().to_owned()), invitees });
            })
        }
        GroupModal::JoinByLink { input } => {
            s::dialog_title(ui, t!("Join group chat|steam"), false);
            s::dialog_text(ui, t!("Paste an invite link (s.team/chat/…) or invite code."));
            let field = s::input(ui, input, "https://s.team/chat/…", ui.available_width(), false).with_edit_menu();
            w::autofocus(&field, true);
            let code = parse_invite_code(input);
            answer(ui, (t!("Join"), Look::Blue, code.is_some()), entered(ui, &field), || client.send(Command::JoinChatGroup { group_id: None, chat_id: None, invite_code: code }))
        }
        GroupModal::InviteFriends { group_id, chat_id, filter, selected } => {
            let Some(g) = state.chat_groups.get(group_id) else { return true };
            let voice = chat_id.and_then(|c| g.channel(c)).is_some_and(|r| r.voice_allowed);
            s::dialog_title(ui, if voice { t!("Invite Friend to Voice") } else { t!("Invite to Group Chat") }, false);
            s::dialog_text(ui, &state.group_display_name(g));
            s::field_title(ui, t!("Select from your Friends List"));
            s::search(ui, filter, t!("Search Friends"), ui.available_width(), 32.0);
            tick_friends(ui, state, filter, selected, |id| voice || !g.members.iter().any(|m| m.steam_id == id), 330.0);
            answer(ui, (t!("Invite Friends|steam"), Look::Blue, !selected.is_empty()), false, || {
                for friend in selected.iter().copied() {
                    client.send(Command::InviteToChatGroup { group_id: *group_id, chat_id: *chat_id, friend });
                }
            })
        }
        GroupModal::GroupSettings { group_id, name, tagline, unread_muted, links_requested, bans_requested } => {
            let Some(g) = state.chat_groups.get(group_id) else { return true };
            let perms = g.effective_permissions(me);
            if perms.can_invite && !std::mem::replace(links_requested, true) {
                client.send(Command::LoadGroupInviteLinks { group_id: g.id });
            }
            if perms.can_ban && !std::mem::replace(bans_requested, true) {
                client.send(Command::LoadGroupBanList { group_id: g.id });
            }
            s::dialog_title(ui, t!("Group settings"), false);
            egui::ScrollArea::vertical().auto_shrink([false, true]).max_height((ui.ctx().content_rect().height() - 190.0).max(80.0)).show(ui, |ui| {
                if perms.can_change_tagline_avatar_name || !g.is_saved() {
                    s::field(ui, t!("Group Chat Name"), name, false).with_edit_menu();
                }
                if perms.can_change_tagline_avatar_name {
                    s::field(ui, t!("Tagline"), tagline, false).with_edit_menu();
                }
                s::check(ui, unread_muted, t!("Mute notifications"));
                if perms.can_invite {
                    links(ui, state, client, g.id);
                }
                if perms.can_ban {
                    bans(ui, state, client, g.id);
                }
            });
            answer(ui, (t!("Save"), Look::Blue, true), false, || save(client, g, perms.can_change_tagline_avatar_name, name.trim(), tagline.trim(), *unread_muted))
        }
        GroupModal::CreateChannel { group_id, name, allow_voice } => {
            s::dialog_title(ui, t!("Create channel"), false);
            let wanted = text_field(ui, t!("Channel name"), name);
            s::check(ui, allow_voice, t!("Voice channel"));
            answer(ui, (t!("Create"), Look::Blue, !name.trim().is_empty()), wanted, || {
                client.send(Command::CreateChatChannel { group_id: *group_id, name: name.trim().to_owned(), allow_voice: *allow_voice });
            })
        }
        GroupModal::RenameChannel { group_id, chat_id, name } => {
            s::dialog_title(ui, t!("Rename channel"), false);
            let wanted = text_field(ui, t!("Channel name"), name);
            answer(ui, (t!("Save"), Look::Blue, !name.trim().is_empty()), wanted, || {
                client.send(Command::RenameChatChannel { group_id: *group_id, chat_id: *chat_id, name: name.trim().to_owned() });
            })
        }
        GroupModal::ConfirmLeave { group_id, name } => {
            let owner = state.chat_groups.get(group_id).is_some_and(|g| g.owner_id == state.steam_id);
            let text = if owner {
                t!("Are you sure you want to leave the Group Chat: '{name}'? You will no longer be the owner and you will need to be invited back if you wish to chat again.", name = name)
            } else {
                t!("Are you sure you want to leave the Group Chat: '{name}'? You will need to be invited back if you wish to chat again.", name = name)
            };
            question(ui, t!("Leave Group Chat"), &text, || client.send(Command::LeaveChatGroup { group_id: *group_id }))
        }
        GroupModal::ConfirmKick { group_id, steam_id, name } => question(ui, t!("Kick|steam"), &t!("Are you sure you want to kick {name}?", name = name), || {
            client.send(Command::KickGroupMember { group_id: *group_id, steam_id: *steam_id, expiration_secs: 300 });
        }),
        GroupModal::ConfirmBan { group_id, steam_id, name } => question(ui, t!("Ban|steam"), &t!("Are you sure you want to ban {name}?", name = name), || {
            client.send(Command::BanGroupMember { group_id: *group_id, steam_id: *steam_id, ban: true });
        }),
        GroupModal::ConfirmDeleteChannel { group_id, chat_id } => {
            question(ui, t!("Delete Channel|steam"), t!("Are you sure you want to delete this channel? What was written in it is lost."), || client.send(Command::DeleteChatChannel { group_id: *group_id, chat_id: *chat_id }))
        }
        GroupModal::ConfirmDelete { group_id, chat_id, message, name } => {
            s::dialog_title(ui, t!("Delete Message"), true);
            s::dialog_text(ui, &t!("Are you sure you want to delete this message from {name}?", name = name));
            answer(ui, (t!("Delete|steam"), Look::Red, true), false, || {
                client.send(Command::DeleteGroupMessages { group_id: *group_id, chat_id: *chat_id, messages: vec![*message] });
            })
        }
    }
}

/// The main button beside "Cancel". `wanted`: Enter was pressed in a field.
fn answer(ui: &mut Ui, main: (&str, Look, bool), wanted: bool, yes: impl FnOnce()) -> bool {
    let ready = main.2;
    let picked = choice(ui, main);
    if picked == Some(true) || wanted && ready {
        yes();
        return true;
    }
    picked.is_some()
}

/// A question before something that cannot be taken back.
fn question(ui: &mut Ui, title: &str, text: &str, yes: impl FnOnce()) -> bool {
    s::dialog_title(ui, title, true);
    s::dialog_text(ui, text);
    answer(ui, (title, Look::Red, true), false, yes)
}

/// The first field of a dialog, which has the keyboard. True on Enter.
fn text_field(ui: &mut Ui, title: &str, value: &mut String) -> bool {
    let field = s::field(ui, title, value, false).with_edit_menu();
    w::autofocus(&field, true);
    entered(ui, &field)
}

fn entered(ui: &Ui, field: &egui::Response) -> bool {
    field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))
}

/// Sends what was changed in the settings of a group chat. A chat without a
/// name is saved by giving it one.
fn save(client: &impl Sender, g: &ChatGroup, may_rename: bool, name: &str, tagline: &str, unread_muted: bool) {
    if !name.is_empty() && name != g.name {
        if !g.is_saved() {
            client.send(Command::SaveChatGroup { group_id: g.id, name: name.to_owned() });
        } else if may_rename {
            client.send(Command::RenameChatGroup { group_id: g.id, name: name.to_owned() });
        }
    }
    if may_rename && tagline != g.tagline {
        client.send(Command::SetChatGroupTagline { group_id: g.id, tagline: tagline.to_owned() });
    }
    if unread_muted != g.unread_muted {
        client.send(Command::SetGroupNotificationPrefs { group_id: g.id, unread_muted, desktop_level: Some(g.desktop_notification_level) });
    }
}

/// A line of text with buttons after it. Returns the button that was clicked.
fn row(ui: &mut Ui, text: &str, buttons: &[&str]) -> Option<usize> {
    let mut clicked = None;
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 28.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        for (n, label) in buttons.iter().enumerate().rev() {
            if s::button_sized(ui, label, Look::Grey, 28.0, 13.0, 0.0).clicked() {
                clicked = Some(n);
            }
        }
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.add(egui::Label::new(w::text(text, 13.0, s::TEXT)).truncate()));
    });
    clicked
}

fn links(ui: &mut Ui, state: &Steam, client: &impl Sender, group_id: GroupChatId) {
    s::field_title(ui, t!("Invite links"));
    match state.group_invite_links.get(&group_id) {
        None => s::dialog_text(ui, t!("Loading...")),
        Some(Err(e)) => s::dialog_text(ui, e),
        Some(Ok(links)) if links.is_empty() => _ = ui.label(w::text(t!("No active invite links."), 13.0, s::TEXT_DIM)),
        Some(Ok(links)) => {
            for link in links.iter().take(MOST) {
                let url = GroupInviteRef::link_url(&link.code);
                match row(ui, &url, &[t!("Copy link"), t!("Delete|steam")]) {
                    Some(0) => ui.ctx().copy_text(url),
                    Some(_) => client.send(Command::DeleteGroupInviteLink { group_id, code: link.code.clone() }),
                    None => {}
                }
            }
        }
    }
    if s::button(ui, t!("Create Invite Link"), Look::Grey).clicked() {
        client.send(Command::CreateGroupInviteLink { group_id, chat_id: None, seconds_valid: 86_400 });
    }
}

fn bans(ui: &mut Ui, state: &Steam, client: &impl Sender, group_id: GroupChatId) {
    let Some(Ok(bans)) = state.group_bans.get(&group_id) else { return };
    if bans.is_empty() {
        return;
    }
    s::field_title(ui, t!("Banned users"));
    let name = |id: SteamId| {
        let p = state.persona(id);
        if p.name.is_empty() { id.to_string() } else { p.display_name() }
    };
    for ban in bans.iter().take(MOST) {
        if row(ui, &name(ban.steam_id), &[t!("Unban")]).is_some() {
            client.send(Command::BanGroupMember { group_id, steam_id: ban.steam_id, ban: false });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, Pos2, Rect, vec2};
    use model::{Persona, Relationship};
    use std::cell::RefCell;

    #[derive(Default)]
    struct Sent(RefCell<Vec<String>>);

    impl Sender for Sent {
        fn send(&self, cmd: Command) {
            self.0.borrow_mut().push(format!("{cmd:?}"));
        }
    }

    fn steam() -> Steam {
        let mut state = Steam { steam_id: 1, ..Default::default() };
        for (id, name, nickname) in [(2, "Wren", None), (3, "Pixel", Some("Pix".to_owned()))] {
            state.friends.insert(id, Relationship::Friend);
            state.personas.insert(id, Persona { steam_id: id, name: name.into(), nickname, ..Default::default() });
        }
        state.chat_groups.insert(7, ChatGroup { id: 7, name: "Squad".into(), my_rank: 50, members: vec![model::ChatGroupMember { steam_id: 2, ..Default::default() }], ..Default::default() });
        state
    }

    /// Clicks these labels one after the other in a window `wide`. Returns what
    /// was sent and whether the dialog closed.
    fn click(modal: GroupModal, wide: f32, labels: &[&str]) -> (Vec<String>, bool) {
        let ctx = egui::Context::default();
        ui::install_fonts(&ctx);
        ui::Theme { widget_style: ui::WidgetStyle::Steam, ..ui::Theme::nevko() }.apply(&ctx);
        let (state, sent) = (steam(), Sent::default());
        let mut ui_state = GroupUiState::default();
        ui_state.modal = Some(modal);
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>, ui_state: &mut GroupUiState| {
            time += 0.1;
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(wide, 700.0))), time: Some(time), events, ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| assert!(show(ui.ctx(), &state, &sent, ui_state)));
            out.textures_delta.clear();
            super::super::settings_window::texts(&out.shapes)
        };
        frame(vec![], &mut ui_state);
        for label in labels {
            let texts = frame(vec![], &mut ui_state);
            assert!(texts.iter().filter(|t| !t.0.is_empty()).all(|t| t.1.right() <= wide), "{texts:?}");
            // The title can have the words of the button, which comes after it.
            let at = texts.iter().rev().find(|t| t.0 == *label).unwrap_or_else(|| panic!("no {label:?} in {texts:?}")).1.center();
            frame(vec![Event::PointerMoved(at)], &mut ui_state);
            for pressed in [true, false] {
                frame(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() }], &mut ui_state);
            }
        }
        drop(frame);
        (sent.0.take(), ui_state.modal.is_none())
    }

    #[test]
    fn a_new_chat_takes_the_friends_that_are_ticked() {
        let mut empty = GroupUiState::default();
        empty.open_create();
        let new = empty.modal.unwrap();
        assert_eq!(click(new.clone(), 372.0, &["Create chat"]), (vec![], false), "nobody and no name");
        assert_eq!(click(new.clone(), 372.0, &["Cancel"]), (vec![], true));
        assert_eq!(click(new, 372.0, &["Pixel (Pix)", "Invite Friends"]), (vec!["CreateChatGroup { name: None, invitees: [3] }".to_owned()], true));
        // Out of a chat with a friend, who is not in the list but in the group.
        assert_eq!(click(GroupModal::with_friend(3), 372.0, &["Wren", "Create chat"]).0, ["CreateChatGroup { name: None, invitees: [2, 3] }"]);
    }

    #[test]
    fn invitations_go_out_together_and_not_to_members() {
        let (sent, closed) = click(GroupModal::invite(7, Some(4)), 372.0, &["Pixel (Pix)", "Invite Friends"]);
        assert_eq!((&sent[..], closed), (&["InviteToChatGroup { group_id: 7, chat_id: Some(4), friend: 3 }".to_owned()][..], true));
        assert!(std::panic::catch_unwind(|| click(GroupModal::invite(7, None), 372.0, &["Wren"])).is_err(), "Wren is in the group");
    }

    #[test]
    fn questions_fit_in_the_narrowest_window() {
        let leave = GroupModal::ConfirmLeave { group_id: 7, name: "Squad".into() };
        assert_eq!(click(leave.clone(), 226.0, &["Cancel"]), (vec![], true));
        assert_eq!(click(leave, 226.0, &["Leave Group Chat"]), (vec!["LeaveChatGroup { group_id: 7 }".to_owned()], true));
        let ban = GroupModal::ConfirmBan { group_id: 7, steam_id: 2, name: "Wren".into() };
        assert_eq!(click(ban, 226.0, &["Ban"]).0, ["BanGroupMember { group_id: 7, steam_id: 2, ban: true }"]);
        let delete = GroupModal::ConfirmDelete { group_id: 7, chat_id: 4, message: (90, 1), name: "Wren".into() };
        assert_eq!(click(delete.clone(), 226.0, &["Cancel"]), (vec![], true));
        assert_eq!(click(delete, 226.0, &["Delete"]).0, ["DeleteGroupMessages { group_id: 7, chat_id: 4, messages: [(90, 1)] }"]);
        let channel = GroupModal::ConfirmDeleteChannel { group_id: 7, chat_id: 4 };
        assert_eq!(click(channel.clone(), 226.0, &["Cancel"]), (vec![], true));
        assert_eq!(click(channel, 226.0, &["Delete Channel"]).0, ["DeleteChatChannel { group_id: 7, chat_id: 4 }"]);
    }

    #[test]
    fn the_settings_send_only_what_was_changed() {
        let settings = |name: &str, tagline: &str, unread_muted| GroupModal::GroupSettings { group_id: 7, name: name.into(), tagline: tagline.into(), unread_muted, links_requested: true, bans_requested: true };
        assert_eq!(click(settings("Squad", "", false), 460.0, &["Save"]), (vec![], true));
        assert_eq!(click(settings(" Team ", "hi", true), 460.0, &["Save"]).0, [
            "RenameChatGroup { group_id: 7, name: \"Team\" }", "SetChatGroupTagline { group_id: 7, tagline: \"hi\" }",
            "SetGroupNotificationPrefs { group_id: 7, unread_muted: true, desktop_level: Some(0) }",
        ]);
    }
}
