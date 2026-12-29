//! How the page and a program it downloads write to each other: JSON text
//! with a version around it. Which messages there are is in `panel_link.rs`,
//! `project_link.rs` and `group_link.rs`, each with a version of its own.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// Why a message could not be read. Whoever gets one ignores the message or
/// offers to load the page again; nothing stops.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// Not JSON, or without a version.
    Broken,
    /// Written by another version.
    OtherVersion(u32),
    /// This version, but no message this side knows.
    Unknown,
}

/// A message as it travels: `{"v":1,"message":{"kind":"escape"}}`. How the
/// message inside looks is up to its own type.
// Book ch. 10 (generics): the same wrapping for every message.
#[derive(Serialize, Deserialize)]
struct Envelope<T> {
    v: u32,
    message: T,
}

/// Only the version of a message. JSON fields a type does not name are
/// skipped, so this reads any version's.
#[derive(Deserialize)]
struct Version {
    v: u32,
}

/// Writes a message in version `v`.
pub fn write<T: Serialize>(v: u32, message: &T) -> String {
    serde_json::to_string(&Envelope { v, message }).expect("plain data always turns into JSON")
}

/// Reads a message, which must be in version `v`.
// Book ch. 9 (recoverable errors): the other side may be of another build, so
// what it says is checked, and a surprise is a value to deal with.
pub fn read<T: DeserializeOwned>(v: u32, text: &str) -> Result<T, Unread> {
    // The version first: another one may have written the rest differently.
    let version: Version = serde_json::from_str(text).map_err(|_| Unread::Broken)?;
    if version.v != v {
        return Err(Unread::OtherVersion(version.v));
    }
    let envelope: Envelope<T> = serde_json::from_str(text).map_err(|_| Unread::Unknown)?;
    Ok(envelope.message)
}
