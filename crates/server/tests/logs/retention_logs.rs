//! The logs of the retention job and of a replay of deletions have counts,
//! and no text, name, id or date (M9 Task 18).

use lambdaria_server::{restore, retention};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::account;
use crate::support::moderation::{DETAILS, SAID, report};

const DAY: &str = "2026-01-17";

#[sqlx::test]
async fn retention_and_replay_log_counts_only(pool: PgPool) {
    // Ids that no count or duration in a log line can be taken for. Before
    // the capture starts, since this SQL has them in its text.
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    let (_guard, captured) = capture();

    let (ana, _) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bianca", Lang::Pt, 0).await;
    report(&pool, bia, ana).await;
    let old = "UPDATE reports SET created_at = now() - interval '91 days'";
    sqlx::query(old).execute(&pool).await.unwrap();
    let outcomes = retention::run(&pool, retention::LIMIT).await;
    assert!(outcomes.iter().all(|outcome| !outcome.failed));

    // Every way a list can be refused, then one the database refuses, with
    // an error that quotes the row.
    for list in [format!("{ana}"), format!("{ana},{DAY} 99:99:99")] {
        let error = restore::replay_deletions(&pool, &list).await.unwrap_err();
        tracing::info!("{error} {error:?}");
    }
    let sql = "ALTER TABLE account_deletions ADD CHECK (account_id < 0) NOT VALID";
    sqlx::query(sql).execute(&pool).await.unwrap();
    let list = format!("{ana},{DAY}");
    let error = restore::replay_deletions(&pool, &list).await.unwrap_err();
    tracing::info!("{error} {error:?}");

    let logs = captured.text();
    // The capture did see the job.
    assert!(logs.contains(r#"rule="reports" rows=1"#), "{logs}");
    let ids = [ana.to_string(), bia.to_string(), "84000000000".to_string()];
    for hidden in [SAID, DETAILS, "Anastacia", "Bianca", DAY]
        .into_iter()
        .chain(ids.iter().map(String::as_str))
    {
        assert!(!logs.contains(hidden), "`{hidden}` is in the logs");
    }
}
