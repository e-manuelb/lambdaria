//! The lesson views: the public half of the content, in one language, as
//! the server sends it to the client (spec 12.4).
//!
//! The outline lists tracks, islands, masters and bosses without any lesson
//! body; a `LessonView` is one master's lesson, fetched when it is opened.
//! Neither has a field for an answer, a bug line, a right technique or a
//! `why` (ADR 004): traps and incidents appear only as slot ids, and their
//! content reaches the client one item at a time during a study session.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::content::{BossId, IslandRef, MasterId, SlotId, TechniqueId, Track};

// Book ch. 5 (structs as wire shapes): each struct below is exactly what
// goes over the wire. `derive(Serialize, Deserialize)` writes it as a JSON
// object with one key per field, so the server and the client agree on the
// shape by sharing these definitions instead of a written schema.

/// Every track, island, master and boss of a content version, in one
/// language. Holds no lesson body.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Outline {
    /// The content version these views come from; set by the importer.
    pub version: u32,
    pub tracks: Vec<TrackOutline>,
}

/// One track of the outline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrackOutline {
    pub track: Track,
    pub name: String,
    /// Sorted by `order`.
    pub islands: Vec<IslandOutline>,
}

/// One island of the outline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IslandOutline {
    pub island: IslandRef,
    pub order: u16,
    pub name: String,
    pub intro: String,
    /// In the content tree's order.
    pub masters: Vec<MasterOutline>,
    pub bosses: Vec<BossOutline>,
}

/// A master as the catalog shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MasterOutline {
    pub id: MasterId,
    pub title: String,
    /// The master's title for a track of its own, such as "Money in Rust" on
    /// a lesson bound to one language (ADR 035); read it with `title_for`.
    /// Empty for most masters, and then left out of the JSON; `default`
    /// reads a view stored before the field existed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub track_titles: BTreeMap<Track, String>,
    pub npc: String,
    /// The master NPC's look, for the catalog's portrait (M3 Task 15).
    /// `default`: an outline imported before this field existed reads as
    /// `None`, and the catalog draws a plain figure.
    #[serde(default)]
    pub npc_look: Option<NpcLookView>,
    /// The chapters that count for finishing the master (not the extra one).
    pub required_chapters: u8,
    pub has_extra: bool,
    /// The techniques finishing the master gives.
    pub techniques: Vec<TechniqueId>,
}

impl MasterOutline {
    /// The title a player on `track` sees (`None` for a guest).
    pub fn title_for(&self, track: Option<Track>) -> &str {
        title_for_track(&self.title, &self.track_titles, track)
    }
}

impl LessonView {
    /// The title a player on `track` sees (`None` for a guest).
    pub fn title_for(&self, track: Option<Track>) -> &str {
        title_for_track(&self.title, &self.track_titles, track)
    }
}

/// The one rule for a master's title: the player's track's own title if the
/// master has one, else `title`, which is what Java players, guests and the
/// players of every other track see (ADR 035).
// Book ch. 10 (lifetimes): the answer borrows from `title` or from `titles`,
// never from `track`, so both share `'a` and nothing is cloned here.
fn title_for_track<'a>(
    title: &'a str,
    titles: &'a BTreeMap<Track, String>,
    track: Option<Track>,
) -> &'a str {
    // Book ch. 6 (`Option`): `and_then` looks the track up only when there is
    // one, and `map_or` falls back to the base title in both other cases.
    track
        .and_then(|track| titles.get(&track))
        .map_or(title, String::as_str)
}

/// A boss as the catalog shows it: its name and what it requires. Its
/// attacks and questions are not here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BossOutline {
    pub id: BossId,
    pub name: String,
    pub requires: Vec<MasterId>,
    pub requires_bosses: Vec<BossId>,
}

/// One master's lesson in one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LessonView {
    pub master: MasterId,
    pub title: String,
    /// The same titles as in the outline ([`MasterOutline::track_titles`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub track_titles: BTreeMap<Track, String>,
    pub npc: String,
    pub npc_look: Option<NpcLookView>,
    pub hello: Vec<String>,
    pub after: String,
    /// The "Open in Atlas" link, only for masters with an Atlas page
    /// (spec 6.5).
    pub atlas_url: Option<String>,
    pub techniques: Vec<TechniqueView>,
    pub chapters: Vec<ChapterView>,
    /// Books to read after the lesson, shown at its end. `default` and
    /// `skip_serializing_if`: a lesson without the list has the same JSON
    /// as before the field existed.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub further_reading: Vec<FurtherReadingView>,
}

/// One book of a lesson's further reading list, in the lesson's language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FurtherReadingView {
    pub title: String,
    pub author: String,
    /// Free short text, such as "chapter 11" or "Parts 3-4"; `None` when
    /// the entry names the whole book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chapter: Option<String>,
    /// The book's page on its publisher's site; `content check` allows only
    /// `https://` addresses on the publisher allowlist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher_url: Option<String>,
}

