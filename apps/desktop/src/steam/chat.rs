//! The inside of a chat, with one friend or with a group.

use crate::builtin::community::Sender;
use crate::builtin::group_chat::GroupUiState;
use client::State as Client;
use egui::Ui;
use extensions::Action;
use model::{GroupChatId, SteamId};
use ui::Theme;

/// What this view remembers between frames.
#[derive(Default)]
pub struct State {}

/// Messages and entry field of a chat with a friend. `None`: not drawn.
/// `Some` holds what `community::chat_body` returns, a game to join.
#[allow(clippy::too_many_arguments)]
pub fn body(_ui: &mut Ui, _t: &Theme, _state: &Client, _client: &impl Sender, _friend: SteamId, _input: &mut String, _height: f32, _in_overlay: bool) -> Option<Option<Action>> {
    None
}

/// Channels, messages, entry field and members of a group chat.
#[allow(clippy::too_many_arguments)]
pub fn group(_ui: &mut Ui, _t: &Theme, _state: &Client, _client: &impl Sender, _group: GroupChatId, _ui_state: &mut GroupUiState, _actions: &mut Vec<Action>, _in_overlay: bool, _height: f32) -> bool {
    false
}
