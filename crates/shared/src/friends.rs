//! What the server says about friendships (M5, ADR 055): the lists of one
//! account and why something was refused. The rules live in the server; these
//! are only the shapes both sides read.

use serde::{Deserialize, Serialize};

/// One person in a list. Outside a room a person has no id, only the random
/// `handle` of the row that names them (a friendship or a request).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendEntry {
    /// `None` only for an account without a display name.
    pub name: Option<String>,
    pub handle: String,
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
    use crate::protocol::{ServerMsg, decode, encode};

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
}
