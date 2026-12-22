//! Islands and arenas as rooms of a plaza, sailing and the gated arena
//! door (M4 Task 7, ADR 040), played over the WebSocket.
//!
//! The server runs on a fixture plaza with a dock
//! (`tests/fixtures/plaza-dock.map`, through `Settings::maps`) next to the
//! built-in JVM island and arena; the real plaza gets its boat in Task 10.
//! The content is synthetic (`tests/fixtures/java` over the study and boss
//! fixtures, ADR 004). The tests need a PostgreSQL through `DATABASE_URL`,
//! as in `tests/it/study.rs`, for the catalog and the accounts.
//!
//! Sailing to a language track's island also switches an account's track
//! (M4 Task 8, the plan's open question 13).
//!
//! Every island without a map of its own is played on the generic island
//! and arena (M4 Task 17); two of the tests here check that over the real
//! `content/` tree, so a content PR that adds a master past the generic
//! island's spots fails CI and calls for the island's own map.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

use futures_util::{SinkExt, StreamExt};
use lambdaria_server::Settings;
use lambdaria_server::progress;
use lambdaria_shared::content::{BossId, IslandRef};
use lambdaria_shared::map::maps;
use lambdaria_shared::progress::{ChapterProgress, Missing};
use lambdaria_shared::protocol::{
    ClientMsg, ErrorCode, Lang, RoomKind, RoomName, SailRefusal, ServerMsg, SlotView, TilePos,
    encode,
};
use lambdaria_shared::world::{Barred, Place, map_of};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;

use crate::support;
use crate::support::chat::{
    Player, account, assert_no_chat_pending, join, next_chat, next_msg, say, send,
};
use crate::support::study::{m, slot, spawn_study_server};
use crate::support::world::{
    ARENA_DOOR, ARENA_DOOR_FRONT, ARENA_ENTRY, ARENA_EXIT, ISLAND_SPAWN, JVM_MASTER, PLAZA_DOCK,
    PLAZA_SPAWN, island, java_catalog, jvm, locked_catalog, me_track, next_own, play_jvm_master,
    sail, sail_from_dock, variants_catalog, walk_to, welcomed, world_settings,
};

fn island_room(n: u32, lang: Lang) -> RoomName {
    RoomName {
        key: RoomKind::Island,
        n,
        lang,
        place: Some(island("java/jvm")),
    }
}

fn plaza_room(n: u32, lang: Lang) -> RoomName {
    RoomName {
        key: RoomKind::Plaza,
        n,
        lang,
        place: None,
    }
}

/// Sends a `Sail` and returns the refusal, with the `Corrected` that
/// follows a `NotAtDock`.
async fn sail_refused(player: &mut Player, to: Place) -> (SailRefusal, Option<TilePos>) {
    send(player, ClientMsg::Sail { to }).await;
    let reason = match next_own(player).await {
        ServerMsg::SailRefused { reason } => reason,
        other => panic!("expected SailRefused, got {other:?}"),
    };
    let corrected = if reason == SailRefusal::NotAtDock {
        match next_own(player).await {
            ServerMsg::Corrected { pos, .. } => Some(pos),
            other => panic!("expected Corrected after NotAtDock, got {other:?}"),
        }
    } else {
        None
    };
    (reason, corrected)
}

/// Checks the player is still in the plaza: a click on grass the island
/// does not have (its corner is water) is walked.
async fn assert_in_plaza(player: &mut Player) {
    let grass = TilePos { x: 0, y: 0 };
    send(player, ClientMsg::MoveTo { to: grass }).await;
    loop {
        match support::chat::next_msg(&mut player.client).await {
            ServerMsg::Walk { id, .. } if id == player.id => return,
            msg @ (ServerMsg::Corrected { .. } | ServerMsg::Welcome { .. }) => {
                panic!("expected a walk in the plaza, got {msg:?}")
            }
            _ => {}
        }
    }
}

/// Stores the JVM's first master as done for `account`: what its arena
/// needs.
async fn jvm_master_done(pool: &PgPool, account: i64) {
    let chapters = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(pool, account, &m(JVM_MASTER), chapters, None)
        .await
        .unwrap();
}

/// From the island spawn to the arena door, and through it.
async fn into_the_arena(player: &mut Player) -> RoomName {
    walk_to(player, ARENA_DOOR).await;
    send(player, ClientMsg::UseDoor).await;
    welcomed(player).await
}

