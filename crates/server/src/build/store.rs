//! The build mode tables (migration 0016): the projects players linked and
//! the last CI result of each stage and incident.
//!
//! Every query is a runtime `sqlx::query`/`query_as` (ADR 022): no
//! compile-time macros, so building the server needs no database. Every
//! function that takes the pool has the time limit of [`db::limited`].
//! Times come back as text in the export's format (ADR 028), the same text
//! the routes send to the client.

use std::collections::BTreeSet;
use std::fmt;

use lambdaria_shared::content::Track;
use sqlx::{PgConnection, PgPool};

use crate::db;
use crate::privacy::TIME_FORMAT;

/// The status of a stage whose check run passed.
pub const STATUS_PASSED: &str = "passed";
/// The status of an incident the game offered, before its issue is seen.
pub const STATUS_OFFERED: &str = "offered";
/// The status of an incident whose issue exists and is not fixed yet.
pub const STATUS_OPEN: &str = "open";
/// The status of an incident the player fixed. It is final.
pub const STATUS_FIXED: &str = "fixed";

/// Why the store refused a write.
// Book ch. 9 (own error type): the routes tell "already linked" apart from
// a broken database without reading SQL error codes themselves.
#[derive(Debug)]
pub enum StoreError {
    /// The account already has a project for this track (spec §3.4).
    AlreadyLinked,
    /// The database failed.
    Database(sqlx::Error),
}

impl From<sqlx::Error> for StoreError {
    fn from(error: sqlx::Error) -> Self {
        StoreError::Database(error)
    }
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::AlreadyLinked => write!(f, "a project is already linked for this track"),
            StoreError::Database(error) => write!(f, "database error: {error}"),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Database(error) => Some(error),
            StoreError::AlreadyLinked => None,
        }
    }
}

/// A repository about to be linked, after the link checks passed.
// Book ch. 5 (structs): the route fills one from GitHub's answer and hands
// it over by reference; the store only reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProject {
    pub track: Track,
    /// GitHub's numeric id of the repository: it survives a rename.
    pub repo_id: i64,
    /// `owner/name`, as GitHub spells it.
    pub full_name: String,
    pub default_branch: String,
}

/// A linked project, as stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Project {
    pub id: i64,
    pub track: Track,
    pub repo_id: i64,
    pub full_name: String,
    pub default_branch: String,
    /// Whether the repository link shows on the profile (off by default).
    pub show_on_profile: bool,
    /// When it was linked, in the export's format (ADR 028).
    pub linked_at: String,
}

/// A `build_projects` row as the database returns it: the track is still
/// text.
#[derive(sqlx::FromRow)]
struct ProjectRow {
    id: i64,
    track: String,
    repo_id: i64,
    full_name: String,
    default_branch: String,
    show_on_profile: bool,
    linked_at: String,
}

impl ProjectRow {
    /// The project, or `None` if its track is one this server does not know
    /// (a track that left the content, as Swift did): such a row is kept
    /// but not shown.
    fn into_project(self) -> Option<Project> {
        // Book ch. 6 (`?` on `Option`): an unknown track ends the function
        // with `None`.
        let track = Track::from_id(&self.track)?;
        Some(Project {
            id: self.id,
            track,
            repo_id: self.repo_id,
            full_name: self.full_name,
            default_branch: self.default_branch,
            show_on_profile: self.show_on_profile,
            linked_at: self.linked_at,
        })
    }
}

/// What a result is about: a stage of the project, or an incident.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultKind {
    Stage,
    Incident,
}

impl ResultKind {
    /// The `kind` column's text.
    fn as_str(self) -> &'static str {
        match self {
            ResultKind::Stage => "stage",
            ResultKind::Incident => "incident",
        }
    }

    fn from_column(text: &str) -> Option<ResultKind> {
        match text {
            "stage" => Some(ResultKind::Stage),
            "incident" => Some(ResultKind::Incident),
            _ => None,
        }
    }
}

/// One result to save. `item` is the stage number (`"3"`) or the
/// incident id.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewResult {
    pub kind: ResultKind,
    pub item: String,
    /// Such as [`STATUS_PASSED`] or [`STATUS_FIXED`]; the routes decide the
    /// rest.
    pub status: String,
    pub commit_sha: Option<String>,
    pub issue_number: Option<i32>,
    /// Marks the incident as offered now. Once set, a later save keeps the
    /// first offer time.
    pub offered_at_now: bool,
}

/// One stored result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredResult {
    pub kind: ResultKind,
    pub item: String,
    pub status: String,
    pub commit_sha: Option<String>,
    pub issue_number: Option<i32>,
    pub offered_at: Option<String>,
    pub checked_at: String,
}

#[derive(sqlx::FromRow)]
struct ResultRow {
    kind: String,
    item: String,
    status: String,
    commit_sha: Option<String>,
    issue_number: Option<i32>,
    offered_at: Option<String>,
    checked_at: String,
}

