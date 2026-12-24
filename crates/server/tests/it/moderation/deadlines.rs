//! The panel's time limit in the database: a locked table fails a request,
//! with nothing stored and its connection free, and never hangs it.

use super::*;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use sqlx::postgres::PgPoolOptions;
use tokio::sync::Mutex;

const FAILED: (StatusCode, Value) = (StatusCode::INTERNAL_SERVER_ERROR, Value::Null);

/// A pool of `size` connections. Unlike the ones of the other tests it keeps
/// a connection that comes back, as the server does.
fn pool_of(pool: &PgPool, size: u32) -> PgPool {
    PgPoolOptions::new()
        .max_connections(size)
        .acquire_timeout(Duration::from_secs(5))
        .connect_lazy_with(pool.connect_options().as_ref().clone())
}

/// Nobody else reads or writes `table` until this is rolled back.
async fn lock_table(pool: &PgPool, table: &str) -> PgTransaction<'static> {
    let mut held = pool.begin().await.unwrap();
    let sql = format!("LOCK TABLE {table} IN ACCESS EXCLUSIVE MODE");
    sqlx::query(sqlx::AssertSqlSafe(sql))
        .execute(&mut *held)
        .await
        .unwrap();
    held
}

/// Which connection a pool of one has, and the time limit it carries.
async fn connection(small: &PgPool) -> (i32, String) {
    sqlx::query_as("SELECT pg_backend_pid(), current_setting('statement_timeout')")
        .fetch_one(small)
        .await
        .expect("the connection is free")
}

/// Every row the panel can write.
async fn everything(pool: &PgPool) -> Value {
    scalar(
        pool,
        "SELECT jsonb_build_array(
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM reports t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY report_id, message_id) FROM report_messages t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY report_id) FROM held_reports t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM sanctions t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY account_id) FROM moderators t),
             (SELECT jsonb_agg(to_jsonb(t) ORDER BY id) FROM mod_actions t))",
    )
    .await
}

/// Two reads, a decision and a hold, one after the other on a server with one
/// connection. The history is the last table a decision and a hold write, so
/// the rest of their work is done when they are stopped, and must not stay.
#[sqlx::test]
async fn locked_table_fails_a_request_and_frees_its_connection(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let small = pool_of(&pool, 1);
    let app = app_with(c.settings.clone(), Some(small.clone()));
    let first = connection(&small).await;
    let before = everything(&pool).await;
    let decision = sanction("chat_mute", "hours24").to_string();
    let (decide_uri, hold_uri) = (
        format!("/mod/reports/{id}/decide"),
        format!("/mod/reports/{id}/hold"),
    );

    // The last one is stopped in the guard, before the route.
    for (table, method, uri, body) in [
        ("mod_actions", "GET", "/mod/history", ""),
        ("reports", "GET", "/mod/reports?state=open", ""),
        ("mod_actions", "POST", &decide_uri, &decision),
        ("mod_actions", "POST", &hold_uri, ""),
        ("sessions", "GET", "/mod/history", ""),
    ] {
        let held = lock_table(&pool, table).await;
        let asked = call(&app, method, uri, Some(&c.owner.cookie), body);
        let answer = tokio::time::timeout(LIMIT, asked).await;
        assert_eq!(answer, Ok(FAILED), "{method} {uri} with {table} locked");
        // The same connection, and nothing of the limit left on it.
        assert_eq!(connection(&small).await, first, "{method} {uri}");
        held.rollback().await.unwrap();
        assert_eq!(everything(&pool).await, before, "{method} {uri}");
    }

    // The same requests work once the lock is gone.
    let done = call(&app, "POST", &hold_uri, Some(&c.owner.cookie), "").await;
    assert_eq!(done, DONE);
    small.close().await;
}

