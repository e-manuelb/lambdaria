//! The thin layer over the browser's `localStorage` (spec 12.1): a few
//! small values kept in this browser, such as a guest's signed receipts
//! (`receipts.rs`) and the date of the privacy policy last told about
//! (`policy.rs`).
//!
//! Storage is a nice-to-have, never a must: a browser may block it
//! (private mode, settings), it may be full, or what it holds may be
//! unreadable. Every call returns a `Result` with a [`StorageError`]; the
//! caller logs a warning with [`warn`] and the game goes on as if nothing
//! was stored.
//!
//! The [`Store`] trait is the seam: the game uses [`Browser`], and the
//! host tests use a map in memory, so the rules above it run in
//! `cargo test`.

use std::fmt;

/// Why the storage could not be used.
// Book ch. 9 (own error type): a small enum of the ways storage fails, so
// callers can `match` on them; none of them stops the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    /// No storage at all: blocked by the browser or its settings.
    Unavailable,
    /// The browser refused to read the value.
    Read,
    /// The browser refused to write the value, most often because the
    /// storage is full.
    Write,
    /// The value is there but is not what this client writes (another
    /// version, or edited by hand).
    BadData,
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            StorageError::Unavailable => "local storage is not available",
            StorageError::Read => "reading local storage failed",
            StorageError::Write => "writing local storage failed (full?)",
            StorageError::BadData => "local storage holds data this client cannot read",
        })
    }
}

impl std::error::Error for StorageError {}

/// A place that keeps text values by key, as `localStorage` does.
// Book ch. 10 (traits): the receipts code asks only for "something that
// stores text by key", so the tests can hand it a map instead of the
// browser.
pub trait Store {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError>;
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError>;
    fn remove(&mut self, key: &str) -> Result<(), StorageError>;
}

/// The browser's `localStorage`.
pub struct Browser(web_sys::Storage);

impl Browser {
    /// The page's `localStorage`, or `Unavailable` when the browser blocks
    /// it (reading `window.localStorage` itself may throw).
    pub fn open() -> Result<Browser, StorageError> {
        let window = web_sys::window().ok_or(StorageError::Unavailable)?;
        // Book ch. 9 (`?` with `map_err`): a thrown error and a missing
        // storage both become `Unavailable`.
        let storage = window
            .local_storage()
            .map_err(|_| StorageError::Unavailable)?
            .ok_or(StorageError::Unavailable)?;
        Ok(Browser(storage))
    }
}

impl Store for Browser {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.0.get_item(key).map_err(|_| StorageError::Read)
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.set_item(key, value).map_err(|_| StorageError::Write)
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.remove_item(key).map_err(|_| StorageError::Write)
    }
}

/// Logs a storage problem as a warning in the browser's console; the game
/// goes on. Only the error's own text is written: never a stored value.
pub fn warn(what: &str, error: StorageError) {
    web_sys::console::warn_1(&format!("{what}: {error}").into());
}

/// A store in memory, for the host tests. `fail_writes` makes every write
/// fail, as a full storage does.
#[cfg(test)]
#[derive(Debug, Default)]
pub struct Memory {
    pub values: std::collections::BTreeMap<String, String>,
    pub fail_writes: bool,
}

#[cfg(test)]
impl Store for Memory {
    fn get(&self, key: &str) -> Result<Option<String>, StorageError> {
        Ok(self.values.get(key).cloned())
    }

    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        if self.fail_writes {
            return Err(StorageError::Write);
        }
        self.values.insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn remove(&mut self, key: &str) -> Result<(), StorageError> {
        if self.fail_writes {
            return Err(StorageError::Write);
        }
        self.values.remove(key);
        Ok(())
    }
}
