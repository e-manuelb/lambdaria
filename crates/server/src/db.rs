//! The PostgreSQL connection pool and the schema migrations (ADR 022).
//!
//! Queries are written as runtime strings (`sqlx::query_as`), not with the
//! compile-time checked `query!` macros, so building the server never needs
//! a database or saved query data.

use std::fmt;
use std::time::Duration;

use lambdaria_shared::report::REPORT_ANSWER_SECS;
use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgPool, PgPoolOptions, PgTransaction};
use sqlx::{AssertSqlSafe, Connection};

/// Most connections the pool keeps open. PostgreSQL's default limit is 100;
/// one server with a few rooms needs far fewer.
const MAX_CONNECTIONS: u32 = 10;

/// How long a caller waits for a free connection (or for a new one to
/// open) before getting an error, so a database that is down fails a
/// request quickly instead of hanging it.
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

/// How long the work of one [`limited_to`] may take.
pub(crate) struct Limits {
    /// How long PostgreSQL lets one statement run, waits for a lock included.
    /// Not the commit: PostgreSQL stops this clock before it. It ends the
    /// statement itself, so nothing of it stays behind there and its
    /// connection is good for the next user.
    pub statement: Duration,
    /// The longest wait for the database once there is a connection. It ends
    /// a network that went silent, where PostgreSQL's own "too long" never
    /// arrives, a commit that hangs, and a long row of statements that each
    /// stay under their limit. So it is clearly longer than `statement`.
    pub transaction: Duration,
}

/// The limits of [`limited`]. The export and the deletion of an account have
/// longer ones of their own (`privacy.rs`).
const SHORT: Limits = Limits {
    statement: Duration::from_secs(2),
    transaction: Duration::from_secs(6),
};

// What the shared crate tells the client about a report, which is stored
// through `limited`. Book ch. 3 (constants): the value of a `const` is worked
// out while compiling, so an `assert!` in one that does not hold is a build
// error, not a failure at run time.
const _: () = assert!(
    ACQUIRE_TIMEOUT.as_millis() + SHORT.transaction.as_millis()
        == REPORT_ANSWER_SECS as u128 * 1_000,
    "REPORT_ANSWER_SECS must follow the limits above"
);

/// Why the database could not be used at startup.
// Book ch. 9 (errors): our own error type names what went wrong in this
// module's terms and keeps the library error as its `source`.
#[derive(Debug)]
pub enum DbError {
    /// No connection could be opened (wrong address, credentials or name,
    /// or the database is down).
    Connect(sqlx::Error),
    /// A migration failed, or the database has a migration this binary
    /// knows with a different checksum.
    Migrate(MigrateError),
}

impl fmt::Display for DbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // The URL is never printed: it holds the password. sqlx's own
        // messages name the failure, not the URL.
        match self {
            DbError::Connect(error) => write!(f, "could not connect to the database: {error}"),
            DbError::Migrate(error) => write!(f, "database migration failed: {error}"),
        }
    }
}

impl std::error::Error for DbError {
    // `source` lets a caller walk down to the sqlx error behind ours.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DbError::Connect(error) => Some(error),
            DbError::Migrate(error) => Some(error),
        }
    }
}

/// Opens the pool and checks that one connection works.
// Book ch. 17 (async): connecting waits on the network, so it is an
// `async fn`; the caller's `.await` lets Tokio run other tasks meanwhile.
pub async fn connect(url: &str) -> Result<PgPool, DbError> {
    PgPoolOptions::new()
        .max_connections(MAX_CONNECTIONS)
        .acquire_timeout(ACQUIRE_TIMEOUT)
        .connect(url)
        .await
        // Book ch. 9 (map_err): wrap sqlx's error in our variant.
        .map_err(DbError::Connect)
}

/// Applies the embedded migrations that the database does not have yet.
///
/// Migrations the database has but this binary does not know (written by a
/// newer server) are ignored, so rolling the server back works.
pub async fn migrate(pool: &PgPool) -> Result<(), DbError> {
    // The files in `crates/server/migrations`, embedded in the binary at
    // build time, so the image needs no SQL files next to it.
    // Book ch. 20.5 (macros): `migrate!` reads the directory while compiling
    // and expands to a `Migrator` value with every file and its checksum.
    let mut migrator: Migrator = sqlx::migrate!("./migrations");
    migrator.set_ignore_missing(true);
    migrator.run(pool).await.map_err(DbError::Migrate)
}