#[sqlx::test]
async fn sail_from_dock_reaches_island_spawn(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    let mut other = join(addr, None, Lang::En).await;
    assert_eq!(guest.pos, PLAZA_SPAWN);
    let id = guest.id;

    let room = sail_from_dock(&mut guest, jvm()).await;
    assert_eq!(room, island_room(1, Lang::En));
    assert_eq!(
        guest.pos, ISLAND_SPAWN,
        "the boat drops players at the spawn"
    );
    assert_eq!(guest.id, id, "the same player");
    // The plaza saw the sailor leave.
    loop {
        if let ServerMsg::Left { id: left } = support::chat::next_msg(&mut other.client).await {
            assert_eq!(left, id);
            break;
        }
    }
}

#[sqlx::test]
async fn sail_away_from_dock_is_refused(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;

    let (reason, corrected) = sail_refused(&mut guest, jvm()).await;
    assert_eq!(reason, SailRefusal::NotAtDock);
    assert_eq!(corrected, Some(PLAZA_SPAWN));
    assert_in_plaza(&mut guest).await;
}

#[sqlx::test]
async fn sail_mid_walk_is_refused(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;

    // The walk to the dock takes 750 ms; the sail comes at once.
    send(&mut guest, ClientMsg::MoveTo { to: PLAZA_DOCK }).await;
    let (reason, corrected) = sail_refused(&mut guest, jvm()).await;
    assert_eq!(reason, SailRefusal::NotAtDock);
    assert_eq!(corrected, Some(PLAZA_DOCK), "where the walk ends");
    assert_in_plaza(&mut guest).await;
}

#[sqlx::test]
async fn guest_sails_only_to_first_islands(pool: PgPool) {
    // JVM first: a guest sails there. Spring and the core's second island
    // have a map (the generic one, M4 Task 17) but are no track's first
    // island, so a guest is told to sign in.
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    walk_to(&mut guest, PLAZA_DOCK).await;
    for (to, why) in [
        (
            Place::Island(island("java/spring")),
            SailRefusal::SignInToPlay,
        ),
        (
            Place::Island(island("core/algorithms")),
            SailRefusal::SignInToPlay,
        ),
        (
            Place::Island(island("java/nowhere")),
            SailRefusal::UnknownIsland,
        ),
    ] {
        assert_eq!(sail_refused(&mut guest, to).await, (why, None));
    }
    assert_eq!(sail(&mut guest, jvm()).await, island_room(1, Lang::En));

    // JVM second: the only island with a map is not a first island, and
    // a guest is told to sign in, from the dock or not.
    let catalog = locked_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    assert_eq!(
        sail_refused(&mut guest, jvm()).await,
        (SailRefusal::SignInToPlay, None)
    );
    walk_to(&mut guest, PLAZA_DOCK).await;
    assert_eq!(
        sail_refused(&mut guest, jvm()).await,
        (SailRefusal::SignInToPlay, None)
    );
    assert_in_plaza(&mut guest).await;
}

#[sqlx::test]
async fn locked_island_refused_with_missing(pool: PgPool) {
    let catalog = locked_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (_, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    walk_to(&mut ada, PLAZA_DOCK).await;

    // Spring, before JVM, has no bosses: nothing to beat opens JVM.
    assert_eq!(
        sail_refused(&mut ada, jvm()).await,
        (
            SailRefusal::Locked(Missing::IslandLocked(island("java/jvm"))),
            None
        )
    );
    assert_in_plaza(&mut ada).await;
}

#[sqlx::test]
async fn sail_back_lands_on_plaza_dock(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::Pt).await;
    sail_from_dock(&mut guest, jvm()).await;

    // From the island spawn, not on the boat's front tile: refused.
    assert_eq!(
        sail_refused(&mut guest, Place::Plaza).await,
        (SailRefusal::NotAtDock, Some(ISLAND_SPAWN))
    );
    let room = sail_from_dock(&mut guest, Place::Plaza).await;
    assert_eq!(
        room,
        plaza_room(1, Lang::Pt),
        "the plaza the guest came from"
    );
    assert_eq!(guest.pos, PLAZA_DOCK, "back on the dock, not the spawn");
}

