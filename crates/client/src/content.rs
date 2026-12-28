//! The lesson content over HTTP (spec 12.4): the outline, fetched once per
//! language and content version, and each master's lesson, fetched when the
//! player opens that master and kept for the visit.
//!
//! The routes are public and serve only the lesson half of the content
//! (ADR 004): nothing here can hold an answer. Reading an answer, keeping
//! it in the cache and choosing a code variant are plain Rust, tested on
//! the host; the `browser` module at the bottom only moves the bytes.

use std::collections::HashMap;
use std::rc::Rc;

use lambdaria_shared::content::{MasterId, Track};
use lambdaria_shared::lesson::{ChapterView, CodeVariant, LessonView, Outline};

use crate::i18n::Lang;

/// Why the content did not arrive.
// Book ch. 9 (own error type): the catalog shows one text for all of them,
// but a test can still tell a missing master from a server without lessons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentError {
    /// No answer at all: offline, the server is down, or CORS refused it.
    Network,
    /// 503: the server has no lessons imported yet.
    Unavailable,
    /// 404: no such master in this content version.
    NotFound,
    /// Any other status.
    Status(u16),
    /// The status was fine but the body was not the expected JSON.
    BadBody,
}

/// `GET {base}/content/outline?lang=`.
pub fn outline_url(base: &str, lang: Lang) -> String {
    format!("{base}/content/outline?lang={}", lang.tag())
}

/// `GET {base}/content/master/{id}?lang=`. A `MasterId` is kebab-case, so
/// it needs no escaping in the path.
pub fn lesson_url(base: &str, master: &MasterId, lang: Lang) -> String {
    format!("{base}/content/master/{master}?lang={}", lang.tag())
}

/// `GET {base}/content/techniques?lang=`: every technique's name and
/// description, for the backpack (M3 Task 18).
pub fn techniques_url(base: &str, lang: Lang) -> String {
    format!("{base}/content/techniques?lang={}", lang.tag())
}

/// `GET {base}/content/workshop/{track}?lang=`: the track's workshop
/// exercises, an empty list when it has none (M4.5 Task 17).
pub fn workshop_url(base: &str, track: Track, lang: Lang) -> String {
    format!("{base}/content/workshop/{}?lang={}", track.id(), lang.tag())
}

/// Reads the answer of a content route as `T` (an [`Outline`] or a
/// [`LessonView`]).
// Book ch. 10 (generics): one function for both routes; the caller picks
// `T`, and serde builds that type from the JSON.
pub fn read_answer<T: serde::de::DeserializeOwned>(
    status: u16,
    body: &str,
) -> Result<T, ContentError> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| ContentError::BadBody),
        404 => Err(ContentError::NotFound),
        503 => Err(ContentError::Unavailable),
        other => Err(ContentError::Status(other)),
    }
}

/// Whether an answer is a list with something in it.
fn any_item(status: u16, body: &str) -> Result<bool, ContentError> {
    // Checked as JSON, and nothing of the items is kept.
    let items: Vec<serde::de::IgnoredAny> = read_answer(status, body)?;
    Ok(!items.is_empty())
}

/// The key of one cached lesson: a lesson belongs to one language and one
/// content version.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct LessonKey {
    lang: Lang,
    version: u32,
    master: MasterId,
}

/// What this visit has fetched: the outline of each language and the
/// lessons opened so far. `Rc` lets the catalog and the dialogue read the
/// same copy without cloning a whole outline.
// Book ch. 8 (HashMap): the outlines are keyed by language and the lessons
// by language, version and master. A lesson from an older version is never
// handed out with a newer outline: its key no longer matches.
#[derive(Debug, Default)]
pub struct ContentCache {
    outlines: HashMap<Lang, Rc<Outline>>,
    lessons: HashMap<LessonKey, Rc<LessonView>>,
}

impl ContentCache {
    /// The outline in `lang`, if it was fetched.
    pub fn outline(&self, lang: Lang) -> Option<Rc<Outline>> {
        self.outlines.get(&lang).cloned()
    }

