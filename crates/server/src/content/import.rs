//! `lambdaria-server import`: builds the content bundle and writes it as a
//! new active version, in one transaction (ADR 029).
//!
//! The log carries the version id, counts and digests, never a text from
//! the quiz: deploy logs are public (ADR 015).

use std::fmt;
use std::path::Path;

use lambdaria_content::bundle::{self, Bundle, StoredOutline};
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::error::ContentError;
use lambdaria_shared::content::Lang;
use sqlx::{PgPool, Postgres, Transaction};

/// What an import did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportOutcome {
    /// A new version was written and is active now.
    Imported { version: i64 },
    /// The active version already has these digests; nothing was written.
    Unchanged { version: i64 },
}

impl ImportOutcome {
    /// The id of the active version after the import.
    pub fn version(self) -> i64 {
        match self {
            ImportOutcome::Imported { version } | ImportOutcome::Unchanged { version } => version,
        }
    }
}

/// Why an import failed. In every case the active version is unchanged.
#[derive(Debug)]
pub enum ImportError {
    /// The trees failed to load or to pass the checks; each error names a
    /// path, a line and an id (already logged one by one).
    Check(Vec<ContentError>),
    /// A view or an assessment item could not be turned into JSON.
    Encode(serde_json::Error),
    /// `lang`'s outline carries a project part other than the Portuguese
    /// one. The server reads the projects from the Portuguese outline only
    /// (`store::load`), so the two must match.
    ProjectsDiffer { lang: Lang },
    /// The transaction failed and was rolled back.
    Db(sqlx::Error),
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ImportError::Check(errors) => {
                write!(f, "the content failed its checks ({} errors)", errors.len())
            }
            ImportError::Encode(error) => write!(f, "could not encode the content: {error}"),
            ImportError::ProjectsDiffer { lang } => write!(
                f,
                "the project part of the {} outline differs from the {} one; nothing was imported",
                lang.code(),
                Lang::Pt.code()
            ),
            ImportError::Db(error) => write!(f, "database: {error}; nothing was imported"),
        }
    }
}

impl std::error::Error for ImportError {}

impl From<sqlx::Error> for ImportError {
    fn from(error: sqlx::Error) -> ImportError {
        ImportError::Db(error)
    }
}

impl From<serde_json::Error> for ImportError {
    fn from(error: serde_json::Error) -> ImportError {
        ImportError::Encode(error)
    }
}

/// Builds the bundle of `content` and `quiz` and imports it, logging the
/// outcome. The pool's migrations must have run.
///
/// A quiz master or boss that `content/` does not have yet (its quiz pull
/// request merged first) is skipped with a warning; every other check
/// error fails the import (ADR 029).
pub async fn run(
    pool: &PgPool,
    content: &Path,
    quiz: Option<&Path>,
    atlas_base: Option<&str>,
) -> Result<ImportOutcome, ImportError> {
    let bundle = match bundle::build(content, quiz, atlas_base, QuizOnly::Skip) {
        Ok(bundle) => bundle,
        Err(errors) => {
            // `ContentError`'s message names a path, a line and an id, never
            // a value from the files (ADR 015).
            for error in &errors {
                tracing::error!("{error}");
            }
            return Err(ImportError::Check(errors));
        }
    };
    // Each warning names the quiz path and the key, never a text.
    for warning in &bundle.skipped {
        tracing::warn!("{warning}");
    }
    let outcome = import(pool, &bundle).await?;
    let quiz_digest = bundle.quiz_digest.as_deref().unwrap_or("none");
    match outcome {
        ImportOutcome::Imported { version } => {
            tracing::info!(
                version,
                has_quiz = bundle.has_quiz(),
                content_digest = %bundle.content_digest,
                quiz_digest,
                "content imported"
            );
            for lang in Lang::ALL {
                let counts = bundle.counts(lang);
                tracing::info!(
                    version,
                    lang = lang.code(),
                    masters = counts.masters,
                    chapters = counts.chapters,
                    questions = counts.questions,
                    traps = counts.traps,
                    incidents = counts.incidents,
                    bosses = counts.bosses,
                    "content counts"
                );
            }
        }
        ImportOutcome::Unchanged { version } => tracing::info!(
            version,
            content_digest = %bundle.content_digest,
            quiz_digest,
            "content unchanged: the active version has these digests, no-op"
        ),
    }
    Ok(outcome)
}

