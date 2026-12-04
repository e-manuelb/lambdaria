//! Room chat rules shared by the server and the client (ADR 025): what a
//! valid message is, and why the server may refuse one.
//!
//! The client checks a message early with [`ChatText::parse`]; the server
//! checks it again, since it never trusts the client.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::text::is_invisible_format;

/// The longest chat message, counted in `char`s (Unicode scalar values,
/// what `str::chars` yields), not in bytes.
pub const MAX_CHAT_CHARS: usize = 200;

/// A chat message that follows the rules: no control characters, no
/// whitespace at either end, no runs of whitespace inside, and 1 to
/// [`MAX_CHAT_CHARS`] characters.
// Book ch. 5 (the newtype pattern): the only way to get a `ChatText` is
// `parse`, so any `ChatText` in the code is known to be clean.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatText(String);

/// Why a text is not a valid chat message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTextError {
    /// Nothing left once whitespace, control characters, bidirectional
    /// controls and zero-width characters are removed.
    Empty,
    /// More than [`MAX_CHAT_CHARS`] characters once cleaned.
    TooLong,
}

impl fmt::Display for ChatTextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ChatTextError::Empty => write!(f, "the message is empty"),
            ChatTextError::TooLong => {
                write!(f, "the message is over {MAX_CHAT_CHARS} characters")
            }
        }
    }
}

impl std::error::Error for ChatTextError {}

impl ChatText {
    /// Cleans `raw` and checks its length: bidirectional controls and
    /// zero-width characters are removed (see [`crate::text`]), every
    /// whitespace character (spaces, tabs, line breaks) becomes a space,
    /// other control characters are removed, the ends are trimmed and runs
    /// of spaces collapse to one.
    pub fn parse(raw: &str) -> Result<ChatText, ChatTextError> {
        // Book ch. 8 (strings): a `String` is UTF-8 bytes, so the work is
        // done on `chars()`, one Unicode scalar value at a time. Whitespace
        // is also a control character (`\n`, `\t`), so it is kept here and
        // handled by `split_whitespace` below.
        let visible: String = raw
            .chars()
            .filter(|&c| !is_invisible_format(c))
            .filter(|c| c.is_whitespace() || !c.is_control())
            .collect();
        // `split_whitespace` skips leading, trailing and repeated
        // whitespace, so joining its words with one space trims and
        // collapses in one go.
        let text = visible.split_whitespace().collect::<Vec<&str>>().join(" ");
        // Book ch. 8 (strings): `len()` counts bytes ("é" is 2), the limit
        // counts characters, hence `chars().count()`.
        match text.chars().count() {
            0 => Err(ChatTextError::Empty),
            n if n > MAX_CHAT_CHARS => Err(ChatTextError::TooLong),
            _ => Ok(ChatText(text)),
        }
    }

    /// The cleaned text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Gives the cleaned text back as a `String`, without copying it.
    pub fn into_string(self) -> String {
        self.0
    }
}

/// A stored chat message's id: the database row's, so a report (M2
/// Task 12) can point at it. On the wire it is a plain number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MessageId(pub i64);

/// Whether this connection may write in the room chat, sent after each
/// `Welcome` and whenever it changes.
// Book ch. 6 (enums): each state carries only the data it needs; only a
// new account has a time at which its chat opens.
// `tag = "kind"` writes the variant in a `"kind"` field next to its data:
// `{"kind":"new_account","opens_at":1764806400}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatAccess {
    /// May write.
    Open,
    /// A guest reads the chat but cannot write (spec 8.1).
    Guest,
    /// A new account may write from `opens_at` (unix seconds) on (spec 9).
    NewAccount { opens_at: u64 },
}

impl ChatAccess {
    /// Why a message is refused under this access, or `None` when it may
    /// go on to the next check.
    pub fn refusal(self) -> Option<ChatRefusal> {
        // Book ch. 6 (match): every variant must be answered, so a new kind
        // of access cannot be forgotten here.
        match self {
            ChatAccess::Open => None,
            ChatAccess::Guest => Some(ChatRefusal::Guest),
            ChatAccess::NewAccount { opens_at } => Some(ChatRefusal::NewAccount { opens_at }),
        }
    }
}

/// Why the server refused a chat message; sent to the sender only.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChatRefusal {
    /// Guests cannot write.
    Guest,
    /// The account's waiting period runs until `opens_at` (unix seconds).
    NewAccount { opens_at: u64 },
    /// Over the limit: the next message may go in `retry_after_secs`.
    SlowDown { retry_after_secs: u32 },
    /// Empty, only control characters, or too long.
    Invalid,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(raw: &str) -> Result<String, ChatTextError> {
        ChatText::parse(raw).map(ChatText::into_string)
    }

    #[test]
    fn chat_text_rules() {
        // Trimmed, and runs of whitespace (tabs and line breaks too)
        // collapse to one space.
        assert_eq!(parsed("  oi  "), Ok("oi".to_string()));
        assert_eq!(parsed("a \t\n  b"), Ok("a b".to_string()));
        // Other control characters are removed, not turned into spaces.
        assert_eq!(parsed("a\u{0}b\u{7}c\u{1b}[31m"), Ok("abc[31m".to_string()));
        // Empty, blank or control characters only: nothing to send.
        for empty in ["", "   ", "\n\t", "\u{0}\u{7f}\u{9b}"] {
            assert_eq!(parsed(empty), Err(ChatTextError::Empty), "{empty:?}");
        }
        // 200 characters, counted as chars: 200 two-byte letters pass...
        let max = "é".repeat(MAX_CHAT_CHARS);
        assert_eq!(max.len(), 2 * MAX_CHAT_CHARS);
        assert_eq!(parsed(&max), Ok(max.clone()));
        // ...and one more does not.
        assert_eq!(parsed(&format!("{max}a")), Err(ChatTextError::TooLong));
        // The limit applies after cleaning: spaces that collapse don't
        // count.
        let spaced = format!("{}   b", "a".repeat(MAX_CHAT_CHARS - 2));
        assert_eq!(
            parsed(&spaced).map(|t| t.chars().count()),
            Ok(MAX_CHAT_CHARS)
        );
        // Emoji and accents are ordinary characters.
        assert_eq!(parsed("olá 👋"), Ok("olá 👋".to_string()));
    }

    #[test]
    fn rtl_override_is_removed() {
        // U+202E would show "olleh" for "hello"; it is dropped, as are the
        // other bidirectional controls.
        assert_eq!(parsed("\u{202E}hello"), Ok("hello".to_string()));
        assert_eq!(
            parsed("a\u{202A}b\u{2066}c\u{2069}d\u{200E}e\u{200F}"),
            Ok("abcde".to_string())
        );
        // Zero-width characters inside a word are dropped too.
        assert_eq!(parsed("pa\u{200B}la\u{FEFF}vra"), Ok("palavra".to_string()));
    }

    #[test]
    fn zero_width_only_message_is_refused() {
        for empty in [
            "\u{200B}",
            "\u{200B}\u{200C}\u{200D}\u{2060}",
            " \u{FEFF} \u{202E} ",
        ] {
            assert_eq!(parsed(empty), Err(ChatTextError::Empty), "{empty:?}");
        }
    }

    #[test]
    fn access_gives_its_refusal() {
        assert_eq!(ChatAccess::Open.refusal(), None);
        assert_eq!(ChatAccess::Guest.refusal(), Some(ChatRefusal::Guest));
        assert_eq!(
            ChatAccess::NewAccount { opens_at: 9 }.refusal(),
            Some(ChatRefusal::NewAccount { opens_at: 9 })
        );
    }
}
