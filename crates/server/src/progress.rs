//! Loading and saving an account's progress (M3 Task 9, ADR 031):
//! `progress_chapters` and `boss_victories` (migration 0011), and the
//! spaced reviews of its finished masters, `reviews` (migration 0013,
//! M3 Task 12).
//!
//! The rules that read it (`master_done`, `open_islands`, ...) are pure and
//! live in `lambdaria_shared::progress`. This module only stores it, and
//! makes sure the stored progress only grows: a save never lowers a count
//! nor forgets a victory, whatever it is given.

use std::time::Duration;

use lambdaria_shared::content::{BossId, MasterId};
use lambdaria_shared::progress::{ChapterProgress, Progress, ProgressView};
use lambdaria_shared::review;
use sqlx::PgPool;

/// The stored progress of `account`; empty for an account with none.
///
/// An id that is no longer valid is skipped: the rules would ignore it
/// anyway, and it must not stop the rest from loading.
pub async fn load(pool: &PgPool, account: i64) -> Result<Progress, sqlx::Error> {
    let chapters: Vec<(String, i16, bool)> = sqlx::query_as(
        "SELECT master_id, required_done, extra_done_at IS NOT NULL
         FROM progress_chapters WHERE account_id = $1",
    )
    .bind(account)
    .fetch_all(pool)
    .await?;
    let bosses: Vec<(String,)> =
        sqlx::query_as("SELECT boss_id FROM boss_victories WHERE account_id = $1")
            .bind(account)
            .fetch_all(pool)
            .await?;
    // Book ch. 13 (iterator chains): `filter_map` turns each row into an
    // entry and drops the rows whose id does not parse; `collect` builds
    // the map and the set straight from the iterator.
    Ok(Progress {
        chapters: chapters
            .into_iter()
            .filter_map(|(master, required_done, extra_done)| {
                let master = MasterId::new(master).ok()?;
                let required_done = u8::try_from(required_done).ok()?;
                Some((
                    master,
                    ChapterProgress {
                        required_done,
                        extra_done,
                    },
                ))
            })
            .collect(),
        bosses: bosses
            .into_iter()
            .filter_map(|(boss,)| BossId::new(boss).ok())
            .collect(),
    })
}

/// Saves `done` for one master of `account`, and whether the master is now
/// done (every required chapter, judged by the caller with
/// `lambdaria_shared::progress::master_done`).
///
/// Only grows: the stored count becomes the larger of the two, and the
/// times of the extra chapter and of the whole master are set once, the
/// first time.
pub async fn save_chapters(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    done: ChapterProgress,
    master_done: bool,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO progress_chapters
             (account_id, master_id, required_done, extra_done_at, master_done_at)
         VALUES ($1, $2, $3,
                 CASE WHEN $4 THEN now() END,
                 CASE WHEN $5 THEN now() END)
         ON CONFLICT (account_id, master_id) DO UPDATE SET
             required_done  = GREATEST(progress_chapters.required_done, EXCLUDED.required_done),
             extra_done_at  = COALESCE(progress_chapters.extra_done_at, EXCLUDED.extra_done_at),
             master_done_at = COALESCE(progress_chapters.master_done_at, EXCLUDED.master_done_at),
             updated_at     = now()",
    )
    .bind(account)
    .bind(master.as_str())
    .bind(i16::from(done.required_done))
    .bind(done.extra_done)
    .bind(master_done)
    .execute(pool)
    .await?;
    Ok(())
}

/// Records that `account` beat `boss`; a second victory keeps the first
/// one's time.
pub async fn save_victory(pool: &PgPool, account: i64, boss: &BossId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO boss_victories (account_id, boss_id) VALUES ($1, $2)
         ON CONFLICT (account_id, boss_id) DO NOTHING",
    )
    .bind(account)
    .bind(boss.as_str())
    .execute(pool)
    .await?;
    Ok(())
}

