//! Who is online and where (M5 Task 6, ADR 055 F7), over the WebSocket. The
//! quiet period after a connection ends, and the islands of other tracks, are
//! tested on a paused clock and without sockets in `rooms.rs`.
//! What friends are studying (M7 Task 11) is at the end.
//!
//! The content is synthetic. The tests need a PostgreSQL through
//! `DATABASE_URL`, as in `chat.rs`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use lambdaria_server::app_and_notifier;
use lambdaria_server::progress;
use lambdaria_shared::content::BossId;
use lambdaria_shared::friends::FriendLists;
use lambdaria_shared::progress::ChapterProgress;
use lambdaria_shared::protocol::{
    ClientMsg, Lang, MasterId, RoomKind, RoomName, ServerMsg, TilePos,
};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use tower::ServiceExt;

use crate::support::chat::{
    CLIENT_ORIGIN, Client, Player, account, join, next_frame, real_pause, send, settings,
    spawn_server,
};
use crate::support::study::{catalog, m, spawn_study_server, study_settings};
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

/// The first master of the study fixtures, open to everyone.
const FIRST: &str = "round-trip-time";
/// A master of the second island, open once its boss is beaten.
const SECOND: &str = "sorting";

async fn study_server(pool: &PgPool) -> std::net::SocketAddr {
    let catalog = catalog(pool, true).await;
    spawn_study_server(study_settings(), Some(pool.clone()), Some(catalog)).await
}

/// Opens the lesson of `master`, seen by others.
async fn study(player: &mut Player, master: &str) {
    let master = m(master);
    let chapter = Some(1);
    send(player, ClientMsg::JoinCircle { master, chapter }).await;
}

/// The lesson the friend called `name` is shown in.
fn lesson_of<'a>(lists: &'a FriendLists, name: &str) -> Option<&'a MasterId> {
    let friend = lists
        .friends
        .iter()
        .find(|f| f.name.as_deref() == Some(name));
    friend.and_then(|f| f.studying.as_ref())
}

/// Waits until `watcher` is shown `name` studying `master`, or nothing.
async fn sees_lesson(watcher: &mut Player, name: &str, master: Option<&str>) -> FriendLists {
    let master = master.map(m);
    until(&mut watcher.client, |l| {
        place_of(l, name).is_some() && lesson_of(l, name) == master.as_ref()
    })
    .await
}

/// Every list sent to `player` by the end of `time`, which is long enough
/// for one that was due at the server's pace to have been sent.
async fn lists_after(player: &mut Player, time: Duration) -> Vec<FriendLists> {
    real_pause(time).await;
    send(player, ClientMsg::Ping { nonce: 7 }).await;
    let mut got = Vec::new();
    loop {
        match next_frame(&mut player.client).await {
            ServerMsg::Friends(lists) => got.push(lists),
            ServerMsg::Pong { nonce: 7 } => return got,
            _ => {}
        }
    }
}