#[sqlx::test]
async fn places_count_in_plaza_cap(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let settings = Settings {
        plaza_cap: 2,
        ..world_settings()
    };
    let addr = spawn_study_server(settings, Some(pool), Some(catalog)).await;
    let mut a = join(addr, None, Lang::Pt).await;
    let b = join(addr, None, Lang::Pt).await;
    assert_eq!(b.room, plaza_room(1, Lang::Pt));
    assert_eq!(
        sail_from_dock(&mut a, jvm()).await,
        island_room(1, Lang::Pt)
    );

    // Plaza 1 holds one guest on its square and one on its island: full.
    let c = join(addr, None, Lang::Pt).await;
    assert_eq!(c.room, plaza_room(2, Lang::Pt));
}

#[sqlx::test]
async fn island_of_plaza_2_is_its_own_room(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let settings = Settings {
        plaza_cap: 1,
        ..world_settings()
    };
    let addr = spawn_study_server(settings, Some(pool), Some(catalog)).await;
    let mut a = join(addr, None, Lang::Pt).await;
    assert_eq!(
        sail_from_dock(&mut a, jvm()).await,
        island_room(1, Lang::Pt)
    );

    let mut b = join(addr, None, Lang::Pt).await;
    assert_eq!(b.room, plaza_room(2, Lang::Pt));
    send(&mut b, ClientMsg::MoveTo { to: PLAZA_DOCK }).await;
    walk_to_settled(&mut b).await;
    send(&mut b, ClientMsg::Sail { to: jvm() }).await;
    let (room, players) = loop {
        if let ServerMsg::Welcome { room, players, .. } = next_own(&mut b).await {
            break (room, players);
        }
    };
    assert_eq!(room, island_room(2, Lang::Pt));
    assert_eq!(players.len(), 1, "Plaza 2's island has only its own guest");
    assert_eq!(players[0].id, b.id);
    // Plaza 1's island heard nothing of it.
    send(&mut a, ClientMsg::Ping { nonce: 7 }).await;
    assert_eq!(next_own(&mut a).await, ServerMsg::Pong { nonce: 7 });
}

/// Waits out a walk to the plaza's dock started by the caller (the
/// `Walk` is read and the time it takes slept).
async fn walk_to_settled(player: &mut Player) {
    loop {
        if let ServerMsg::Walk { id, path } = support::chat::next_msg(&mut player.client).await
            && id == player.id
        {
            let ms = lambdaria_shared::path::walk_ms(player.pos, &path);
            tokio::time::sleep(Duration::from_millis(ms + 150)).await;
            player.pos = *path.last().unwrap();
            return;
        }
    }
}

#[sqlx::test]
async fn arena_door_refused_until_masters_done(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    sail_from_dock(&mut ada, jvm()).await;
    walk_to(&mut ada, ARENA_DOOR).await;

    send(&mut ada, ClientMsg::UseDoor).await;
    assert_eq!(
        next_own(&mut ada).await,
        ServerMsg::DoorRefused {
            reason: Barred::Locked(Missing::Masters(vec![m(JVM_MASTER)]))
        }
    );
    match next_own(&mut ada).await {
        ServerMsg::Corrected { pos, .. } => assert_eq!(pos, ARENA_DOOR),
        other => panic!("expected Corrected, got {other:?}"),
    }

    // Done in another tab: the door reads the progress again.
    jvm_master_done(&pool, id).await;
    send(&mut ada, ClientMsg::UseDoor).await;
    let room = welcomed(&mut ada).await;
    assert_eq!(room.key, RoomKind::Arena);
    assert_eq!(room.place, Some(island("java/jvm")));
    assert_eq!(ada.pos, ARENA_ENTRY);
}

#[sqlx::test]
async fn arena_door_opens_for_guest_on_jvm(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    play_jvm_master(&mut guest).await;
    sail_from_dock(&mut guest, jvm()).await;

    let room = into_the_arena(&mut guest).await;
    assert_eq!(
        room,
        RoomName {
            key: RoomKind::Arena,
            n: 1,
            lang: Lang::En,
            place: Some(island("java/jvm")),
        }
    );
    assert_eq!(guest.pos, ARENA_ENTRY);
}

#[sqlx::test]
async fn arena_exit_returns_to_island_door(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "Ada", Lang::Pt, 0).await;
    jvm_master_done(&pool, id).await;
    let mut ada = join(addr, Some(&cookie), Lang::Pt).await;
    sail_from_dock(&mut ada, jvm()).await;
    assert_eq!(into_the_arena(&mut ada).await.key, RoomKind::Arena);

    walk_to(&mut ada, ARENA_EXIT).await;
    send(&mut ada, ClientMsg::UseDoor).await;
    let room = welcomed(&mut ada).await;
    assert_eq!(room, island_room(1, Lang::Pt), "the same island");
    assert_eq!(ada.pos, ARENA_DOOR_FRONT, "in front of the arena door");
}

