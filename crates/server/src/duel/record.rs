//! The stored duel rating (M6 Task 13, ADR 058).
//!
//! A duel's task never touches the database: when a queue duel ends it puts
//! the result on a channel, and one writer task saves it. Both accounts'
//! rows change in one transaction, or neither does.

use std::sync::OnceLock;
use std::time::Duration;

use lambdaria_shared::duel::Side;
use lambdaria_shared::duel::rating::{self, Outcome};
use sqlx::PgPool;
use sqlx::postgres::PgTransaction;
use tokio::sync::{mpsc, oneshot};

use crate::db;

/// The longest a shutdown waits for the results still to be saved.
const FLUSH_WAIT: Duration = Duration::from_secs(2);

/// A finished queue duel: the accounts of sides A and B, and who won.
#[derive(Debug, Clone, Copy)]
struct Finished {
    accounts: [i64; 2],
    outcome: Outcome,
}

/// What the writer is told.
#[derive(Debug)]
enum Job {
    Save(Finished),
    /// Answered once every job before this one is done.
    Flush(oneshot::Sender<()>),
}

/// The way to the writer, held by the task of a rated duel.
#[derive(Debug, Clone)]
pub(super) struct Results(mpsc::UnboundedSender<Job>);

impl Results {
    /// Never waits. `accounts` are those of sides A and B.
    pub(super) fn save(&self, accounts: [i64; 2], outcome: Outcome) {
        let job = Job::Save(Finished { accounts, outcome });
        // Fails only if the writer is gone, with the server.
        if self.0.send(job).is_err() {
            tracing::warn!(failed = 1, "duel rating counts");
        }
    }
}

/// The writer of one server, started by its first rated duel.
#[derive(Debug, Default)]
pub(super) struct Records {
    // Book ch. 17 (async): an unbounded channel never makes the sender
    // wait. It holds one small job per duel that ended.
    writer: OnceLock<mpsc::UnboundedSender<Job>>,
}

impl Records {
    pub(super) fn results(&self, pool: &PgPool) -> Results {
        let sender = self.writer.get_or_init(|| {
            let (sender, jobs) = mpsc::unbounded_channel();
            tokio::spawn(write_all(pool.clone(), jobs));
            sender
        });
        Results(sender.clone())
    }

    /// Waits, for a short while, until the results sent so far are saved.
    pub(super) async fn flush(&self) {
        let Some(writer) = self.writer.get() else {
            return;
        };
        let (done, saved) = oneshot::channel();
        if writer.send(Job::Flush(done)).is_err() {
            return;
        }
        if tokio::time::timeout(FLUSH_WAIT, saved).await.is_err() {
            tracing::warn!("duel ratings were still being saved at the shutdown");
        }
    }
}

// Book ch. 17 (async): the loop ends when every sender is dropped, which is
// when the server's state is.
async fn write_all(pool: PgPool, mut jobs: mpsc::UnboundedReceiver<Job>) {
    let (mut saved, mut skipped, mut failed) = (0_u64, 0_u64, 0_u64);
    while let Some(job) = jobs.recv().await {
        match job {
            Job::Save(finished) => {
                match save(&pool, finished).await {
                    Ok(true) => saved += 1,
                    Ok(false) => skipped += 1,
                    // Book ch. 9 (errors): the writer goes on; only this
                    // result is lost. Counts only in the log.
                    Err(_) => failed += 1,
                }
                tracing::info!(saved, skipped, failed, "duel rating counts");
            }
            Job::Flush(done) => {
                // Nobody left to hear it is fine.
                let _ = done.send(());
            }
        }
    }
}

/// Changes both rows in one transaction. `false` if one of the accounts no
/// longer exists: then nothing changes.
async fn save(pool: &PgPool, finished: Finished) -> Result<bool, sqlx::Error> {
    db::limited(pool, async |tx| write(tx, finished).await).await
}

