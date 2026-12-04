//! The PostgreSQL connection pool and the schema migrations (ADR 022).
//!
//! Queries are written as runtime strings (`sqlx::query_as`), not with the
//! compile-time checked `query!` macros, so building the server never needs
//! a database or saved query data.

use std::fmt;
use std::time::Duration;

use sqlx::migrate::{MigrateError, Migrator};
use sqlx::postgres::{PgPool, PgPoolOptions};

/// Most connections the pool keeps open. PostgreSQL's default limit is 100;
/// one server with a few rooms needs far fewer.
const MAX_CONNECTIONS: u32 = 10;

/// How long a caller waits for a free connection (or for a new one to
/// open) before getting an error, so a database that is down fails a
/// request quickly instead of hanging it.
const ACQUIRE_TIMEOUT: Duration = Duration::from_secs(5);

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
