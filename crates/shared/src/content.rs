//! Content ids: the names that the server, the client and the content tools
//! use to point at a track, a master, a chapter or a question.
//!
//! Only plain ids live here. The public lesson views are in `lesson.rs`;
//! the full lesson and assessment types live in the `lambdaria-content`
//! crate, which the client never depends on (ADR 013).

use std::fmt;

use serde::{Deserialize, Serialize};

/// A learning track: the shared core or one programming language.
// Book ch. 6 (enums): a track is exactly one of these values, so a `match`
// on it must handle every track, and an unknown track cannot exist.
// `rename_all = "kebab-case"` makes serde write `JsTs` as `"js-ts"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Track {
    Core,
    Java,
    Kotlin,
    Python,
    JsTs,
    Go,
    Rust,
    CCpp,
    #[serde(rename = "csharp")]
    CSharp,
    Php,
    Ruby,
}

impl Track {
    /// Every track, in the spec's order, except Ruby: it holds the last
    /// slot, the one Swift had until it left the launch (2026-12-14),
    /// because the client's baked world-map tables are keyed by this order.
    // Book ch. 3 (constants): a `const` array has its length in its type,
    // `[Track; 11]`, and is built at compile time, so the tables keyed by
    // a track's index here always agree on the order.
    pub const ALL: [Track; 11] = [
        Track::Core,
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

    /// The track id used in folder names and data files, such as `"js-ts"`.
    pub fn id(self) -> &'static str {
        match self {
            Track::Core => "core",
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

    /// The track with this id, or `None` if there is no such track.
    pub fn from_id(id: &str) -> Option<Track> {
        Track::ALL.into_iter().find(|track| track.id() == id)
    }
}

impl fmt::Display for Track {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// A language the game's text is written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Pt,
    En,
}

impl Lang {
    /// Every language, Portuguese (the source) first.
    pub const ALL: [Lang; 2] = [Lang::Pt, Lang::En];

    /// The language code used in file names, such as `"pt"` in `pt.md`.
    pub fn code(self) -> &'static str {
        match self {
            Lang::Pt => "pt",
            Lang::En => "en",
        }
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Whether `id` is kebab-case: lowercase ASCII letters and digits in
/// words joined by single hyphens, such as `"round-trip-time"` or `"c1-q2"`.
pub fn is_kebab_case(id: &str) -> bool {
    !id.is_empty()
        && id.split('-').all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// An id that is not kebab-case.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidId(pub String);

impl fmt::Display for InvalidId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "id `{}` is not kebab-case (like `round-trip-time`)",
            self.0
        )
    }
}

impl std::error::Error for InvalidId {}

/// A master's id, such as `"round-trip-time"`. Always kebab-case.
// Book ch. 5 (structs): a tuple struct with one field, the "newtype"
// pattern. A `MasterId` is a `String` underneath, but the compiler will not
// let one be passed where a `QuestionId` is expected. The field is private,
// so the only way to make one is `MasterId::new`, which validates it; serde
// goes through the same check (`try_from`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct MasterId(String);

impl MasterId {
    /// A master id, or an error if `id` is not kebab-case.
    pub fn new(id: impl Into<String>) -> Result<MasterId, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(MasterId(id))
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for MasterId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<MasterId, InvalidId> {
        MasterId::new(id)
    }
}

impl From<MasterId> for String {
    fn from(id: MasterId) -> String {
        id.0
    }
}

impl fmt::Display for MasterId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// One chapter of a master: the master's id and the chapter's index, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ChapterRef {
    pub master: MasterId,
    pub index: u8,
}

/// A question's id inside its master, such as `"c1-q2"`. Always kebab-case.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct QuestionId(String);

impl QuestionId {
    /// A question id, or an error if `id` is not kebab-case.
    pub fn new(id: impl Into<String>) -> Result<QuestionId, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(QuestionId(id))
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for QuestionId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<QuestionId, InvalidId> {
        QuestionId::new(id)
    }
}

impl From<QuestionId> for String {
    fn from(id: QuestionId) -> String {
        id.0
    }
}

impl fmt::Display for QuestionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A boss's id, such as `"lag-wraith"`. Always kebab-case.
// The same newtype pattern as `MasterId`: a boss id cannot be passed where
// a master id is expected.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BossId(String);

impl BossId {
    /// A boss id, or an error if `id` is not kebab-case.
    pub fn new(id: impl Into<String>) -> Result<BossId, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(BossId(id))
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for BossId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<BossId, InvalidId> {
        BossId::new(id)
    }
}

impl From<BossId> for String {
    fn from(id: BossId) -> String {
        id.0
    }
}

impl fmt::Display for BossId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A technique id, such as `"set-timeouts"`. Always kebab-case.
// It moved here from `lambdaria-content` in M3: the lesson views and the
// study messages carry it, so the client needs it too.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TechniqueId(String);

impl TechniqueId {
    /// A technique id, or an error if `id` is not kebab-case.
    pub fn new(id: impl Into<String>) -> Result<TechniqueId, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(TechniqueId(id))
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for TechniqueId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<TechniqueId, InvalidId> {
        TechniqueId::new(id)
    }
}

impl From<TechniqueId> for String {
    fn from(id: TechniqueId) -> String {
        id.0
    }
}

