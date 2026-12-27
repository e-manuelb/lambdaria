//! Friendship over the WebSocket (M5 Task 5, ADR 055): the messages, the
//! lists each account is sent, and who of them is in the room. The database
//! rules alone are in `friends.rs`.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in `chat.rs`.

use std::time::{Duration, Instant};

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::app_and_notifier;
use lambdaria_server::friends::MAX_FRIENDS;
use lambdaria_shared::friends::{FriendEntry, FriendLists, FriendRefusal};
use lambdaria_shared::protocol::{ClientMsg, Lang, PlayerId, ServerMsg};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::support::chat::{
    CLIENT_ORIGIN, Client, Player, account, join, next_frame, next_hidden, send, settings,
    spawn_server,
};

/// A handle that names nothing.
const NOTHING: &str = "3f2b8c1e-9a4d-4e7b-8c2a-1d0e5f6a7b8c";

struct Person {
    id: i64,
    cookie: String,
}

async fn person(pool: &PgPool, name: &str) -> Person {
    let (id, cookie) = account(pool, name, Lang::Pt, 0).await;
    Person { id, cookie }
}

async fn enter(url: std::net::SocketAddr, who: &Person) -> Player {
    join(url, Some(&who.cookie), Lang::Pt).await
}

/// The next list, skipping every other frame.
async fn next_lists(client: &mut Client) -> FriendLists {
    loop {
        if let ServerMsg::Friends(lists) = next_frame(client).await {
            return lists;
        }
    }
}

/// Lists until they are empty: one with a friend's new place may be on its
/// way still.
async fn until_empty(client: &mut Client) {
    while next_lists(client).await != FriendLists::default() {}
}

/// The next `FriendsHere`, skipping every other frame.
async fn next_here(client: &mut Client) -> Vec<PlayerId> {
    loop {
        if let ServerMsg::FriendsHere { ids } = next_frame(client).await {
            return ids;
        }
    }
}

/// Joins and reads the two frames of friendship that follow a `Welcome`.
async fn settled(url: std::net::SocketAddr, who: &Person) -> (Player, FriendLists, Vec<PlayerId>) {
    let mut player = enter(url, who).await;
    let lists = next_lists(&mut player.client).await;
    let here = next_here(&mut player.client).await;
    (player, lists, here)
}

/// Sends `msg` and returns the reason it is refused with.
async fn refused(player: &mut Player, msg: ClientMsg) -> FriendRefusal {
    send(player, msg).await;
    loop {
        if let ServerMsg::FriendRefused { reason } = next_frame(&mut player.client).await {
            return reason;
        }
    }
}

