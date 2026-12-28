//! The read side of the content tables: the active version, loaded once at
//! startup into a [`Catalog`] that every request shares.

use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use axum::body::Bytes;
use lambdaria_content::bundle::{Assessment, BossAssessment, MasterAssessment, StoredOutline};
use lambdaria_content::incident::IncidentStory;
use lambdaria_content::project::TrackProject;
use lambdaria_shared::content::{Lang, MasterId, TechniqueId, Track};
use lambdaria_shared::lesson::{LessonView, Outline, TechniqueView};
use lambdaria_shared::workshop::ExerciseView;
use sqlx::PgPool;

use super::ContentState;
use crate::duel::questions::Bank;

/// The active content version, in memory. The views are kept as JSON bytes,
/// ready to be sent over HTTP without a database query (`content::routes`);
/// the assessment is kept parsed, to judge answers. It is never served.
///
/// `Bytes` is a shared, reference-counted buffer: a route clones the
/// pointer into its response, never the JSON.
#[derive(Debug)]
pub struct Catalog {
    version: i64,
    /// Names the questions of this version; `None` without the quiz.
    quiz_digest: Option<String>,
    outlines: HashMap<Lang, Bytes>,
    /// The outline parsed, for the progress rules (study sessions, M3
    /// Task 10). Its structure is the same in every language; the
    /// Portuguese one is kept, as every master has Portuguese text.
    rules: Option<Outline>,
    /// Each track's project, from the project part stored with the
    /// Portuguese outline (M4.5 build mode). A track without a project
    /// file is not here.
    projects: BTreeMap<Track, TrackProject>,
    /// The on-call incidents of each language, by id (M4.5 build mode).
    incidents: HashMap<Lang, Vec<IncidentStory>>,
    /// Every track's workshop exercises per language, as the route sends
    /// them (M4.5 build mode); `[]` for a track that has none.
    workshops: HashMap<(Track, Lang), Bytes>,
    lessons: HashMap<(MasterId, Lang), Bytes>,
    /// Every master's techniques per language, built at load time from the
    /// lessons, for the backpack.
    techniques: HashMap<Lang, Bytes>,
    assessment: Option<Assessment>,
    /// The questions a duel may draw from, their words counted once here
    /// (M6 Task 5); `None` without the assessment.
    duel_bank: Option<Bank>,
}

#[cfg(test)]
impl Catalog {
    /// Only what a boss fight reads: the rules and the questions, with no
    /// lesson, for the unit tests that run a fight without a database.
    pub(crate) fn of_bosses(outline: Outline, assessment: Assessment) -> Catalog {
        Catalog {
            version: 1,
            quiz_digest: None,
            outlines: HashMap::new(),
            rules: Some(outline),
            projects: BTreeMap::new(),
            incidents: HashMap::new(),
            workshops: HashMap::new(),
            lessons: HashMap::new(),
            techniques: HashMap::new(),
            assessment: Some(assessment),
            duel_bank: None,
        }
    }
}

impl Catalog {
    /// The id of the version in `content_versions`.
    pub fn version(&self) -> i64 {
        self.version
    }

    /// The SHA-256 of the questions, in hex, as in `content_versions`;
    /// `None` when the version has no quiz.
    pub fn quiz_digest(&self) -> Option<&str> {
        self.quiz_digest.as_deref()
    }

    /// `ok` with the assessment, `lessons-only` without it.
    pub fn state(&self) -> ContentState {
        if self.assessment.is_some() {
            ContentState::Ok
        } else {
            ContentState::LessonsOnly
        }
    }

    /// The outline of `lang`, as JSON.
    pub fn outline(&self, lang: Lang) -> Option<&Bytes> {
        self.outlines.get(&lang)
    }

    /// One master's lesson in `lang`, as JSON; `None` for a master that is
    /// not in this version.
    pub fn lesson(&self, master: &MasterId, lang: Lang) -> Option<&Bytes> {
        // Book ch. 8 (hash maps): `get` hashes the key and finds the entry
        // without scanning the other lessons. The key is a tuple of owned
        // values, so the lookup builds one; a master id is a short string.
        self.lessons.get(&(master.clone(), lang))
    }

    /// Every technique in `lang`, sorted by id, as a JSON array.
    pub fn techniques(&self, lang: Lang) -> Option<&Bytes> {
        self.techniques.get(&lang)
    }

    /// The workshop exercises of `track` in `lang`, as a JSON array, empty
    /// for a track without exercises.
    pub fn workshop(&self, track: Track, lang: Lang) -> Option<&Bytes> {
        self.workshops.get(&(track, lang))
    }