#[sqlx::test]
async fn places_dropped_with_plaza(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let settings = Settings {
        plaza_cap: 1,
        empty_plaza_ttl: Duration::from_millis(50),
        ..world_settings()
    };
    let addr = spawn_study_server(settings, Some(pool), Some(catalog)).await;
    let _a = join(addr, None, Lang::Pt).await;
    let mut b = join(addr, None, Lang::Pt).await;
    assert_eq!(b.room, plaza_room(2, Lang::Pt));
    sail_from_dock(&mut b, jvm()).await;
    let b_id = b.id;
    drop(b);

    // Plaza 2 empties, and is dropped with its island after the TTL.
    tokio::time::sleep(Duration::from_millis(300)).await;
    let mut c = join(addr, None, Lang::Pt).await;
    assert_eq!(c.room, plaza_room(2, Lang::Pt), "a new Plaza 2");
    walk_to(&mut c, PLAZA_DOCK).await;
    send(&mut c, ClientMsg::Sail { to: jvm() }).await;
    let players = loop {
        if let ServerMsg::Welcome { room, players, .. } = next_own(&mut c).await {
            assert_eq!(room, island_room(2, Lang::Pt));
            break players;
        }
    };
    assert!(
        players.iter().all(|p| p.id != b_id),
        "nothing of the old island is left"
    );
    assert_eq!(players.len(), 1);
}