/// What a project shows on its owner's public profile: the passed stages
/// and fixed incidents (the routes turn them into insignias), and the
/// repository only when its owner turned the link on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileProject {
    pub track: Track,
    /// `owner/name`, or `None` while the link is off.
    pub repo: Option<String>,
    pub stages_passed: BTreeSet<u8>,
    pub incidents_fixed: Vec<String>,
}

/// Links `project` to `account`. A second project for the same track is
/// refused with [`StoreError::AlreadyLinked`] and stores nothing.
// Book ch. 17 (async): each call awaits the database; the request's task
// waits, not a thread.
pub async fn link(
    pool: &PgPool,
    account: i64,
    project: &NewProject,
) -> Result<Project, StoreError> {
    // `$1` is the time format in every query that returns a `ProjectRow`.
    let inserted = db::limited(pool, async |tx| {
        sqlx::query_as::<_, ProjectRow>(
            "INSERT INTO build_projects (account_id, track, repo_id, full_name, default_branch)
         VALUES ($2, $3, $4, $5, $6)
         RETURNING id, track, repo_id, full_name, default_branch, show_on_profile,
                   to_char(linked_at AT TIME ZONE 'UTC', $1) AS linked_at",
        )
        .bind(TIME_FORMAT)
        .bind(account)
        .bind(project.track.id())
        .bind(project.repo_id)
        .bind(&project.full_name)
        .bind(&project.default_branch)
        .fetch_one(&mut **tx)
        .await
    })
    .await;
    // Book ch. 6 (match guards): only a unique violation on
    // `(account_id, track)` means "already linked"; any other error stays a
    // database error.
    let row = match inserted {
        Ok(row) => row,
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => {
            return Err(StoreError::AlreadyLinked);
        }
        Err(error) => return Err(error.into()),
    };
    // The track came from a `Track`, so it reads back.
    row.into_project()
        .ok_or(StoreError::Database(sqlx::Error::RowNotFound))
}

/// Unlinks `account`'s project for `track`; its results go with it (the
/// foreign key cascades). Returns whether there was one.
pub async fn unlink(pool: &PgPool, account: i64, track: Track) -> Result<bool, sqlx::Error> {
    let deleted = db::limited(pool, async |tx| {
        sqlx::query("DELETE FROM build_projects WHERE account_id = $1 AND track = $2")
            .bind(account)
            .bind(track.id())
            .execute(&mut **tx)
            .await
    })
    .await?;
    Ok(deleted.rows_affected() == 1)
}

/// `account`'s project for `track`, if it linked one.
pub async fn project(
    pool: &PgPool,
    account: i64,
    track: Track,
) -> Result<Option<Project>, sqlx::Error> {
    // Book ch. 9 (`?`): a database error returns early; otherwise the
    // optional row becomes an optional project.
    let row = db::limited(pool, async |tx| {
        sqlx::query_as::<_, ProjectRow>(
            "SELECT id, track, repo_id, full_name, default_branch, show_on_profile,
                    to_char(linked_at AT TIME ZONE 'UTC', $1) AS linked_at
         FROM build_projects WHERE account_id = $2 AND track = $3",
        )
        .bind(TIME_FORMAT)
        .bind(account)
        .bind(track.id())
        .fetch_optional(&mut **tx)
        .await
    })
    .await?;
    Ok(row.and_then(ProjectRow::into_project))
}

/// Every project `account` linked, by track.
pub async fn projects_of(pool: &PgPool, account: i64) -> Result<Vec<Project>, sqlx::Error> {
    db::limited(pool, async |tx| projects_on(tx, account).await).await
}

/// [`projects_of`] on a connection the caller has.
async fn projects_on(conn: &mut PgConnection, account: i64) -> Result<Vec<Project>, sqlx::Error> {
    let rows = sqlx::query_as::<_, ProjectRow>(
        "SELECT id, track, repo_id, full_name, default_branch, show_on_profile,
                    to_char(linked_at AT TIME ZONE 'UTC', $1) AS linked_at
         FROM build_projects WHERE account_id = $2 ORDER BY track",
    )
    .bind(TIME_FORMAT)
    .bind(account)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(ProjectRow::into_project)
        .collect())
}

/// Turns the repository link on the profile on or off. Returns whether
/// `account` has a project for `track`.
pub async fn set_visibility(
    pool: &PgPool,
    account: i64,
    track: Track,
    show: bool,
) -> Result<bool, sqlx::Error> {
    let updated = db::limited(pool, async |tx| {
        sqlx::query(
            "UPDATE build_projects SET show_on_profile = $3 WHERE account_id = $1 AND track = $2",
        )
        .bind(account)
        .bind(track.id())
        .bind(show)
        .execute(&mut **tx)
        .await
    })
    .await?;
    Ok(updated.rows_affected() == 1)
}

