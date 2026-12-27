//! What an account does in the community without Steam's website: joining and
//! leaving groups, answering an invitation to one, a new discussion and an
//! answer in one.
//!
//! The requests are those that Steam's own pages send (the join form of a
//! group, `leave_group` of friends.js, `createtopic` of forums.js, `post` of a
//! comment thread) and the call that its client makes for an invitation. Plain
//! functions build and read them, so that the tests need no account.

use model::SteamId;
use net::Connection;

/// Where the account stands with a group (Steam's EClanRelationship, which
/// comes with the friends list).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ClanRelationship {
    #[default]
    None,
    Blocked,
    Invited,
    Member,
    Kicked,
    KickAcknowledged,
    PendingApproval,
    RequestDenied,
    Other(u32),
}

impl ClanRelationship {
    pub fn from_u32(v: u32) -> Self {
        match v {
            0 => Self::None,
            1 => Self::Blocked,
            2 => Self::Invited,
            3 => Self::Member,
            4 => Self::Kicked,
            5 => Self::KickAcknowledged,
            6 => Self::PendingApproval,
            7 => Self::RequestDenied,
            other => Self::Other(other),
        }
    }
}

/// The id of a group (account type 7), as opposed to a person's.
pub fn is_clan(id: SteamId) -> bool {
    (id >> 52) & 0xF == 7
}

pub(crate) const NO_GROUP: &str = "This isn't a Steam group";

/// `CClan_RespondToClanInvite_Request`, from the field table in the interface
/// files of the Steam client.
#[derive(Clone, PartialEq, prost::Message)]
struct RespondToClanInvite {
    #[prost(fixed64, optional, tag = "1")]
    steamid: Option<u64>,
    #[prost(bool, optional, tag = "2")]
    accept: Option<bool>,
}

#[derive(Clone, PartialEq, prost::Message)]
struct NothingSaid {}

/// Accept or ignore an invitation. Steam's list of groups changes afterwards.
pub(crate) async fn answer_invite(conn: &Connection, group: SteamId, accept: bool) -> Result<(), String> {
    if !is_clan(group) {
        return Err(NO_GROUP.into());
    }
    let ask = RespondToClanInvite { steamid: Some(group), accept: Some(accept) };
    let why = if accept { "There was an error accepting the group invitation." } else { "There was an error ignoring the group invitation." };
    conn.call::<_, NothingSaid>("Clan.RespondToClanInvite#1", &ask).await.map(|_| ()).map_err(|e| {
        tracing::warn!("invitation to group {group}: {e}");
        why.to_string()
    })
}

#[cfg(test)]
mod tests;
