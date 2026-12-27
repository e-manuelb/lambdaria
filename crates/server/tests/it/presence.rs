//! Who is online and where (M5 Task 6, ADR 055 F7), over the WebSocket. The
//! quiet period after a connection ends, and the islands of other tracks, are
//! tested on a paused clock and without sockets in `rooms.rs`.
//!
//! The content is synthetic. The tests need a PostgreSQL through
//! `DATABASE_URL`, as in `chat.rs`.

use std::sync::Arc;
use std::time::Instant;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use lambdaria_server::app_and_notifier;
use lambdaria_server::progress;
use lambdaria_shared::friends::FriendLists;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{ClientMsg, Lang, RoomKind, RoomName, ServerMsg, TilePos};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tower::ServiceExt;

use crate::support::chat::{
    Client, Player, account, join, next_frame, send, settings, spawn_server,
};
use crate::support::study::{m, spawn_study_server};
use crate::support::world::{
    ARENA_DOOR, ARENA_EXIT, JVM_MASTER, java_catalog, jvm, sail_from_dock, walk_to, welcomed,
    world_settings,
};

/// The door of the built-in plaza's study room.
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };

async fn befriend(pool: &PgPool, a: i64, b: i64) {
    sqlx::query(
        "INSERT INTO friendships (low_id, high_id) VALUES (LEAST($1, $2), GREATEST($1, $2))",
    )
    .bind(a)
    .bind(b)
    .execute(pool)
    .await
    .unwrap();
}

/// Reads lists until one is `wanted`, and returns it.
async fn until(client: &mut Client, wanted: impl Fn(&FriendLists) -> bool) -> FriendLists {
    loop {
        if let ServerMsg::Friends(lists) = next_frame(client).await
            && wanted(&lists)
        {
            return lists;
        }
    }
}

/// Where the friend called `name` is shown in `lists`.
fn place_of<'a>(lists: &'a FriendLists, name: &str) -> Option<&'a RoomName> {
    let friend = lists
        .friends
        .iter()
        .find(|f| f.name.as_deref() == Some(name));
    friend.and_then(|f| f.online.as_ref())
}

/// Waits until `watcher` is shown `name` in the room `room`.
async fn sees(watcher: &mut Player, name: &str, room: &RoomName) {
    until(&mut watcher.client, |l| place_of(l, name) == Some(room)).await;
}

/// Goes through the door at `door`, and returns the room behind it.
async fn through(player: &mut Player, door: TilePos) -> RoomName {
    walk_to(player, door).await;
    send(player, ClientMsg::UseDoor).await;
    welcomed(player).await
}

#[sqlx::test]
async fn a_friend_sees_the_island_and_the_arena(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    // The arena opens once the island's master is done.
    let done = ChapterProgress {
        required_done: 1,
        extra_done: false,
    };
    progress::save_chapters(&pool, bia, &m(JVM_MASTER), done, None)
        .await
        .unwrap();
    let url = spawn_study_server(world_settings(), Some(pool.clone()), Some(catalog)).await;

    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let lists = until(&mut watcher.client, |l| l.friends.len() == 1).await;
    assert_eq!(place_of(&lists, "Bia"), None, "offline");

    let mut walker = join(url, Some(&bia_cookie), Lang::Pt).await;
    let plaza = walker.room.clone();
    sees(&mut watcher, "Bia", &plaza).await;

    let island = sail_from_dock(&mut walker, jvm()).await;
    assert_eq!(island.key, RoomKind::Island);
    sees(&mut watcher, "Bia", &island).await;

    let arena = through(&mut walker, ARENA_DOOR).await;
    assert_eq!(arena.key, RoomKind::Arena);
    sees(&mut watcher, "Bia", &arena).await;

    let back = through(&mut walker, ARENA_EXIT).await;
    sees(&mut watcher, "Bia", &back).await;
}

