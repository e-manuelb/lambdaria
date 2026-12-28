//! Lesson circle logs carry counts only (M7 Task 4): never a name, an id or
//! the master a person is reading.

use std::time::Duration;

use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use sqlx::PgPool;

use crate::support::capture::{Captured, capture};
use crate::support::chat::{account, join, next_msg, send};
use crate::support::study::{catalog, m, spawn_study_server, study_settings};

/// Waits until `text` is in the logs.
async fn wait_for_log(captured: &Captured, text: &str) {
    let deadline = tokio::time::Instant::now() + Duration::from_secs(20);
    while !captured.text().contains(text) {
        assert!(
            tokio::time::Instant::now() < deadline,
            "{text:?} is not in the logs:\n{}",
            captured.text()
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[sqlx::test]
async fn circle_logs_carry_counts_only(pool: PgPool) {
    // Account ids that cannot be in a log by chance.
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 918273640001")
        .execute(&pool)
        .await
        .unwrap();
    let catalog = catalog(&pool, true).await;

    let (_guard, captured) = capture();
    let (_, cookie) = account(&pool, "Anastacia", Lang::En, 0).await;
    let addr = spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut a = join(addr, Some(&cookie), Lang::En).await;
    send(
        &mut a,
        ClientMsg::JoinCircle {
            master: m("round-trip-time"),
            chapter: Some(1),
        },
    )
    .await;
    while !matches!(next_msg(&mut a.client).await, ServerMsg::Circle { .. }) {}
    // A lesson line: neither its text nor where it was said is logged.
    let text = "quokka".to_string();
    send(&mut a, ClientMsg::SayInCircle { text }).await;
    while !matches!(next_msg(&mut a.client).await, ServerMsg::CircleSaid { .. }) {}
    drop(a);
    wait_for_log(&captured, "closed a circle").await;

    let logs = captured.text();
    assert!(logs.contains("opened a circle"), "{logs}");
    assert!(logs.contains("members=1"), "{logs}");
    for secret in ["Anastacia", "91827364000", "quokka", "lesson:"] {
        assert!(!logs.contains(secret), "{secret:?} in the logs:\n{logs}");
    }
    for line in logs.lines().filter(|line| line.contains("circle")) {
        for secret in ["round-trip-time", "account", "player"] {
            assert!(!line.contains(secret), "{line}");
        }
    }
}