    /// The private half, if the version has it.
    pub fn assessment(&self) -> Option<&Assessment> {
        self.assessment.as_ref()
    }

    /// The questions for duels, if the version has the assessment.
    pub(crate) fn duel_bank(&self) -> Option<&Bank> {
        self.duel_bank.as_ref()
    }

    /// The outline the progress rules read (which islands are open, which
    /// masters are done); `None` if the version has no outline.
    pub fn rules_outline(&self) -> Option<&Outline> {
        self.rules.as_ref()
    }

    /// The project of `track`, if its content has a `project.toml`.
    pub fn project(&self, track: Track) -> Option<&TrackProject> {
        self.projects.get(&track)
    }

    /// The on-call incident `id` in `lang`, or in Portuguese when `lang`
    /// has none; `None` for an incident that is not in this version.
    pub fn incident(&self, id: &str, lang: Lang) -> Option<&IncidentStory> {
        let find = |lang| self.incidents.get(&lang)?.iter().find(|i| i.id == id);
        find(lang).or_else(|| find(Lang::Pt))
    }

    /// Every on-call incident of this version in `lang`, or in Portuguese
    /// when `lang` has none, in catalog order.
    pub fn incidents(&self, lang: Lang) -> &[IncidentStory] {
        self.incidents
            .get(&lang)
            .or_else(|| self.incidents.get(&Lang::Pt))
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// One master's lesson in `lang`, parsed, or in Portuguese when `lang`
    /// has none. A study session reads it once, when a chapter starts.
    pub fn lesson_view(&self, master: &MasterId, lang: Lang) -> Option<LessonView> {
        let bytes = self
            .lesson(master, lang)
            .or_else(|| self.lesson(master, Lang::Pt))?;
        // The JSON was parsed once at load time, so this cannot fail on a
        // catalog that loaded; `ok()` keeps a surprise from panicking.
        serde_json::from_slice(bytes).ok()
    }
}

/// The content tables of the database, read side.
pub struct ContentStore;

impl ContentStore {
    /// Loads the active version. `None` when nothing was imported yet, or
    /// when it cannot be read (the reason is logged, and the server starts
    /// with lessons off rather than not at all).
    // Book ch. 15 (smart pointers): the catalog comes back in an `Arc`, a
    // pointer that counts its owners. Every request that needs it clones
    // the pointer, never the views; the catalog is freed when the last
    // clone is dropped.
    pub async fn load_active(pool: &PgPool) -> Option<Arc<Catalog>> {
        match load(pool).await {
            Ok(Some(catalog)) => {
                tracing::info!(
                    version = catalog.version,
                    state = catalog.state().as_str(),
                    "content loaded"
                );
                Some(Arc::new(catalog))
            }
            Ok(None) => {
                tracing::info!("no content version imported: lessons are off");
                None
            }
            Err(error) => {
                tracing::error!("could not load the content: {error}; lessons are off");
                None
            }
        }
    }
}

/// Why the active version could not be read.
#[derive(Debug)]
enum LoadError {
    Db(sqlx::Error),
    /// A stored document does not match this server's types; names the
    /// row, never its content.
    Json {
        what: String,
        error: serde_json::Error,
    },
}

impl std::fmt::Display for LoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadError::Db(error) => write!(f, "database: {error}"),
            LoadError::Json { what, error } => {
                // serde_json's message names a line and column, not values.
                write!(f, "{what} does not match this server's types: {error}")
            }
        }
    }
}

impl From<sqlx::Error> for LoadError {
    fn from(error: sqlx::Error) -> LoadError {
        LoadError::Db(error)
    }
}

