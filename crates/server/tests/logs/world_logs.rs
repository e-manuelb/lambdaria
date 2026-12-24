//! The world's logs carry counts only: sails, refusals by reason and
//! places open, never an id, a name or an account's data (M4 Task 7,
//! ADR 040).

use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use lambdaria_shared::world::Place;
use sqlx::PgPool;

use crate::support::capture::capture;
use crate::support::chat::{account, join, send};
use crate::support::study::spawn_study_server;
use crate::support::world::{
    ARENA_DOOR, java_catalog, jvm, next_own, sail_from_dock, walk_to, world_settings,
};

#[sqlx::test]
async fn world_logs_have_no_ids(pool: PgPool) {
    let (_guard, captured) = capture();

    const NAME: &str = "Zephyrine";
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (account_id, cookie) = account(&pool, NAME, Lang::Pt, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::Pt).await;
    let player_id = ada.id;

    // A refusal by reason, a sail, a refused arena door, a sail back.
    send(&mut ada, ClientMsg::Sail { to: jvm() }).await;
    assert!(matches!(
        next_own(&mut ada).await,
        ServerMsg::SailRefused { .. }
    ));
    assert!(matches!(
        next_own(&mut ada).await,
        ServerMsg::Corrected { .. }
    ));
    sail_from_dock(&mut ada, jvm()).await;
    walk_to(&mut ada, ARENA_DOOR).await;
    send(&mut ada, ClientMsg::UseDoor).await;
    assert!(matches!(
        next_own(&mut ada).await,
        ServerMsg::DoorRefused { .. }
    ));
    assert!(matches!(
        next_own(&mut ada).await,
        ServerMsg::Corrected { .. }
    ));
    sail_from_dock(&mut ada, Place::Plaza).await;
    ada.client.close(None).await.unwrap();
    drop(ada);
    // Let the connection end and log its counts.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;

    let logs = captured.text();
    assert!(logs.contains("world counts"), "{logs}");
    assert!(logs.contains("sails=2"), "{logs}");
    assert!(logs.contains("sail_not_at_dock=1"), "{logs}");
    assert!(logs.contains("door_locked=1"), "{logs}");
    assert!(logs.contains("opened a place"), "{logs}");
    assert!(!logs.contains(NAME), "no name in the logs");
    assert!(!logs.contains("java/jvm"), "no island key");
    assert!(
        !logs.contains(&format!("account={account_id}"))
            && !logs.contains(&format!("account_id={account_id}")),
        "no account id"
    );
    assert!(
        !logs.contains(&format!("id={}", player_id.0))
            && !logs.contains(&format!("player={}", player_id.0)),
        "no player id"
    );
    let token = cookie.split_once('=').unwrap().1;
    assert!(!logs.contains(token), "no session token");
}