#[sqlx::test]
async fn a_friend_sees_the_study_room(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut walker = join(url, Some(&bia_cookie), Lang::Pt).await;

    let study = through(&mut walker, STUDY_DOOR).await;
    assert_eq!(study.key, RoomKind::StudyRoom);
    sees(&mut watcher, "Bia", &study).await;
}

/// A reload and a second tab (ADR 039): not one list shows the friend offline
/// in between.
#[sqlx::test]
async fn a_reload_and_a_second_tab_never_show_offline(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let first = join(url, Some(&bia_cookie), Lang::Pt).await;
    sees(&mut watcher, "Bia", &first.room).await;

    drop(first);
    let again = join(url, Some(&bia_cookie), Lang::Pt).await;
    let mut tab = join(url, Some(&bia_cookie), Lang::Pt).await;
    // It goes elsewhere, so that there is news to read after the three.
    let study = through(&mut tab, STUDY_DOOR).await;
    loop {
        if let ServerMsg::Friends(lists) = next_frame(&mut watcher.client).await {
            let shown = place_of(&lists, "Bia").expect("never offline");
            if *shown == study {
                break;
            }
        }
    }
    drop(again);
}

/// Places go to accepted friends alone: not with a request in either
/// direction, not to a stranger, and not after a removal or a block by either
/// side.
#[sqlx::test]
async fn only_a_friend_is_told_the_place(pool: PgPool) {
    let mut people = Vec::new();
    for name in ["Ana", "Bia", "Caio", "Duda", "Eva", "Fabi", "Hugo"] {
        let (id, cookie) = account(&pool, name, Lang::Pt, 0).await;
        people.push((id, cookie));
    }
    let [ana, bia, caio, duda, eva, fabi, hugo] = people.try_into().unwrap();
    // Bia asked Ana, Ana asked Caio; Duda is a stranger.
    for (from, to) in [(bia.0, ana.0), (ana.0, caio.0)] {
        sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
            .bind(from)
            .bind(to)
            .execute(&pool)
            .await
            .unwrap();
    }
    for other in [eva.0, fabi.0, hugo.0] {
        befriend(&pool, ana.0, other).await;
    }
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut others = Vec::new();
    for who in [&bia, &caio, &eva, &fabi, &hugo] {
        others.push(join(url, Some(&who.1), Lang::Pt).await);
    }
    let [mut bia, mut caio, mut eva, mut fabi, _hugo] =
        others.try_into().unwrap_or_else(|_| panic!("five players"));
    let mut stranger = join(url, Some(&duda.1), Lang::Pt).await;
    let mut me = join(url, Some(&ana.1), Lang::Pt).await;

    let online = |lists: &FriendLists| lists.friends.iter().filter(|f| f.online.is_some()).count();
    // The requests never carry a place, whatever else a list says.
    let requests_hide = |lists: &FriendLists| {
        let mut requests = lists.received.iter().chain(&lists.sent);
        assert!(requests.all(|e| e.online.is_none()), "{lists:?}");
    };
    let lists = until(&mut me.client, |l| online(l) == 3).await;
    assert_eq!((lists.received.len(), lists.sent.len()), (1, 1));
    requests_hide(&lists);
    for player in [&mut bia, &mut caio] {
        let lists = until(&mut player.client, |_| true).await;
        requests_hide(&lists);
        assert!(lists.friends.is_empty());
    }
    let lists = until(&mut stranger.client, |_| true).await;
    assert_eq!(lists, FriendLists::default());

    // Eva blocks Ana: both lose the other at once.
    until(&mut eva.client, |l| place_of(l, "Ana").is_some()).await;
    send(&mut eva, ClientMsg::Block { id: me.id }).await;
    until(&mut eva.client, |l| l.friends.is_empty()).await;
    let lists = until(&mut me.client, |l| l.friends.len() == 2).await;
    assert_eq!(place_of(&lists, "Eva"), None);

    // Ana blocks Fabi.
    until(&mut fabi.client, |l| place_of(l, "Ana").is_some()).await;
    send(&mut me, ClientMsg::Block { id: fabi.id }).await;
    until(&mut fabi.client, |l| l.friends.is_empty()).await;
    let lists = until(&mut me.client, |l| l.friends.len() == 1).await;

    // Ana removes Hugo.
    assert!(place_of(&lists, "Hugo").is_some());
    let handle = lists.friends[0].handle.clone();
    send(&mut me, ClientMsg::RemoveFriend { handle }).await;
    let lists = until(&mut me.client, |l| l.friends.is_empty()).await;
    requests_hide(&lists);
}