async fn load(pool: &PgPool) -> Result<Option<Catalog>, LoadError> {
    let active: Option<(i64, bool, Option<String>)> =
        sqlx::query_as("SELECT id, has_quiz, quiz_digest FROM content_versions WHERE active")
            .fetch_optional(pool)
            .await?;
    let Some((version, has_quiz, quiz_digest)) = active else {
        return Ok(None);
    };

    // JSONB comes back as text (`::text`), so sqlx needs no JSON feature.
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT lang, outline::text FROM content_outline WHERE version_id = $1")
            .bind(version)
            .fetch_all(pool)
            .await?;
    let outlines: HashMap<Lang, Bytes> = rows
        .into_iter()
        .filter_map(|(lang, json)| Some((lang_of(&lang)?, Bytes::from(json))))
        .collect();
    // The Portuguese document gives both the outline the rules read and
    // the project part (the import refuses a bundle whose languages carry
    // different ones, `import::check_projects_agree`); each document gives
    // the incidents and the workshop exercises in its own language. A
    // document stored before any of them existed reads as none.
    let mut rules = None;
    let mut projects = BTreeMap::new();
    let mut incidents = HashMap::new();
    let mut workshops = HashMap::new();
    for (&lang, json) in &outlines {
        let stored =
            serde_json::from_slice::<StoredOutline>(json).map_err(|error| LoadError::Json {
                what: format!("content_outline ({lang}) of version {version}"),
                error,
            })?;
        incidents.insert(lang, stored.project_incidents);
        for track in Track::ALL {
            // Book ch. 4 (slices): a track without exercises borrows an
            // empty slice, so both cases become the same JSON array.
            let exercises: &[ExerciseView] = stored.workshop.get(&track).map_or(&[], Vec::as_slice);
            let json = serde_json::to_vec(exercises).map_err(|error| LoadError::Json {
                what: format!("the workshop of {track} ({lang}) of version {version}"),
                error,
            })?;
            workshops.insert((track, lang), Bytes::from(json));
        }
        if lang == Lang::Pt {
            rules = Some(stored.outline);
            projects = stored.projects;
        }
    }

    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT master_id, lang, view::text FROM content_lessons WHERE version_id = $1",
    )
    .bind(version)
    .fetch_all(pool)
    .await?;
    let mut lessons = HashMap::new();
    let mut techniques: HashMap<Lang, BTreeMap<TechniqueId, TechniqueView>> = HashMap::new();
    for (master, lang, json) in rows {
        let (Ok(master), Some(lang)) = (MasterId::new(master), lang_of(&lang)) else {
            continue;
        };
        let view: LessonView = serde_json::from_str(&json).map_err(|error| LoadError::Json {
            what: format!("content_lessons `{master}` ({lang}) of version {version}"),
            error,
        })?;
        // A `BTreeMap` keyed by id keeps one entry per technique, sorted.
        let by_id = techniques.entry(lang).or_default();
        for technique in view.techniques {
            by_id.insert(technique.id.clone(), technique);
        }
        lessons.insert((master, lang), Bytes::from(json));
    }
    // Every language gets a list, empty if it has no lesson.
    for lang in Lang::ALL {
        techniques.entry(lang).or_default();
    }
    let techniques = techniques
        .into_iter()
        .map(|(lang, by_id)| {
            let list: Vec<&TechniqueView> = by_id.values().collect();
            Ok((lang, Bytes::from(serde_json::to_vec(&list)?)))
        })
        .collect::<Result<HashMap<_, _>, serde_json::Error>>()
        .map_err(|error| LoadError::Json {
            what: format!("the techniques of version {version}"),
            error,
        })?;

    let assessment = if has_quiz {
        Some(load_assessment(pool, version).await?)
    } else {
        None
    };
    let duel_bank = assessment.as_ref().map(Bank::new);
    Ok(Some(Catalog {
        duel_bank,
        version,
        quiz_digest,
        outlines,
        workshops,
        rules,
        projects,
        incidents,
        lessons,
        techniques,
        assessment,
    }))
}

async fn load_assessment(pool: &PgPool, version: i64) -> Result<Assessment, LoadError> {
    // Masters and bosses in id order, as the bundle has them. `COLLATE "C"`
    // compares bytes, as Rust's `String` does, whatever the database's
    // locale.
    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT kind, item_id, doc::text FROM content_assessment
         WHERE version_id = $1 ORDER BY kind, item_id COLLATE \"C\"",
    )
    .bind(version)
    .fetch_all(pool)
    .await?;
    let mut assessment = Assessment {
        masters: Vec::new(),
        bosses: Vec::new(),
    };
    for (kind, id, json) in rows {
        let what = || format!("content_assessment {kind} `{id}` of version {version}");
        if kind == "boss" {
            let boss: BossAssessment =
                serde_json::from_str(&json).map_err(|error| LoadError::Json {
                    what: what(),
                    error,
                })?;
            assessment.bosses.push(boss);
        } else {
            let master: MasterAssessment =
                serde_json::from_str(&json).map_err(|error| LoadError::Json {
                    what: what(),
                    error,
                })?;
            assessment.masters.push(master);
        }
    }
    Ok(assessment)
}

/// The `Lang` of a stored `pt` or `en`.
pub(crate) fn lang_of(code: &str) -> Option<Lang> {
    Lang::ALL.into_iter().find(|lang| lang.code() == code)
}