/// [`limited_to`] with the [`SHORT`] limits, for everything a player waits
/// for that reads or writes a few rows.
///
/// The worst case is [`ACQUIRE_TIMEOUT`] for a connection plus 6 seconds for
/// all the rest, 11 seconds. With one statement behind a lock it is 2
/// seconds.
pub(crate) async fn limited<T, E: From<sqlx::Error>>(
    pool: &PgPool,
    work: impl AsyncFnOnce(&mut PgTransaction<'_>) -> Result<T, E>,
) -> Result<T, E> {
    limited_to(pool, SHORT, work).await
}

/// Runs `work` in a transaction of its own that cannot last: commits when it
/// gives `Ok`, rolls back when it gives `Err`. Running out of time is an error
/// like any other. The wait for a connection ([`ACQUIRE_TIMEOUT`]) comes
/// before the `limits`.
///
/// After an error nothing of `work` is stored, with one exception: when the
/// time runs out, or the connection breaks, during the commit itself,
/// PostgreSQL may have stored it, or may still do so, and only its answer is
/// missing. So an error must never be told as "it was not stored", nor as a
/// success.
// Book ch. 13 (closures): `AsyncFnOnce` is a closure whose body may `.await`,
// called once. It borrows the transaction, so it cannot keep it, and ending
// it is always done here.
pub(crate) async fn limited_to<T, E: From<sqlx::Error>>(
    pool: &PgPool,
    limits: Limits,
    work: impl AsyncFnOnce(&mut PgTransaction<'_>) -> Result<T, E>,
) -> Result<T, E> {
    // `LOCAL`: only until the end of the transaction, as the pool is shared.
    // `SET` takes no bound value, and `SELECT set_config(..)` would be a
    // query, after which `work` could no longer choose its isolation level.
    // The text holds a number only, in milliseconds.
    let set_limit = format!(
        "SET LOCAL statement_timeout = {}",
        limits.statement.as_millis()
    );
    // This wait has the pool's own limit.
    let mut conn = pool.acquire().await?;
    let transaction = async {
        let mut tx = conn.begin().await?;
        sqlx::query(AssertSqlSafe(set_limit))
            .execute(&mut *tx)
            .await?;
        match work(&mut tx).await {
            Ok(done) => {
                tx.commit().await?;
                Ok(done)
            }
            Err(error) => {
                // Waited for, so the transaction is over when the caller goes
                // on. If it fails too, the first error is the one that counts,
                // and a broken connection rolls back by itself.
                let _ = tx.rollback().await;
                Err(error)
            }
        }
    };
    match tokio::time::timeout(limits.transaction, transaction).await {
        Ok(answer) => answer,
        Err(_) => {
            // The pool would first wait for the answer that does not come.
            // PostgreSQL rolls back once it sees that nobody is there.
            conn.close_on_drop();
            Err(sqlx::Error::Io(std::io::ErrorKind::TimedOut.into()).into())
        }
    }
}

/// What `/health` says about the database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbStatus {
    /// A query answered.
    Ok,
    /// The server runs without a database (`DATABASE_URL` not set).
    Off,
    /// There is a pool, but the query failed or took too long.
    Error,
}

impl DbStatus {
    /// The value shown in `/health`.
    pub fn as_str(self) -> &'static str {
        match self {
            DbStatus::Ok => "ok",
            DbStatus::Off => "off",
            DbStatus::Error => "error",
        }
    }
}

/// Runs `SELECT 1` to tell whether the database answers.
pub async fn status(pool: Option<&PgPool>) -> DbStatus {
    // Book ch. 6 (if let / let else): no pool means no database at all.
    let Some(pool) = pool else {
        return DbStatus::Off;
    };
    match sqlx::query("SELECT 1").execute(pool).await {
        Ok(_) => DbStatus::Ok,
        Err(_) => DbStatus::Error,
    }
}