/// Writes `bundle` as the new active version, unless the active version
/// has the same digests. Keeps that new version and the one that was
/// active before it; older ones are deleted with their rows.
// Book ch. 17 (async): every query below is awaited inside one
// transaction. If any of them fails, `?` returns early and the dropped
// `Transaction` rolls back, so the database never holds half a version and
// the active one does not change.
pub async fn import(pool: &PgPool, bundle: &Bundle) -> Result<ImportOutcome, ImportError> {
    let mut tx = pool.begin().await?;

    // `FOR UPDATE` locks the active row, so two imports at once do not
    // both decide to write.
    let previous: Option<(i64, String, Option<String>)> = sqlx::query_as(
        "SELECT id, content_digest, quiz_digest FROM content_versions
         WHERE active FOR UPDATE",
    )
    .fetch_optional(&mut *tx)
    .await?;
    if let Some((id, content_digest, quiz_digest)) = &previous
        && *content_digest == bundle.content_digest
        && *quiz_digest == bundle.quiz_digest
    {
        tx.commit().await?;
        return Ok(ImportOutcome::Unchanged { version: *id });
    }

    let (version,): (i64,) = sqlx::query_as(
        "INSERT INTO content_versions (content_digest, quiz_digest, has_quiz)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(&bundle.content_digest)
    .bind(&bundle.quiz_digest)
    .bind(bundle.has_quiz())
    .fetch_one(&mut *tx)
    .await?;

    write_rows(&mut tx, version, bundle).await?;

    // Unmark first: the unique index allows one active row at a time.
    sqlx::query("UPDATE content_versions SET active = false WHERE active")
        .execute(&mut *tx)
        .await?;
    sqlx::query("UPDATE content_versions SET active = true WHERE id = $1")
        .bind(version)
        .execute(&mut *tx)
        .await?;
    // Two versions stay: this one and the one active before it, for a
    // rollback. `ON DELETE CASCADE` takes their rows along.
    let previous_id = previous.map(|(id, _, _)| id);
    sqlx::query(
        "DELETE FROM content_versions
         WHERE id <> $1 AND ($2::BIGINT IS NULL OR id <> $2)",
    )
    .bind(version)
    .bind(previous_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(ImportOutcome::Imported { version })
}

/// Checks that every outline document carries the same project part as
/// the Portuguese one, which is the one the server reads.
// Book ch. 9 (own error type): a mismatch is a typed `ImportError`, so the
// import stops through `?` and its transaction rolls back.
pub fn check_projects_agree(outlines: &[(Lang, StoredOutline)]) -> Result<(), ImportError> {
    let Some((_, pt)) = outlines.iter().find(|(lang, _)| *lang == Lang::Pt) else {
        return Ok(());
    };
    match outlines
        .iter()
        .find(|(_, stored)| stored.projects != pt.projects)
    {
        Some((lang, _)) => Err(ImportError::ProjectsDiffer { lang: *lang }),
        None => Ok(()),
    }
}

/// Inserts the outlines, lessons and assessment of `version`. JSON goes in
/// as text and is cast to JSONB by PostgreSQL.
async fn write_rows(
    tx: &mut Transaction<'_, Postgres>,
    version: i64,
    bundle: &Bundle,
) -> Result<(), ImportError> {
    // The outline carries its version, so a client can tell which content
    // it has; ids start at 1 and stay far below `u32::MAX`.
    let outline_version = u32::try_from(version).unwrap_or(u32::MAX);
    // The outline document also carries the project part (empty, and then
    // left out, for a tree without project files). Every language's part
    // is checked against the Portuguese one first; a mismatch returns
    // through `?` and the transaction rolls back.
    let outlines: Vec<(Lang, StoredOutline)> = bundle
        .views
        .keys()
        .filter_map(|lang| Some((*lang, bundle.stored_outline(*lang)?)))
        .collect();
    check_projects_agree(&outlines)?;
    for (lang, mut stored) in outlines {
        let Some(views) = bundle.views.get(&lang) else {
            continue;
        };
        stored.outline.version = outline_version;
        sqlx::query(
            "INSERT INTO content_outline (version_id, lang, outline) VALUES ($1, $2, $3::jsonb)",
        )
        .bind(version)
        .bind(lang.code())
        .bind(serde_json::to_string(&stored)?)
        .execute(&mut **tx)
        .await?;

        for entry in &views.lessons {
            sqlx::query(
                "INSERT INTO content_lessons (version_id, master_id, lang, track, island, view)
                 VALUES ($1, $2, $3, $4, $5, $6::jsonb)",
            )
            .bind(version)
            .bind(entry.master.as_str())
            .bind(lang.code())
            .bind(entry.track.to_string())
            .bind(entry.island.to_string())
            .bind(serde_json::to_string(&entry.view)?)
            .execute(&mut **tx)
            .await?;
        }
    }

    let Some(assessment) = &bundle.assessment else {
        return Ok(());
    };
    let insert = "INSERT INTO content_assessment (version_id, kind, item_id, doc)
                  VALUES ($1, $2, $3, $4::jsonb)";
    for master in &assessment.masters {
        sqlx::query(insert)
            .bind(version)
            .bind("master")
            .bind(master.master.as_str())
            .bind(serde_json::to_string(master)?)
            .execute(&mut **tx)
            .await?;
    }
    for boss in &assessment.bosses {
        sqlx::query(insert)
            .bind(version)
            .bind("boss")
            .bind(&boss.id)
            .bind(serde_json::to_string(boss)?)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}
