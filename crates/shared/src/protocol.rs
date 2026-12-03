//! The versioned JSON protocol spoken over the WebSocket.
//!
//! Every frame is an [`Envelope`]: `{"v":<version>,"msg":{"type":"...",...}}`.
//! The server is the judge, so it decodes every client frame with [`decode`]
//! and never trusts a message it cannot parse.

use std::fmt;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Version of the wire format. Bump it on any incompatible change.
pub const PROTOCOL_VERSION: u16 = 1;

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

    #[test]
    fn ping_round_trip() {
        let wire = encode(&ClientMsg::Ping { nonce: 7 });
        assert_eq!(decode::<ClientMsg>(&wire), Ok(ClientMsg::Ping { nonce: 7 }));
    }

    #[test]
    fn wire_format_is_stable() {
        assert_eq!(
            encode(&ClientMsg::Ping { nonce: 7 }),
            r#"{"v":1,"msg":{"type":"ping","nonce":7}}"#
        );
    }

    #[test]
    fn wrong_version_is_rejected() {
        let wire = r#"{"v":2,"msg":{"type":"ping","nonce":1}}"#;
        assert_eq!(
            decode::<ClientMsg>(wire),
            Err(DecodeError::Version { got: 2 })
        );
    }

    #[test]
    fn garbage_is_malformed() {
        assert_eq!(decode::<ClientMsg>("not json"), Err(DecodeError::Malformed));
        let unknown = r#"{"v":1,"msg":{"type":"nope"}}"#;
        assert_eq!(decode::<ClientMsg>(unknown), Err(DecodeError::Malformed));
    }
}