/// Two friends, Ana watching Bia, who has a lesson open.
async fn ana_watches_bia_study(pool: &PgPool) -> (Player, Player) {
    let (ana, ana_cookie) = account(pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(pool, "Bia", Lang::Pt, 0).await;
    befriend(pool, ana, bia).await;
    let url = study_server(pool).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut studier = join(url, Some(&bia_cookie), Lang::Pt).await;
    study(&mut studier, FIRST).await;
    sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
    (watcher, studier)
}

/// "Study on my own" leaves the circle: the friend keeps the place and loses
/// the lesson.
#[sqlx::test]
async fn a_friend_sees_the_lesson_only_while_it_is_shared(pool: PgPool) {
    let (mut watcher, mut studier) = ana_watches_bia_study(&pool).await;
    send(&mut studier, ClientMsg::LeaveCircle).await;
    sees_lesson(&mut watcher, "Bia", None).await;
    study(&mut studier, FIRST).await;
    sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
}

#[sqlx::test]
async fn a_friend_in_the_other_language_sees_the_lesson(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    befriend(&pool, ana, bia).await;
    let url = study_server(&pool).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut studier = join(url, Some(&bia_cookie), Lang::En).await;
    study(&mut studier, FIRST).await;
    let lists = sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
    assert_eq!(
        place_of(&lists, "Bia").map(|room| room.lang),
        Some(Lang::En)
    );
}

#[sqlx::test]
async fn a_friendship_that_ends_takes_the_lesson_with_it(pool: PgPool) {
    let (mut watcher, mut studier) = ana_watches_bia_study(&pool).await;
    let lists = sees_lesson(&mut studier, "Ana", None).await;
    let handle = lists.friends[0].handle.clone();
    send(&mut studier, ClientMsg::RemoveFriend { handle }).await;
    until(&mut watcher.client, |l| l.friends.is_empty()).await;

    send(&mut studier, ClientMsg::LeaveCircle).await;
    study(&mut studier, FIRST).await;
    let later = lists_after(&mut watcher, Duration::from_millis(2_500)).await;
    assert!(later.iter().all(|l| l.friends.is_empty()), "{later:?}");
}

#[sqlx::test]
async fn a_block_takes_the_lesson_away(pool: PgPool) {
    let (mut watcher, mut studier) = ana_watches_bia_study(&pool).await;
    let lists = sees_lesson(&mut studier, "Ana", None).await;
    let handle = lists.friends[0].handle.clone();
    send(&mut studier, ClientMsg::BlockFriend { handle }).await;
    until(&mut watcher.client, |l| l.friends.is_empty()).await;

    send(&mut studier, ClientMsg::LeaveCircle).await;
    study(&mut studier, FIRST).await;
    let later = lists_after(&mut watcher, Duration::from_millis(2_500)).await;
    assert!(later.iter().all(|l| l.friends.is_empty()), "{later:?}");
}

/// A mute works one way (ADR 065): the muter loses the lesson, not the place,
/// and the muted friend still sees the muter's. Both changes reach the list of
/// the connection that is already open.
#[sqlx::test]
async fn a_mute_hides_the_lesson_from_the_muter_alone(pool: PgPool) {
    let (mut watcher, mut studier) = ana_watches_bia_study(&pool).await;
    // The helper has read the list that shows Bia; another change brings one
    // with the handle.
    send(&mut studier, ClientMsg::LeaveCircle).await;
    let lists = sees_lesson(&mut watcher, "Bia", None).await;
    let handle = lists.friends[0].handle.clone();
    study(&mut studier, FIRST).await;
    sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
    send(&mut watcher, ClientMsg::MuteFriend { handle }).await;
    sees_lesson(&mut watcher, "Bia", None).await;

    study(&mut watcher, FIRST).await;
    sees_lesson(&mut studier, "Ana", Some(FIRST)).await;

    send(&mut studier, ClientMsg::LeaveCircle).await;
    study(&mut studier, FIRST).await;
    for lists in lists_after(&mut watcher, Duration::from_millis(2_500)).await {
        assert_eq!(lesson_of(&lists, "Bia"), None, "{lists:?}");
        assert_eq!(place_of(&lists, "Bia"), Some(&studier.room), "{lists:?}");
    }

    send(&mut watcher, ClientMsg::Unmute { id: studier.id }).await;
    sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
}

/// Unmuting from the account menu brings the lesson back too.
#[sqlx::test]
async fn an_unmute_from_the_menu_brings_the_lesson_back(pool: PgPool) {
    let catalog = catalog(&pool, true).await;
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    let server_pool = crate::support::server_pool(&pool);
    let (app, _) = app_and_notifier(study_settings(), Some(server_pool), Some(catalog));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = listener.local_addr().unwrap();
    let serving = app.clone();
    tokio::spawn(async move { axum::serve(listener, serving).await.unwrap() });
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut studier = join(url, Some(&bia_cookie), Lang::Pt).await;
    study(&mut studier, FIRST).await;
    let lists = sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
    let handle = lists.friends[0].handle.clone();
    send(&mut watcher, ClientMsg::MuteFriend { handle }).await;
    sees_lesson(&mut watcher, "Bia", None).await;

    let request = Request::get("/me/blocks")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, ana_cookie.clone())
        .body(Body::empty())
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), 1 << 20).await.unwrap();
    let rows: Vec<serde_json::Value> = serde_json::from_slice(&body).unwrap();
    let row = rows[0]["handle"].as_str().unwrap();
    let request = Request::post(format!("/me/blocks/{row}/remove"))
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, ana_cookie)
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    sees_lesson(&mut watcher, "Bia", Some(FIRST)).await;
}

/// Neither a stranger nor someone with a request still waiting is told.
#[sqlx::test]
async fn who_is_not_a_friend_is_told_no_lesson(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, caio_cookie) = account(&pool, "Caio", Lang::Pt, 0).await;
    let (_, duda_cookie) = account(&pool, "Duda", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
        .bind(bia)
        .bind(caio)
        .execute(&pool)
        .await
        .unwrap();
    let url = study_server(&pool).await;
    let mut friend = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut asked = join(url, Some(&caio_cookie), Lang::Pt).await;
    let mut stranger = join(url, Some(&duda_cookie), Lang::Pt).await;
    let mut studier = join(url, Some(&bia_cookie), Lang::Pt).await;
    study(&mut studier, FIRST).await;
    sees_lesson(&mut friend, "Bia", Some(FIRST)).await;

    for player in [&mut asked, &mut stranger] {
        for lists in lists_after(player, Duration::from_millis(1_500)).await {
            assert!(lists.friends.is_empty(), "{lists:?}");
            let mut requests = lists.received.iter().chain(&lists.sent);
            assert!(requests.all(|e| e.studying.is_none()), "{lists:?}");
        }
    }
}

/// Lessons changing faster than M5's pace still make one list a second at
/// most, and the last one has the last lesson.
#[sqlx::test]
async fn lessons_changing_fast_make_one_message_a_second(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    befriend(&pool, ana, bia).await;
    let boss = BossId::new("lag-wraith").unwrap();
    progress::save_victory(&pool, bia, &boss).await.unwrap();
    let url = study_server(&pool).await;
    let mut watcher = join(url, Some(&ana_cookie), Lang::Pt).await;
    let mut studier = join(url, Some(&bia_cookie), Lang::Pt).await;
    sees(&mut watcher, "Bia", &studier.room).await;

    let started = Instant::now();
    for master in [FIRST, SECOND].repeat(6) {
        study(&mut studier, master).await;
        real_pause(Duration::from_millis(200)).await;
    }
    let lists = lists_after(&mut watcher, Duration::from_millis(1_500)).await;
    // One more than the seconds, and one for a list already on its way.
    let most = started.elapsed().as_secs() as usize + 2;
    assert!(lists.len() <= most, "{} lists, at most {most}", lists.len());
    let last = lists.last().expect("a list with the lesson");
    assert_eq!(lesson_of(last, "Bia"), Some(&m(SECOND)));
}