// Book ch. 9 (`?`): the first error returns at once, and the transaction
// that `limited` opened is rolled back.
async fn write(tx: &mut PgTransaction<'_>, finished: Finished) -> Result<bool, sqlx::Error> {
    let Finished { accounts, outcome } = finished;
    let [a, b] = accounts;
    // Every lock is taken in the order of the account ids, so two saves
    // cannot wait for each other. The accounts come first, as everywhere:
    // a deletion waits for this, or this finds the account gone.
    let found: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM accounts WHERE id IN ($1, $2) ORDER BY id FOR KEY SHARE",
    )
    .bind(a)
    .bind(b)
    .fetch_all(&mut **tx)
    .await?;
    if found.len() != 2 {
        return Ok(false);
    }
    // A first row is made before it is locked: there is nothing to lock in
    // a row that does not exist.
    for account in [a.min(b), a.max(b)] {
        sqlx::query(
            "INSERT INTO duel_ratings (account_id, rating) VALUES ($1, $2)
             ON CONFLICT (account_id) DO NOTHING",
        )
        .bind(account)
        .bind(stored(rating::START))
        .execute(&mut **tx)
        .await?;
    }
    // `FOR UPDATE`: another save of one of these waits here, and then reads
    // the new rating, so no update is lost.
    let rows: Vec<(i64, i32)> = sqlx::query_as(
        "SELECT account_id, rating FROM duel_ratings
         WHERE account_id IN ($1, $2) ORDER BY account_id FOR UPDATE",
    )
    .bind(a)
    .bind(b)
    .fetch_all(&mut **tx)
    .await?;
    // Book ch. 13 (closures): finds an account's rating among the rows.
    let before = |account: i64| {
        rows.iter()
            .find(|row| row.0 == account)
            .map_or(rating::START, |row| read(row.1))
    };
    let after = rating::after(before(a), before(b), outcome);
    let mut changes = [(a, after.0, Side::A), (b, after.1, Side::B)];
    changes.sort_unstable_by_key(|change| change.0);
    for (account, rating, side) in changes {
        let (won, drawn, lost) = match outcome {
            Outcome::Won(winner) if winner == side => (1, 0, 0),
            Outcome::Won(_) => (0, 0, 1),
            Outcome::Draw => (0, 1, 0),
        };
        sqlx::query(
            "UPDATE duel_ratings
             SET rating = $2, won = won + $3, drawn = drawn + $4, lost = lost + $5
             WHERE account_id = $1",
        )
        .bind(account)
        .bind(stored(rating))
        .bind(won)
        .bind(drawn)
        .bind(lost)
        .execute(&mut **tx)
        .await?;
    }
    Ok(true)
}

/// A rating as the column holds it.
fn stored(rating: u32) -> i32 {
    i32::try_from(rating).unwrap_or(i32::MAX)
}

/// A rating as the rules take it.
fn read(rating: i32) -> u32 {
    u32::try_from(rating).unwrap_or(rating::FLOOR)
}