/// The snapshot of `account` at `now` (UTC seconds): its progress and the
/// masters whose review is due.
pub async fn load_view(pool: &PgPool, account: i64, now: u64) -> Result<ProgressView, sqlx::Error> {
    Ok(ProgressView {
        progress: load(pool, account).await?,
        reviews_due: reviews_due(pool, account, now).await?,
    })
}

/// A time in UTC seconds as PostgreSQL's `BIGINT`, saturating far in the
/// future (`u64` seconds past `i64::MAX` never happen).
fn secs(time: u64) -> i64 {
    i64::try_from(time).unwrap_or(i64::MAX)
}

/// The masters of `account` whose review is due at `now`: those flagged
/// "needs review" first, then the longest overdue, as in the Atlas.
pub async fn reviews_due(
    pool: &PgPool,
    account: i64,
    now: u64,
) -> Result<Vec<MasterId>, sqlx::Error> {
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT master_id FROM reviews
         WHERE account_id = $1 AND due_at <= to_timestamp($2)
         ORDER BY needs_review DESC, due_at, master_id",
    )
    .bind(account)
    .bind(secs(now))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(master,)| MasterId::new(master).ok())
        .collect())
}

/// Schedules the first review of `master` for `account`, [`review::LADDER_DAYS`]`[0]`
/// days of `day` after `now`. Called when the master is finished; a
/// master that already has a review keeps it, so finishing a chapter
/// again (or claiming it) never moves a review.
pub async fn schedule_first_review(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    now: u64,
    day: Duration,
) -> Result<(), sqlx::Error> {
    let due = now.saturating_add(u64::from(review::first_due_in_days()) * day.as_secs());
    sqlx::query(
        "INSERT INTO reviews (account_id, master_id, step, due_at)
         VALUES ($1, $2, 0, to_timestamp($3))
         ON CONFLICT (account_id, master_id) DO NOTHING",
    )
    .bind(account)
    .bind(master.as_str())
    .bind(secs(due))
    .execute(pool)
    .await?;
    Ok(())
}

/// The ladder step of `master`'s review for `account` when it is due at
/// `now`; `None` when it is not due yet, or the master has no review.
pub async fn due_step(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    now: u64,
) -> Result<Option<u8>, sqlx::Error> {
    let row: Option<(i16,)> = sqlx::query_as(
        "SELECT step FROM reviews
         WHERE account_id = $1 AND master_id = $2 AND due_at <= to_timestamp($3)",
    )
    .bind(account)
    .bind(master.as_str())
    .bind(secs(now))
    .fetch_optional(pool)
    .await?;
    // A stored step that does not fit a `u8` cannot happen (the column's
    // CHECK keeps it in 0..=3); read it as the top step.
    Ok(row.map(|(step,)| u8::try_from(step).unwrap_or(review::TOP_STEP)))
}

/// What a finished review changes: the new step, the days until the next
/// one, and the "needs review" flag (see `review::after`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReviewUpdate {
    pub step: u8,
    pub due_in_days: u32,
    pub needs_review: bool,
}

/// Records a review of `master` that `account` finished at `now`, with a
/// ladder day of `day`. Only a review that is still due is changed:
/// when two tabs finish the same review, the first one counts and the
/// second changes nothing. Returns whether it was recorded.
pub async fn save_review(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    update: ReviewUpdate,
    now: u64,
    day: Duration,
) -> Result<bool, sqlx::Error> {
    let due = now.saturating_add(u64::from(update.due_in_days) * day.as_secs());
    let done = sqlx::query(
        "UPDATE reviews SET step = $3, due_at = to_timestamp($4), needs_review = $5,
                            last_at = to_timestamp($6)
         WHERE account_id = $1 AND master_id = $2 AND due_at <= to_timestamp($6)",
    )
    .bind(account)
    .bind(master.as_str())
    .bind(i16::from(update.step))
    .bind(secs(due))
    .bind(update.needs_review)
    .bind(secs(now))
    .execute(pool)
    .await?;
    Ok(done.rows_affected() == 1)
}
