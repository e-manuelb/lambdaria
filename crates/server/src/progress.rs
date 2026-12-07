//! Loading and saving an account's progress (M3 Task 9, ADR 031):
//! `progress_chapters` and `boss_victories` (migration 0011).
//!
//! The rules that read it (`master_done`, `open_islands`, ...) are pure and
//! live in `lambdaria_shared::progress`. This module only stores it, and
//! makes sure the stored progress only grows: a save never lowers a count
//! nor forgets a victory, whatever it is given.

use lambdaria_shared::content::{BossId, MasterId};
use lambdaria_shared::progress::{ChapterProgress, Progress};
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
