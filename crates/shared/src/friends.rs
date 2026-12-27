//! What the server says about friendships (M5, ADR 055): the lists of one
//! account and why something was refused. The rules live in the server; these
//! are only the shapes both sides read.

use serde::{Deserialize, Serialize};

use crate::protocol::RoomName;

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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::protocol::{Lang, RoomKind, ServerMsg, decode, encode};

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

    /// An offline friend has no `online` field; one online has the room.
    #[test]
    fn a_friend_online_is_sent_with_the_room() {
        let entry = |online| FriendEntry {
            name: None,
            handle: "h".into(),
            online,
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
}
