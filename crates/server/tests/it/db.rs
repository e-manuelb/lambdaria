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

use crate::support::temp::TempDir;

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
    for table in [
        "accounts",
        "auth_identities",
        "sessions",
        "messages",
        "mutes",
        "blocks",
        "reports",
        "report_messages",
        "content_versions",
        "content_lessons",
        "content_outline",
        "content_assessment",
        "progress_chapters",
        "boss_victories",
        "server_keys",
        "reviews",
        "build_projects",
        "build_results",
        "moderators",
        "sanctions",
        "mod_actions",
        "held_reports",
        "account_deletions",
        "direct_messages",
        "question_reports",
        "duel_ratings",
        "_sqlx_migrations",
    ] {
        assert!(
            tables.contains(&table.to_string()),
            "{table} missing: {tables:?}"
        );
    }
    assert_eq!(
        applied(&pool).await,
        vec![
            1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27
        ]
    );
}

#[sqlx::test(migrations = false)]
async fn migrations_are_idempotent(pool: PgPool) {
    db::migrate(&pool).await.unwrap();
    // A restart runs the migrator again: nothing new to apply, no error.
    db::migrate(&pool).await.unwrap();
    assert_eq!(
        applied(&pool).await,
        vec![
            1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27
        ]
    );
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
    assert_eq!(
        applied(&pool).await,
        vec![
            1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27, 9999
        ]
    );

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

// ---------------------------------------------------------------------------
// Login identities (M2 Task 8b, ADR 026): migration 0004 moves "who signed
// in with which provider" out of `accounts` into `auth_identities`.
// ---------------------------------------------------------------------------

/// A migrator with only the first migration, `0001_accounts.sql`: the
/// schema a server from before Task 8b left behind. The file is copied into
/// a directory of its own, so the checksum is the real one and the full
/// migrator accepts the database afterwards.
async fn migrator_up_to_0001(dir_name: &str) -> Migrator {
    let source = concat!(env!("CARGO_MANIFEST_DIR"), "/migrations/0001_accounts.sql");
    // Removed when the function returns or panics: `Migrator::new` reads
    // the SQL into memory, so nothing needs the files after that.
    let dir = TempDir::named(dir_name);
    std::fs::copy(source, dir.join("0001_accounts.sql")).unwrap();
    Migrator::new(dir.as_path()).await.unwrap()
}

/// `(provider, provider_user_id, login)` of every identity, by account id.
async fn identities(pool: &PgPool) -> Vec<(i64, String, String, String)> {
    sqlx::query_as(
        "SELECT account_id, provider, provider_user_id, login
         FROM auth_identities ORDER BY account_id, id",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// Inserts an account the old way (GitHub columns only); returns its id.
/// Only for a schema from before migration 0014, which drops the columns.
async fn insert_old_account(pool: &PgPool, github_id: i64, login: &str) -> i64 {
    let (id,): (i64,) = sqlx::query_as(
        "INSERT INTO accounts (github_id, github_login) VALUES ($1, $2) RETURNING id",
    )
    .bind(github_id)
    .bind(login)
    .fetch_one(pool)
    .await
    .unwrap();
    id
}

/// Inserts an empty account, as the current schema allows; returns its id.
async fn insert_account(pool: &PgPool) -> i64 {
    let (id,): (i64,) = sqlx::query_as("INSERT INTO accounts DEFAULT VALUES RETURNING id")
        .fetch_one(pool)
        .await
        .unwrap();
    id
}

#[sqlx::test(migrations = false)]
async fn backfill_gives_each_old_account_one_github_identity(pool: PgPool) {
    // The database as staging has it before Task 8b: only 0001, with a
    // GitHub user and a dev-login user (negative id, Task 6).
    let dir = format!("lambdaria-0001-only-{}", std::process::id());
    migrator_up_to_0001(&dir).await.run(&pool).await.unwrap();
    let alice = insert_old_account(&pool, 101, "alice").await;
    let dev = insert_old_account(&pool, -42, "dev-bob").await;

    // The new server starts and applies every later migration, among them
    // 0014, which drops the GitHub columns the backfill read.
    db::migrate(&pool).await.unwrap();
    assert_eq!(
        applied(&pool).await,
        vec![
            1, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
            26, 27
        ]
    );

    assert_eq!(
        identities(&pool).await,
        vec![
            (alice, "github".into(), "101".into(), "alice".into()),
            (dev, "github".into(), "-42".into(), "dev-bob".into()),
        ]
    );
    // The backfilled identity keeps the account's creation time.
    let (same_time,): (bool,) = sqlx::query_as(
        "SELECT bool_and(i.created_at = a.created_at)
         FROM auth_identities i JOIN accounts a ON a.id = i.account_id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert!(same_time);
}

#[sqlx::test]
async fn deleting_an_account_deletes_its_identities(pool: PgPool) {
    let alice = insert_account(&pool).await;
    let bob = insert_account(&pool).await;
    for (account, id, login) in [(alice, "101", "alice"), (bob, "102", "bob")] {
        sqlx::query(
            "INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
             VALUES ($1, 'github', $2, $3)",
        )
        .bind(account)
        .bind(id)
        .bind(login)
        .execute(&pool)
        .await
        .unwrap();
    }

    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(alice)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(
        identities(&pool).await,
        vec![(bob, "github".into(), "102".into(), "bob".into())]
    );
}

#[sqlx::test]
async fn identity_is_unique_per_provider_user(pool: PgPool) {
    let alice = insert_account(&pool).await;
    let other = insert_account(&pool).await;
    let insert = |account: i64, provider: &'static str| {
        sqlx::query(
            "INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
             VALUES ($1, $2, '101', 'alice')",
        )
        .bind(account)
        .bind(provider)
    };
    insert(alice, "github").execute(&pool).await.unwrap();

    // The same GitHub user again, even for another account: refused.
    let duplicate = insert(other, "github").execute(&pool).await.unwrap_err();
    let code = duplicate.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23505"), "{duplicate}"); // unique_violation

    // A provider the schema does not know yet: refused by the CHECK.
    let unknown = insert(other, "gitlab").execute(&pool).await.unwrap_err();
    let code = unknown.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"), "{unknown}"); // check_violation
}

// ---------------------------------------------------------------------------
// M3 Task 22 (ADR 026): migration 0014 drops the deprecated GitHub columns
// (and the unique index on `github_id`); `auth_identities` is the only
// record of who signed in.
// Book ch. 11 (tests that pin a migration's behavior): if a later change
// brought the columns back, this test fails before a deploy does.
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn accounts_has_no_github_columns(pool: PgPool) {
    let columns: Vec<(String,)> = sqlx::query_as(
        "SELECT column_name::text FROM information_schema.columns
         WHERE table_schema = 'public' AND table_name = 'accounts'
           AND column_name IN ('github_id', 'github_login')",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(columns.is_empty(), "{columns:?}");

    // The unique index went with `github_id`.
    let (indexes,): (i64,) = sqlx::query_as(
        "SELECT count(*) FROM pg_indexes
         WHERE schemaname = 'public' AND indexname = 'accounts_github_id_key'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(indexes, 0);
}

// ---------------------------------------------------------------------------
// Swift's track cleared (C9 Task 0, ADR 040): migration 0015.
// ---------------------------------------------------------------------------

/// A migrator with every migration up to `last`. The files are copied into
/// a directory of their own, as in [`migrator_up_to_0001`], so their
/// checksums are the real ones.
async fn migrator_up_to(last: u32, dir_name: &str) -> Migrator {
    let source = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"));
    let dir = TempDir::named(dir_name);
    for entry in std::fs::read_dir(source).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_string();
        let version: u32 = name[..4].parse().unwrap();
        if version <= last {
            std::fs::copy(&path, dir.join(&name)).unwrap();
        }
    }
    Migrator::new(dir.as_path()).await.unwrap()
}

#[sqlx::test(migrations = false)]
async fn swift_track_becomes_no_track(pool: PgPool) {
    let dir = format!("lambdaria-up-to-0014-{}", std::process::id());
    // Up to 0014: the schema before Ruby took Swift's slot.
    migrator_up_to(14, &dir).await.run(&pool).await.unwrap();
    let swift = insert_account(&pool).await;
    let java = insert_account(&pool).await;
    let none = insert_account(&pool).await;
    for (id, track) in [(swift, Some("swift")), (java, Some("java")), (none, None)] {
        sqlx::query("UPDATE accounts SET track = $2 WHERE id = $1")
            .bind(id)
            .bind(track)
            .execute(&pool)
            .await
            .unwrap();
    }

    db::migrate(&pool).await.unwrap();

    let tracks: Vec<(i64, Option<String>)> =
        sqlx::query_as("SELECT id, track FROM accounts ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        tracks,
        vec![
            (swift, None),
            (java, Some("java".to_string())),
            (none, None)
        ]
    );
}

// ---------------------------------------------------------------------------
// Build mode (M4.5 Task 5): migration 0016 adds two tables and nothing
// else, so a server from before it keeps working on the new schema.
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = false)]
async fn migration_is_expand_only(pool: PgPool) {
    // Every statement in the file creates something: no DROP, ALTER,
    // UPDATE or DELETE statement.
    let sql = include_str!("../../migrations/0016_build.sql");
    let code: String = sql
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    let statements: Vec<&str> = code
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
        .collect();
    assert_eq!(statements.len(), 2, "{statements:?}");
    for statement in statements {
        assert!(
            statement.to_uppercase().starts_with("CREATE TABLE "),
            "not expand-only: {statement}"
        );
    }

    // An account made before 0016 is untouched by it, and the tables a
    // server from before 0016 reads are all still there.
    let dir = format!("lambdaria-up-to-0015-{}", std::process::id());
    migrator_up_to(15, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let account = insert_account(&pool).await;

    // Only up to 0016: later migrations have tests of their own.
    let dir = format!("lambdaria-up-to-0016-{}", std::process::id());
    migrator_up_to(16, &dir).await.run(&pool).await.unwrap();

    let after = tables(&pool).await;
    for table in &before {
        assert!(after.contains(table), "{table} went away: {after:?}");
    }
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["build_projects", "build_results"]);
    let (accounts,): (i64,) = sqlx::query_as("SELECT count(*) FROM accounts WHERE id = $1")
        .bind(account)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(accounts, 1);
}

// ---------------------------------------------------------------------------
// Moderation (M9 Task 4): migration 0017 adds three tables and two nullable
// columns of `reports`, so a server from before it keeps working.
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = false)]
async fn moderation_migration_is_expand_only(pool: PgPool) {
    let sql = include_str!("../../migrations/0017_moderation.sql");
    let code: String = sql
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .collect::<Vec<_>>()
        .join("\n");
    for statement in code.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let upper = statement.to_uppercase();
        // A unique index is safe only on a new table: on an old one it
        // could refuse what the older server writes.
        let creates = upper.starts_with("CREATE TABLE ")
            || upper.starts_with("CREATE INDEX ")
            || upper.ends_with(" ON MODERATORS (HANDLE)");
        let adds_columns = upper.starts_with("ALTER TABLE REPORTS")
            && upper.contains("ADD COLUMN")
            && !["DROP", "NOT NULL", "ALTER COLUMN", "RENAME"]
                .iter()
                .any(|word| upper.contains(word));
        assert!(creates || adds_columns, "not expand-only: {statement}");
    }

    let dir = format!("lambdaria-up-to-0016-moderation-{}", std::process::id());
    migrator_up_to(16, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let reporter = insert_account(&pool).await;
    let reported = insert_account(&pool).await;
    // The insert of a server from before 0017, run before and after it.
    let report = "INSERT INTO reports (reporter_id, reported_id, room) VALUES ($1, $2, 'plaza')";
    let insert = || sqlx::query(report).bind(reporter).bind(reported);
    insert().execute(&pool).await.unwrap();

    // Only 0017: what comes later has its own test.
    let dir = format!("lambdaria-up-to-0017-moderation-{}", std::process::id());
    migrator_up_to(17, &dir).await.run(&pool).await.unwrap();

    insert().execute(&pool).await.unwrap();
    let after = tables(&pool).await;
    for table in &before {
        assert!(after.contains(table), "{table} went away: {after:?}");
    }
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["mod_actions", "moderators", "sanctions"]);
    let (undecided,): (i64,) =
        sqlx::query_as("SELECT count(*) FROM reports WHERE decided_at IS NULL AND held_at IS NULL")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(undecided, 2);
}

