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
use sqlx::{PgConnection, PgPool};

use crate::db;

/// The stored progress of `account`; empty for an account with none.
///
/// An id that is no longer valid is skipped: the rules would ignore it
/// anyway, and it must not stop the rest from loading. It has the time limit
/// of [`db::limited`].
pub async fn load(pool: &PgPool, account: i64) -> Result<Progress, sqlx::Error> {
    db::limited(pool, async |tx| load_on(tx, account).await).await
}

/// [`load`] on a connection the caller has.
async fn load_on(conn: &mut PgConnection, account: i64) -> Result<Progress, sqlx::Error> {
    let chapters: Vec<(String, i16, bool)> = sqlx::query_as(
        "SELECT master_id, required_done, extra_done_at IS NOT NULL
         FROM progress_chapters WHERE account_id = $1",
    )
    .bind(account)
    .fetch_all(&mut *conn)
    .await?;
    let bosses: Vec<(String,)> =
        sqlx::query_as("SELECT boss_id FROM boss_victories WHERE account_id = $1")
            .bind(account)
            .fetch_all(conn)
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

/// When a master is finished, what its first review needs: the server's
/// clock `now` (UTC seconds) and the length of a ladder `day`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FirstReview {
    pub now: u64,
    pub day: Duration,
}

/// Saves `done` for one master of `account`. `first_review` is `Some` when
/// the master is now done (every required chapter, judged by the caller
/// with `lambdaria_shared::progress::master_done`): the master is recorded
/// as finished and its first review is scheduled in the same transaction,
/// so a finished master always has a review, or nothing is saved.
///
/// Only grows: the stored count becomes the larger of the two, and the
/// times of the extra chapter and of the whole master are set once, the
/// first time. A master that already has a review keeps it.
///
/// Like all that a connection's loop awaits here, it has the time limit of
/// [`db::limited`]: the loop does nothing else meanwhile.
pub async fn save_chapters(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    done: ChapterProgress,
    first_review: Option<FirstReview>,
) -> Result<(), sqlx::Error> {
    // Book ch. 9 (error handling): each `?` below ends the closure early with
    // the error. `limited` then rolls the whole transaction back, so the
    // chapter and its review are saved together or not at all.
    db::limited(pool, async |tx| {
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
        .bind(first_review.is_some())
        .execute(&mut **tx)
        .await?;
        if let Some(first) = first_review {
            schedule_first_review(tx, account, master, first).await?;
        }
        Ok(())
    })
    .await
}

/// Records that `account` beat `boss`; a second victory keeps the first
/// one's time. It has the time limit of [`db::limited`].
pub async fn save_victory(pool: &PgPool, account: i64, boss: &BossId) -> Result<(), sqlx::Error> {
    db::limited(pool, async |tx| {
        sqlx::query(
            "INSERT INTO boss_victories (account_id, boss_id) VALUES ($1, $2)
             ON CONFLICT (account_id, boss_id) DO NOTHING",
        )
        .bind(account)
        .bind(boss.as_str())
        .execute(&mut **tx)
        .await?;
        Ok(())
    })
    .await
}

/// The snapshot of `account` at `now` (UTC seconds), with review days of
/// `day`: its progress, the masters whose review is due and how many days
/// late each one is. It has the time limit of [`db::limited`].
pub async fn load_view(
    pool: &PgPool,
    account: i64,
    now: u64,
    day: Duration,
) -> Result<ProgressView, sqlx::Error> {
    let (due, progress) = db::limited(pool, async |tx| {
        let due = due_reviews(tx, account, now).await?;
        Ok::<_, sqlx::Error>((due, load_on(tx, account).await?))
    })
    .await?;
    Ok(ProgressView {
        progress,
        reviews_late: due
            .iter()
            .map(|(master, due_at)| {
                let late = review::days_late(*due_at, now, day.as_secs());
                (master.clone(), late)
            })
            .collect(),
        reviews_due: due.into_iter().map(|(master, _)| master).collect(),
    })
}

/// A time in UTC seconds as PostgreSQL's `BIGINT`, saturating far in the
/// future (`u64` seconds past `i64::MAX` never happen).
fn secs(time: u64) -> i64 {
    i64::try_from(time).unwrap_or(i64::MAX)
}

/// The due reviews of `account` at `now`: those flagged "needs review"
/// first, then the longest overdue, as in the Atlas. Each comes with its
/// due time in UTC seconds (0 if stored before 1970, which never happens).
async fn due_reviews(
    conn: &mut PgConnection,
    account: i64,
    now: u64,
) -> Result<Vec<(MasterId, u64)>, sqlx::Error> {
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT master_id, extract(epoch FROM due_at)::bigint FROM reviews
         WHERE account_id = $1 AND due_at <= to_timestamp($2)
         ORDER BY needs_review DESC, due_at, master_id",
    )
    .bind(account)
    .bind(secs(now))
    .fetch_all(conn)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(master, due_at)| {
            Some((
                MasterId::new(master).ok()?,
                u64::try_from(due_at).unwrap_or(0),
            ))
        })
        .collect())
}

/// Schedules the first review of `master` for `account`, [`review::LADDER_DAYS`]`[0]`
/// days of `first.day` after `first.now`. A master that already has a
/// review keeps it, so finishing a chapter again (or claiming it) never
/// moves a review.
async fn schedule_first_review(
    conn: &mut PgConnection,
    account: i64,
    master: &MasterId,
    first: FirstReview,
) -> Result<(), sqlx::Error> {
    let due = first
        .now
        .saturating_add(u64::from(review::first_due_in_days()) * first.day.as_secs());
    sqlx::query(
        "INSERT INTO reviews (account_id, master_id, step, due_at)
         VALUES ($1, $2, 0, to_timestamp($3))
         ON CONFLICT (account_id, master_id) DO NOTHING",
    )
    .bind(account)
    .bind(master.as_str())
    .bind(secs(due))
    .execute(conn)
    .await?;
    Ok(())
}

/// The ladder step of `master`'s review for `account` when it is due at
/// `now`; `None` when it is not due yet, or the master has no review. It has
/// the time limit of [`db::limited`].
pub async fn due_step(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    now: u64,
) -> Result<Option<u8>, sqlx::Error> {
    let row: Option<(i16,)> = db::limited(pool, async |tx| {
        sqlx::query_as(
            "SELECT step FROM reviews
             WHERE account_id = $1 AND master_id = $2 AND due_at <= to_timestamp($3)",
        )
        .bind(account)
        .bind(master.as_str())
        .bind(secs(now))
        .fetch_optional(&mut **tx)
        .await
    })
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
/// second changes nothing. Returns whether it was recorded. It has the time
/// limit of [`db::limited`].
pub async fn save_review(
    pool: &PgPool,
    account: i64,
    master: &MasterId,
    update: ReviewUpdate,
    now: u64,
    day: Duration,
) -> Result<bool, sqlx::Error> {
    let due = now.saturating_add(u64::from(update.due_in_days) * day.as_secs());
    let done = db::limited(pool, async |tx| {
        sqlx::query(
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
        .execute(&mut **tx)
        .await
    })
    .await?;
    Ok(done.rows_affected() == 1)
}
