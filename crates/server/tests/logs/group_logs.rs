//! What a group fight leaves in the logs: counts, never a name, an id, a
//! question or a pick (M8 Task 7, ADR 062).

use std::cell::Cell;
use std::time::Duration;

use lambdaria_server::Settings;
use lambdaria_shared::protocol::ServerMsg;
use sqlx::PgPool;

use crate::support::capture::{Captured, capture};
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
    // And one they lose.
    start(&mut raiders).await;
    play(&mut raiders, |_| false).await;
    for raider in &mut raiders {
        raider.over().await;
        raider.lobby().await;
    }
    // A fight's last line is written before anyone hears of its end.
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
        "group::fight: started a boss group fight players=2",
        "group::fight: ended a boss group fight end=\"lost\" players=2 passed=0",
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
    written(&logs, "end=\"abandoned\" players=2 passed=0").await;
}

/// Waits until the logs have `line`.
async fn written(logs: &Captured, line: &str) {
    let found = async {
        while !logs.text().contains(line) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    let found = tokio::time::timeout(FRAME_WAIT, found).await;
    assert!(found.is_ok(), "{line:?} is not in the logs");
}

/// The turns whose time ended are counted. One player leaves after the first,
/// and the other one, alone, has no clock. That is one turn, or two if the
/// machine is slow: the line says as many as the player heard of.
#[sqlx::test]
async fn a_missed_turn_is_counted_in_the_logs(pool: PgPool) {
    let catalog = group_catalog(&pool).await;
    let (_guard, logs) = capture();
    let settings = Settings {
        group_turn: Duration::from_secs(3),
        ..world_settings()
    };
    let addr = spawn_study_server(settings, Some(pool.clone()), Some(catalog)).await;
    let (first, second) = tokio::join!(
        Raider::join(addr, &pool, "Zuleide", "java"),
        Raider::join(addr, &pool, "Ortolan", "java"),
    );
    let mut raiders = vec![first, second];
    gather(&mut raiders, GOLEM).await;
    start(&mut raiders).await;
    let mut stays = raiders.pop().expect("two players");
    raiders[0]
        .until(|msg| matches!(msg, ServerMsg::GroupPassed { .. }))
        .await;
    drop(raiders);
    let mut passed = 0;
    loop {
        match stays.next().await {
            ServerMsg::GroupPassed { .. } => passed += 1,
            ServerMsg::GroupState { members, .. } if members.len() == 1 => break,
            ServerMsg::GroupRefused { reason, .. } => panic!("out of the group: {reason:?}"),
            _ => {}
        }
    }
    assert!(passed > 0);
    drop(stays);
    let line = format!("end=\"abandoned\" players=2 passed={passed}");
    written(&logs, &line).await;
}