/// Fails if any friendship frame arrives in the next moments. It waits longer
/// than the pause between two lists, so one held back would show too.
async fn assert_no_friend_news(player: &mut Player) {
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    send(player, ClientMsg::Ping { nonce: 7 }).await;
    loop {
        match next_frame(&mut player.client).await {
            ServerMsg::Pong { nonce: 7 } => return,
            msg @ (ServerMsg::Friends(_)
            | ServerMsg::FriendsHere { .. }
            | ServerMsg::FriendRefused { .. }) => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
}

fn names(entries: &[FriendEntry]) -> Vec<&str> {
    entries.iter().filter_map(|e| e.name.as_deref()).collect()
}

async fn count(pool: &PgPool, sql: &'static str) -> i64 {
    sqlx::query_scalar(sql).fetch_one(pool).await.unwrap()
}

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

#[sqlx::test]
async fn ask_accept_and_remove_change_both_lists(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, lists, here) = settled(url, &ana).await;
    assert_eq!((lists, here), (FriendLists::default(), vec![]));
    let (mut second, ..) = settled(url, &bia).await;

    send(&mut first, ClientMsg::AskFriend { id: second.id }).await;
    let asked = next_lists(&mut first.client).await;
    assert_eq!(names(&asked.sent), ["Bia"]);
    let got = next_lists(&mut second.client).await;
    assert_eq!(names(&got.received), ["Ana"]);

    let handle = got.received[0].handle.clone();
    send(&mut second, ClientMsg::AcceptFriend { handle }).await;
    let of_bia = next_lists(&mut second.client).await;
    let of_ana = next_lists(&mut first.client).await;
    assert_eq!(names(&of_bia.friends), ["Ana"]);
    assert_eq!(names(&of_ana.friends), ["Bia"]);
    assert!(of_bia.received.is_empty() && of_ana.sent.is_empty());
    // Both are in the plaza, so each learns who the other is in it.
    assert_eq!(next_here(&mut first.client).await, [second.id]);
    assert_eq!(next_here(&mut second.client).await, [first.id]);

    let handle = of_ana.friends[0].handle.clone();
    send(&mut first, ClientMsg::RemoveFriend { handle }).await;
    assert_eq!(next_lists(&mut first.client).await, FriendLists::default());
    assert_eq!(next_lists(&mut second.client).await, FriendLists::default());
    assert_eq!(next_here(&mut first.client).await, []);
    assert_eq!(next_here(&mut second.client).await, []);
}

/// F3: not a word, not a list, whether the sender asks again or not.
#[sqlx::test]
async fn a_decline_shows_the_sender_nothing(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, ..) = settled(url, &ana).await;
    let (mut second, ..) = settled(url, &bia).await;
    send(&mut first, ClientMsg::AskFriend { id: second.id }).await;
    let asked = next_lists(&mut first.client).await;
    let handle = next_lists(&mut second.client).await.received[0]
        .handle
        .clone();

    send(&mut second, ClientMsg::DeclineFriend { handle }).await;
    assert_eq!(next_lists(&mut second.client).await, FriendLists::default());
    assert_no_friend_news(&mut first).await;

    // Asking again gets the same silence as asking a request still waiting.
    send(&mut first, ClientMsg::AskFriend { id: second.id }).await;
    assert_no_friend_news(&mut first).await;
    assert_no_friend_news(&mut second).await;

    // Even a new connection sees what it saw before.
    let (_again, lists, _) = settled(url, &ana).await;
    assert_eq!(lists, asked);
}

#[sqlx::test]
async fn a_guest_and_a_wrong_target_are_refused(pool: PgPool) {
    let ana = person(&pool, "Ana").await;
    let (id, cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let bia = Person { id, cookie };
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, ..) = settled(url, &ana).await;
    let mut guest = join(url, None, Lang::Pt).await;
    // The English plaza is another room.
    let elsewhere = join(url, Some(&bia.cookie), Lang::En).await;

    for msg in [
        ClientMsg::AskFriend { id: first.id },
        ClientMsg::AcceptFriend {
            handle: NOTHING.to_string(),
        },
        ClientMsg::BlockFriend {
            handle: NOTHING.to_string(),
        },
    ] {
        assert_eq!(refused(&mut guest, msg).await, FriendRefusal::Guest);
    }
    // A guest, oneself, a player of another room and nobody.
    let ids = [guest.id, first.id, elsewhere.id, PlayerId(9_999)];
    for id in ids {
        let reason = refused(&mut first, ClientMsg::AskFriend { id }).await;
        assert_eq!(reason, FriendRefusal::NotAvailable, "{id:?}");
    }
    assert_eq!(
        count(&pool, "SELECT count(*) FROM friend_requests").await,
        0
    );
}

