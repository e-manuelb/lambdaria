//! What a test needs to hold a table while the server works: the lock, and a
//! small pool that shows its connection came back as it was.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use sqlx::PgPool;
use sqlx::postgres::{PgPoolOptions, PgTransaction};
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

/// A pool of `size` connections. Unlike the ones of the other tests it keeps
/// a connection that comes back, as the server does. Close it at the end of
/// the test, or sqlx cannot drop the database.
pub fn pool_of(pool: &PgPool, size: u32) -> PgPool {
    options(size).connect_lazy_with(pool.connect_options().as_ref().clone())
}

fn options(size: u32) -> PgPoolOptions {
    PgPoolOptions::new()
        .max_connections(size)
        .acquire_timeout(Duration::from_secs(5))
}

/// Nobody else reads or writes `table` until this is rolled back.
pub async fn lock_table(pool: &PgPool, table: &str) -> PgTransaction<'static> {
    let mut held = pool.begin().await.unwrap();
    let sql = format!("LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&mut *held)
        .await
        .unwrap();
    held
}

/// Which connection a pool of one has, and the time limit it carries.
pub async fn connection(small: &PgPool) -> (i32, String) {
    sqlx::query_as("SELECT pg_backend_pid(), current_setting('statement_timeout')")
        .fetch_one(small)
        .await
        .expect("the connection is free")
}

/// Whether a query that starts with `sql` waits for a lock right now.
pub async fn is_blocked(pool: &PgPool, sql: &str) -> bool {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
         WHERE datname = current_database() AND wait_event_type = 'Lock'
           AND starts_with(query, $1))",
    )
    .bind(sql)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Waits until a query that starts with `sql` waits for a lock.
pub async fn until_blocked(pool: &PgPool, sql: &str) {
    let blocked = async {
        while !is_blocked(pool, sql).await {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), blocked)
        .await
        .unwrap_or_else(|_| panic!("no {sql:?} waits for a lock"));
}

/// How many queries of this test's database wait for a lock.
pub async fn lock_waits(pool: &PgPool) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM pg_stat_activity
         WHERE datname = current_database() AND wait_event_type = 'Lock'",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Waits until `n` queries wait for a lock, or one of `running` is over:
/// `false`. A request gives up after 2 seconds, so on a slow machine that may
/// be before the next one gets to the lock.
pub async fn waits_with<T>(pool: &PgPool, n: i64, running: &[&JoinHandle<T>]) -> bool {
    let waiting = async {
        while !running.iter().any(|one| one.is_finished()) {
            if lock_waits(pool).await >= n {
                return true;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        false
    };
    tokio::time::timeout(Duration::from_secs(20), waiting)
        .await
        .expect("the requests reach the lock")
}

/// Waits until somebody waits for `table` itself, whatever the query.
pub async fn until_wanted(pool: &PgPool, table: &str) {
    let wanted = async {
        while !sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS (SELECT 1 FROM pg_locks
             WHERE NOT granted AND relation = to_regclass($1)
               AND database = (SELECT oid FROM pg_database WHERE datname = current_database()))",
        )
        .bind(table)
        .fetch_one(pool)
        .await
        .unwrap()
        {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(20), wanted)
        .await
        .unwrap_or_else(|_| panic!("nobody waits for {table}"));
}

/// The lock of [`pool_locking`], which comes in the middle of a request.
// Book ch. 16 (shared state): the pool keeps the hook that takes the lock,
// and the hook must own what it uses, so it shares these with the test
// through `Arc`.
#[derive(Clone)]
pub struct LateLock {
    /// How many times the pool's connection was taken.
    pub taken: Arc<AtomicUsize>,
    /// The turn that takes the lock first. `usize::MAX`: none.
    pub at: Arc<AtomicUsize>,
    held: Arc<Mutex<Option<PgTransaction<'static>>>>,
}

impl LateLock {
    /// Gives the table back.
    pub async fn release(&self) {
        let lock = self.held.lock().await.take().expect("the lock was taken");
        lock.rollback().await.unwrap();
    }
}

/// [`pool_of`] one connection that locks `table` when a request takes it for
/// the time [`LateLock::at`]. A lock that is there from the start stops the
/// first read of a table; this one lets the reads before it through.
pub fn pool_locking(pool: &PgPool, table: &'static str) -> (PgPool, LateLock) {
    let late = LateLock {
        taken: Arc::new(AtomicUsize::new(0)),
        at: Arc::new(AtomicUsize::new(usize::MAX)),
        held: Arc::new(Mutex::new(None)),
    };
    let hook = (pool.clone(), late.clone());
    let small = options(1)
        // Runs each time a connection the pool already has is taken.
        .before_acquire(move |_conn, _meta| {
            let (pool, late) = hook.clone();
            Box::pin(async move {
                let turn = late.taken.fetch_add(1, Ordering::SeqCst) + 1;
                if turn == late.at.load(Ordering::SeqCst) {
                    *late.held.lock().await = Some(lock_table(&pool, table).await);
                }
                Ok(true)
            })
        })
        .connect_lazy_with(pool.connect_options().as_ref().clone());
    (small, late)
}
