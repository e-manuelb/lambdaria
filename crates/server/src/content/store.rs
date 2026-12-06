//! The read side of the content tables: the active version, loaded once at
//! startup into a [`Catalog`] that every request shares.

use std::collections::HashMap;
use std::sync::Arc;

use lambdaria_content::bundle::{Assessment, BossAssessment, MasterAssessment};
use lambdaria_shared::content::{Lang, MasterId};
use sqlx::PgPool;

use super::ContentState;

/// The active content version, in memory. The views are kept as JSON bytes,
/// ready to be sent over HTTP without a database query (Task 7); the
/// assessment is kept parsed, to judge answers. It is never served.
#[derive(Debug)]
pub struct Catalog {
    version: i64,
    outlines: HashMap<Lang, Vec<u8>>,
    lessons: HashMap<(MasterId, Lang), Vec<u8>>,
    assessment: Option<Assessment>,
}

impl Catalog {
    /// The id of the version in `content_versions`.
    pub fn version(&self) -> i64 {
        self.version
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
    pub fn outline(&self, lang: Lang) -> Option<&[u8]> {
        self.outlines.get(&lang).map(Vec::as_slice)
    }

    /// One master's lesson in `lang`, as JSON.
    pub fn lesson(&self, master: &MasterId, lang: Lang) -> Option<&[u8]> {
        // The key is a tuple of owned values, so the lookup builds one; a
        // master id is a short string.
        self.lessons.get(&(master.clone(), lang)).map(Vec::as_slice)
    }

    /// The private half, if the version has it.
    pub fn assessment(&self) -> Option<&Assessment> {
        self.assessment.as_ref()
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
    let active: Option<(i64, bool)> =
        sqlx::query_as("SELECT id, has_quiz FROM content_versions WHERE active")
            .fetch_optional(pool)
            .await?;
    let Some((version, has_quiz)) = active else {
        return Ok(None);
    };

    // JSONB comes back as text (`::text`), so sqlx needs no JSON feature.
    let rows: Vec<(String, String)> =
        sqlx::query_as("SELECT lang, outline::text FROM content_outline WHERE version_id = $1")
            .bind(version)
            .fetch_all(pool)
            .await?;
    let outlines = rows
        .into_iter()
        .filter_map(|(lang, json)| Some((lang_of(&lang)?, json.into_bytes())))
        .collect();

    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT master_id, lang, view::text FROM content_lessons WHERE version_id = $1",
    )
    .bind(version)
    .fetch_all(pool)
    .await?;
    let mut lessons = HashMap::new();
    for (master, lang, json) in rows {
        let (Ok(master), Some(lang)) = (MasterId::new(master), lang_of(&lang)) else {
            continue;
        };
        lessons.insert((master, lang), json.into_bytes());
    }

    let assessment = if has_quiz {
        Some(load_assessment(pool, version).await?)
    } else {
        None
    };
    Ok(Some(Catalog {
        version,
        outlines,
        lessons,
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