#[sqlx::test]
async fn a_forged_malformed_or_foreign_handle_gets_one_answer(pool: PgPool) {
    let ana = person(&pool, "Ana").await;
    let bia = person(&pool, "Bia").await;
    let caio = person(&pool, "Caio").await;
    // Handles of rows that are not Ana's.
    befriend(&pool, bia.id, caio.id).await;
    sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
        .bind(bia.id)
        .bind(caio.id)
        .execute(&pool)
        .await
        .unwrap();
    let foreign: Vec<String> = sqlx::query_scalar(
        "SELECT handle::text FROM friendships
         UNION ALL SELECT handle::text FROM friend_requests",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, ..) = settled(url, &ana).await;

    for handle in [NOTHING, "not a handle", "", &foreign[0], &foreign[1]] {
        let handle = handle.to_string();
        for msg in [
            ClientMsg::AcceptFriend {
                handle: handle.clone(),
            },
            ClientMsg::DeclineFriend {
                handle: handle.clone(),
            },
            ClientMsg::RemoveFriend {
                handle: handle.clone(),
            },
            ClientMsg::MuteFriend {
                handle: handle.clone(),
            },
            ClientMsg::BlockFriend {
                handle: handle.clone(),
            },
        ] {
            let what = format!("{msg:?}");
            let reason = refused(&mut first, msg).await;
            assert_eq!(reason, FriendRefusal::NotAvailable, "{what}");
        }
        // Under the limit of moves per second.
        tokio::time::sleep(Duration::from_millis(600)).await;
    }
    assert_eq!(count(&pool, "SELECT count(*) FROM friendships").await, 1);
    assert_eq!(
        count(&pool, "SELECT count(*) FROM friend_requests").await,
        1
    );
    assert_eq!(count(&pool, "SELECT count(*) FROM blocks").await, 0);
    assert_eq!(count(&pool, "SELECT count(*) FROM mutes").await, 0);
}

#[sqlx::test]
async fn a_full_list_and_too_many_waiting_say_so(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    // Ana has sent the most there may be; Caio has a full list.
    let caio = person(&pool, "Caio").await;
    for n in 0..MAX_FRIENDS {
        let other: i64 = sqlx::query_scalar(
            "INSERT INTO accounts (display_name, profile_done_at) VALUES ($1, now())
             RETURNING id",
        )
        .bind(format!("player {n}"))
        .fetch_one(&pool)
        .await
        .unwrap();
        befriend(&pool, caio.id, other).await;
        if n < 20 {
            sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
                .bind(ana.id)
                .bind(other)
                .execute(&pool)
                .await
                .unwrap();
        }
    }
    sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
        .bind(caio.id)
        .bind(bia.id)
        .execute(&pool)
        .await
        .unwrap();
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, ..) = settled(url, &ana).await;
    let (mut second, lists, _) = settled(url, &bia).await;

    let id = second.id;
    let reason = refused(&mut first, ClientMsg::AskFriend { id }).await;
    assert_eq!(reason, FriendRefusal::TooManyWaiting);
    let handle = lists.received[0].handle.clone();
    let reason = refused(&mut second, ClientMsg::AcceptFriend { handle }).await;
    assert_eq!(reason, FriendRefusal::ListFull);
}

/// F6: per account, so a new connection does not start again.
#[sqlx::test]
async fn the_sixth_request_in_a_minute_says_slow_down(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut second, ..) = settled(url, &bia).await;
    let (mut first, ..) = settled(url, &ana).await;
    for _ in 0..5 {
        send(&mut first, ClientMsg::AskFriend { id: second.id }).await;
    }
    // The first list shows that the requests are being handled.
    next_lists(&mut first.client).await;
    next_lists(&mut second.client).await;
    // The sixth on the same connection is answered after the five before it.
    let msg = ClientMsg::AskFriend { id: second.id };
    let reason = refused(&mut first, msg).await;
    assert!(
        matches!(reason, FriendRefusal::SlowDown { .. }),
        "{reason:?}"
    );
    let (mut again, ..) = settled(url, &ana).await;
    let msg = ClientMsg::AskFriend { id: second.id };
    let reason = refused(&mut again, msg).await;
    assert!(
        matches!(reason, FriendRefusal::SlowDown { retry_after_secs } if retry_after_secs > 0),
        "{reason:?}"
    );
}

#[sqlx::test]
async fn a_block_by_either_side_is_not_available(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, ..) = settled(url, &ana).await;
    let (mut second, ..) = settled(url, &bia).await;
    send(&mut first, ClientMsg::Block { id: second.id }).await;
    next_hidden(&mut first.client).await;
    let id = second.id;
    let reason = refused(&mut first, ClientMsg::AskFriend { id }).await;
    assert_eq!(reason, FriendRefusal::NotAvailable);
    let id = first.id;
    let reason = refused(&mut second, ClientMsg::AskFriend { id }).await;
    assert_eq!(reason, FriendRefusal::NotAvailable);
}

/// A block made from the room, which names a player, updates both lists too.
#[sqlx::test]
async fn a_block_from_the_room_updates_both_lists(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    befriend(&pool, ana.id, bia.id).await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut second, ..) = settled(url, &bia).await;
    let (mut first, ..) = settled(url, &ana).await;
    assert_eq!(next_here(&mut second.client).await, [first.id]);
    send(&mut first, ClientMsg::Block { id: second.id }).await;
    until_empty(&mut first.client).await;
    until_empty(&mut second.client).await;
}

