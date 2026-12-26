//! The messages of chats with friends, out of what Steam sends.

use model::{ChatMessage, MessageReaction, SteamId, steam_id_to_account};
use proto::*;

pub fn message_from_notification(me: SteamId, n: &CFriendMessagesIncomingMessageNotification) -> ChatMessage {
    let from = if n.local_echo() { me } else { n.steamid_friend() };
    // The markup keeps invites (game, lobby, group); the plain text loses them.
    let mut m = ChatMessage::new(n.steamid_friend(), from, n.message(), (n.rtime32_server_timestamp() as u64, n.ordinal()));
    if m.text.is_empty() && m.invite.is_none() && m.group_invite.is_none() && m.media.is_empty() {
        m.text = n.message_no_bbcode().to_string();
    }
    m
}

pub fn message_from_history(me: SteamId, friend: SteamId, m: &c_friend_messages_get_recent_messages_response::FriendMessage) -> ChatMessage {
    let from = me & 0xFFFF_FFFF_0000_0000 | m.accountid() as u64;
    let reactions = m
        .reactions
        .iter()
        .filter(|r| !r.reactors.is_empty())
        .map(|r| MessageReaction {
            reaction_type: r.reaction_type().into(),
            reaction: r.reaction().to_string(),
            count: r.reactors.len() as u32,
            reacted: r.reactors.contains(&steam_id_to_account(me)),
        })
        .collect();
    ChatMessage { reactions, ..ChatMessage::new(friend, from, m.message(), (m.timestamp() as u64, m.ordinal())) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ME: SteamId = 76561197960265728 + 5;
    const FRIEND: SteamId = 76561197960265728 + 9;

    #[test]
    fn messages_keep_their_markup_and_reactions() {
        use c_friend_messages_get_recent_messages_response::{FriendMessage, friend_message::MessageReaction as Reaction};
        let reaction = |name: &str, kind, reactors: &[u32]| Reaction { reaction: Some(name.into()), reaction_type: Some(kind), reactors: reactors.to_vec() };
        let m = message_from_history(ME, FRIEND, &FriendMessage {
            accountid: Some(9),
            timestamp: Some(100),
            ordinal: Some(2),
            message: Some("[spoiler]hi[/spoiler] [emoticon]steamhappy[/emoticon]".into()),
            reactions: vec![reaction(":steamhappy:", 1, &[5, 9]), reaction("Sticker_Hi", 2, &[9]), reaction(":gone:", 1, &[])],
        });
        assert_eq!((m.from, m.time, m.ordinal, &m.text[..]), (FRIEND, 100, 2, "hi :steamhappy:"));
        assert_eq!(m.raw, "[spoiler]hi[/spoiler] [emoticon]steamhappy[/emoticon]");
        let seen: Vec<_> = m.reactions.iter().map(|r| (r.reaction_type, &r.reaction[..], r.count, r.reacted)).collect();
        assert_eq!(seen, [(1, ":steamhappy:", 2, true), (2, "Sticker_Hi", 1, false)]);

        let n = CFriendMessagesIncomingMessageNotification {
            steamid_friend: Some(FRIEND),
            message: Some(r#"[roomeffect type="snow"][/roomeffect]"#.into()),
            message_no_bbcode: Some("/roomeffect snow".into()),
            rtime32_server_timestamp: Some(100),
            ordinal: Some(3),
            local_echo: Some(true),
            ..Default::default()
        };
        let m = message_from_notification(ME, &n);
        assert_eq!((m.friend, m.from, m.time, m.ordinal, &m.text[..]), (FRIEND, ME, 100, 3, "/roomeffect snow"));
        assert_eq!(model::chat::rich(&m.raw), [model::chat::Part::Effect("snow".into())]);
        let m = message_from_notification(ME, &CFriendMessagesIncomingMessageNotification { local_echo: None, ..n });
        assert_eq!(m.from, FRIEND);
    }
}