/// Fifty friends who connect together, as after a deploy.
#[sqlx::test]
async fn fifty_friends_reconnecting_make_one_message_a_second(pool: PgPool) {
    const FRIENDS: u8 = 50;
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let mut cookies = Vec::new();
    for n in 0..FRIENDS {
        // One byte each, all different: `account` tells names apart by their
        // bytes and length.
        let name = format!("friend{}", char::from(b'0' + n));
        let (id, cookie) = account(&pool, &name, Lang::Pt, 0).await;
        befriend(&pool, ana, id).await;
        cookies.push(cookie);
    }
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    until(&mut watcher.client, |l| l.friends.len() == 50).await;

    let started = Instant::now();
    // Book ch. 17 (tasks): a `JoinSet` holds many tasks and gives their
    // results back as they end.
    let mut joining = JoinSet::new();
    // A few at a time, so that the joins themselves stay within the time the
    // server gives its database: the news still comes all at once.
    let turns = Arc::new(Semaphore::new(8));
    for cookie in cookies {
        let turns = Arc::clone(&turns);
        joining.spawn(async move {
            let _turn = turns.acquire().await.unwrap();
            join(url, Some(&cookie), Lang::Pt).await
        });
    }
    let everybody = async {
        let mut lists_got = 0;
        loop {
            if let ServerMsg::Friends(lists) = next_frame(&mut watcher.client).await {
                lists_got += 1;
                if lists.friends.iter().all(|f| f.online.is_some()) {
                    return lists_got;
                }
            }
        }
    };
    let (lists_got, mut players) = tokio::join!(everybody, joining.join_all());

    // Sent at least a second apart, so a slow machine only lowers the count
    // allowed for. One more for a list sent before the clock started.
    let most = started.elapsed().as_secs() + 2;
    assert!(lists_got <= most, "{lists_got} lists, at most {most}");
    // Nobody was dropped.
    for player in players.iter_mut().chain([&mut watcher]) {
        send(player, ClientMsg::Ping { nonce: 9 }).await;
        while next_frame(&mut player.client).await != (ServerMsg::Pong { nonce: 9 }) {}
    }
}

/// Presence is in memory alone: after a friend moved and was seen, no table
/// holds the room, and the export of neither account has it.
#[sqlx::test]
async fn presence_is_neither_stored_nor_exported(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    let (app, _) = app_and_notifier(settings(), Some(crate::support::server_pool(&pool)), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = listener.local_addr().unwrap();
    let serving = app.clone();
    tokio::spawn(async move { axum::serve(listener, serving).await.unwrap() });
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut walker = join(url, Some(&bia_cookie), Lang::Pt).await;
    let study = through(&mut walker, STUDY_DOOR).await;
    sees(&mut watcher, "Bia", &study).await;

    // Every row of every table, as one XML text.
    let database: String = sqlx::query_scalar("SELECT database_to_xml(true, false, '')::text")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(database.contains("Bia"), "the dump has the rows");
    assert!(!database.contains("room-study"));

    for cookie in [ana_cookie, bia_cookie] {
        let request = Request::get("/me/export")
            .header(header::COOKIE, cookie)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
        let text = String::from_utf8(body.to_vec()).unwrap();
        assert!(!text.contains("room-study") && !text.contains(r#""online""#));
    }
}