#[sqlx::test]
async fn a_friend_elsewhere_can_be_muted_and_blocked_by_handle(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    befriend(&pool, ana.id, bia.id).await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, lists, here) = settled(url, &ana).await;
    assert!(here.is_empty());
    let handle = lists.friends[0].handle.clone();

    send(
        &mut first,
        ClientMsg::MuteFriend {
            handle: handle.clone(),
        },
    )
    .await;
    // The hidden list is sent again once the mute is stored.
    next_hidden(&mut first.client).await;
    assert_eq!(count(&pool, "SELECT count(*) FROM mutes").await, 1);
    // A mute ends nothing.
    assert_eq!(count(&pool, "SELECT count(*) FROM friendships").await, 1);
    // And it holds when they meet.
    let mut second = join(url, Some(&bia.cookie), Lang::Pt).await;
    assert_eq!(next_hidden(&mut first.client).await, [second.id]);
    next_lists(&mut second.client).await;

    send(&mut first, ClientMsg::BlockFriend { handle }).await;
    until_empty(&mut first.client).await;
    until_empty(&mut second.client).await;
    assert_eq!(count(&pool, "SELECT count(*) FROM blocks").await, 1);
}

/// After every `Welcome`, and when a friend arrives.
#[sqlx::test]
async fn friends_in_the_room_are_named_by_player_id(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let caio = person(&pool, "Caio").await;
    befriend(&pool, ana.id, bia.id).await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let (mut first, _, here) = settled(url, &ana).await;
    assert!(here.is_empty());
    // A stranger arriving says nothing; a friend does.
    let _stranger = enter(url, &caio).await;
    assert_no_friend_news(&mut first).await;
    let (second, _, here) = settled(url, &bia).await;
    assert_eq!(here, [first.id]);
    assert_eq!(next_here(&mut first.client).await, [second.id]);
    // A new connection of Ana has its own `Welcome`.
    let (_again, _, here) = settled(url, &ana).await;
    assert_eq!(here, [second.id]);
}