/// The master NPC's look: CSS colors and a few shape hints.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NpcLookView {
    pub skin: Option<String>,
    pub hair: Option<String>,
    pub shirt: Option<String>,
    pub pants: Option<String>,
    pub hat: Option<String>,
    pub beard: Option<bool>,
    pub beard_color: Option<String>,
    pub glasses: Option<bool>,
    pub glasses_color: Option<String>,
    /// `bald` or `long`; absent means short hair.
    pub hair_style: Option<String>,
    pub bun: Option<bool>,
    pub dress: Option<bool>,
}

/// A technique's name and description in one language.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TechniqueView {
    pub id: TechniqueId,
    pub name: String,
    pub desc: String,
}

/// One chapter of a lesson, or another track's version of one.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterView {
    /// From 1. A chapter variant has its chapter's index.
    pub index: u8,
    pub title: String,
    pub summary: Vec<String>,
    /// The optional chapter, which does not count for finishing the master.
    pub extra: bool,
    pub files: Vec<FileView>,
    /// `None` for a chapter; the track of a chapter variant (ADR 035).
    // Book ch. 10 (serde defaults): `default` reads JSON written before
    // this field existed as `None`, and `skip_serializing_if` leaves `None`
    // out, so the JSON of a chapter without variants stays byte for byte
    // the same as before.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<Track>,
    /// For a language-bound chapter (spec 7.1), its versions for other
    /// tracks, each with the same `index` and `extra` and no variants of its
    /// own. Empty for every other chapter, and then left out of the JSON.
    // Book ch. 15 (recursive types): a `ChapterView` holds more
    // `ChapterView`s. That is fine because a `Vec` keeps them on the heap,
    // so the struct still has a known size. Reusing the type also lets the
    // client show a variant exactly as it shows a chapter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub variants: Vec<ChapterView>,
}

impl ChapterView {
    /// The version of this chapter a player on `track` sees (`None` for a
    /// guest): the track's own variant of a language-bound chapter if it
    /// has one (ADR 035), else the chapter itself. The client shows it and
    /// the server asks its slots and questions, so both use this one rule.
    pub fn for_track(&self, track: Option<Track>) -> &ChapterView {
        // Book ch. 6 (`Option`): a guest's `None` never equals a variant's
        // `Some(track)`, so `find` gives `None` and `unwrap_or` keeps the
        // chapter.
        self.variants
            .iter()
            .find(|variant| track.is_some() && variant.track == track)
            .unwrap_or(self)
    }

    /// The tracks this chapter has variants for.
    pub fn variant_tracks(&self) -> Vec<Track> {
        self.variants
            .iter()
            .filter_map(|variant| variant.track)
            .collect()
    }
}

/// Whether a question of a chapter is asked on the version a player sees.
///
/// `tag` is the question's track tag (`None` for `neutral`), `variants` the
/// tracks the chapter has variants for, and `shown` the version seen:
/// `None` for the chapter itself, `Some(track)` for its variant. A chapter
/// variant asks the questions tagged with its track; the chapter itself
/// asks every other one. In a chapter without variants, that is all of
/// them (ADR 035).
pub fn asked_in_version(tag: Option<Track>, variants: &[Track], shown: Option<Track>) -> bool {
    // Book ch. 6 (`match` on `Option`): both cases are handled, and
    // `is_some_and` asks "is there a tag, and is it a variant's track?".
    match shown {
        Some(track) => tag == Some(track),
        None => !tag.is_some_and(|tag| variants.contains(&tag)),
    }
}

/// One IDE file of a chapter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FileView {
    /// The file name in this language.
    pub name: String,
    pub role: FileRoleView,
    /// The file's language, such as `"java"`, `"md"` or `"log"`.
    pub lang: String,
    /// The command an example's "Run" button shows.
    pub command: Option<String>,
    /// One per track variant. Empty for a trap or incident.
    pub variants: Vec<CodeVariant>,
    pub panels: Vec<PanelView>,
    /// Set only for a trap or incident.
    pub slot: Option<SlotId>,
}

/// What an IDE file is.
// Book ch. 6 (enums): a file is exactly one of these. A `match` on the
// role in the client must handle all four, so a new role cannot be
// forgotten. serde writes each variant as a lowercase string, `"trap"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FileRoleView {
    Idea,
    Example,
    Trap,
    Incident,
}

/// The content of an idea or example file for one track (or for every
/// track when `track` is `None`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CodeVariant {
    pub track: Option<Track>,
    pub lang: String,
    pub code: String,
    /// What the "Run" button types into the terminal.
    pub output: Option<String>,
    // Book ch. 8 (collections): a `BTreeMap` keeps its keys sorted, so the
    // notes come out in line order. serde writes the `u16` keys as JSON
    // object keys (strings) and reads them back as numbers.
    pub notes: BTreeMap<u16, String>,
    /// A track variant's own file name and run command (ADR 035). `None` for
    /// the file's own code, which uses the `FileView`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
}

/// A side panel next to an IDE file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PanelView {
    pub title: Option<String>,
    pub caption: Option<String>,
    /// The one track whose players see this panel; `None` means everyone.
    // `default` reads an old server's panel, which has no `track`, and
    // `skip_serializing_if` leaves the key out when there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<Track>,
    // `flatten` writes `kind` and the kind's fields next to `title`, the
    // same shape as a `panel` block in the lesson files.
    #[serde(flatten)]
    pub content: PanelKindView,
}