    /// Keeps `outline` as `lang`'s. A new version drops the lessons of
    /// the old one in that language.
    pub fn put_outline(&mut self, lang: Lang, outline: Outline) -> Rc<Outline> {
        let version = outline.version;
        // Book ch. 13 (closures): `retain` keeps the entries for which the
        // closure says `true`.
        self.lessons
            .retain(|key, _| key.lang != lang || key.version == version);
        let outline = Rc::new(outline);
        self.outlines.insert(lang, Rc::clone(&outline));
        outline
    }

    /// `master`'s lesson in `lang`, if it was fetched for the outline this
    /// cache holds in `lang`.
    pub fn lesson(&self, lang: Lang, master: &MasterId) -> Option<Rc<LessonView>> {
        let version = self.outlines.get(&lang)?.version;
        let key = LessonKey {
            lang,
            version,
            master: master.clone(),
        };
        self.lessons.get(&key).cloned()
    }

    /// Keeps `lesson` under the version of `lang`'s outline. Without an
    /// outline in `lang` there is no version to file it under, so it is
    /// only handed back.
    pub fn put_lesson(&mut self, lang: Lang, lesson: LessonView) -> Rc<LessonView> {
        let lesson = Rc::new(lesson);
        if let Some(outline) = self.outlines.get(&lang) {
            let key = LessonKey {
                lang,
                version: outline.version,
                master: lesson.master.clone(),
            };
            self.lessons.insert(key, Rc::clone(&lesson));
        }
        lesson
    }
}

/// The code variant a player sees (spec 7.1), and whether it comes with
/// the "shown in X; the Y version is coming" notice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VariantPick<'a> {
    pub variant: &'a CodeVariant,
    /// The player's track, when the variant shown is another language's.
    pub missing: Option<Track>,
}

/// The variant of a file for a player on `track` (`None` for a guest):
/// the track's own variant if the file has one; else a variant written for
/// every track; else the master's own (the first), with the notice. A
/// guest sees the first variant without a notice.
pub fn pick_variant(variants: &[CodeVariant], track: Option<Track>) -> Option<VariantPick<'_>> {
    let first = variants.first()?;
    let Some(track) = track else {
        return Some(VariantPick {
            variant: first,
            missing: None,
        });
    };
    // Book ch. 13 (iterators): `find` stops at the first match, and
    // `or_else` looks for the neutral variant only when there is none.
    let fitting = variants
        .iter()
        .find(|v| v.track == Some(track))
        .or_else(|| variants.iter().find(|v| v.track.is_none()));
    Some(match fitting {
        Some(variant) => VariantPick {
            variant,
            missing: None,
        },
        None => VariantPick {
            variant: first,
            missing: Some(track),
        },
    })
}

/// The version of `chapter` a player on `track` sees (`None` for a guest):
/// the track's own variant of a language-bound chapter if it has one (ADR
/// 035), else the chapter itself, whose code variants then follow
/// `pick_variant`. A guest sees the chapter itself.
pub fn pick_chapter(chapter: &ChapterView, track: Option<Track>) -> &ChapterView {
    // The rule lives in `shared`, so the server asks the questions of the
    // very version the client shows (C1 Task 4).
    chapter.for_track(track)
}

pub use browser::{fetch_lesson, fetch_outline, fetch_techniques, fetch_workshop, has_exercises};

/// The `fetch` calls. Not unit-tested: they only move bytes between the
/// browser and the functions above.
mod browser {
    use lambdaria_shared::content::{MasterId, Track};
    use lambdaria_shared::lesson::{LessonView, Outline, TechniqueView};
    use lambdaria_shared::workshop::ExerciseView;

    use super::{
        ContentError, Lang, any_item, lesson_url, outline_url, read_answer, techniques_url,
        workshop_url,
    };
    use crate::api::{ApiError, get_public};

    // Book ch. 17 (async): each call awaits the browser's `fetch` without
    // blocking the page; the caller runs it with `spawn_local`.

    /// The outline in `lang`.
    pub async fn fetch_outline(base: &str, lang: Lang) -> Result<Outline, ContentError> {
        let (status, body) = get_public(&outline_url(base, lang))
            .await
            .map_err(network)?;
        read_answer(status, &body)
    }

    /// `master`'s lesson in `lang`.
    pub async fn fetch_lesson(
        base: &str,
        master: &MasterId,
        lang: Lang,
    ) -> Result<LessonView, ContentError> {
        let (status, body) = get_public(&lesson_url(base, master, lang))
            .await
            .map_err(network)?;
        read_answer(status, &body)
    }