/// Whether `error` says that a [`limited`] ran out of time. The log of the
/// moderation routes tells it, and so do the tests where two requests meet: on
/// a slow machine one may give up before that, and only then they try again.
pub(crate) fn out_of_time(error: &sqlx::Error) -> bool {
    match error {
        // PostgreSQL's code for a statement it ended, also when an operator
        // cancels one by hand, which nothing here does. A deadlock, which it
        // finds after 1 second, has another one.
        sqlx::Error::Database(error) => error.code().as_deref() == Some("57014"),
        sqlx::Error::Io(error) => error.kind() == std::io::ErrorKind::TimedOut,
        _ => false,
    }
}

/// Whether what a [`limited`] wrote may be stored all the same after `error`:
/// it ran out of time or lost its connection, maybe during the commit. Not
/// after an answer of PostgreSQL, which then undid it, nor when there was no
/// connection to begin with.
pub(crate) fn maybe_stored(error: &sqlx::Error) -> bool {
    !matches!(
        error,
        sqlx::Error::Database(_) | sqlx::Error::PoolTimedOut | sqlx::Error::PoolClosed
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Far above every limit here.
    const PATIENCE: Duration = Duration::from_secs(20);

    async fn count(pool: &PgPool) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM accounts")
            .fetch_one(pool)
            .await
            .unwrap()
    }

    async fn insert(tx: &mut PgTransaction<'_>) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO accounts DEFAULT VALUES")
            .execute(&mut **tx)
            .await?;
        Ok(())
    }

    /// A commit that hangs is given up too, as an error although PostgreSQL
    /// goes on and stores it: what [`limited`] says about its errors.
    #[sqlx::test]
    async fn a_commit_that_hangs_is_an_error(pool: PgPool) {
        // A deferred trigger runs during the commit.
        for sql in [
            "CREATE FUNCTION wait() RETURNS trigger LANGUAGE plpgsql
             AS $$ BEGIN PERFORM pg_sleep(8); RETURN NULL; END $$",
            "CREATE CONSTRAINT TRIGGER wait AFTER INSERT ON accounts
             DEFERRABLE INITIALLY DEFERRED FOR EACH ROW EXECUTE FUNCTION wait()",
        ] {
            sqlx::query(sql).execute(&pool).await.unwrap();
        }
        let answer = tokio::time::timeout(PATIENCE, limited(&pool, insert)).await;
        let error = answer.expect("the commit is given up").unwrap_err();
        assert!(matches!(error, sqlx::Error::Io(_)), "{error}");
        assert!(maybe_stored(&error));
        assert_eq!(count(&pool).await, 0, "not yet");
        let stored = async {
            while count(&pool).await == 0 {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        tokio::time::timeout(PATIENCE, stored)
            .await
            .expect("stored after the error");
    }

    /// Statements that each stay under their limit still end, by the limit of
    /// the whole transaction, and nothing of it stays.
    #[sqlx::test]
    async fn many_statements_share_one_limit(pool: PgPool) {
        let answer = limited(&pool, async |tx| {
            insert(tx).await?;
            loop {
                sqlx::query("SELECT pg_sleep(1)").execute(&mut **tx).await?;
            }
            // Only for the compiler: it tells what the loop never gives.
            #[expect(unreachable_code)]
            Ok::<(), sqlx::Error>(())
        });
        let answer = tokio::time::timeout(PATIENCE, answer).await;
        let error = answer.expect("the transaction is given up").unwrap_err();
        assert!(matches!(error, sqlx::Error::Io(_)), "{error}");
        // PostgreSQL notices at the end of the statement it is in.
        let gone = async {
            let others = "SELECT count(*) FROM pg_stat_activity
                          WHERE datname = current_database() AND query LIKE '%pg_sleep(1)'";
            while sqlx::query_scalar::<_, i64>(others)
                .fetch_one(&pool)
                .await
                .unwrap()
                > 0
            {
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        };
        tokio::time::timeout(PATIENCE, gone)
            .await
            .expect("its connection ends");
        assert_eq!(count(&pool).await, 0);
    }
}
