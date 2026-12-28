//! What the server says about friendships (M5, ADR 055): the lists of one
//! account and why something was refused. The rules live in the server; these
//! are only the shapes both sides read.

use serde::{Deserialize, Serialize};

use crate::protocol::{MasterId, RoomName};
use crate::world::Barred;

/// One person in a list. Outside a room a person has no id, only the random
/// `handle` of the row that names them (a friendship or a request).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendEntry {
    /// `None` only for an account without a display name.
    pub name: Option<String>,
    pub handle: String,
    /// The room a friend who is online is in (F7): the kind, the language,
    /// the number and the island. `None` for a friend who is offline, and
    /// always in the requests.
    // Book ch. 6 (`Option`): "offline" is the absence of a place, so there
    // is no second flag that could disagree with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub online: Option<RoomName>,
    /// The master whose lesson an online friend is studying (M7, R7: also
    /// a friend who plays in the other language). `None` for everyone else:
    /// offline, studying on their own, in no lesson, and in the requests.
    // Book ch. 10 (serde's traits): a field added later. `default` reads a
    // message without it as `None`, and `skip_serializing_if` writes
    // nothing for `None`, so old and new sides still read each other.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub studying: Option<MasterId>,
}

/// Everything one account sees, each list newest first.
// Book ch. 10 (serde's traits): `Serialize` and `Deserialize` are derived, so
// the server writes this and the client reads it with no code of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendLists {
    pub friends: Vec<FriendEntry>,
    /// Requests waiting for this account's answer.
    pub received: Vec<FriendEntry>,
    /// Requests it sent that have not expired, declined or not.
    pub sent: Vec<FriendEntry>,
}

/// Why a friendship message did nothing.
// Book ch. 6 (enums): the wire names are stable; only `SlowDown` carries data.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FriendRefusal {
    /// Guests have no friendships.
    Guest,
    /// One of the two already has a full list.
    ListFull,
    /// Too many requests sent are still waiting.
    TooManyWaiting,
    /// Too many requests in a short time.
    SlowDown { retry_after_secs: u32 },
    /// Everything else, on purpose without detail: a block by either side, a
    /// handle that names nothing of the sender's, a player who is not in the
    /// room or has no account, or a server that could not do it.
    NotAvailable,
}

/// Names one invite, to accept or dismiss it.
// Book ch. 5 (the newtype pattern): a number that cannot be mixed up with a
// `PlayerId` or another id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct InviteId(pub u32);

/// What an invite asks for.
// Book ch. 6 (enums): a new kind (the duel of M6) is one more variant, and
// every `match` on the kind stops compiling until it handles it. The message
// that carries it keeps its shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InviteKind {
    /// "Come to where I am" (F8).
    Come,
    /// "Duel me" (M6). A client from before it drops the frames that name it
    /// (ADR 020).
    Duel,
}