impl PanelView {
    /// Whether a player on `player`'s track sees this panel. A guest
    /// (`None`) has no track and sees every panel.
    pub fn shown_to(&self, player: Option<Track>) -> bool {
        // Book ch. 6 (`match` on a tuple): only two tracks that differ hide
        // the panel; every other combination shows it.
        match (self.track, player) {
            (Some(tag), Some(player)) => tag == player,
            _ => true,
        }
    }
}

/// The kind of a panel, with its fields.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum PanelKindView {
    Text {
        lines: Vec<String>,
    },
    List {
        items: Vec<String>,
    },
    Flow {
        steps: Vec<FlowStepView>,
    },
    Table {
        header: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Bars {
        unit: Option<String>,
        stacked: bool,
        items: Vec<BarView>,
    },
}

/// One step of a `flow` panel: a single step or steps that run in parallel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FlowStepView {
    One(String),
    Parallel(Vec<String>),
}

/// One bar of a `bars` panel.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BarView {
    pub label: String,
    pub value: f64,
    pub color: Option<String>,
    pub text: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(list: &[(Track, &str)]) -> BTreeMap<Track, String> {
        list.iter().map(|(t, s)| (*t, s.to_string())).collect()
    }

    fn outline(track_titles: BTreeMap<Track, String>) -> MasterOutline {
        MasterOutline {
            id: MasterId::new("money").unwrap(),
            title: "Money in Java".to_string(),
            track_titles,
            npc: "Leo".to_string(),
            npc_look: None,
            required_chapters: 1,
            has_extra: false,
            techniques: Vec::new(),
        }
    }

    fn lesson(track_titles: BTreeMap<Track, String>) -> LessonView {
        LessonView {
            master: MasterId::new("money").unwrap(),
            title: "Money in Java".to_string(),
            track_titles,
            npc: "Leo".to_string(),
            npc_look: None,
            hello: Vec::new(),
            after: String::new(),
            atlas_url: None,
            techniques: Vec::new(),
            chapters: Vec::new(),
            further_reading: Vec::new(),
        }
    }

    #[test]
    fn a_track_sees_its_own_title_and_the_others_the_base_one() {
        let named = titles(&[
            (Track::Rust, "Money in Rust"),
            (Track::Python, "Money in Python"),
        ]);
        for (track, want) in [
            (Some(Track::Rust), "Money in Rust"),
            (Some(Track::Python), "Money in Python"),
            // Java's title is the base one, a track without a title of its
            // own gets it too, and so does a guest.
            (Some(Track::Java), "Money in Java"),
            (Some(Track::Go), "Money in Java"),
            (None, "Money in Java"),
        ] {
            // The catalog and the open lesson agree.
            assert_eq!(outline(named.clone()).title_for(track), want, "{track:?}");
            assert_eq!(lesson(named.clone()).title_for(track), want, "{track:?}");
        }
        // Most masters have one title for everyone.
        let plain = outline(BTreeMap::new());
        assert_eq!(plain.title_for(Some(Track::Rust)), "Money in Java");
    }

    #[test]
    fn views_stored_before_the_track_titles_still_read() {
        // No titles: the key is not in the JSON, the same bytes as before
        // the field existed, and that JSON reads back as an empty table.
        let old = serde_json::to_string(&outline(BTreeMap::new())).unwrap();
        assert!(!old.contains("track_titles"), "{old}");
        let read: MasterOutline = serde_json::from_str(&old).unwrap();
        assert_eq!(read.title_for(Some(Track::Rust)), "Money in Java");
        let old = serde_json::to_string(&lesson(BTreeMap::new())).unwrap();
        assert!(!old.contains("track_titles"), "{old}");
        assert!(serde_json::from_str::<LessonView>(&old).is_ok());

        // With titles, both views go over the wire and back unchanged.
        let named = titles(&[(Track::JsTs, "Money in TypeScript")]);
        let view = outline(named.clone());
        let json = serde_json::to_string(&view).unwrap();
        assert!(json.contains(r#""track_titles":{"js-ts":"Money in TypeScript"}"#));
        assert_eq!(serde_json::from_str::<MasterOutline>(&json).unwrap(), view);
        let view = lesson(named);
        let json = serde_json::to_string(&view).unwrap();
        assert_eq!(serde_json::from_str::<LessonView>(&json).unwrap(), view);
    }

    #[test]
    fn a_panel_track_is_optional_on_the_wire() {
        let plain = r#"{"title":null,"caption":null,"kind":"list","items":[]}"#;
        let panel: PanelView = serde_json::from_str(plain).unwrap();
        assert_eq!(panel.track, None);
        assert_eq!(serde_json::to_string(&panel).unwrap(), plain);

        let tagged = PanelView {
            track: Some(Track::CSharp),
            ..panel
        };
        let json = serde_json::to_string(&tagged).unwrap();
        assert!(json.contains(r#""track":"csharp""#), "{json}");
        assert_eq!(serde_json::from_str::<PanelView>(&json).unwrap(), tagged);
    }
}
