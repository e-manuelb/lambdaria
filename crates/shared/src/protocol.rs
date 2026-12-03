//! The versioned JSON protocol spoken over the WebSocket.
//!
//! Every frame is an [`Envelope`]: `{"v":<version>,"msg":{"type":"...",...}}`.
//! The server is the judge, so it decodes every client frame with [`decode`]
//! and never trusts a message it cannot parse.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

pub use crate::map::TilePos;

/// Version of the wire format. Bump it on any incompatible change.
///
/// Version 2 (M1) adds presence and movement in the plaza.
pub const PROTOCOL_VERSION: u16 = 2;

/// The longest walk, in steps, the server accepts for one
/// [`ClientMsg::MoveTo`] and sends in one [`ServerMsg::Walk`].
pub const MAX_PATH: usize = 64;

/// The longest player name, in characters.
pub const MAX_NAME_CHARS: usize = 24;

/// Largest frame the server accepts, in bytes (64 KiB).
pub const MAX_FRAME_BYTES: usize = 64 * 1024;

/// Wraps every message with the protocol version it was written for.
///
/// Book ch. 10 (generics): `T` is the message type, so the same struct wraps
/// both [`ClientMsg`] and [`ServerMsg`].
// Book ch. 5 (structs): a struct with named fields; `pub` on each field makes
// it readable outside this module.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Envelope<T> {
    pub v: u16,
    pub msg: T,
}

impl<T> Envelope<T> {
    /// Wraps `msg` with the current [`PROTOCOL_VERSION`].
    pub fn new(msg: T) -> Self {
        Self {
            v: PROTOCOL_VERSION,
            msg,
        }
    }
}

/// A player's id, unique in the server while they are connected.
///
/// Book ch. 5 (structs, the newtype pattern): wrapping the number in its own
/// type means a `PlayerId` can't be mixed up with a `seq` or any other `u32`
/// by accident. `serde(transparent)` keeps it a plain number on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PlayerId(pub u32);

/// How a character looks, as indexes into the looks of spec section 11. The
/// client turns them into sprites.
// Book ch. 10 (derive): `derive` writes the trait impls for us. `Copy` and
// `Eq` are fine here because the struct only holds numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Look {
    /// 0 short, 1 long, 2 bun, 3 bald. Below [`Look::HAIR_STYLES`].
    pub hair: u8,
    /// A skin tone, lightest first. Below [`Look::SKIN_TONES`].
    pub skin: u8,
    /// 0 none, 1 cap, 2 glasses, 3 beard. Below [`Look::EXTRAS`].
    pub extra: u8,
}

impl Look {
    /// How many hair styles there are.
    pub const HAIR_STYLES: u8 = 4;
    /// How many skin tones there are.
    pub const SKIN_TONES: u8 = 8;
    /// How many extras there are, "none" included.
    pub const EXTRAS: u8 = 4;
}

/// What everyone in the room knows about one player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerView {
    pub id: PlayerId,
    /// At most [`MAX_NAME_CHARS`] characters.
    pub name: String,
    pub look: Look,
    /// The tile the player stands on, or is walking to.
    pub pos: TilePos,
}

/// A room's name as a translation key and a number, such as `room-plaza`
/// and 2 for "Plaza 2". The client builds the text in the player's
/// language; the server never sends display text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomName {
    /// A Fluent key in the client's `locales/`.
    pub key: String,
    /// Which instance of the room, from 1.
    pub n: u32,
}

/// Messages the client sends to the server.
// Book ch. 6 (enums): each message kind is a variant; match forces handling
// all of them.
// `tag = "type"` puts the variant name in a `"type"` field next to its data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMsg {
    /// Keep-alive; the server answers with [`ServerMsg::Pong`] and the same
    /// nonce.
    Ping { nonce: u32 },
    /// Walk to a tile (a click or a tap). The server plans the path from the
    /// player's position as it knows it.
    MoveTo { to: TilePos },
    /// Move one tile (a key press). `seq` counts the client's steps, so a
    /// [`ServerMsg::Corrected`] can say which step it answers.
    Step { to: TilePos, seq: u32 },
}

