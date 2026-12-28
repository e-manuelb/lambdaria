//! Changing the look (M5 Task 1, ADR 060): `POST /me/look`, the look in
//! `POST /me/profile`, and what the other players of the room see.
//!
//! These tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/db.rs`.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::auth::session::{self, COOKIE_NAME};
use lambdaria_server::{Settings, app_with, app_with_content};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::protocol::{ClientMsg, Lang, Look, PlayerId, ServerMsg, TilePos};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower::ServiceExt;

use crate::circle::{ask, circle_msg, expect_joined, expect_left};
use crate::support;
use crate::support::chat::{
    CLIENT_ORIGIN, Player, account, join, next_msg, progress_and_hidden, send, settings,
};
use crate::support::study::{catalog, study_settings};
use crate::support::world::{java_catalog, jvm, sail_from_dock, walk_to, world_settings};

/// The study room's door on the plaza (as in `tests/it/ws.rs`).
const STUDY_DOOR: TilePos = TilePos { x: 10, y: 12 };

/// Every index at its last value; `account` starts with every index at 0.
pub(crate) const LAST: Look = Look {
    hair: Look::HAIR_STYLES - 1,
    hair_color: Look::HAIR_COLORS - 1,
    skin: Look::SKIN_TONES - 1,
    shirt: Look::SHIRT_COLORS - 1,
    cap: true,
    glasses: true,
    beard: true,
};

/// Each index one past its last value, the rest valid.
fn one_past() -> [(&'static str, Value); 4] {
    let past = |field: &str, count: u8| {
        let mut look = json!(LAST);
        look[field] = json!(count);
        look
    };
    [
        ("hair", past("hair", Look::HAIR_STYLES)),
        ("hair_color", past("hair_color", Look::HAIR_COLORS)),
        ("skin", past("skin", Look::SKIN_TONES)),
        ("shirt", past("shirt", Look::SHIRT_COLORS)),
    ]
}

/// One server's router: the HTTP calls of a test and the socket it listens
/// on share the rooms and the limits, as on the real server.
struct Server {
    app: Router,
    addr: SocketAddr,
}

async fn serve(app: Router) -> Server {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let served = app.clone();
    tokio::spawn(async move { axum::serve(listener, served).await.unwrap() });
    Server { app, addr }
}

async fn server(pool: &PgPool, settings: Settings) -> Server {
    serve(app_with(settings, Some(support::server_pool(pool)))).await
}

/// Settings whose limit no test waits out.
fn slow_changes() -> Settings {
    Settings {
        look_change_wait: Duration::from_secs(3_600),
        ..settings()
    }
}

/// Settings with no limit, for tests that change the look many times.
fn no_limit() -> Settings {
    Settings {
        look_change_wait: Duration::ZERO,
        ..settings()
    }
}

/// A `POST` of `body` with the cookie, if any, from `origin`: the status
/// and the JSON reply (`Null` when empty).
async fn post_from(
    app: &Router,
    path: &str,
    cookie: Option<&str>,
    body: String,
    origin: &str,
) -> (StatusCode, Value) {
    let mut request = Request::post(path)
        .header(header::ORIGIN, origin)
        .header(header::CONTENT_TYPE, "application/json");
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::from(body)).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// `POST /me/look` with `look`.
pub(crate) async fn change(app: &Router, cookie: &str, look: &Value) -> (StatusCode, Value) {
    let body = json!({ "look": look }).to_string();
    post_from(app, "/me/look", Some(cookie), body, CLIENT_ORIGIN).await
}

pub(crate) fn changed() -> (StatusCode, Value) {
    (StatusCode::NO_CONTENT, Value::Null)
}

fn refused(status: StatusCode, reason: &str) -> (StatusCode, Value) {
    (status, json!({ "reason": reason }))
}

async fn stored_look(pool: &PgPool, account: i64) -> Option<Look> {
    let (look,): (Option<String>,) =
        sqlx::query_as("SELECT look::text FROM accounts WHERE id = $1")
            .bind(account)
            .fetch_one(pool)
            .await
            .unwrap();
    look.map(|look| serde_json::from_str(&look).unwrap())
}

/// An account with a session and no profile, past the 16+ confirmation.
async fn without_profile(pool: &PgPool) -> (i64, String) {
    let (id,): (i64,) = sqlx::query_as(
        "WITH account AS (
             INSERT INTO accounts (lang, age_confirmed_at) VALUES ('en', now()) RETURNING id
         )
         INSERT INTO auth_identities (account_id, provider, provider_user_id, login)
         SELECT id, 'github', '1', 'newcomer' FROM account
         RETURNING account_id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    (id, session_of(pool, id).await)
}

/// The cookie of one more session of `account`.
async fn session_of(pool: &PgPool, account: i64) -> String {
    let token = session::create(pool, account, Duration::from_secs(600))
        .await
        .unwrap();
    format!("{COOKIE_NAME}={}", token.to_hex())
}

/// The look `player` sees on itself in the next `Welcome`, after reading
/// what follows it.
async fn welcome_look(player: &mut Player) -> Look {
    loop {
        if let ServerMsg::Welcome { you, room, players } = next_msg(&mut player.client).await {
            let ServerMsg::ChatAccess { .. } = next_msg(&mut player.client).await else {
                panic!("expected ChatAccess right after the Welcome");
            };
            progress_and_hidden(&mut player.client).await;
            let me = players.iter().find(|p| p.id == you).unwrap();
            player.id = you;
            player.pos = me.pos;
            player.room = room;
            return me.look;
        }
    }
}

/// The next `LookChanged`, skipping everything else.
async fn next_look(player: &mut Player) -> (PlayerId, Look) {
    loop {
        if let ServerMsg::LookChanged { id, look } = next_msg(&mut player.client).await {
            return (id, look);
        }
    }
}

/// Checks that no `LookChanged` waits for `player`: a move into water is
/// refused through the same room and outbox, so its `Corrected` would come
/// after any change already sent.
async fn assert_no_look_pending(player: &mut Player) {
    send(
        player,
        ClientMsg::MoveTo {
            to: TilePos { x: 500, y: 500 },
        },
    )
    .await;
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Corrected { .. } => return,
            msg @ ServerMsg::LookChanged { .. } => panic!("unexpected {msg:?}"),
            _ => {}
        }
    }
}