/// Migration 0020 adds one table and touches no other (ADR 054).
#[sqlx::test(migrations = false)]
async fn held_reports_migration_is_expand_only(pool: PgPool) {
    let sql = include_str!("../../migrations/0020_held_reports.sql");
    let code: String = sql
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .map(|line| format!("{line}\n"))
        .collect();
    let statements: Vec<&str> = code
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let [only] = statements.as_slice() else {
        panic!("one statement: {statements:?}");
    };
    assert!(only.starts_with("CREATE TABLE held_reports ("), "{only}");

    let dir = format!("lambdaria-up-to-0019-{}", std::process::id());
    let older = migrator_up_to(19, &dir).await;
    older.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let account = insert_account(&pool).await;
    // The insert of a server from before 0020, run before and after it.
    let insert = || {
        sqlx::query("INSERT INTO reports (reporter_id, room) VALUES ($1, 'plaza')").bind(account)
    };
    insert().execute(&pool).await.unwrap();
    // Only 0020: what comes later has its own test.
    let dir = format!("lambdaria-up-to-0020-{}", std::process::id());
    migrator_up_to(20, &dir).await.run(&pool).await.unwrap();
    insert().execute(&pool).await.unwrap();
    let after = tables(&pool).await;
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["held_reports"]);
}

/// Migration 0021 adds one table and touches no other (ADR 048).
#[sqlx::test(migrations = false)]
async fn retention_migration_is_expand_only(pool: PgPool) {
    let sql = include_str!("../../migrations/0021_retention.sql");
    let code: String = sql
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .map(|line| format!("{line}\n"))
        .collect();
    let statements: Vec<&str> = code
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let [only] = statements.as_slice() else {
        panic!("one statement: {statements:?}");
    };
    assert!(
        only.starts_with("CREATE TABLE account_deletions ("),
        "{only}"
    );

    let dir = format!("lambdaria-before-0021-{}", std::process::id());
    migrator_up_to(20, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let dir = format!("lambdaria-up-to-0021-{}", std::process::id());
    migrator_up_to(21, &dir).await.run(&pool).await.unwrap();
    // A server from before 0021 deletes an account and writes no list.
    let account = insert_account(&pool).await;
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(account)
        .execute(&pool)
        .await
        .unwrap();
    let after = tables(&pool).await;
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["account_deletions"]);
}

