//! Direct messages between friends (M5, ADR 059). A conversation is named by
//! the friend's handle ([`crate::friends::FriendEntry`]); no account id
//! reaches a client.

use serde::{Deserialize, Serialize};

use crate::chat::{ChatRefusal, MessageId};

/// One line of a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectMessage {
    pub id: MessageId,
    /// Whether the player who reads it is the one who sent it.
    pub mine: bool,
    pub text: String,
    /// When it was stored, in unix seconds.
    pub at: u64,
}

/// A conversation with messages the player has not read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectUnread {
    pub handle: String,
    pub unread: u32,
    /// The newest unread message: a conversation on screen that does not
    /// have it yet asks for its latest page again.
    pub last: MessageId,
}

/// Why a direct message request did nothing.
// Book ch. 6 (enums): a chat refusal keeps its own type and travels inside
// this one, so the client words both chats the same way.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DirectRefusal {
    /// The handle names no friend of the sender. A forged, malformed or
    /// foreign handle, and a friendship that ended, all answer this.
    NotAvailable,
    /// What the room chat would answer.
    Chat { why: ChatRefusal },
}
