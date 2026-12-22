//! What a player chooses at first login (M2 Task 8): the display name, the
//! track, and which version of the terms they accepted. The client checks
//! these early to help the player; the server checks them again, because
//! the server is the judge.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::text::strip_invisible;

/// The version of the terms of use and privacy policy a profile must
/// accept. Raising it makes `POST /me/profile` refuse the old version.
pub const TERMS_VERSION: &str = "2026-12-22";

/// Fewest characters in a display name.
pub const MIN_DISPLAY_NAME_CHARS: usize = 2;
/// Most characters in a display name (the approved reference's limit).
pub const MAX_DISPLAY_NAME_CHARS: usize = 16;

/// A display name that passed the name rules.
// Book ch. 5 (newtype struct): a struct with one field wraps a `String`.
// The field is private, so the only way to get a `DisplayName` is
// `DisplayName::parse`: holding one proves the rules were checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisplayName(String);

/// Why a display name was refused.
// Book ch. 9 (own error type): one variant per reason, so the caller can
// `match` on it (the server sends `reason()` to the client) instead of
// reading an error message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    /// Fewer than [`MIN_DISPLAY_NAME_CHARS`] characters after trimming.
    TooShort,
    /// More than [`MAX_DISPLAY_NAME_CHARS`] characters after trimming.
    TooLong,
    /// A control character, such as a tab or a line break.
    ControlChar,
    /// Two spaces in a row.
    DoubleSpace,
    /// A character other than a letter, a digit, a space, `_`, `-` or `.`.
    InvalidChar,
    /// A word from the server's word filter. Only the server checks this
    /// one, since the lists live there.
    Filtered,
}

impl NameError {
    /// Every reason, so the client can check each one has a translated
    /// text, and map a reason code back to its variant.
    pub const ALL: [NameError; 6] = [
        NameError::TooShort,
        NameError::TooLong,
        NameError::ControlChar,
        NameError::DoubleSpace,
        NameError::InvalidChar,
        NameError::Filtered,
    ];

    /// The reason with this code (as [`NameError::reason`] writes it), or
    /// `None` for any other text. The client reads the server's refusals
    /// with it.
    pub fn from_reason(code: &str) -> Option<NameError> {
        NameError::ALL
            .into_iter()
            .find(|error| error.reason() == code)
    }

    /// A stable code for the reason, as sent to the client.
    pub fn reason(self) -> &'static str {
        match self {
            NameError::TooShort => "name_too_short",
            NameError::TooLong => "name_too_long",
            NameError::ControlChar => "name_control_char",
            NameError::DoubleSpace => "name_double_space",
            NameError::InvalidChar => "name_invalid_char",
            NameError::Filtered => "name_filtered",
        }
    }
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            NameError::TooShort => "the name is too short",
            NameError::TooLong => "the name is too long",
            NameError::ControlChar => "the name has a control character",
            NameError::DoubleSpace => "the name has two spaces in a row",
            NameError::InvalidChar => "the name has a character that is not allowed",
            NameError::Filtered => "the name has a word that is not allowed",
        };
        f.write_str(text)
    }
}

impl std::error::Error for NameError {}

impl DisplayName {
    /// Checks `input` against the name rules: bidirectional controls and
    /// zero-width characters removed (see [`crate::text`]), trimmed, 2 to 16
    /// characters, only letters, digits, single spaces and `_ - .`, no
    /// control characters.
    pub fn parse(input: &str) -> Result<DisplayName, NameError> {
        let visible = strip_invisible(input);
        let name = visible.trim();
        // Book ch. 8 (strings are UTF-8): `len()` counts bytes, and "João"
        // is 5 bytes but 4 characters. `chars().count()` counts Unicode
        // scalar values, which is what a player calls a character.
        let count = name.chars().count();
        if count < MIN_DISPLAY_NAME_CHARS {
            return Err(NameError::TooShort);
        }
        if count > MAX_DISPLAY_NAME_CHARS {
            return Err(NameError::TooLong);
        }
        // Book ch. 8 (iterating over chars): `chars()` walks the string one
        // character at a time. `is_alphanumeric` is Unicode-aware, so
        // letters such as "ã" or "ß" pass, while emoji and symbols do not.
        for c in name.chars() {
            if c.is_control() {
                return Err(NameError::ControlChar);
            }
            if !(c.is_alphanumeric() || matches!(c, ' ' | '_' | '-' | '.')) {
                return Err(NameError::InvalidChar);
            }
        }
        // `zip` with the same characters moved by one looks at each pair of
        // neighbours, to find two spaces in a row.
        if name
            .chars()
            .zip(name.chars().skip(1))
            .any(|(a, b)| a == ' ' && b == ' ')
        {
            return Err(NameError::DoubleSpace);
        }
        Ok(DisplayName(name.to_string()))
    }