/// Migration 0022 adds two tables and touches no other (ADR 055).
#[sqlx::test(migrations = false)]
async fn friendships_migration_is_expand_only(pool: PgPool) {
    let dir = format!("lambdaria-before-0022-{}", std::process::id());
    migrator_up_to(21, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let dir = format!("lambdaria-up-to-0022-{}", std::process::id());
    migrator_up_to(22, &dir).await.run(&pool).await.unwrap();
    let after = tables(&pool).await;
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["friend_requests", "friendships"]);
    // A server from before 0022 deletes an account and knows neither table.
    let (one, two) = (insert_account(&pool).await, insert_account(&pool).await);
    sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
        .bind(one)
        .bind(two)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(one)
        .execute(&pool)
        .await
        .unwrap();
}

/// Migration 0024 adds one table and touches no other (ADR 059).
#[sqlx::test(migrations = false)]
async fn direct_messages_migration_is_expand_only(pool: PgPool) {
    let dir = format!("lambdaria-before-0024-{}", std::process::id());
    migrator_up_to(23, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let dir = format!("lambdaria-up-to-0024-{}", std::process::id());
    migrator_up_to(24, &dir).await.run(&pool).await.unwrap();
    let after = tables(&pool).await;
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["direct_messages"]);
    // A server from before 0024 deletes an account and knows nothing of it:
    // the cascade takes the rows along.
    let (one, two) = (insert_account(&pool).await, insert_account(&pool).await);
    sqlx::query("INSERT INTO direct_messages (sender_id, recipient_id, text) VALUES ($1, $2, 'x')")
        .bind(one)
        .bind(two)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(one)
        .execute(&pool)
        .await
        .unwrap();
}