/// Saves `results` for `project`: one row per kind and item, so a newer
/// result replaces the older one. All of them or none are saved. A fixed
/// incident stays fixed: a check that started before the fix was saved and
/// ends after it changes nothing.
pub async fn save_results(
    pool: &PgPool,
    project: i64,
    results: &[NewResult],
) -> Result<(), sqlx::Error> {
    // Book ch. 9 (`?` in a closure): if one write fails, `?` ends the closure
    // with its error, and `limited` rolls the others back.
    db::limited(pool, async |tx| {
        for result in results {
            sqlx::query(
                "INSERT INTO build_results
                 (project_id, kind, item, status, commit_sha, issue_number, offered_at)
             VALUES ($1, $2, $3, $4, $5, $6, CASE WHEN $7 THEN now() END)
             ON CONFLICT (project_id, kind, item) DO UPDATE SET
                 status = excluded.status,
                 commit_sha = excluded.commit_sha,
                 issue_number = excluded.issue_number,
                 offered_at = COALESCE(build_results.offered_at, excluded.offered_at),
                 checked_at = now()
             WHERE build_results.kind <> 'incident' OR build_results.status <> $8",
            )
            .bind(project)
            .bind(result.kind.as_str())
            .bind(&result.item)
            .bind(&result.status)
            .bind(&result.commit_sha)
            .bind(result.issue_number)
            .bind(result.offered_at_now)
            .bind(STATUS_FIXED)
            .execute(&mut **tx)
            .await?;
        }
        Ok(())
    })
    .await
}

/// Records incident `id` as offered now. A row that is already there, in
/// any state, is left exactly as it is.
pub async fn offer_incident(pool: &PgPool, project: i64, id: &str) -> Result<(), sqlx::Error> {
    db::limited(pool, async |tx| {
        sqlx::query(
            "INSERT INTO build_results (project_id, kind, item, status, offered_at)
         VALUES ($1, $2, $3, $4, now())
         ON CONFLICT (project_id, kind, item) DO NOTHING",
        )
        .bind(project)
        .bind(ResultKind::Incident.as_str())
        .bind(id)
        .bind(STATUS_OFFERED)
        .execute(&mut **tx)
        .await?;
        Ok(())
    })
    .await
}

/// Every stored result of `project`, by kind and item.
pub async fn results(pool: &PgPool, project: i64) -> Result<Vec<StoredResult>, sqlx::Error> {
    db::limited(pool, async |tx| results_on(tx, project).await).await
}

/// [`results`] on a connection the caller has.
async fn results_on(
    conn: &mut PgConnection,
    project: i64,
) -> Result<Vec<StoredResult>, sqlx::Error> {
    let rows = sqlx::query_as::<_, ResultRow>(
        "SELECT kind, item, status, commit_sha, issue_number,
                to_char(offered_at AT TIME ZONE 'UTC', $2) AS offered_at,
                to_char(checked_at AT TIME ZONE 'UTC', $2) AS checked_at
         FROM build_results WHERE project_id = $1 ORDER BY kind, item",
    )
    .bind(project)
    .bind(TIME_FORMAT)
    .fetch_all(conn)
    .await?;
    // Book ch. 13 (iterators): `filter_map` skips a row whose kind this
    // server does not know; the table's CHECK allows only the two, so
    // none is skipped today.
    Ok(rows
        .into_iter()
        .filter_map(|row| {
            Some(StoredResult {
                kind: ResultKind::from_column(&row.kind)?,
                item: row.item,
                status: row.status,
                commit_sha: row.commit_sha,
                issue_number: row.issue_number,
                offered_at: row.offered_at,
                checked_at: row.checked_at,
            })
        })
        .collect())
}

/// What `account`'s projects show on its public profile, by track.
pub async fn public_profile(
    pool: &PgPool,
    account: i64,
) -> Result<Vec<ProfileProject>, sqlx::Error> {
    db::limited(pool, async |tx| {
        let mut profile = Vec::new();
        for project in projects_on(tx, account).await? {
            let mut stages_passed = BTreeSet::new();
            let mut incidents_fixed = Vec::new();
            for result in results_on(tx, project.id).await? {
                match result.kind {
                    ResultKind::Stage if result.status == STATUS_PASSED => {
                        // A stage item that is not a number is not a stage.
                        if let Ok(n) = result.item.parse::<u8>() {
                            stages_passed.insert(n);
                        }
                    }
                    ResultKind::Incident if result.status == STATUS_FIXED => {
                        incidents_fixed.push(result.item);
                    }
                    _ => {}
                }
            }
            profile.push(ProfileProject {
                track: project.track,
                // `bool::then_some` gives `Some(name)` only when the link is on.
                repo: project.show_on_profile.then_some(project.full_name),
                stages_passed,
                incidents_fixed,
            });
        }
        Ok(profile)
    })
    .await
}