/// Messages the server sends to the client.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerMsg {
    /// First frame after connecting.
    Hello {
        protocol: u16,
        server_version: String,
    },
    /// Answer to [`ClientMsg::Ping`].
    Pong { nonce: u32 },
    /// The last client frame was rejected.
    Error { code: ErrorCode },
    /// Sent once after joining a room: who you are, where, and everyone in
    /// it, you included.
    Welcome {
        you: PlayerId,
        room: RoomName,
        players: Vec<PlayerView>,
    },
    /// Someone entered your room.
    Joined { player: PlayerView },
    /// Someone left your room.
    Left { id: PlayerId },
    /// A player walks these tiles in order, not counting where they stand
    /// now. At most [`MAX_PATH`] tiles.
    Walk { id: PlayerId, path: Vec<TilePos> },
    /// Sent only to the mover: your last move was refused, you are at `pos`.
    /// `seq` is the last [`ClientMsg::Step`] the server handled (0 before
    /// the first).
    Corrected { pos: TilePos, seq: u32 },
}

/// Why the server rejected a client frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Not valid JSON, or not a known message.
    BadMessage,
    /// Written for another [`PROTOCOL_VERSION`]; the client must reload.
    ProtocolMismatch,
}

/// Why [`decode`] failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DecodeError {
    /// Not valid JSON, not an envelope, or an unknown message.
    Malformed,
    /// A well-formed envelope for another protocol version.
    Version { got: u16 },
}

// Book ch. 10 (traits): implementing `Display` gives the error a
// human-readable message, which `std::error::Error` requires.
impl fmt::Display for DecodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Book ch. 6 (match): every variant must be handled, or this won't
        // compile.
        match self {
            DecodeError::Malformed => write!(f, "malformed message"),
            DecodeError::Version { got } => {
                write!(f, "protocol version {got}, expected {PROTOCOL_VERSION}")
            }
        }
    }
}

// Book ch. 9 (error types): with `Debug` and `Display` in place, the default
// methods of `Error` are enough, so the impl block is empty.
impl std::error::Error for DecodeError {}

/// Wraps `msg` in an [`Envelope`] and serializes it to JSON.
///
/// Book ch. 10 (trait bounds): `T: Serialize` accepts any type that serde can
/// serialize, and nothing else, checked at compile time.
pub fn encode<T: Serialize>(msg: &T) -> String {
    // Book ch. 4 (borrowing): the envelope holds `&T`, a reference, so encoding
    // never copies or takes ownership of the caller's message.
    serde_json::to_string(&Envelope::new(msg))
        // `ClientMsg` and `ServerMsg` only hold numbers, strings and enums,
        // which always serialize. Other `T: Serialize` types could fail (for
        // example a map with non-string keys), but this function is only
        // meant for protocol messages.
        .expect("protocol messages always serialize to JSON")
}