/// Migration 0023 adds one table and its indexes and touches no other (ADR
/// 050), so the server before it runs on the new schema.
#[sqlx::test(migrations = false)]
async fn question_reports_migration_is_expand_only(pool: PgPool) {
    let sql = include_str!("../../migrations/0023_question_reports.sql");
    let code: String = sql
        .lines()
        .filter(|line| !line.trim_start().starts_with("--"))
        .map(|line| format!("{line}\n"))
        .collect();
    let statements: Vec<&str> = code
        .split(';')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let [table, one_open, account_index] = statements.as_slice() else {
        panic!("a table and two indexes: {statements:?}");
    };
    assert!(
        table.starts_with("CREATE TABLE question_reports ("),
        "{table}"
    );
    for index in [one_open, account_index] {
        assert!(index.contains("INDEX question_reports_"), "{index}");
        assert!(index.contains("ON question_reports ("), "{index}");
    }

    let dir = format!("lambdaria-before-0023-{}", std::process::id());
    migrator_up_to(22, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let account = insert_account(&pool).await;
    let dir = format!("lambdaria-up-to-0023-{}", std::process::id());
    migrator_up_to(23, &dir).await.run(&pool).await.unwrap();
    let after = tables(&pool).await;
    let added: Vec<&String> = after.iter().filter(|t| !before.contains(t)).collect();
    assert_eq!(added, ["question_reports"]);

    // Rolled back, a server from before 0023 deletes an account that has a
    // report. It knows nothing of the table: the foreign key clears it.
    sqlx::query(
        "INSERT INTO question_reports
             (account_id, place, source, question, variant, lang, quiz_digest, category)
         VALUES ($1, 'chapter', 'round-trip-time', 'c1-q1', '', 'pt', 'd', 'typo')",
    )
    .bind(account)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(account)
        .execute(&pool)
        .await
        .unwrap();
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM question_reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// Migration 0027 adds two empty columns and one kind of history entry, and
/// no table (ADR 066), so the server before it runs on the new schema.
#[sqlx::test(migrations = false)]
async fn hidden_messages_migration_is_expand_only(pool: PgPool) {
    let dir = format!("lambdaria-before-0027-{}", std::process::id());
    migrator_up_to(26, &dir).await.run(&pool).await.unwrap();
    let before = tables(&pool).await;
    let (one, two) = (insert_account(&pool).await, insert_account(&pool).await);
    // What a server from before 0027 writes, run before and after it.
    let older_writes = async || {
        sqlx::query("INSERT INTO messages (room, account_id, text) VALUES ('plaza:pt:1', $1, 'x')")
            .bind(one)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO direct_messages (sender_id, recipient_id, text) VALUES ($1, $2, 'x')",
        )
        .bind(one)
        .bind(two)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO mod_actions (kind) VALUES ('dismissed')")
            .execute(&pool)
            .await
            .unwrap();
    };
    older_writes().await;
    let hides = "INSERT INTO mod_actions (kind) VALUES ('message_hidden')";
    let too_early = sqlx::query(hides).execute(&pool).await.unwrap_err();
    let code = too_early.as_database_error().and_then(|e| e.code());
    assert_eq!(code.as_deref(), Some("23514"), "{too_early}"); // check_violation

    let dir = format!("lambdaria-up-to-0027-{}", std::process::id());
    migrator_up_to(27, &dir).await.run(&pool).await.unwrap();
    assert_eq!(tables(&pool).await, before);
    older_writes().await;
    sqlx::query(hides).execute(&pool).await.unwrap();
    // Nothing is hidden by the migration, nor by a server that knows no mark.
    let marks: (i64, i64) = sqlx::query_as(
        "SELECT (SELECT count(*) FROM messages WHERE hidden_at IS NULL),
                (SELECT count(*) FROM direct_messages WHERE hidden_at IS NULL)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(marks, (2, 2));
}

/// Migrations 0022 and 0023 were written at the same time, in two branches.
/// Whichever is deployed first, the other one is still applied.
#[sqlx::test(migrations = false)]
async fn a_migration_with_a_lower_number_may_come_later(pool: PgPool) {
    // A server that has every migration but 0021, as if that one were still
    // waiting in another branch.
    let source = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"));
    let dir = std::env::temp_dir().join(format!("lambdaria-no-0021-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for entry in std::fs::read_dir(source).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if !name.starts_with("0021") {
            std::fs::copy(&path, dir.join(name)).unwrap();
        }
    }
    let without = Migrator::new(dir.as_path()).await;
    std::fs::remove_dir_all(&dir).unwrap();
    without.unwrap().run(&pool).await.unwrap();
    let first = applied(&pool).await;
    assert!(!first.contains(&21) && first.contains(&23), "{first:?}");

    db::migrate(&pool).await.unwrap();
    assert!(applied(&pool).await.contains(&21));
    assert!(
        tables(&pool)
            .await
            .contains(&"account_deletions".to_string())
    );
}
