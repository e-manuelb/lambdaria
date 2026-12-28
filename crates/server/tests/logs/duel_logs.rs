//! What a duel leaves in the logs: counts, never a name or a question
//! (M6 Task 6, ADR 057).

use std::time::Duration;

use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::FRAME_WAIT;
use crate::support::duel::{
    Dueler, answer, duel_catalog, duel_server, duel_settings, entrant, play_round,
};

#[sqlx::test]
async fn a_duel_logs_counts_only(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let first = entrant(&pool, "Zuleide", Lang::Pt, 3).await;
    let second = entrant(&pool, "Ortolan", Lang::En, 3).await;
    let (_guard, logs) = capture();
    let (addr, duels) = duel_server(duel_settings(), &pool, catalog).await;
    let mut players = [
        Dueler::join(addr, &first).await,
        Dueler::join(addr, &second).await,
    ];
    duels.start([first.id, second.id], true).await.unwrap();

    let [a, b] = &mut players;
    a.started().await;
    b.started().await;
    let questions = [a.question().await, b.question().await];
    play_round(&mut players, &questions, [true, false]).await;
    let [a, b] = &mut players;
    let next = a.question().await;
    b.question().await;
    a.send(answer(&next, true)).await;
    a.send(ClientMsg::LeaveDuel).await;
    loop {
        if let ServerMsg::DuelOver { .. } = a.next().await {
            break;
        }
    }

    let text = logs.text();
    assert!(text.contains("duel counts"), "{text}");
    assert!(text.contains("started=1 finished=1 cancelled=0"), "{text}");
    for secret in ["QMARKER", "OMARKER", "WMARKER", "Zuleide", "Ortolan"] {
        assert!(!text.contains(secret), "{secret} reached the logs");
    }
}

#[sqlx::test]
async fn the_queue_logs_counts_only(pool: PgPool) {
    let catalog = duel_catalog(&pool).await;
    let first = entrant(&pool, "Zuleide", Lang::Pt, 3).await;
    let second = entrant(&pool, "Ortolan", Lang::En, 3).await;
    let (_guard, logs) = capture();
    let (addr, _duels) = duel_server(duel_settings(), &pool, catalog).await;
    let mut players = [
        Dueler::join(addr, &first).await,
        Dueler::join(addr, &second).await,
    ];
    let [a, b] = &mut players;
    a.queue().await;
    b.queue().await;
    let duel = a.found().await;
    b.found().await;
    a.send(ClientMsg::AcceptDuel { duel }).await;
    b.send(ClientMsg::AcceptDuel { duel }).await;
    a.started().await;
    b.started().await;
    // The queue's line is written just after the duel starts.
    let written = async {
        while !logs.text().contains("duel queue counts") {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    };
    tokio::time::timeout(FRAME_WAIT, written)
        .await
        .expect("the queue logs its counts");

    let text = logs.text();
    assert!(text.contains("offered=1 matched=1 waited_secs="), "{text}");
    for secret in ["QMARKER", "OMARKER", "Zuleide", "Ortolan"] {
        assert!(!text.contains(secret), "{secret} reached the logs");
    }
}
