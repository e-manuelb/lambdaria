//! What a group fight leaves in the logs: counts, never a name, an id, a
//! question or a pick (M8 Task 7, ADR 062).

use std::cell::Cell;
use std::time::Duration;

use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::FRAME_WAIT;
use crate::support::group::{GOLEM, MARKERS, Raider, gather, group_catalog, play, start};
use crate::support::study::spawn_study_server;
use crate::support::world::world_settings;

#[sqlx::test]
async fn a_group_fight_logs_counts_only(pool: PgPool) {
    let catalog = group_catalog(&pool).await;
    // An id that no count can be taken for.
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 918273640001")
        .execute(&pool)
        .await
        .unwrap();
    let (_guard, logs) = capture();
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (first, second) = tokio::join!(
        Raider::join(addr, &pool, "Zuleide", "java"),
        Raider::join(addr, &pool, "Ortolan", "rust"),
    );
    let mut raiders = vec![first, second];
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    // The first answer is wrong, and all the others right.
    // Book ch. 15 (interior mutability): a `Cell` changes behind a shared
    // reference, as `play` takes a closure that may not change its own state.
    let first = Cell::new(true);
    play(&mut raiders, |_| !first.replace(false)).await;
    for raider in &mut raiders {
        raider.over().await;
        raider.lobby().await;
    }
    // The fight's last line is written before anyone hears of its end.
    let text = logs.text();

    // Nowhere in the logs, whoever wrote them.
    for secret in MARKERS.iter().chain(&["Zuleide", "Ortolan"]) {
        assert!(!text.contains(secret), "{secret} reached the logs");
    }
    // The group's own lines, whole after the name of their module: no word
    // but these, and no number but the counts.
    let own: Vec<&str> = text
        .lines()
        .filter(|line| line.contains("boss group"))
        .collect();
    let expected = [
        "group: opened a boss group groups=1",
        "group::fight: started a boss group fight players=2",
        "group::fight: ended a boss group fight end=\"won\" players=2 passed=0",
    ];
    assert_eq!(own.len(), expected.len(), "{own:?}");
    for (line, expected) in own.iter().zip(expected) {
        assert!(line.ends_with(expected), "{line:?} is not {expected:?}");
        for raider in &raiders {
            let account = raider.account.expect("an account").to_string();
            assert!(!line.contains(&account), "{line:?} names an account");
        }
    }

    // A fight nobody finishes says so.
    start(&mut raiders).await;
    drop(raiders);
    let written = async {
        while !logs.text().contains("end=\"abandoned\" players=2") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(FRAME_WAIT, written)
        .await
        .expect("the abandoned fight is counted");
}