    /// The name as text.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Gives the `String` inside back.
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for DisplayName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A language track (spec 7.2). On the wire and in the database it is its
/// stable id, such as `"js-ts"`.
// Book ch. 6 (enums): the ten tracks are a closed set, so an enum, not a
// string: a `Track` can only ever be one of them. Each id is given by hand
// because no serde naming rule turns both `JsTs` into `js-ts` and
// `CSharp` into `csharp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Track {
    #[serde(rename = "java")]
    Java,
    #[serde(rename = "kotlin")]
    Kotlin,
    #[serde(rename = "python")]
    Python,
    #[serde(rename = "js-ts")]
    JsTs,
    #[serde(rename = "go")]
    Go,
    #[serde(rename = "rust")]
    Rust,
    #[serde(rename = "c-cpp")]
    CCpp,
    #[serde(rename = "csharp")]
    CSharp,
    #[serde(rename = "php")]
    Php,
    #[serde(rename = "ruby")]
    Ruby,
}

impl Track {
    /// Every track, in the order of spec 7.2 (and of the first-login
    /// screen), except Ruby: it holds the last slot, Swift's until it left
    /// the launch (2026-12-14), the same as in `content::Track::ALL`.
    pub const ALL: [Track; 10] = [
        Track::Java,
        Track::Kotlin,
        Track::Python,
        Track::JsTs,
        Track::Go,
        Track::Rust,
        Track::CCpp,
        Track::CSharp,
        Track::Php,
        Track::Ruby,
    ];