#[sqlx::test]
async fn deleting_an_account_updates_its_connected_friends(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let caio = person(&pool, "Caio").await;
    befriend(&pool, ana.id, bia.id).await;
    // Caio only has a request with Ana.
    sqlx::query("INSERT INTO friend_requests (sender_id, recipient_id) VALUES ($1, $2)")
        .bind(caio.id)
        .bind(ana.id)
        .execute(&pool)
        .await
        .unwrap();
    // The route and the sockets are one server: the router is cloned.
    let (app, _) = app_and_notifier(settings(), Some(crate::support::server_pool(&pool)), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = listener.local_addr().unwrap();
    let serving = app.clone();
    tokio::spawn(async move { axum::serve(listener, serving).await.unwrap() });
    let (mut second, lists, _) = settled(url, &bia).await;
    assert_eq!(names(&lists.friends), ["Ana"]);
    let (mut third, lists, _) = settled(url, &caio).await;
    assert_eq!(names(&lists.sent), ["Ana"]);

    let request = Request::post("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, &ana.cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"confirm":true}"#))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert_eq!(next_lists(&mut second.client).await, FriendLists::default());
    assert_eq!(next_lists(&mut third.client).await, FriendLists::default());
}

/// Several changes within a second reach the client as few lists, a second
/// apart, and the last one has them all.
#[sqlx::test]
async fn changes_are_merged_into_one_list_a_second(pool: PgPool) {
    let bia = person(&pool, "Bia").await;
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut askers = Vec::new();
    for name in ["Ana", "Caio", "Duda", "Edu", "Fabi"] {
        let who = person(&pool, name).await;
        askers.push(settled(url, &who).await.0);
    }
    let (mut second, ..) = settled(url, &bia).await;
    // Past the pause since its first list.
    tokio::time::sleep(Duration::from_millis(1_100)).await;
    let id = second.id;
    let asking = async {
        for asker in &mut askers {
            send(asker, ClientMsg::AskFriend { id }).await;
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    };
    // Read while they ask, so that each list is timed when it arrives.
    let listening = async {
        let mut at = Vec::new();
        loop {
            let lists = next_lists(&mut second.client).await;
            at.push(Instant::now());
            if lists.received.len() == 5 {
                return at;
            }
        }
    };
    // Book ch. 17 (`join!`): both futures make progress on this one task.
    let ((), at) = tokio::join!(asking, listening);
    assert!(at.len() <= 2, "{} lists for five changes", at.len());
    for pair in at.windows(2) {
        let gap = pair[1] - pair[0];
        assert!(gap >= Duration::from_millis(900), "lists {gap:?} apart");
    }
}

/// An M4.5 client sends only what it knows and skips what it does not: its
/// connection goes on working with the new messages in between.
#[sqlx::test]
async fn an_older_client_keeps_working(pool: PgPool) {
    let (ana, bia) = (person(&pool, "Ana").await, person(&pool, "Bia").await);
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let mut old = enter(url, &ana).await;
    let (mut second, ..) = settled(url, &bia).await;
    send(&mut second, ClientMsg::AskFriend { id: old.id }).await;
    // It is sent the lists, after its join and after the request.
    assert_eq!(next_lists(&mut old.client).await, FriendLists::default());
    assert_eq!(names(&next_lists(&mut old.client).await.received), ["Bia"]);
    // It still walks, talks to the server and is still connected.
    send(&mut old, ClientMsg::Ping { nonce: 3 }).await;
    loop {
        if next_frame(&mut old.client).await == (ServerMsg::Pong { nonce: 3 }) {
            break;
        }
    }
    send(&mut old, ClientMsg::Say { text: "oi".into() }).await;
    loop {
        if matches!(next_frame(&mut second.client).await, ServerMsg::Said { .. }) {
            break;
        }
    }
}

/// How many queries of this test's database wait for a lock.
async fn waiting(pool: &PgPool) -> i64 {
    count(
        pool,
        "SELECT count(*) FROM pg_stat_activity
         WHERE datname = current_database() AND wait_event_type = 'Lock'",
    )
    .await
}

/// Returns once `queries` of them wait.
async fn wait_for(pool: &PgPool, queries: i64) {
    let enough = async {
        while waiting(pool).await < queries {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    };
    tokio::time::timeout(Duration::from_secs(10), enough)
        .await
        .expect("the friendship queries wait");
}

/// With the friendship tables locked, connections go on answering, and only a
/// few of the server's connections to the database wait with them.
#[sqlx::test]
async fn a_slow_database_holds_no_connection_and_few_queries(pool: PgPool) {
    let url = spawn_server(settings(), Some(pool.clone())).await;
    let ana = person(&pool, "Ana").await;
    // Made before the lock: PostgreSQL ends a query that waits for 2 seconds,
    // so little may happen between the lock and the answers below.
    let mut people = Vec::new();
    for name in ["Bia", "Caio", "Duda", "Edu"] {
        people.push(person(&pool, name).await);
    }
    let (mut first, ..) = settled(url, &ana).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE friendships, friend_requests IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *held)
        .await
        .unwrap();

    let msg = ClientMsg::RemoveFriend {
        handle: NOTHING.to_string(),
    };
    send(&mut first, msg).await;
    wait_for(&pool, 1).await;
    // The connection that asked answers before its action does. Checked
    // first: on a busy machine the four joins alone can take the 2 seconds
    // after which the action is refused.
    send(&mut first, ClientMsg::Ping { nonce: 5 }).await;
    loop {
        match next_frame(&mut first.client).await {
            ServerMsg::Pong { nonce: 5 } => break,
            msg @ ServerMsg::FriendRefused { .. } => panic!("{msg:?} before the pong"),
            _ => {}
        }
    }

    let mut others = Vec::new();
    for who in &people {
        others.push(enter(url, who).await);
    }
    wait_for(&pool, 2).await;
    // Time for any query over the limit to arrive too. "At most", as there is
    // a moment with one: when a query's 2 seconds end and the next one starts.
    for _ in 0..30 {
        assert!(waiting(&pool).await <= 2);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    held.rollback().await.unwrap();
}