/// The look everyone has in the `Welcome` of a new guest, for `id`.
async fn look_in_room(server: &Server, id: PlayerId) -> Look {
    let mut client = support::chat::connect(server.addr, None, Lang::En).await;
    loop {
        if let ServerMsg::Welcome { players, .. } = next_msg(&mut client).await {
            return players.iter().find(|p| p.id == id).unwrap().look;
        }
    }
}

#[sqlx::test]
async fn others_see_the_change_live(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    let server = server(&pool, no_limit()).await;
    let mut a = join(server.addr, Some(&ana_cookie), Lang::En).await;
    let mut b = join(server.addr, Some(&bia_cookie), Lang::En).await;
    let mut guest = join(server.addr, None, Lang::En).await;

    assert_eq!(
        change(&server.app, &ana_cookie, &json!(LAST)).await,
        changed()
    );
    // Book ch. 4 (borrowing): the id is copied out before `a` is lent.
    let changer = a.id;
    for player in [&mut b, &mut guest, &mut a] {
        assert_eq!(next_look(player).await, (changer, LAST));
    }
    assert_eq!(stored_look(&pool, ana).await, Some(LAST));
    assert_eq!(look_in_room(&server, a.id).await, LAST);
}

#[sqlx::test]
async fn an_index_past_its_count_changes_nothing(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia_cookie) = account(&pool, "Bia", Lang::En, 0).await;
    // A long limit: a refused request must not use up the turn either.
    let server = server(&pool, slow_changes()).await;
    let a = join(server.addr, Some(&ana_cookie), Lang::En).await;
    let mut b = join(server.addr, Some(&bia_cookie), Lang::En).await;
    let before = stored_look(&pool, ana).await.unwrap();

    for (field, look) in one_past() {
        assert_eq!(
            change(&server.app, &ana_cookie, &look).await,
            refused(StatusCode::BAD_REQUEST, "look"),
            "{field}"
        );
    }
    assert_eq!(stored_look(&pool, ana).await, Some(before));
    assert_no_look_pending(&mut b).await;
    assert_eq!(look_in_room(&server, a.id).await, before);
    // The last value of every index passes.
    assert_eq!(
        change(&server.app, &ana_cookie, &json!(LAST)).await,
        changed()
    );
}