/// Why an invite was not sent, or not accepted. Internally tagged, so a
/// reason can carry data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum InviteRefusal {
    /// Guests have no friendships and do not duel.
    Guest,
    /// The invite ran out, was dismissed or never was.
    Expired,
    /// The friend is not in the game now.
    FriendOffline,
    /// The friend's plaza is full.
    PlaceFull,
    /// The place is not open to this player; `barred` says what is missing.
    Locked { barred: Barred },
    /// In a chapter, a review or a boss fight, or, for a "come" invite, in a
    /// duel. An invite being accepted stays open.
    Busy,
    /// Too many invites in a short time.
    SlowDown { retry_after_secs: u32 },
    /// Everything else, on purpose without detail: no friendship, a block by
    /// either side, or a server that could not do it. For a duel invite also a
    /// mute, a duel going on or a recent dismissal (M6).
    NotAvailable,
    /// A duel invite between two players with fewer than three topics in
    /// common. Said only when no reason for `NotAvailable` applies.
    TooFewTopics,
    /// A reason added by a newer server.
    // `serde(other)`: an unknown `"kind"` reads as this variant instead of
    // losing the whole frame. It must be a unit variant, and the last one.
    #[serde(other)]
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{ClientMsg, Lang, PlayerId, RoomKind, ServerMsg, decode, encode};

    #[test]
    fn the_wire_names_are_stable() {
        let lists = ServerMsg::Friends(FriendLists::default());
        assert!(
            encode(&lists).contains(r#""type":"friends","friends":[],"received":[],"sent":[]"#)
        );
        let refused = ServerMsg::FriendRefused {
            reason: FriendRefusal::TooManyWaiting,
        };
        assert!(encode(&refused).contains(r#""reason":"too_many_waiting""#));
        assert_eq!(decode::<ServerMsg>(&encode(&refused)), Ok(refused));
    }

    #[test]
    fn the_invite_wire_names_are_stable() {
        let invite = ClientMsg::InviteFriend {
            handle: "h".into(),
            kind: InviteKind::Come,
        };
        assert!(encode(&invite).contains(r#""type":"invite_friend","handle":"h","kind":"come""#));
        assert_eq!(decode::<ClientMsg>(&encode(&invite)), Ok(invite));
        let refused = ServerMsg::InviteRefused {
            invite: Some(InviteId(3)),
            reason: InviteRefusal::Locked {
                barred: Barred::SignInToPlay,
            },
        };
        let wire = encode(&refused);
        assert!(
            wire.contains(r#""reason":{"kind":"locked","barred":"sign_in_to_play"}"#),
            "{wire}"
        );
        assert_eq!(decode::<ServerMsg>(&wire), Ok(refused));
        let newer = serde_json::from_str::<InviteRefusal>(r#"{"kind":"of_next_year"}"#);
        assert_eq!(newer.ok(), Some(InviteRefusal::Unknown));
    }

    #[test]
    fn the_duel_invite_wire_names_are_stable() {
        let invite = ClientMsg::InvitePlayer { id: PlayerId(7) };
        assert!(encode(&invite).contains(r#""type":"invite_player","id":7"#));
        assert_eq!(decode::<ClientMsg>(&encode(&invite)), Ok(invite));
        let sent = ServerMsg::InviteSent {
            handle: "h".into(),
            kind: InviteKind::Duel,
        };
        assert!(encode(&sent).contains(r#""kind":"duel""#));
        let few = ServerMsg::InviteRefused {
            invite: None,
            reason: InviteRefusal::TooFewTopics,
        };
        assert!(encode(&few).contains(r#""reason":{"kind":"too_few_topics"}"#));
        assert_eq!(decode::<ServerMsg>(&encode(&few)), Ok(few));
        let ack = ServerMsg::ChallengeSent { id: PlayerId(7) };
        assert!(encode(&ack).contains(r#""type":"challenge_sent","id":7"#));
    }

    /// ADR 020: a tab opened before invites cannot decode their messages, so
    /// it drops the frame and goes on.
    #[test]
    fn an_old_client_drops_the_invite_messages() {
        #[derive(Debug, Deserialize)]
        #[serde(tag = "type", rename_all = "snake_case")]
        // The field is only read by `Debug`.
        #[allow(dead_code)]
        enum OldServerMsg {
            Friends(FriendLists),
        }
        let invited = ServerMsg::Invited {
            invite: InviteId(1),
            handle: "h".into(),
            kind: InviteKind::Come,
            seconds: 120,
        };
        assert!(decode::<OldServerMsg>(&encode(&invited)).is_err());
        let ack = ServerMsg::ChallengeSent { id: PlayerId(1) };
        assert!(decode::<OldServerMsg>(&encode(&ack)).is_err());
    }

    /// An offline friend has no `online` field; one online has the room.
    #[test]
    fn a_friend_online_is_sent_with_the_room() {
        let entry = |online| FriendEntry {
            name: None,
            handle: "h".into(),
            online,
            studying: None,
        };
        let lists = ServerMsg::Friends(FriendLists {
            friends: vec![
                entry(None),
                entry(Some(RoomName {
                    key: RoomKind::StudyRoom,
                    n: 2,
                    lang: Lang::En,
                    place: None,
                })),
            ],
            ..FriendLists::default()
        });
        let wire = encode(&lists);
        assert_eq!(wire.matches(r#""online""#).count(), 1);
        assert!(
            wire.contains(r#""online":{"key":"room-study","n":2"#),
            "{wire}"
        );
        assert_eq!(decode::<ServerMsg>(&wire), Ok(lists));
    }

    /// The lesson is an added field (ADR 020): absent when there is none,
    /// and an entry from an older server reads as none.
    #[test]
    fn the_lesson_of_a_friend_is_an_optional_field() {
        let mut entry = FriendEntry {
            name: None,
            handle: "h".into(),
            online: None,
            studying: None,
        };
        let older = serde_json::to_string(&entry).unwrap();
        assert!(!older.contains("studying"), "{older}");
        assert_eq!(serde_json::from_str::<FriendEntry>(&older).unwrap(), entry);
        entry.studying = MasterId::new("paper-boats").ok();
        let wire = serde_json::to_string(&entry).unwrap();
        assert!(wire.contains(r#""studying":"paper-boats""#), "{wire}");
        assert_eq!(serde_json::from_str::<FriendEntry>(&wire).unwrap(), entry);
    }
}
