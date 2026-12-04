//! Database tests (M2 Task 4, ADR 022). Each `#[sqlx::test]` gets a fresh,
//! empty database created on the PostgreSQL that `DATABASE_URL` points to,
//! and dropped afterwards; without `DATABASE_URL` these tests fail (they
//! never pass silently). Locally: `docker compose -f deploy/dev/compose.yml
//! up -d`, then see CONTRIBUTING.md for the URL.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use lambdaria_server::{Settings, app_with, db};
use sqlx::PgPool;
use sqlx::migrate::{MigrateError, Migrator};
use tower::ServiceExt;

/// Names of the tables in the `public` schema, sorted.
async fn tables(pool: &PgPool) -> Vec<String> {
    // A runtime query (no compile-time `query!`, ADR 022). Book ch. 5
    // (tuples as rows): each row decodes into a one-field tuple.
    let rows: Vec<(String,)> = sqlx::query_as(
        "SELECT table_name::text FROM information_schema.tables
         WHERE table_schema = 'public' ORDER BY table_name",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    rows.into_iter().map(|(name,)| name).collect()
}

/// Applied migration versions, in order.
async fn applied(pool: &PgPool) -> Vec<i64> {
    let rows: Vec<(i64,)> = sqlx::query_as("SELECT version FROM _sqlx_migrations ORDER BY version")
        .fetch_all(pool)
        .await
        .unwrap();
    rows.into_iter().map(|(version,)| version).collect()
}

// `migrations = false`: the test database starts empty, and the test runs
// the server's own `db::migrate`.
#[sqlx::test(migrations = false)]
async fn migrations_apply_on_empty_db(pool: PgPool) {
    assert!(!tables(&pool).await.contains(&"accounts".to_string()));

    db::migrate(&pool).await.unwrap();

    let tables = tables(&pool).await;
    for table in ["accounts", "sessions", "messages", "_sqlx_migrations"] {
        assert!(
            tables.contains(&table.to_string()),
            "{table} missing: {tables:?}"
        );
    }
    assert_eq!(applied(&pool).await, vec![1, 3]);
}

#[sqlx::test(migrations = false)]
async fn migrations_are_idempotent(pool: PgPool) {
    db::migrate(&pool).await.unwrap();
    // A restart runs the migrator again: nothing new to apply, no error.
    db::migrate(&pool).await.unwrap();
    assert_eq!(applied(&pool).await, vec![1, 3]);
}

#[sqlx::test(migrations = false)]
async fn old_binary_ignores_newer_migration(pool: PgPool) {
    // The current server applies its N migrations...
    db::migrate(&pool).await.unwrap();
    // ...then a "newer server" applies migration N+1, which this binary
    // does not know. It knows only its own file, so it ignores ours.
    let future = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/future_migrations"
    );
    let mut newer = Migrator::new(std::path::Path::new(future)).await.unwrap();
    newer.set_ignore_missing(true);
    newer.run(&pool).await.unwrap();
    assert_eq!(applied(&pool).await, vec![1, 3, 9999]);

    // A strict migrator built from the first N files refuses that database...
    let strict: Migrator = sqlx::migrate!("./migrations");
    assert!(matches!(
        strict.run(&pool).await,
        Err(MigrateError::VersionMissing(9999))
    ));
    // ...and the server's migrator (rolled back to N files) accepts it.
    db::migrate(&pool).await.unwrap();
}

// Default `#[sqlx::test]`: the database comes with `./migrations` applied.
#[sqlx::test]
async fn health_reports_db_ok_with_pool(pool: PgPool) {
    let response = app_with(Settings::default(), Some(pool))
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["db"], "ok");
}