    /// Every technique in `lang` (the backpack's names and descriptions).
    pub async fn fetch_techniques(
        base: &str,
        lang: Lang,
    ) -> Result<Vec<TechniqueView>, ContentError> {
        let (status, body) = get_public(&techniques_url(base, lang))
            .await
            .map_err(network)?;
        read_answer(status, &body)
    }

    /// The workshop exercises of `track` in `lang`.
    pub async fn fetch_workshop(
        base: &str,
        track: Track,
        lang: Lang,
    ) -> Result<Vec<ExerciseView>, ContentError> {
        let (status, body) = get_public(&workshop_url(base, track, lang))
            .await
            .map_err(network)?;
        read_answer(status, &body)
    }

    /// Whether `track` has workshop exercises. The game only shows a button
    /// for them, so it counts the answer and leaves reading it to the project
    /// panel (`project.rs`).
    pub async fn has_exercises(base: &str, track: Track, lang: Lang) -> Result<bool, ContentError> {
        let (status, body) = get_public(&workshop_url(base, track, lang))
            .await
            .map_err(network)?;
        any_item(status, &body)
    }

    fn network(_: ApiError) -> ContentError {
        ContentError::Network
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn outline(version: u32) -> Outline {
        Outline {
            version,
            tracks: Vec::new(),
        }
    }

    fn lesson(master: &str) -> LessonView {
        LessonView {
            master: MasterId::new(master).unwrap(),
            title: master.to_string(),
            track_titles: Default::default(),
            npc: "Ada".to_string(),
            npc_look: None,
            hello: Vec::new(),
            after: String::new(),
            atlas_url: None,
            further_reading: Vec::new(),
            techniques: Vec::new(),
            chapters: Vec::new(),
        }
    }

    #[test]
    fn outline_cached_per_lang_and_version() {
        let rtt = MasterId::new("rtt").unwrap();
        let mut cache = ContentCache::default();
        assert!(cache.outline(Lang::Pt).is_none());

        cache.put_outline(Lang::Pt, outline(7));
        assert_eq!(cache.outline(Lang::Pt).map(|o| o.version), Some(7));
        // Each language has its own outline.
        assert!(cache.outline(Lang::En).is_none());

        cache.put_lesson(Lang::Pt, lesson("rtt"));
        assert!(cache.lesson(Lang::Pt, &rtt).is_some());
        assert!(cache.lesson(Lang::En, &rtt).is_none());

        // English has no outline yet: its lesson is handed back, not kept.
        let handed = cache.put_lesson(Lang::En, lesson("rtt"));
        assert_eq!(handed.master, rtt);
        assert!(cache.lesson(Lang::En, &rtt).is_none());

        // A new version in Portuguese drops the lessons of the old one.
        cache.put_outline(Lang::En, outline(7));
        cache.put_lesson(Lang::En, lesson("rtt"));
        cache.put_outline(Lang::Pt, outline(8));
        assert!(cache.lesson(Lang::Pt, &rtt).is_none());
        assert!(cache.lesson(Lang::En, &rtt).is_some());
    }

    /// Only whether the list has something: the project panel reads what.
    #[test]
    fn a_list_of_exercises_is_only_counted() {
        assert_eq!(any_item(200, "[]"), Ok(false));
        let list = r#"[{"id":"a","statement":"\"]"},{"new":[1,{}]}]"#;
        assert_eq!(any_item(200, list), Ok(true));
        // Half of an answer, a page in place of it, and a failure.
        assert_eq!(any_item(200, r#"[{"id":"#), Err(ContentError::BadBody));
        assert_eq!(any_item(200, "<html>"), Err(ContentError::BadBody));
        assert_eq!(any_item(503, "[]"), Err(ContentError::Unavailable));
    }

    #[test]
    fn answers_map_to_errors() {
        let body = r#"{"version":3,"tracks":[]}"#;
        assert_eq!(read_answer::<Outline>(200, body), Ok(outline(3)));
        assert_eq!(
            read_answer::<Outline>(200, "<html>"),
            Err(ContentError::BadBody)
        );
        assert_eq!(read_answer::<Outline>(404, ""), Err(ContentError::NotFound));
        assert_eq!(
            read_answer::<Outline>(503, ""),
            Err(ContentError::Unavailable)
        );
        assert_eq!(
            read_answer::<Outline>(500, ""),
            Err(ContentError::Status(500))
        );
        let rtt = MasterId::new("rtt").unwrap();
        assert_eq!(
            lesson_url("http://h", &rtt, Lang::En),
            "http://h/content/master/rtt?lang=en"
        );
        assert_eq!(
            outline_url("http://h", Lang::Pt),
            "http://h/content/outline?lang=pt"
        );
        assert_eq!(
            workshop_url("http://h", Track::Python, Lang::Pt),
            "http://h/content/workshop/python?lang=pt"
        );
    }

    fn variant(track: Option<Track>, lang: &str) -> CodeVariant {
        CodeVariant {
            track,
            lang: lang.to_string(),
            code: String::new(),
            output: None,
            notes: BTreeMap::new(),
            name: None,
            command: None,
        }
    }

    fn chapter(track: Option<Track>, title: &str) -> ChapterView {
        ChapterView {
            index: 2,
            title: title.to_string(),
            summary: Vec::new(),
            extra: false,
            files: Vec::new(),
            track,
            variants: Vec::new(),
        }
    }

    /// A Java-bound chapter with a Rust variant.
    fn bound_chapter() -> ChapterView {
        ChapterView {
            variants: vec![chapter(Some(Track::Rust), "Rust")],
            ..chapter(None, "Java")
        }
    }

    #[test]
    fn pick_chapter_variant_for_track() {
        let bound = bound_chapter();
        // The track's own variant, with the chapter's index.
        let pick = pick_chapter(&bound, Some(Track::Rust));
        assert_eq!((pick.title.as_str(), pick.index), ("Rust", 2));
        // No variant for the track, or for Java itself: the chapter.
        assert_eq!(pick_chapter(&bound, Some(Track::Go)).title, "Java");
        assert_eq!(pick_chapter(&bound, Some(Track::Java)).title, "Java");
        // A chapter without variants is itself for every track.
        let neutral = chapter(None, "Neutral");
        assert_eq!(pick_chapter(&neutral, Some(Track::Rust)), &neutral);
    }

    #[test]
    fn guest_sees_original_variant() {
        // The original chapter, not the Rust one.
        let bound = bound_chapter();
        assert_eq!(pick_chapter(&bound, None).title, "Java");
        // The original (first) code variant, with no notice, and with the
        // file's own name and command (a variant's are not used).
        let java = variant(Some(Track::Java), "java");
        let rust = CodeVariant {
            name: Some("total.rs".to_string()),
            command: Some("cargo run --bin total".to_string()),
            ..variant(Some(Track::Rust), "rust")
        };
        let both = [java.clone(), rust];
        let pick = pick_variant(&both, None).unwrap();
        assert_eq!((pick.variant, pick.missing), (&java, None));
        assert_eq!(pick.variant.name, None);
    }

    #[test]
    fn variant_for_track_with_fallback_notice() {
        let java = variant(Some(Track::Java), "java");
        let kotlin = variant(Some(Track::Kotlin), "kotlin");
        let both = [java.clone(), kotlin.clone()];

        // The track's own variant, without a notice.
        let pick = pick_variant(&both, Some(Track::Kotlin)).unwrap();
        assert_eq!(pick.variant, &kotlin);
        assert_eq!(pick.missing, None);

        // No Python variant: the master's own (the first), with the notice.
        let pick = pick_variant(&both, Some(Track::Python)).unwrap();
        assert_eq!(pick.variant, &java);
        assert_eq!(pick.missing, Some(Track::Python));

        // A variant for every track fits any track, without a notice.
        let neutral = variant(None, "sql");
        let mixed = [java.clone(), neutral.clone()];
        let pick = pick_variant(&mixed, Some(Track::Python)).unwrap();
        assert_eq!(pick.variant, &neutral);
        assert_eq!(pick.missing, None);

        // A guest sees the first variant, without a notice.
        let pick = pick_variant(&both, None).unwrap();
        assert_eq!(pick.variant, &java);
        assert_eq!(pick.missing, None);

        // A trap or an incident has no variants.
        assert_eq!(pick_variant(&[], Some(Track::Java)), None);
    }
}