/// Parses one JSON frame and checks its protocol version.
///
/// Book ch. 10 (trait bounds): `DeserializeOwned` means the result owns its
/// data and does not borrow from `text`.
pub fn decode<T: DeserializeOwned>(text: &str) -> Result<T, DecodeError> {
    // Book ch. 9 (Result and ?): `map_err` turns serde's error into ours, and
    // `?` returns it early on failure.
    // The message stays untyped JSON until the version is checked, so a frame
    // from another version reports `Version`, not `Malformed`.
    let envelope: Envelope<serde_json::Value> =
        serde_json::from_str(text).map_err(|_| DecodeError::Malformed)?;
    if envelope.v != PROTOCOL_VERSION {
        return Err(DecodeError::Version { got: envelope.v });
    }
    serde_json::from_value(envelope.msg).map_err(|_| DecodeError::Malformed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    fn ana() -> PlayerView {
        PlayerView {
            id: PlayerId(7),
            name: "Ana".to_string(),
            look: Look {
                hair: 2,
                skin: 5,
                extra: 1,
            },
            pos: pos(19, 14),
        }
    }

    const ANA_JSON: &str =
        r#"{"id":7,"name":"Ana","look":{"hair":2,"skin":5,"extra":1},"pos":{"x":19,"y":14}}"#;

    /// Checks that `msg` encodes to exactly `wire` and decodes back to `msg`.
    // Book ch. 10 (trait bounds): one helper works for both message enums,
    // because each implements every trait listed here.
    fn pinned<T>(msg: T, wire: &str)
    where
        T: Serialize + DeserializeOwned + PartialEq + fmt::Debug,
    {
        assert_eq!(encode(&msg), wire);
        assert_eq!(decode::<T>(wire), Ok(msg));
    }

    #[test]
    fn ping_round_trip() {
        let wire = encode(&ClientMsg::Ping { nonce: 7 });
        assert_eq!(decode::<ClientMsg>(&wire), Ok(ClientMsg::Ping { nonce: 7 }));
    }

    #[test]
    fn wire_format_is_stable() {
        pinned(
            ClientMsg::Ping { nonce: 7 },
            r#"{"v":2,"msg":{"type":"ping","nonce":7}}"#,
        );
    }

    #[test]
    fn move_to_wire_format() {
        pinned(
            ClientMsg::MoveTo { to: pos(3, 4) },
            r#"{"v":2,"msg":{"type":"move_to","to":{"x":3,"y":4}}}"#,
        );
    }

    #[test]
    fn step_wire_format() {
        pinned(
            ClientMsg::Step {
                to: pos(20, 14),
                seq: 9,
            },
            r#"{"v":2,"msg":{"type":"step","to":{"x":20,"y":14},"seq":9}}"#,
        );
    }

    #[test]
    fn welcome_wire_format() {
        let msg = ServerMsg::Welcome {
            you: PlayerId(7),
            room: RoomName {
                key: "room-plaza".to_string(),
                n: 1,
            },
            players: vec![ana()],
        };
        let wire = format!(
            r#"{{"v":2,"msg":{{"type":"welcome","you":7,"room":{{"key":"room-plaza","n":1}},"players":[{ANA_JSON}]}}}}"#
        );
        pinned(msg, &wire);
    }

    #[test]
    fn joined_wire_format() {
        let wire = format!(r#"{{"v":2,"msg":{{"type":"joined","player":{ANA_JSON}}}}}"#);
        pinned(ServerMsg::Joined { player: ana() }, &wire);
    }

    #[test]
    fn left_wire_format() {
        pinned(
            ServerMsg::Left { id: PlayerId(7) },
            r#"{"v":2,"msg":{"type":"left","id":7}}"#,
        );
    }

    #[test]
    fn walk_wire_format() {
        pinned(
            ServerMsg::Walk {
                id: PlayerId(7),
                path: vec![pos(20, 14), pos(20, 15)],
            },
            r#"{"v":2,"msg":{"type":"walk","id":7,"path":[{"x":20,"y":14},{"x":20,"y":15}]}}"#,
        );
    }

    #[test]
    fn corrected_wire_format() {
        pinned(
            ServerMsg::Corrected {
                pos: pos(19, 14),
                seq: 9,
            },
            r#"{"v":2,"msg":{"type":"corrected","pos":{"x":19,"y":14},"seq":9}}"#,
        );
    }

    #[test]
    fn v1_is_mismatch() {
        let wire = r#"{"v":1,"msg":{"type":"ping","nonce":1}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 1 })
        );
    }

    #[test]
    fn wrong_version_is_rejected() {
        let wire = r#"{"v":3,"msg":{"type":"ping","nonce":1}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 3 })
        );
    }

    #[test]
    fn garbage_is_malformed() {
        assert_eq!(decode::<ClientMsg>("not json"), Err(DecodeError::Malformed));
        let unknown = r#"{"v":2,"msg":{"type":"nope"}}"#;
        assert_eq!(decode::<ClientMsg>(unknown), Err(DecodeError::Malformed));
        // A tile position must be two numbers that fit in a u16.
        let off = r#"{"v":2,"msg":{"type":"move_to","to":{"x":70000,"y":1}}}"#;
        assert_eq!(decode::<ClientMsg>(off), Err(DecodeError::Malformed));
        let negative = r#"{"v":2,"msg":{"type":"step","to":{"x":-1,"y":1},"seq":1}}"#;
        assert_eq!(decode::<ClientMsg>(negative), Err(DecodeError::Malformed));
    }
}