/// The moderators list reads the tables the guard has just read, so a lock
/// that is there from the start stops the guard and never reaches the list.
/// Here the lock comes in between: when the request takes the pool's only
/// connection for the last time, which is for the list.
#[sqlx::test]
async fn locked_table_fails_the_moderators_list(pool: PgPool) {
    let c = cast(&pool).await;
    // Book ch. 16 (shared state): the pool keeps the hook, which must own
    // what it uses, so the test and the hook share these through `Arc`.
    let taken = Arc::new(AtomicUsize::new(0));
    let lock_at = Arc::new(AtomicUsize::new(usize::MAX));
    let held = Arc::new(Mutex::new(None));
    let hook = (
        pool.clone(),
        Arc::clone(&taken),
        Arc::clone(&lock_at),
        Arc::clone(&held),
    );
    let small = PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(Duration::from_secs(5))
        // Runs each time a connection the pool already has is taken.
        .before_acquire(move |_conn, _meta| {
            let (pool, taken, lock_at, held) = hook.clone();
            Box::pin(async move {
                let turn = taken.fetch_add(1, Ordering::SeqCst) + 1;
                if turn == lock_at.load(Ordering::SeqCst) {
                    *held.lock().await = Some(lock_table(&pool, "moderators").await);
                }
                Ok(true)
            })
        })
        .connect_lazy_with(pool.connect_options().as_ref().clone());
    let app = app_with(c.settings.clone(), Some(small.clone()));
    let first = connection(&small).await;

    taken.store(0, Ordering::SeqCst);
    let (status, _) = call(&app, "GET", "/mod/moderators", Some(&c.owner.cookie), "").await;
    assert_eq!(status, StatusCode::OK);
    let last = taken.swap(0, Ordering::SeqCst);
    assert!(last > 1, "the guard takes it too");

    lock_at.store(last, Ordering::SeqCst);
    let asked = call(&app, "GET", "/mod/moderators", Some(&c.owner.cookie), "");
    let answer = tokio::time::timeout(LIMIT, asked).await;
    assert_eq!(answer, Ok(FAILED));
    assert_eq!(
        taken.load(Ordering::SeqCst),
        last,
        "the guard let it through"
    );
    assert_eq!(connection(&small).await, first);
    let lock = held.lock().await.take().expect("the lock was taken");
    lock.rollback().await.unwrap();

    let (status, _) = call(&app, "GET", "/mod/moderators", Some(&c.owner.cookie), "").await;
    assert_eq!(status, StatusCode::OK);
    small.close().await;
}

/// The other routes, each with the last table it needs locked. The list of
/// the appeals is not here: the guard reads the same tables first, so a lock
/// never reaches it. For that of the moderators see
/// [`locked_table_fails_the_moderators_list`].
#[sqlx::test]
async fn no_route_waits_for_a_lock_without_end(pool: PgPool) {
    let c = cast(&pool).await;
    let id = report(&pool, c.bia.id, c.ana.id).await;
    let held_id = report(&pool, c.ana.id, c.bia.id).await;
    let hold_uri = format!("/mod/reports/{held_id}/hold");
    let done = call(&c.app, "POST", &hold_uri, Some(&c.owner.cookie), "").await;
    assert_eq!(done, DONE);
    let muted = mute(&pool, c.ana.id, SanctionLength::Day1).await;
    run(
        &pool,
        "UPDATE sanctions SET appealed_at = now(), appeal_text = 'Sorry.' WHERE id = $1",
        muted,
    )
    .await;
    let login: String =
        sqlx::query_scalar("SELECT login FROM auth_identities WHERE account_id = $1")
            .bind(c.bia.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let handle: String =
        sqlx::query_scalar("SELECT handle::text FROM moderators WHERE account_id = $1")
            .bind(c.other.id)
            .fetch_one(&pool)
            .await
            .unwrap();
    let before = everything(&pool).await;

    let small = pool_of(&pool, 10);
    let app = app_with(c.settings.clone(), Some(small.clone()));
    let mut history = lock_table(&pool, "mod_actions").await;
    sqlx::query("LOCK TABLE held_reports IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *history)
        .await
        .unwrap();
    let appoint = json!({"login": login, "confirm": true}).to_string();
    let lifted = json!({"outcome": "lifted"}).to_string();
    let requests = [
        ("GET", format!("/mod/reports/{id}"), String::new()),
        ("GET", format!("/mod/reports/{held_id}"), String::new()),
        ("GET", "/mod/reports/held".to_string(), String::new()),
        (
            "POST",
            format!("/mod/reports/{held_id}/release"),
            String::new(),
        ),
        (
            "POST",
            format!("/mod/sanctions/{muted}/lift"),
            String::new(),
        ),
        ("POST", format!("/mod/appeals/{muted}/decide"), lifted),
        ("POST", "/mod/moderators".to_string(), appoint),
        (
            "POST",
            format!("/mod/moderators/{handle}/remove"),
            String::new(),
        ),
    ];
    // All at once: one after the other would take two seconds each.
    let running = requests.map(|(method, uri, body)| {
        let (app, cookie) = (app.clone(), c.owner.cookie.clone());
        let asked = uri.clone();
        let task: Running =
            tokio::spawn(async move { call(&app, method, &uri, Some(&cookie), &body).await });
        (asked, task)
    });
    for (uri, task) in running {
        assert_eq!(finish(task).await, FAILED, "{uri}");
    }
    history.rollback().await.unwrap();
    assert_eq!(everything(&pool).await, before);
    assert_eq!(lift(&app, &c.owner, muted).await, DONE);
    small.close().await;
}
