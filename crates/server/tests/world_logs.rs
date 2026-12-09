//! The world's logs carry counts only: sails, refusals by reason and
//! places open, never an id, a name or an account's data (M4 Task 7,
//! ADR 040).
//!
//! A test binary of its own, like `tests/login_logs.rs` (which says why):
//! alone in its binary, the captured subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};

use lambdaria_shared::protocol::{ClientMsg, Lang, ServerMsg};
use lambdaria_shared::world::Place;
use sqlx::PgPool;

mod support;

use support::chat::{account, join, send};
use support::study::spawn_study_server;
use support::world::{
    ARENA_DOOR, java_catalog, jvm, next_own, sail_from_dock, walk_to, world_settings,
};

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
    }
}

#[sqlx::test]
async fn world_logs_have_no_ids(pool: PgPool) {
    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    // `#[sqlx::test]` runs on a single-thread runtime, so this thread's
    // subscriber sees the server and sqlx.
    let _guard = tracing::subscriber::set_default(subscriber);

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