    /// The stable id, as on the wire and in the database.
    // Book ch. 6 (match): the match must cover every variant, so a new
    // track does not compile until it has an id here (and a key below).
    pub fn id(self) -> &'static str {
        match self {
            Track::Java => "java",
            Track::Kotlin => "kotlin",
            Track::Python => "python",
            Track::JsTs => "js-ts",
            Track::Go => "go",
            Track::Rust => "rust",
            Track::CCpp => "c-cpp",
            Track::CSharp => "csharp",
            Track::Php => "php",
            Track::Ruby => "ruby",
        }
    }

    /// The track with exactly this id, or `None` for any other text.
    pub fn from_id(id: &str) -> Option<Track> {
        Track::ALL.into_iter().find(|track| track.id() == id)
    }

    /// The Fluent key of the track's name, as shown on the first-login
    /// screen.
    pub fn key(self) -> &'static str {
        match self {
            Track::Java => "track-java",
            Track::Kotlin => "track-kotlin",
            Track::Python => "track-python",
            Track::JsTs => "track-js-ts",
            Track::Go => "track-go",
            Track::Rust => "track-rust",
            Track::CCpp => "track-c-cpp",
            Track::CSharp => "track-csharp",
            Track::Php => "track-php",
            Track::Ruby => "track-ruby",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `NameError::ALL` is written by hand; this keeps it complete. A new
    /// variant does not compile here until it gets an arm, and its arm
    /// names its slot in `ALL`: `NameError::ALL[6]` does not compile either
    /// while `ALL` has only six slots (indexing past the end of an array
    /// with a constant is a compile error, the `unconditional_panic` lint).
    #[test]
    fn name_error_all_lists_every_variant() {
        // Book ch. 6 (exhaustive match): no `_` arm, so the compiler checks
        // that every variant is answered.
        fn slot(error: NameError) -> NameError {
            match error {
                NameError::TooShort => NameError::ALL[0],
                NameError::TooLong => NameError::ALL[1],
                NameError::ControlChar => NameError::ALL[2],
                NameError::DoubleSpace => NameError::ALL[3],
                NameError::InvalidChar => NameError::ALL[4],
                NameError::Filtered => NameError::ALL[5],
            }
        }
        for (i, error) in NameError::ALL.into_iter().enumerate() {
            assert_eq!(slot(error), error, "ALL[{i}] is in the wrong slot");
            // No variant twice, so `ALL` holds every variant once.
            assert!(
                !NameError::ALL[..i].contains(&error),
                "{error:?} twice in ALL"
            );
        }
    }

    #[test]
    fn name_rules() {
        let valid = [
            ("Alice", "Alice"),
            ("  Alice  ", "Alice"),
            ("Al", "Al"),
            ("João", "João"),
            ("Ana Clara", "Ana Clara"),
            ("dev_42", "dev_42"),
            ("mary-jane", "mary-jane"),
            ("j.r.r", "j.r.r"),
            ("abcdefghijklmnop", "abcdefghijklmnop"),
            // 16 characters but 32 bytes: the limit counts characters.
            ("çççççççççççççççç", "çççççççççççççççç"),
        ];
        for (input, expected) in valid {
            let name = DisplayName::parse(input).unwrap_or_else(|e| panic!("{input:?}: {e}"));
            assert_eq!(name.as_str(), expected);
        }

        let invalid = [
            ("", NameError::TooShort),
            ("   ", NameError::TooShort),
            ("A", NameError::TooShort),
            (" A ", NameError::TooShort),
            ("abcdefghijklmnopq", NameError::TooLong),
            ("ççççççççççççççççç", NameError::TooLong),
            ("Ana  Clara", NameError::DoubleSpace),
            ("Ana\tClara", NameError::ControlChar),
            ("Ana\u{0}", NameError::ControlChar),
            ("a\nb", NameError::ControlChar),
            ("<script>", NameError::InvalidChar),
            ("hi!", NameError::InvalidChar),
            ("a@b", NameError::InvalidChar),
            ("ab😀", NameError::InvalidChar),
            ("a\u{00A0}b", NameError::InvalidChar),
        ];
        for (input, expected) in invalid {
            assert_eq!(DisplayName::parse(input), Err(expected), "{input:?}");
        }
    }

    #[test]
    fn name_bidi_and_zero_width_are_stripped() {
        let name = DisplayName::parse("\u{202E}Ana\u{200B} Cla\u{FEFF}ra\u{2069}").unwrap();
        assert_eq!(name.as_str(), "Ana Clara");
    }

    #[test]
    fn zero_width_only_name_is_refused() {
        for empty in ["\u{200B}\u{200C}", " \u{202E}\u{FEFF} ", "A\u{200D}"] {
            assert_eq!(
                DisplayName::parse(empty),
                Err(NameError::TooShort),
                "{empty:?}"
            );
        }
    }

    #[test]
    fn name_reasons_round_trip() {
        for error in NameError::ALL {
            assert_eq!(NameError::from_reason(error.reason()), Some(error));
        }
        for code in ["", "name", "terms", "Name_Too_Short"] {
            assert_eq!(NameError::from_reason(code), None, "{code:?}");
        }
    }

    #[test]
    fn track_ids_round_trip() {
        let ids = [
            "java", "kotlin", "python", "js-ts", "go", "rust", "c-cpp", "csharp", "php", "ruby",
        ];
        assert_eq!(Track::ALL.map(Track::id), ids);
        for track in Track::ALL {
            assert_eq!(Track::from_id(track.id()), Some(track));
            let json = serde_json::to_string(&track).unwrap();
            assert_eq!(json, format!("\"{}\"", track.id()));
            assert_eq!(serde_json::from_str::<Track>(&json).unwrap(), track);
            assert_eq!(track.key(), format!("track-{}", track.id()));
        }
        for id in ["", "Java", "js", "c++", "c#", "cobol"] {
            assert_eq!(Track::from_id(id), None, "{id:?}");
        }
        assert!(serde_json::from_str::<Track>("\"cobol\"").is_err());
    }

    #[test]
    fn ruby_track_round_trips() {
        assert_eq!(Track::from_id("ruby"), Some(Track::Ruby));
        assert_eq!(Track::Ruby.key(), "track-ruby");
        assert_eq!(serde_json::to_string(&Track::Ruby).unwrap(), "\"ruby\"");
        assert_eq!(
            serde_json::from_str::<Track>("\"ruby\"").unwrap(),
            Track::Ruby
        );
        // The first-login screen lists Ruby last, in Swift's old place.
        assert_eq!(Track::ALL.last(), Some(&Track::Ruby));
    }

    #[test]
    fn swift_id_is_unknown() {
        assert_eq!(Track::from_id("swift"), None);
        assert!(serde_json::from_str::<Track>("\"swift\"").is_err());
    }
}