#[sqlx::test]
async fn reconnect_lands_in_plaza(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (_, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    sail_from_dock(&mut ada, jvm()).await;
    ada.client.close(None).await.unwrap();
    drop(ada);

    let ada = join(addr, Some(&cookie), Lang::En).await;
    assert_eq!(ada.room, plaza_room(1, Lang::En));
    assert_eq!(ada.pos, PLAZA_SPAWN);

    let mut guest = join(addr, None, Lang::En).await;
    sail_from_dock(&mut guest, jvm()).await;
    drop(guest);
    let guest = join(addr, None, Lang::En).await;
    assert_eq!(guest.room, plaza_room(1, Lang::En));
}

#[sqlx::test]
async fn chat_on_island_stays_on_island(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (_, ana) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let (_, cai) = account(&pool, "Caio", Lang::Pt, 0).await;
    let mut a = join(addr, Some(&ana), Lang::Pt).await;
    let mut b = join(addr, Some(&bia), Lang::Pt).await;
    let mut c = join(addr, Some(&cai), Lang::Pt).await;
    sail_from_dock(&mut a, jvm()).await;
    sail_from_dock(&mut b, jvm()).await;

    say(&mut a, "on the island").await;
    for player in [&mut a, &mut b] {
        assert!(matches!(
            next_chat(&mut player.client).await,
            ServerMsg::Said { .. }
        ));
    }
    assert_no_chat_pending(&mut c).await;

    let (room,): (String,) = sqlx::query_as("SELECT room FROM messages")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(room, "island:java/jvm:pt:1");
}

#[sqlx::test]
async fn start_boss_still_works_from_plaza(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    play_jvm_master(&mut guest).await;

    // The "Lessons" shortcut: the boss starts from the plaza, nowhere near
    // the arena (M3 rules, ADR 040).
    send(
        &mut guest,
        ClientMsg::StartBoss {
            boss: BossId::new("jvm-golem").unwrap(),
        },
    )
    .await;
    let started = next_own(&mut guest).await;
    assert!(
        matches!(started, ServerMsg::BossStarted { .. }),
        "{started:?}"
    );
    assert_eq!(guest.room, plaza_room(1, Lang::En));
}

#[sqlx::test]
async fn sail_flood_closes_with_1008(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let settings = Settings {
        over_limit_close_after: Duration::from_millis(500),
        ..world_settings()
    };
    let addr = spawn_study_server(settings, Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;

    // Sailing shares the movement bucket: over it, `SlowDown`...
    let sail = encode(&ClientMsg::Sail { to: jvm() });
    for _ in 0..30 {
        guest
            .client
            .send(Message::text(sail.clone()))
            .await
            .unwrap();
    }
    let mut slow = 0;
    for _ in 0..30 {
        match next_own(&mut guest).await {
            ServerMsg::SailRefused {
                reason: SailRefusal::SlowDown,
            } => slow += 1,
            ServerMsg::SailRefused {
                reason: SailRefusal::NotAtDock,
            }
            | ServerMsg::Corrected { .. } => {}
            other => panic!("unexpected {other:?}"),
        }
        if slow > 0 {
            break;
        }
    }
    assert!(slow > 0, "a flood is told to slow down");

    // ...and a flood that keeps going is closed with 1008.
    let started = Instant::now();
    loop {
        assert!(started.elapsed() < Duration::from_secs(5), "never closed");
        let _ = guest.client.send(Message::text(sail.clone())).await;
        match tokio::time::timeout(Duration::from_millis(20), guest.client.next()).await {
            Ok(Some(Ok(Message::Close(Some(frame))))) => {
                assert_eq!(frame.code, CloseCode::Policy);
                break;
            }
            Ok(Some(Ok(_))) | Err(_) => {}
            Ok(other) => panic!("expected a close frame, got {other:?}"),
        }
    }
}

/// Sailing to an arena is never a boat trip: the arena is behind its
/// island's door. The message is malformed for this server.
#[sqlx::test]
async fn sail_to_an_arena_is_a_bad_message(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    play_jvm_master(&mut guest).await;
    walk_to(&mut guest, PLAZA_DOCK).await;
    send(
        &mut guest,
        ClientMsg::Sail {
            to: Place::Arena(island("java/jvm")),
        },
    )
    .await;
    assert_eq!(
        next_own(&mut guest).await,
        ServerMsg::Error {
            code: ErrorCode::BadMessage
        }
    );
    assert_in_plaza(&mut guest).await;
}

/// The track stored for `account` (the M2 column `/me` reads).
async fn stored_track(pool: &PgPool, account: i64) -> Option<String> {
    sqlx::query_scalar("SELECT track FROM accounts WHERE id = $1")
        .bind(account)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Every account and its stored track, by id.
async fn all_tracks(pool: &PgPool) -> Vec<(i64, Option<String>)> {
    sqlx::query_as("SELECT id, track FROM accounts ORDER BY id")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// Waits until the server has handled everything `player` sent: a sail
/// to an island no outline has is refused only after the messages before
/// it, so the write that follows an accepted sail is done by then.
async fn settled(player: &mut Player) {
    let nowhere = Place::Island(island("java/nowhere"));
    assert_eq!(
        sail_refused(player, nowhere).await,
        (SailRefusal::UnknownIsland, None)
    );
}

#[sqlx::test]
async fn sail_to_track_island_sets_track(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    // The test accounts are made on the Rust track.
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    assert_eq!(me_track(addr, &cookie).await.as_deref(), Some("rust"));
    let mut ada = join(addr, Some(&cookie), Lang::En).await;

    assert_eq!(
        sail_from_dock(&mut ada, jvm()).await,
        island_room(1, Lang::En)
    );
    settled(&mut ada).await;
    assert_eq!(stored_track(&pool, id).await.as_deref(), Some("java"));
    assert_eq!(me_track(addr, &cookie).await.as_deref(), Some("java"));
}

#[sqlx::test]
async fn sail_to_core_keeps_track(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    walk_to(&mut ada, PLAZA_DOCK).await;

    // The core's first island, on the generic map (M4 Task 17): the core
    // is no track of its own, so the track stays.
    let core = Place::Island(island("core/networking"));
    assert_eq!(sail(&mut ada, core).await.key, RoomKind::Island);
    sail_from_dock(&mut ada, Place::Plaza).await;
    settled(&mut ada).await;
    assert_eq!(stored_track(&pool, id).await.as_deref(), Some("rust"));

    // To Java and back (she is back on the plaza's dock): the plaza is no
    // track, so Java stays.
    sail(&mut ada, jvm()).await;
    sail_from_dock(&mut ada, Place::Plaza).await;
    settled(&mut ada).await;
    assert_eq!(stored_track(&pool, id).await.as_deref(), Some("java"));
    assert_eq!(me_track(addr, &cookie).await.as_deref(), Some("java"));
}

#[sqlx::test]
async fn refused_sail_keeps_track(pool: PgPool) {
    // Away from the dock: `NotAtDock`, from the room.
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    let (reason, _) = sail_refused(&mut ada, jvm()).await;
    assert_eq!(reason, SailRefusal::NotAtDock);
    settled(&mut ada).await;
    assert_eq!(stored_track(&pool, id).await.as_deref(), Some("rust"));
    drop(ada);

    // At the dock but locked: `Locked`, from the rule.
    let catalog = locked_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    walk_to(&mut ada, PLAZA_DOCK).await;
    let (reason, _) = sail_refused(&mut ada, jvm()).await;
    assert!(matches!(reason, SailRefusal::Locked(_)), "{reason:?}");
    settled(&mut ada).await;
    assert_eq!(stored_track(&pool, id).await.as_deref(), Some("rust"));
}

#[sqlx::test]
async fn guest_sail_stores_nothing(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    account(&pool, "Ada", Lang::En, 0).await;
    let before = all_tracks(&pool).await;
    let mut guest = join(addr, None, Lang::En).await;

    assert_eq!(
        sail_from_dock(&mut guest, jvm()).await,
        island_room(1, Lang::En)
    );
    settled(&mut guest).await;
    assert_eq!(all_tracks(&pool).await, before, "no row written or added");
}

/// Starts chapter 1 of `cents` (the variant fixtures) and opens its trap:
/// the code and its language, as this player's track picks them.
async fn cents_trap(player: &mut Player) -> (String, String) {
    send(
        player,
        ClientMsg::StartChapter {
            master: m("cents"),
            chapter: 1,
        },
    )
    .await;
    let started = next_own(player).await;
    assert!(
        matches!(started, ServerMsg::ChapterStarted { .. }),
        "{started:?}"
    );
    send(
        player,
        ClientMsg::OpenSlot {
            slot: slot("c1-trap"),
        },
    )
    .await;
    match next_own(player).await {
        ServerMsg::SlotOpened {
            view: SlotView::Trap { code, lang, .. },
            ..
        } => (code, lang),
        other => panic!("expected the trap, got {other:?}"),
    }
}

#[sqlx::test]
async fn variant_follows_new_track_next_chapter(pool: PgPool) {
    let catalog = variants_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (_, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut ada = join(addr, Some(&cookie), Lang::En).await;

    // On the Rust track: the Rust variant.
    let (code, lang) = cents_trap(&mut ada).await;
    assert!(code.starts_with("fn main()"), "{code}");
    assert_eq!(lang, "rust");

    // Sailing to Java's archipelago: the next chapter, on the same
    // connection, shows the Java originals, and so does `/me`.
    sail_from_dock(&mut ada, jvm()).await;
    let (code, lang) = cents_trap(&mut ada).await;
    assert!(code.starts_with("long a = 150;"), "{code}");
    assert_eq!(lang, "java");
    assert_eq!(me_track(addr, &cookie).await.as_deref(), Some("java"));

    // And on a new connection, read from the stored track.
    drop(ada);
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    let (_, lang) = cents_trap(&mut ada).await;
    assert_eq!(lang, "java");
}

/// The QA demo (M4 Task 7): a guest's whole tour over the WebSocket, with
/// a transcript of what it sent and what decided each step. Ignored in
/// the normal run; `m4-t7-tools/run-demo.sh` runs it with `--ignored` and
/// `LAMBDARIA_DEMO_OUT` set to where the transcript goes (printed
/// otherwise). The real server cannot load the fixture plaza with a dock,
/// so the demo drives the same server the tests do.
#[sqlx::test]
#[ignore = "the QA demo; run it with --ignored"]
async fn qa_demo_guest_world_tour(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let pool2 = pool.clone();
    let addr = spawn_study_server(world_settings(), Some(pool), Some(catalog)).await;
    let mut log: Vec<String> = Vec::new();
    // Book ch. 8 (strings): `format!` builds each line; `encode` gives the
    // exact JSON frame the client sends.
    let mut note = |line: String| {
        println!("{line}");
        log.push(line);
    };
    let room_json = |room: &RoomName| serde_json::to_string(room).unwrap();

    let mut guest = join(addr, None, Lang::En).await;
    note(format!(
        "guest joined {} at {:?}",
        room_json(&guest.room),
        guest.pos
    ));
    note("plays chapter 1 of java-code-to-jvm (the JVM arena's requirement)".to_string());
    play_jvm_master(&mut guest).await;

    note(format!("walks to the plaza dock front tile {PLAZA_DOCK:?}"));
    walk_to(&mut guest, PLAZA_DOCK).await;
    note(format!("> {}", encode(&ClientMsg::Sail { to: jvm() })));
    let room = sail(&mut guest, jvm()).await;
    note(format!(
        "< welcome {} at {:?} (island spawn)",
        room_json(&room),
        guest.pos
    ));

    note(format!("walks to the arena door {ARENA_DOOR:?}"));
    walk_to(&mut guest, ARENA_DOOR).await;
    note(format!("> {}", encode(&ClientMsg::UseDoor)));
    send(&mut guest, ClientMsg::UseDoor).await;
    let room = welcomed(&mut guest).await;
    note(format!(
        "< welcome {} at {:?} (inside the arena)",
        room_json(&room),
        guest.pos
    ));

    note(format!("walks to the arena's way out {ARENA_EXIT:?}"));
    walk_to(&mut guest, ARENA_EXIT).await;
    note(format!("> {}", encode(&ClientMsg::UseDoor)));
    send(&mut guest, ClientMsg::UseDoor).await;
    let room = welcomed(&mut guest).await;
    note(format!(
        "< welcome {} at {:?} (in front of the arena door)",
        room_json(&room),
        guest.pos
    ));

    note("walks to the island's boat and sails back".to_string());
    note(format!(
        "> {}",
        encode(&ClientMsg::Sail { to: Place::Plaza })
    ));
    let room = sail_from_dock(&mut guest, Place::Plaza).await;
    note(format!(
        "< welcome {} at {:?} (the plaza dock)",
        room_json(&room),
        guest.pos
    ));

    for to in [
        Place::Island(island("java/spring")),
        Place::Island(island("java/nowhere")),
    ] {
        let sent = ClientMsg::Sail { to: to.clone() };
        note(format!("> {}", encode(&sent)));
        send(&mut guest, sent).await;
        let refused = next_own(&mut guest).await;
        note(format!("< {}", encode(&refused)));
    }
    assert_in_plaza(&mut guest).await;
    note("still in the plaza".to_string());

    // Spring is the Java track's second island, so a guest is told to
    // sign in. The same rule on JVM itself, on content where it is the
    // track's second island.
    note("--- a second server: content with java/spring first, java/jvm second".to_string());
    let catalog = locked_catalog(&pool2).await;
    let addr = spawn_study_server(world_settings(), Some(pool2), Some(catalog)).await;
    let mut guest = join(addr, None, Lang::En).await;
    walk_to(&mut guest, PLAZA_DOCK).await;
    let sent = ClientMsg::Sail { to: jvm() };
    note(format!("> {}", encode(&sent)));
    send(&mut guest, sent).await;
    let refused = next_own(&mut guest).await;
    note(format!("< {}", encode(&refused)));

    if let Ok(path) = std::env::var("LAMBDARIA_DEMO_OUT") {
        std::fs::write(path, log.join("\n") + "\n").unwrap();
    }
}

/// The QA demo of M4 Task 8: an account on the Rust track sails to
/// `java/jvm`, and then a core chapter shows the Java variant and `/me`
/// answers `java`. Ignored in the normal run; run it with `--ignored` and
/// `LAMBDARIA_DEMO_OUT` set to where the transcript goes (printed
/// otherwise). The real plaza got its boat only in Task 10, so the demo
/// drives the same server
/// (real `/ws`, real `/me` over HTTP, real Postgres) the tests do.
#[sqlx::test]
#[ignore = "the QA demo; run it with --ignored"]
async fn qa_demo_account_sails_to_java(pool: PgPool) {
    let catalog = variants_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    let mut log: Vec<String> = Vec::new();
    let mut note = |line: String| {
        println!("{line}");
        log.push(line);
    };

    note(format!(
        "GET /me -> track {:?}",
        me_track(addr, &cookie).await
    ));
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    note(format!("account joined at {:?}", ada.pos));
    let (code, lang) = cents_trap(&mut ada).await;
    note(format!(
        "core chapter cents/1, trap: lang {lang:?}, first line {:?}",
        code.lines().next().unwrap_or_default()
    ));

    note(format!("walks to the plaza dock front tile {PLAZA_DOCK:?}"));
    walk_to(&mut ada, PLAZA_DOCK).await;
    note(format!("> {}", encode(&ClientMsg::Sail { to: jvm() })));
    let room = sail(&mut ada, jvm()).await;
    note(format!(
        "< welcome {} at {:?}",
        serde_json::to_string(&room).unwrap(),
        ada.pos
    ));

    let (code, lang) = cents_trap(&mut ada).await;
    note(format!(
        "core chapter cents/1 again, trap: lang {lang:?}, first line {:?}",
        code.lines().next().unwrap_or_default()
    ));
    note(format!(
        "GET /me -> track {:?}",
        me_track(addr, &cookie).await
    ));
    note(format!(
        "accounts.track in Postgres -> {:?}",
        stored_track(&pool, id).await
    ));

    if let Ok(path) = std::env::var("LAMBDARIA_DEMO_OUT") {
        std::fs::write(path, log.join("\n") + "\n").unwrap();
    }
}

/// The real `content/` tree of the repository, as the importer reads it.
fn real_content() -> lambdaria_content::lesson::ContentTree {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    lambdaria_content::lesson::load_tree(&root)
        .unwrap_or_else(|errors| panic!("content/ does not load: {errors:?}"))
}

/// Every island of the real content, with its number of masters.
// Book ch. 8 (collections): a `BTreeMap` keeps the islands sorted, so a
// failure lists them in the same order every run.
fn real_islands() -> BTreeMap<IslandRef, usize> {
    let tree = real_content();
    let mut islands = BTreeMap::new();
    for island in tree.tracks.iter().flat_map(|track| &track.islands) {
        let key = IslandRef::try_from(island.key()).expect("a valid island key");
        islands.insert(key, island.masters.len());
    }
    islands
}

/// Every island of the real content has a built-in map, and so does its
/// arena: no island answers `no_map` any more (M4 Task 17).
#[test]
fn every_island_has_a_map() {
    let islands = real_islands();
    assert!(islands.len() > 20, "the real content has {}", islands.len());
    for island in islands.keys() {
        for place in [Place::Island(island.clone()), Place::Arena(island.clone())] {
            let id = map_of(&place).unwrap_or_else(|| panic!("{place:?} has no map"));
            assert!(
                maps().get(id).is_some(),
                "{place:?}: map {id:?} is not built in"
            );
        }
    }
}

/// Every island of the real content has at least as many master spots on
/// its map as it has masters: the k-th master stands on the k-th spot, and
/// a master past the last spot would be in the catalog but nowhere to see.
#[test]
fn spots_cover_every_island_masters() {
    let mut short: Vec<String> = Vec::new();
    for (island, masters) in real_islands() {
        let id = map_of(&Place::Island(island.clone())).expect("a map");
        let spots = maps().get(id).expect("built in").master_spots().len();
        if masters > spots {
            short.push(format!(
                "{island}: {masters} masters, {spots} spots on {id}"
            ));
        }
    }
    assert!(
        short.is_empty(),
        "islands with more masters than spots (give them their own map):\n{}",
        short.join("\n")
    );
}

/// Two islands on the generic map are still two rooms: the room is keyed
/// by the island (`Place` carries it), not by the map it is played on.
#[sqlx::test]
async fn generic_rooms_are_per_island(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let addr = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;
    // A guest on the core's first island.
    let networking = island("core/networking");
    let mut guest = join(addr, None, Lang::En).await;
    let room = sail_from_dock(&mut guest, Place::Island(networking.clone())).await;
    assert_eq!(room.key, RoomKind::Island);
    assert_eq!(room.place, Some(networking));
    assert_eq!(guest.pos, ISLAND_SPAWN, "the generic island's spawn");

    // An account that beat the core's first boss, on its second island.
    let (id, cookie) = account(&pool, "Ada", Lang::En, 0).await;
    progress::save_victory(&pool, id, &BossId::new("lag-wraith").unwrap())
        .await
        .unwrap();
    let algorithms = island("core/algorithms");
    let mut ada = join(addr, Some(&cookie), Lang::En).await;
    let room = sail_from_dock(&mut ada, Place::Island(algorithms.clone())).await;
    assert_eq!(room.key, RoomKind::Island);
    assert_eq!(room.place, Some(algorithms), "a room of its own");
    assert_eq!(ada.pos, ISLAND_SPAWN, "the same generic map");

    // The guest on Networking heard nothing of Ada: up to the answer to its
    // own ping, no `Joined` came.
    send(&mut guest, ClientMsg::Ping { nonce: 9 }).await;
    loop {
        match next_msg(&mut guest.client).await {
            ServerMsg::Pong { nonce: 9 } => break,
            ServerMsg::Joined { player, .. } => panic!("{player:?} joined Networking"),
            _ => {}
        }
    }
}
