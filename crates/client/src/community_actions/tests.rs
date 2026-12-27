//! Pages and answers in the form Steam sends, with invented names, ids and tokens.

use super::*;

const ME: SteamId = 76561197960265729;
const GROUP: SteamId = 103582791429521412;

#[test]
fn a_group_is_no_person_and_its_relation_has_a_name() {
    use ClanRelationship as R;
    assert!(is_clan(GROUP) && !is_clan(ME) && !is_clan(0));
    for (n, r) in [(0, R::None), (1, R::Blocked), (2, R::Invited), (3, R::Member), (4, R::Kicked), (5, R::KickAcknowledged), (6, R::PendingApproval), (7, R::RequestDenied), (9, R::Other(9))] {
        assert_eq!(R::from_u32(n), r);
    }
}

#[tokio::test]
async fn an_invitation_is_answered_the_way_steams_client_does() {
    let (conn, mut sent) = Connection::loopback();
    // Nobody answers here: only what goes out counts.
    let answer = tokio::spawn(async move { answer_invite(&conn, GROUP, true).await });
    let packet = net::Packet::decode(&sent.recv().await.unwrap()).unwrap().unwrap();
    assert_eq!(packet.header.target_job_name(), "Clan.RespondToClanInvite#1");
    // The id as eight bytes under number 1, the choice under number 2.
    let mut raw = vec![0x09];
    raw.extend(GROUP.to_le_bytes());
    raw.extend([0x10, 0x01]);
    assert_eq!(packet.body, raw);
    answer.abort();
    assert_eq!(answer_invite(&Connection::loopback().0, ME, true).await.unwrap_err(), NO_GROUP);
}