#[sqlx::test]
async fn a_body_that_is_no_look_is_refused(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let server = server(&pool, slow_changes()).await;
    let before = stored_look(&pool, ana).await;
    let mut missing = json!(LAST);
    missing.as_object_mut().unwrap().remove("beard");
    let mut negative = json!(LAST);
    negative["hair"] = json!(-1);
    let bodies = [
        String::new(),
        "not json".to_string(),
        "{}".to_string(),
        json!({ "look": null }).to_string(),
        json!({ "look": [0, 0, 0, 0, false, false, false] }).to_string(),
        json!([json!(LAST)]).to_string(),
        json!({ "look": missing }).to_string(),
        json!({ "look": negative }).to_string(),
    ];
    for body in bodies {
        let reply = post_from(
            &server.app,
            "/me/look",
            Some(&cookie),
            body.clone(),
            CLIENT_ORIGIN,
        )
        .await;
        assert_eq!(reply, refused(StatusCode::BAD_REQUEST, "look"), "{body}");
    }
    assert_eq!(stored_look(&pool, ana).await, before);
}

#[sqlx::test]
async fn only_a_finished_profile_from_the_game_may_change(pool: PgPool) {
    let (ana, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let (new, newcomer) = without_profile(&pool).await;
    let server = server(&pool, slow_changes()).await;
    let before = stored_look(&pool, ana).await;
    let body = json!({ "look": LAST }).to_string();

    let guest = post_from(&server.app, "/me/look", None, body.clone(), CLIENT_ORIGIN).await;
    assert_eq!(guest.0, StatusCode::UNAUTHORIZED);
    let foreign = post_from(
        &server.app,
        "/me/look",
        Some(&cookie),
        body,
        "https://evil.example",
    )
    .await;
    assert_eq!(foreign.0, StatusCode::FORBIDDEN);
    assert_eq!(
        change(&server.app, &newcomer, &json!(LAST)).await,
        refused(StatusCode::FORBIDDEN, "profile")
    );
    assert_eq!(stored_look(&pool, ana).await, before);
    assert_eq!(stored_look(&pool, new).await, None);

    sqlx::query("DELETE FROM accounts WHERE id = $1")
        .bind(ana)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        change(&server.app, &cookie, &json!(LAST)).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn a_change_refused_for_no_profile_does_not_use_the_turn(pool: PgPool) {
    let (_, cookie) = without_profile(&pool).await;
    let server = server(&pool, slow_changes()).await;
    assert_eq!(
        change(&server.app, &cookie, &json!(LAST)).await,
        refused(StatusCode::FORBIDDEN, "profile")
    );
    assert_eq!(
        save_profile(&server.app, &cookie, None).await.0,
        StatusCode::OK
    );
    assert_eq!(change(&server.app, &cookie, &json!(LAST)).await, changed());
}

/// The account can be deleted between the read of the session and the
/// write. A trigger that skips the update stands in for that moment.
#[sqlx::test]
async fn a_write_that_finds_no_account_is_not_a_success(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let server = server(&pool, slow_changes()).await;
    for sql in [
        "CREATE FUNCTION skip_row() RETURNS trigger LANGUAGE plpgsql
         AS 'BEGIN RETURN NULL; END'",
        "CREATE TRIGGER skip_row BEFORE UPDATE ON accounts
         FOR EACH ROW EXECUTE FUNCTION skip_row()",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }
    assert_eq!(
        change(&server.app, &cookie, &json!(LAST)).await.0,
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn one_change_per_account_within_the_wait(pool: PgPool) {
    let (ana, first) = account(&pool, "Ana", Lang::En, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::En, 0).await;
    let second = session_of(&pool, ana).await;
    let server = server(&pool, slow_changes()).await;
    let mut b = join(server.addr, Some(&bia), Lang::En).await;
    let a = join(server.addr, Some(&first), Lang::En).await;

    assert_eq!(change(&server.app, &first, &json!(LAST)).await, changed());
    assert_eq!(next_look(&mut b).await, (a.id, LAST));
    let other = json!(Look { cap: false, ..LAST });
    let too_soon = refused(StatusCode::TOO_MANY_REQUESTS, "slow_down");
    // The same session, and another session of the same account.
    assert_eq!(change(&server.app, &first, &other).await, too_soon);
    assert_eq!(change(&server.app, &second, &other).await, too_soon);
    assert_eq!(stored_look(&pool, ana).await, Some(LAST));
    assert_no_look_pending(&mut b).await;
    // Another account has its own turn.
    assert_eq!(change(&server.app, &bia, &other).await, changed());
}

#[sqlx::test]
async fn of_changes_sent_at_once_only_one_passes(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let server = server(&pool, slow_changes()).await;
    // Book ch. 16 (spawning): the requests run on their own tasks, so they
    // overlap.
    let tasks: Vec<_> = (0..8)
        .map(|_| {
            let (app, cookie) = (server.app.clone(), cookie.clone());
            tokio::spawn(async move { change(&app, &cookie, &json!(LAST)).await.0 })
        })
        .collect();
    let mut passed = 0;
    for task in tasks {
        match task.await.unwrap() {
            StatusCode::NO_CONTENT => passed += 1,
            status => assert_eq!(status, StatusCode::TOO_MANY_REQUESTS),
        }
    }
    assert_eq!(passed, 1);
}

#[sqlx::test]
async fn the_wait_ends(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let wait = Duration::from_millis(200);
    let server = server(
        &pool,
        Settings {
            look_change_wait: wait,
            ..settings()
        },
    )
    .await;
    assert_eq!(change(&server.app, &cookie, &json!(LAST)).await, changed());
    // Only a lower bound: a slow machine waits longer, and still passes.
    tokio::time::sleep(wait * 2).await;
    assert_eq!(change(&server.app, &cookie, &json!(LAST)).await, changed());
}

/// The look goes with the player through a door, and a change made inside
/// reaches the room they are in now; a reconnect, and a restarted server,
/// read it from the database.
#[sqlx::test]
async fn the_look_stays_through_a_door_and_a_reconnect(pool: PgPool) {
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let server = server(&pool, no_limit()).await;
    let mut a = join(server.addr, Some(&ana), Lang::En).await;
    assert_eq!(change(&server.app, &ana, &json!(LAST)).await, changed());
    next_look(&mut a).await;

    walk_to(&mut a, STUDY_DOOR).await;
    send(&mut a, ClientMsg::UseDoor).await;
    assert_eq!(welcome_look(&mut a).await, LAST);
    let inside = Look { cap: false, ..LAST };
    assert_eq!(change(&server.app, &ana, &json!(inside)).await, changed());
    assert_eq!(next_look(&mut a).await, (a.id, inside));

    a.client.close(None).await.unwrap();
    let mut back = support::chat::connect(server.addr, Some(&ana), Lang::En).await;
    let looks = loop {
        if let ServerMsg::Welcome { you, players, .. } = next_msg(&mut back).await {
            break players
                .into_iter()
                .filter(|p| p.id == you)
                .map(|p| p.look)
                .collect::<Vec<_>>();
        }
    };
    assert_eq!(looks, [inside]);

    let restarted = self::server(&pool, no_limit()).await;
    let b = join(restarted.addr, Some(&ana), Lang::En).await;
    assert_eq!(look_in_room(&restarted, b.id).await, inside);
}

#[sqlx::test]
async fn the_look_stays_when_sailing(pool: PgPool) {
    let catalog = java_catalog(&pool).await;
    let settings = Settings {
        look_change_wait: Duration::ZERO,
        ..world_settings()
    };
    let pool_for_server = Some(support::server_pool(&pool));
    let server = serve(app_with_content(settings, pool_for_server, Some(catalog))).await;
    let (_, ana) = account(&pool, "Ana", Lang::En, 0).await;
    let mut a = join(server.addr, Some(&ana), Lang::En).await;
    assert_eq!(change(&server.app, &ana, &json!(LAST)).await, changed());
    next_look(&mut a).await;

    sail_from_dock(&mut a, jvm()).await;
    let mut guest = join(server.addr, None, Lang::En).await;
    sail_from_dock(&mut guest, jvm()).await;
    // The guest's `Welcome` was read by the helper, so ask with a change.
    let there = Look {
        glasses: false,
        ..LAST
    };
    assert_eq!(change(&server.app, &ana, &json!(there)).await, changed());
    assert_eq!(next_look(&mut guest).await, (a.id, there));
    assert_eq!(next_look(&mut a).await, (a.id, there));

    sail_from_dock(&mut a, lambdaria_shared::world::Place::Plaza).await;
    assert_eq!(look_in_room(&server, a.id).await, there);
}

#[sqlx::test]
async fn the_export_has_the_new_look(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let server = server(&pool, no_limit()).await;
    assert_eq!(change(&server.app, &cookie, &json!(LAST)).await, changed());
    let request = Request::get("/me/export")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let response = server.app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let export: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(export["account"]["look"], json!(LAST));
}

fn profile(look: Option<&Value>) -> String {
    let mut body = json!({
        "name": "Nina Reis",
        "lang": "en",
        "track": "rust",
        "accept_terms": TERMS_VERSION,
    });
    if let Some(look) = look {
        body["look"] = look.clone();
    }
    body.to_string()
}

async fn save_profile(app: &Router, cookie: &str, look: Option<&Value>) -> (StatusCode, Value) {
    post_from(
        app,
        "/me/profile",
        Some(cookie),
        profile(look),
        CLIENT_ORIGIN,
    )
    .await
}

#[sqlx::test]
async fn the_first_profile_takes_the_chosen_look(pool: PgPool) {
    let (id, cookie) = without_profile(&pool).await;
    let server = server(&pool, settings()).await;
    let chosen = json!(LAST);
    assert_eq!(
        save_profile(&server.app, &cookie, Some(&chosen)).await.0,
        StatusCode::OK
    );
    assert_eq!(stored_look(&pool, id).await, Some(LAST));
    // Sent again, the profile keeps the look: only `/me/look` changes it,
    // under its limit.
    let other = json!(Look { cap: false, ..LAST });
    assert_eq!(
        save_profile(&server.app, &cookie, Some(&other)).await.0,
        StatusCode::OK
    );
    assert_eq!(stored_look(&pool, id).await, Some(LAST));
}

#[sqlx::test]
async fn a_profile_with_a_bad_look_writes_nothing(pool: PgPool) {
    let (id, cookie) = without_profile(&pool).await;
    let server = server(&pool, settings()).await;
    let mut bad: Vec<_> = one_past().into_iter().collect();
    bad.push(("text", json!("short")));
    bad.push(("array", json!([0, 0, 0, 0, false, false, false])));
    for (what, look) in bad {
        assert_eq!(
            save_profile(&server.app, &cookie, Some(&look)).await,
            refused(StatusCode::BAD_REQUEST, "look"),
            "{what}"
        );
    }
    let (name, look): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT display_name, look::text FROM accounts WHERE id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((name, look), (None, None));
}

#[sqlx::test]
async fn a_profile_without_a_look_gets_one(pool: PgPool) {
    for look in [None, Some(Value::Null)] {
        sqlx::query("DELETE FROM accounts")
            .execute(&pool)
            .await
            .unwrap();
        let (id, cookie) = without_profile(&pool).await;
        let server = server(&pool, settings()).await;
        assert_eq!(
            save_profile(&server.app, &cookie, look.as_ref()).await.0,
            StatusCode::OK
        );
        assert!(stored_look(&pool, id).await.unwrap().in_range());
    }
}

/// The circle's snapshot, as `(id, look)` pairs.
async fn circle_looks(player: &mut Player) -> Vec<(PlayerId, Look)> {
    match circle_msg(player).await {
        ServerMsg::Circle { members, .. } => members.iter().map(|m| (m.id, m.look)).collect(),
        other => panic!("expected the circle, got {other:?}"),
    }
}

#[sqlx::test]
async fn a_new_look_shows_to_the_lesson_circle(pool: PgPool) {
    const MASTER: &str = "round-trip-time";
    // One player to a plaza, so only the circle can tell of the change.
    let settings = Settings {
        plaza_cap: 1,
        ..study_settings()
    };
    let catalog = catalog(&pool, true).await;
    let pool_for_server = support::server_pool(&pool);
    let app = app_with_content(settings, Some(pool_for_server), Some(catalog));
    let server = serve(app).await;
    let (_, cookie) = account(&pool, "Ana", Lang::En, 0).await;
    let mut ana = join(server.addr, Some(&cookie), Lang::En).await;
    let mut watcher = join(server.addr, None, Lang::En).await;
    assert_ne!(ana.room, watcher.room);
    ask(&mut watcher, MASTER, Some(1)).await;
    circle_looks(&mut watcher).await;
    ask(&mut ana, MASTER, Some(1)).await;
    circle_looks(&mut ana).await;
    expect_joined(&mut watcher, ana.id).await;

    assert_eq!(change(&server.app, &cookie, &json!(LAST)).await, changed());
    let told = loop {
        if let ServerMsg::LookChanged { id, look } = next_msg(&mut watcher.client).await {
            break (id, look);
        }
    };
    assert_eq!(told, (ana.id, LAST));

    // Whoever arrives later sees it too.
    let mut late = join(server.addr, None, Lang::En).await;
    ask(&mut late, MASTER, Some(1)).await;
    assert!(circle_looks(&mut late).await.contains(&(ana.id, LAST)));
    expect_joined(&mut watcher, late.id).await;

    // And so does a circle joined again on the same connection.
    send(&mut ana, ClientMsg::LeaveCircle).await;
    expect_left(&mut watcher, ana.id).await;
    ask(&mut ana, MASTER, Some(1)).await;
    match circle_msg(&mut watcher).await {
        ServerMsg::CircleJoined { member } => assert_eq!(member.look, LAST),
        other => panic!("expected Ana back, got {other:?}"),
    }
}