/// The rating of the account: the first one if it has no row yet.
pub(crate) async fn rating_of(pool: &PgPool, account: i64) -> Result<u32, sqlx::Error> {
    let stored: Option<i32> = db::limited(pool, async |tx| {
        sqlx::query_scalar("SELECT rating FROM duel_ratings WHERE account_id = $1")
            .bind(account)
            .fetch_optional(&mut **tx)
            .await
    })
    .await?;
    Ok(stored.map_or(rating::START, read))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duel::{Command, Duels};

    /// Stands in for the writer: it takes the jobs and never does them.
    fn stalled_writer(records: &Records) -> mpsc::UnboundedReceiver<Job> {
        let (sender, jobs) = mpsc::unbounded_channel();
        records.writer.set(sender).unwrap();
        jobs
    }

    // Book ch. 17 (async): with a paused clock Tokio jumps to the next timer
    // when every task waits, so no real time passes.
    #[tokio::test(start_paused = true)]
    async fn a_flush_gives_up_on_a_writer_that_does_not_answer() {
        let records = Records::default();
        // Kept, so the flush is sent and waits for its answer.
        let _jobs = stalled_writer(&records);

        tokio::time::timeout(Duration::from_secs(3), records.flush())
            .await
            .expect("the flush ends after its two seconds");
    }

    #[tokio::test(start_paused = true)]
    async fn a_shutdown_that_cancels_a_duel_still_flushes_the_results() {
        let duels = Duels::default();
        let mut jobs = stalled_writer(&duels.records);
        let (entry, mut inbox) = duels.open([1, 2]).unwrap();
        let duel = tokio::spawn(async move {
            let _entry = entry;
            matches!(inbox.recv().await, Some(Command::Cancel))
        });

        duels.shut_down().await;

        assert!(duel.await.unwrap(), "the duel was cancelled");
        assert!(matches!(jobs.try_recv(), Ok(Job::Flush(_))));
    }

    async fn account(pool: &PgPool) -> i64 {
        sqlx::query_scalar("INSERT INTO accounts DEFAULT VALUES RETURNING id")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    /// `(rating, won, drawn, lost)`.
    async fn row(pool: &PgPool, account: i64) -> (i32, i32, i32, i32) {
        sqlx::query_as("SELECT rating, won, drawn, lost FROM duel_ratings WHERE account_id = $1")
            .bind(account)
            .fetch_one(pool)
            .await
            .unwrap()
    }

    fn won_by_a(accounts: [i64; 2]) -> Finished {
        Finished {
            accounts,
            outcome: Outcome::Won(Side::A),
        }
    }

    #[sqlx::test]
    async fn the_writer_goes_on_after_a_save_that_fails(pool: PgPool) {
        let refused = [account(&pool).await, account(&pool).await];
        let normal = [account(&pool).await, account(&pool).await];
        sqlx::query(
            "CREATE FUNCTION refuse_change() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN RAISE EXCEPTION 'refused'; END $$",
        )
        .execute(&pool)
        .await
        .unwrap();
        let trigger = format!(
            "CREATE TRIGGER refuse BEFORE UPDATE ON duel_ratings FOR EACH ROW
             WHEN (OLD.account_id = {}) EXECUTE FUNCTION refuse_change()",
            refused[0]
        );
        sqlx::query(sqlx::AssertSqlSafe(trigger))
            .execute(&pool)
            .await
            .unwrap();

        let records = Records::default();
        let results = records.results(&pool);
        results.save(refused, Outcome::Won(Side::A));
        results.save(normal, Outcome::Won(Side::A));
        records.flush().await;

        assert_eq!(row(&pool, normal[0]).await, (1216, 1, 0, 0));
        assert_eq!(row(&pool, normal[1]).await, (1184, 0, 0, 1));
        let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM duel_ratings")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(rows, 2, "nothing of the refused save is stored");
    }

    #[sqlx::test]
    async fn a_save_waits_for_a_change_under_way_and_builds_on_it(pool: PgPool) {
        let accounts = [account(&pool).await, account(&pool).await];
        save(&pool, won_by_a(accounts)).await.unwrap();

        // Someone else has the first account's row, and has not changed it
        // yet: a save that reads without locking would read the old rating.
        let mut held = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM duel_ratings WHERE account_id = $1 FOR UPDATE")
            .bind(accounts[0])
            .execute(&mut *held)
            .await
            .unwrap();
        let (server, finished) = (pool.clone(), won_by_a(accounts));
        let saving = tokio::spawn(async move { save(&server, finished).await });
        let blocked = async {
            loop {
                let waits: i64 = sqlx::query_scalar(
                    "SELECT count(*) FROM pg_stat_activity
                     WHERE datname = current_database() AND wait_event_type = 'Lock'",
                )
                .fetch_one(&pool)
                .await
                .unwrap();
                if waits > 0 {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(20), blocked)
            .await
            .expect("the save waits for the row");
        sqlx::query("UPDATE duel_ratings SET rating = 1300 WHERE account_id = $1")
            .bind(accounts[0])
            .execute(&mut *held)
            .await
            .unwrap();
        held.commit().await.unwrap();
        assert!(saving.await.unwrap().unwrap());

        let (winner, loser) = rating::after(1300, 1184, Outcome::Won(Side::A));
        assert_eq!(row(&pool, accounts[0]).await, (stored(winner), 2, 0, 0));
        assert_eq!(row(&pool, accounts[1]).await, (stored(loser), 0, 0, 2));
    }

    #[sqlx::test]
    async fn first_rows_saved_at_the_same_moment_both_count(pool: PgPool) {
        for _ in 0..5 {
            let [x, y] = [account(&pool).await, account(&pool).await];
            // Opposite side orders, the usual way into a deadlock.
            let (one, two) =
                tokio::join!(save(&pool, won_by_a([x, y])), save(&pool, won_by_a([y, x])));
            assert!(one.unwrap() && two.unwrap());
            for account in [x, y] {
                let (_, won, drawn, lost) = row(&pool, account).await;
                assert_eq!((won, drawn, lost), (1, 0, 1));
            }
        }
    }
}