impl fmt::Display for TechniqueId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A trap or incident slot's id inside its master, such as `"c1-trap-1"`.
/// Always kebab-case. The lesson shows only this id; the slot's content is
/// in `lambdaria-quiz`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SlotId(String);

impl SlotId {
    /// A slot id, or an error if `id` is not kebab-case.
    pub fn new(id: impl Into<String>) -> Result<SlotId, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(SlotId(id))
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SlotId {
    type Error = InvalidId;

    fn try_from(id: String) -> Result<SlotId, InvalidId> {
        SlotId::new(id)
    }
}

impl From<SlotId> for String {
    fn from(id: SlotId) -> String {
        id.0
    }
}

impl fmt::Display for SlotId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An island: its track and its id inside the track. Written as
/// `"<track>/<island>"`, such as `"core/networking"`, the same key the
/// boss files and `i18n.toml` use.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct IslandRef {
    track: Track,
    id: String,
}

impl IslandRef {
    /// An island of `track`, or an error if `id` is not kebab-case.
    pub fn new(track: Track, id: impl Into<String>) -> Result<IslandRef, InvalidId> {
        let id = id.into();
        if is_kebab_case(&id) {
            Ok(IslandRef { track, id })
        } else {
            Err(InvalidId(id))
        }
    }

    pub fn track(&self) -> Track {
        self.track
    }

    /// The island's id inside its track, such as `"networking"`.
    pub fn id(&self) -> &str {
        &self.id
    }
}

impl TryFrom<String> for IslandRef {
    type Error = InvalidId;

    fn try_from(key: String) -> Result<IslandRef, InvalidId> {
        // Book ch. 6 (`if let ... else`): both halves must be there and the
        // first must be a track id; anything else is an invalid key.
        if let Some((track, id)) = key.split_once('/')
            && let Some(track) = Track::from_id(track)
        {
            IslandRef::new(track, id)
        } else {
            Err(InvalidId(key))
        }
    }
}

impl From<IslandRef> for String {
    fn from(island: IslandRef) -> String {
        island.to_string()
    }
}

impl fmt::Display for IslandRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.track, self.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_ids_are_validated_and_plain_strings() {
        let boss: BossId = serde_json::from_str("\"lag-wraith\"").unwrap();
        assert_eq!(serde_json::to_string(&boss).unwrap(), "\"lag-wraith\"");
        assert!(BossId::new("Lag").is_err());
        assert!(TechniqueId::new("set_timeouts").is_err());
        assert!(serde_json::from_str::<SlotId>("\"c1 trap\"").is_err());

        let island: IslandRef = serde_json::from_str("\"core/networking\"").unwrap();
        assert_eq!(island.track(), Track::Core);
        assert_eq!(island.id(), "networking");
        assert_eq!(
            serde_json::to_string(&island).unwrap(),
            "\"core/networking\""
        );
        for bad in ["core", "cobol/networking", "core/Net", "core/a/b"] {
            assert!(IslandRef::try_from(bad.to_string()).is_err(), "{bad}");
        }
    }

    #[test]
    fn kebab_case_ids() {
        for good in ["round-trip-time", "c1-q2", "jvm", "orm-jpa-n1"] {
            assert!(is_kebab_case(good), "{good}");
        }
        for bad in ["", "Round", "round_trip", "-a", "a-", "a--b", "tempo-é"] {
            assert!(!is_kebab_case(bad), "{bad}");
        }
    }

    #[test]
    fn master_id_is_validated_by_serde_too() {
        let ok: MasterId = serde_json::from_str("\"round-trip-time\"").unwrap();
        assert_eq!(ok.as_str(), "round-trip-time");
        assert!(serde_json::from_str::<MasterId>("\"RoundTrip\"").is_err());
        assert!(QuestionId::new("c1 q1").is_err());
    }

    #[test]
    fn track_ids_round_trip() {
        for track in Track::ALL {
            assert_eq!(Track::from_id(track.id()), Some(track));
            let json = serde_json::to_string(&track).unwrap();
            assert_eq!(json, format!("\"{}\"", track.id()));
        }
        assert_eq!(Track::from_id("cobol"), None);
    }

    #[test]
    fn ruby_track_round_trips() {
        assert_eq!(Track::from_id("ruby"), Some(Track::Ruby));
        assert_eq!(Track::Ruby.id(), "ruby");
        assert_eq!(serde_json::to_string(&Track::Ruby).unwrap(), "\"ruby\"");
        assert_eq!(
            serde_json::from_str::<Track>("\"ruby\"").unwrap(),
            Track::Ruby
        );
        // Ruby holds the last slot, the one Swift had: the client's baked
        // world-map tables are keyed by this order.
        assert_eq!(Track::ALL.last(), Some(&Track::Ruby));
    }

    #[test]
    fn swift_id_is_unknown() {
        assert_eq!(Track::from_id("swift"), None);
        assert!(serde_json::from_str::<Track>("\"swift\"").is_err());
    }

    #[test]
    fn chapter_ref_serializes_with_plain_ids() {
        let chapter = ChapterRef {
            master: MasterId::new("round-trip-time").unwrap(),
            index: 2,
        };
        let json = serde_json::to_string(&chapter).unwrap();
        assert_eq!(json, r#"{"master":"round-trip-time","index":2}"#);
        assert_eq!(serde_json::to_string(&Lang::Pt).unwrap(), "\"pt\"");
    }
}
