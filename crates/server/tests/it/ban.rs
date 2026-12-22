//! The ban (M9 Task 6): a banned account plays only as a guest and reaches
//! only what is needed to see the ban, take its data and leave; its live
//! connection ends; and once the ban is over it plays on as before.
//!
//! No route gives a sanction yet (M9 Task 7), so the tests store one and
//! send the notice the route will send. They need a PostgreSQL through
//! `DATABASE_URL`, as in `tests/it/chat.rs`; each gets a fresh database with
//! the migrations applied.

use std::path::Path;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use axum::response::Response;
use futures_util::StreamExt;
use lambdaria_server::config::Allowlist;
use lambdaria_server::moderation::sanctions::{Standing, standing};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::{
    CLOSE_NO_RECONNECT, ChatAccess, ClientMsg, ErrorCode, Lang, PlayerId, ServerMsg, TilePos,
    decode,
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio_tungstenite::tungstenite::Message;
use tower::ServiceExt;

use crate::support::chat::{
    CLIENT_ORIGIN, Client, Player, account, assert_nothing_from, connect, join, next_msg, say,
    send, settings, spawn_server, spawn_server_and_notifier, stored,
};
use crate::support::moderation::{TOLD, active_mute, ban, lift_now, mute};
use crate::support::{github, spawn_mock_github};

/// Far above any wait in these tests.
const LIMIT: Duration = Duration::from_secs(20);

/// Reads until the server closes; returns the messages before the close,
/// and its code and reason.
async fn until_closed(client: &mut Client) -> (Vec<ServerMsg>, u16, String) {
    let closed = async {
        let mut before = Vec::new();
        loop {
            match client.next().await {
                Some(Ok(Message::Text(text))) => before.push(decode(&text).unwrap()),
                Some(Ok(Message::Close(Some(close)))) => {
                    return (before, close.code.into(), close.reason.to_string());
                }
                Some(Ok(_)) => {}
                other => panic!("expected a close frame, got {other:?}"),
            }
        }
    };
    tokio::time::timeout(LIMIT, closed).await.expect("a close")
}

/// The server closes `client` because of a ban; returns what came before.
async fn assert_closed_by_ban(client: &mut Client) -> Vec<ServerMsg> {
    let (before, code, reason) = until_closed(client).await;
    assert_eq!((code, reason.as_str()), (CLOSE_NO_RECONNECT, "banned"));
    before
}

/// Everything the room has sent `player` so far. A refused move goes
/// through the same queue, so its `Corrected` comes last.
async fn heard(player: &mut Player) -> Vec<ServerMsg> {
    let to = TilePos { x: 500, y: 500 };
    send(player, ClientMsg::MoveTo { to }).await;
    let mut heard = Vec::new();
    loop {
        match next_msg(&mut player.client).await {
            ServerMsg::Corrected { .. } => return heard,
            msg => heard.push(msg),
        }
    }
}

/// Waits until the room says that `id` left.
async fn wait_for_left(player: &mut Player, id: PlayerId) {
    while next_msg(&mut player.client).await != (ServerMsg::Left { id }) {}
}

/// Joins as the account, and not as a guest, who gets no progress.
async fn join_as_account(addr: std::net::SocketAddr, cookie: &str) -> Player {
    let player = join(addr, Some(cookie), Lang::Pt).await;
    assert!(player.progress.is_some(), "joined as a guest");
    player
}

async fn assert_joins_as_guest(addr: std::net::SocketAddr, cookie: &str) {
    let player = join(addr, Some(cookie), Lang::Pt).await;
    assert_eq!(player.access, ChatAccess::Guest);
    assert!(player.progress.is_none(), "joined as the account");
}

/// Sends one request from the client's page, without a socket.
async fn call(
    app: &Router,
    method: &str,
    uri: &str,
    cookie: &str,
    body: &str,
) -> (StatusCode, Value) {
    let request = Request::builder()
        .method(Method::from_bytes(method.as_bytes()).unwrap())
        .uri(uri)
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    answer(app.clone().oneshot(request).await.unwrap()).await
}

/// The status and the JSON body (`null` without one).
async fn answer(response: Response) -> (StatusCode, Value) {
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

async fn get(app: &Router, uri: &str, cookie: &str) -> (StatusCode, Value) {
    call(app, "GET", uri, cookie, "").await
}

fn refusal() -> (StatusCode, Value) {
    (StatusCode::FORBIDDEN, json!({"reason": "banned"}))
}

fn app(pool: &PgPool) -> Router {
    app_with(settings(), Some(pool.clone()))
}

// ---------------------------------------------------------------------------
// The connection
// ---------------------------------------------------------------------------

#[sqlx::test]
async fn ban_closes_the_live_connection(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    let mut b = join_as_account(addr, &bia).await;

    let id = ban(&pool, ana_id, SanctionLength::Days7).await;
    assert!(notifier.sanctions_changed(ana_id));
    assert_closed_by_ban(&mut a.client).await;
    // Gone from the room, and Bia plays on.
    wait_for_left(&mut b, a.id).await;
    assert!(
        !notifier.sanctions_changed(ana_id),
        "the seat is still held"
    );
    assert_joins_as_guest(addr, &ana).await;

    // Lifted: the account plays again at once, on the same server.
    lift_now(&pool, id).await;
    assert_eq!(
        join_as_account(addr, &ana).await.access,
        ChatAccess::Open,
        "nothing of the ban is left"
    );
}

/// The ban is stored after the connection looked the account up, and no
/// notice comes: the read after the seat finds it.
#[sqlx::test]
async fn ban_racing_a_new_connection(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut b = join_as_account(addr, &bia).await;

    // The connection reads who the account mutes between taking the seat and
    // reading its sanctions. Holding that table stops it right there, so the
    // order is certain.
    let mut held = pool.begin().await.unwrap();
    sqlx::query("LOCK TABLE mutes IN ACCESS EXCLUSIVE MODE")
        .execute(&mut *held)
        .await
        .unwrap();
    let mut a = connect(addr, Some(&ana), Lang::Pt).await;
    let stopped = async {
        let mut waiting = false;
        while !waiting {
            (waiting,) = sqlx::query_as(
                "SELECT EXISTS (SELECT 1 FROM pg_locks
                                WHERE relation = 'mutes'::regclass AND NOT granted)",
            )
            .fetch_one(&pool)
            .await
            .unwrap();
        }
    };
    tokio::time::timeout(LIMIT, stopped)
        .await
        .expect("the connection reaches the held table");
    let id = ban(&pool, ana_id, SanctionLength::Days7).await;
    held.rollback().await.unwrap();

    let before = assert_closed_by_ban(&mut a).await;
    assert!(
        matches!(before.as_slice(), [ServerMsg::Hello { .. }]),
        "no welcome and no progress: {before:?}"
    );
    // No ghost in the room, and nobody in the seat.
    let heard = heard(&mut b).await;
    assert!(
        !heard.iter().any(|m| matches!(m, ServerMsg::Joined { .. })),
        "{heard:?}"
    );
    assert!(!notifier.sanctions_changed(ana_id));

    // The seat keeps no mark of the ban.
    lift_now(&pool, id).await;
    join_as_account(addr, &ana).await;
}

/// The notice never comes: the insert refuses the next message, and the
/// sender's connection ends with it.
#[sqlx::test]
async fn ban_with_a_lost_notice_ends_at_the_next_message(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    let mut b = join_as_account(addr, &bia).await;
    ban(&pool, ana_id, SanctionLength::Days7).await;

    say(&mut a, "oi").await;
    let before = assert_closed_by_ban(&mut a.client).await;
    // A ban is not shown as a mute.
    assert!(
        !before.iter().any(|msg| matches!(
            msg,
            ServerMsg::Said { .. } | ServerMsg::ChatRefused { .. } | ServerMsg::ChatAccess { .. }
        )),
        "{before:?}"
    );
    assert_nothing_from(&mut b, a.id).await;
    assert_eq!(stored(&pool).await, 0);
}

#[sqlx::test]
async fn banned_joins_as_guest(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    ban(&pool, ana_id, SanctionLength::Days7).await;
    let mut b = join_as_account(addr, &bia).await;

    let a = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(a.access, ChatAccess::Guest);
    assert!(a.progress.is_none());
    // The others see a guest, not Ana.
    let heard = heard(&mut b).await;
    let name = heard.iter().find_map(|msg| match msg {
        ServerMsg::Joined { player, .. } if player.id == a.id => Some(&player.name),
        _ => None,
    });
    assert_ne!(name.expect("Bia sees the guest"), "Ana");
}

/// Both at once: the ban rules while it lasts, and the mute still holds
/// after it, whichever would end last.
#[sqlx::test]
async fn mute_and_ban_do_not_hide_each_other(pool: PgPool) {
    let addr = spawn_server(settings(), Some(pool.clone())).await;
    for (name, ban_length, mute_length) in [
        ("Ana", SanctionLength::Day1, SanctionLength::Days7),
        ("Bia", SanctionLength::Days30, SanctionLength::Hour1),
    ] {
        // The ban ends first: the mute is still there.
        let (id, cookie) = account(&pool, name, Lang::Pt, 0).await;
        let given = ban(&pool, id, ban_length).await;
        mute(&pool, id, mute_length).await;
        assert_eq!(standing(&pool, id).await.unwrap(), Standing::Banned);
        assert_joins_as_guest(addr, &cookie).await;
        lift_now(&pool, given).await;
        let until = active_mute(&pool, id).await.ends_at;
        let player = join_as_account(addr, &cookie).await;
        assert_eq!(player.access, ChatAccess::Muted { until }, "{name}");
        drop(player);

        // The mute ends first: the ban is still there.
        let (id, cookie) = account(&pool, &format!("{name}2"), Lang::Pt, 0).await;
        ban(&pool, id, ban_length).await;
        let given = mute(&pool, id, mute_length).await;
        lift_now(&pool, given).await;
        assert_eq!(standing(&pool, id).await.unwrap(), Standing::Banned);
        assert_joins_as_guest(addr, &cookie).await;
    }
}

/// Nobody ends it: the database's clock does, with no notice and on the same
/// server, for the routes and for `/ws`.
#[sqlx::test]
async fn ban_ends_by_itself(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let app = app(&pool);
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    let id = ban(&pool, ana_id, SanctionLength::Day1).await;
    assert!(notifier.sanctions_changed(ana_id));
    assert_closed_by_ban(&mut a.client).await;
    assert_eq!(get(&app, "/me/blocks", &ana).await, refusal());

    // Cut short in the database, which has no length this small, and waited
    // for there: its clock is the one that counts.
    sqlx::query(
        "UPDATE sanctions SET ends_at = clock_timestamp() + interval '1 second' WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("SELECT pg_sleep_until(ends_at) FROM sanctions WHERE id = $1")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(get(&app, "/me/blocks", &ana).await.0, StatusCode::OK);
    assert_eq!(get(&app, "/me", &ana).await.1["ban"], Value::Null);
    assert_eq!(join_as_account(addr, &ana).await.access, ChatAccess::Open);
}

#[sqlx::test]
async fn progress_survives_a_ban(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    for sql in [
        "INSERT INTO progress_chapters (account_id, master_id, required_done) VALUES ($1, 'dns', 2)",
        "INSERT INTO boss_victories (account_id, boss_id) VALUES ($1, 'networking-boss')",
    ] {
        sqlx::query(sql).bind(ana_id).execute(&pool).await.unwrap();
    }
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    let saved = a.progress.take().unwrap();
    assert_eq!(saved.progress.chapters.len(), 1);
    assert_eq!(saved.progress.bosses.len(), 1);

    let id = ban(&pool, ana_id, SanctionLength::Days7).await;
    assert!(notifier.sanctions_changed(ana_id));
    assert_closed_by_ban(&mut a.client).await;
    assert_joins_as_guest(addr, &ana).await;
    lift_now(&pool, id).await;
    assert_eq!(join_as_account(addr, &ana).await.progress, Some(saved));
}

/// When it cannot be known whether the account is banned, the player is a
/// guest, the routes fail, and an open connection ends.
#[sqlx::test]
async fn database_error_never_opens_an_account(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let app = app(&pool);
    let (addr, notifier) = spawn_server_and_notifier(settings(), Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    // Only the sanctions fail; the session and the account still read.
    sqlx::query("ALTER TABLE sanctions RENAME TO sanctions_gone")
        .execute(&pool)
        .await
        .unwrap();

    assert!(notifier.sanctions_changed(ana_id));
    let (before, code, _) = until_closed(&mut a.client).await;
    assert_eq!(code, 1011, "the client reconnects");
    assert_eq!(
        before.last(),
        Some(&ServerMsg::Error {
            code: ErrorCode::ServerError
        })
    );
    assert_joins_as_guest(addr, &ana).await;
    for uri in ["/me", "/me/blocks", "/me/export"] {
        let (status, body) = get(&app, uri, &ana).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        assert_eq!(body, Value::Null, "{uri}");
    }
}

// ---------------------------------------------------------------------------
// The routes
// ---------------------------------------------------------------------------

/// What a ban does not close. Anything else under `/me` or `/mod` must be
/// refused: a new route is closed unless someone adds it here.
const OPEN_TO_A_BAN: [(&str, &str); 3] = [
    ("GET", "/me"),
    ("GET", "/me/export"),
    ("POST", "/me/delete"),
];

/// Every path under `/me` and `/mod` in the server's code, read from its
/// `.route("...")` calls, as axum cannot list a router's routes.
fn account_paths() -> Vec<String> {
    let mut paths = Vec::new();
    let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            // Ways to add a route that this test would not see.
            for hidden in [".nest(", ".nest_service(", ".route_service("] {
                assert!(
                    !source.contains(hidden),
                    "{}: teach this test to read {hidden}",
                    path.display()
                );
            }
            for call in source.split(".route(").skip(1) {
                let literal = call
                    .trim_start()
                    .strip_prefix('"')
                    .and_then(|rest| rest.split_once('"'));
                let Some((route, _)) = literal else {
                    panic!("{}: a route without a literal path", path.display());
                };
                let first = route.split('/').nth(1);
                if matches!(first, Some("me" | "mod")) {
                    paths.push(route.to_string());
                }
            }
        }
    }
    paths
}

/// A body the route accepts, where axum checks it before the handler runs.
fn body_for(path: &str) -> String {
    match path {
        "/me/profile" => json!({
            "name": "Ana", "lang": "pt", "track": "rust", "accept_terms": TERMS_VERSION,
        })
        .to_string(),
        _ => "{}".to_string(),
    }
}

#[sqlx::test]
async fn banned_reaches_only_the_listed_routes(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let app = app(&pool);
    ban(&pool, ana_id, SanctionLength::Days7).await;

    let paths = account_paths();
    // The reading works: a route of each file is there.
    for known in ["/me", "/me/blocks/{handle}/remove", "/me/build/link"] {
        assert!(paths.iter().any(|path| path == known), "{known}: {paths:?}");
    }
    let mut open = Vec::new();
    for path in &paths {
        // Any value does for a parameter: a ban is refused before it counts.
        let uri: String = path
            .split('/')
            .map(|part| if part.starts_with('{') { "1" } else { part })
            .collect::<Vec<_>>()
            .join("/");
        let body = body_for(path);
        let mut answered = false;
        for method in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            let banned = call(&app, method, &uri, &ana, &body).await;
            if banned.0 == StatusCode::METHOD_NOT_ALLOWED {
                continue;
            }
            answered = true;
            if banned != refusal() {
                open.push((method, path.as_str()));
                // Open to the ban, not merely refused for another reason:
                // the empty body is a deletion without its confirmation.
                let expected = match path.as_str() {
                    "/me/delete" => StatusCode::BAD_REQUEST,
                    _ => StatusCode::OK,
                };
                assert_eq!(banned.0, expected, "{method} {path}: {}", banned.1);
            }
            // Someone who is not banned never gets that refusal.
            let free = call(&app, method, &uri, &bia, &body).await;
            assert_ne!(free, refusal(), "{method} {path}");
        }
        assert!(answered, "{path} answers no method this test tries");
    }
    open.sort_unstable();
    let mut expected = OPEN_TO_A_BAN;
    expected.sort_unstable();
    assert_eq!(open, expected, "routes a banned account reaches");
}

/// `/me` says why and until when, in the player's words only.
#[sqlx::test]
async fn me_shows_the_ban_and_the_mute(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let app = app(&pool);
    let (status, me) = get(&app, "/me", &ana).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!((&me["ban"], &me["mute"]), (&Value::Null, &Value::Null));

    let muted = mute(&pool, ana_id, SanctionLength::Hour1).await;
    let banned = ban(&pool, ana_id, SanctionLength::Days7).await;
    let (status, me) = get(&app, "/me", &ana).await;
    assert_eq!(status, StatusCode::OK);
    for (field, kind, id) in [("mute", "chat_mute", muted), ("ban", "ban", banned)] {
        let (ends_at,): (i64,) = sqlx::query_as(
            "SELECT ceil(extract(epoch FROM ends_at))::bigint FROM sanctions WHERE id = $1",
        )
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
        // The whole object: not who gave it, nor a report.
        assert_eq!(
            me[field],
            json!({"kind": kind, "rule": "spam", "message": TOLD, "ends_at": ends_at})
        );
    }
    // The rest of the answer is as it was.
    assert_eq!(me["name"], "Ana");
    assert_eq!(me["needs_profile"], false);

    // A muted player who is not banned saves the profile, and its answer is
    // the same view.
    lift_now(&pool, banned).await;
    let body = body_for("/me/profile");
    let (status, saved) = call(&app, "POST", "/me/profile", &ana, &body).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(saved, get(&app, "/me", &ana).await.1);
    assert_eq!(saved["mute"], me["mute"]);
    assert_eq!(saved["ban"], Value::Null);
}

#[sqlx::test]
async fn banned_can_export_and_delete(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let app = app(&pool);
    ban(&pool, ana_id, SanctionLength::Days7).await;

    let (status, export) = get(&app, "/me/export", &ana).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(export["sanctions"][0]["message"], TOLD);
    let (status, _) = call(&app, "POST", "/me/delete", &ana, r#"{"confirm": true}"#).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, "/me", &ana).await.0, StatusCode::UNAUTHORIZED);
}

/// Otherwise there would be no way to see the ban, export or delete.
#[sqlx::test]
async fn banned_can_sign_in_and_out(pool: PgPool) {
    let settings = Settings {
        login_allowlist: Allowlist::Ids([101].into()),
        github: Some(github(spawn_mock_github().await)),
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let cookie = sign_in(&app).await;
    let (status, me) = get(&app, "/me", &cookie).await;
    assert_eq!(status, StatusCode::OK);
    ban(&pool, me["id"].as_i64().unwrap(), SanctionLength::Days7).await;

    let (status, _) = call(&app, "POST", "/auth/logout", &cookie, "").await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, "/me", &cookie).await.0, StatusCode::UNAUTHORIZED);

    let cookie = sign_in(&app).await;
    let (status, me) = get(&app, "/me", &cookie).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(me["ban"]["kind"], "ban");
    assert_eq!(get(&app, "/me/blocks", &cookie).await, refusal());
}

/// The whole GitHub login of the mock's Alice; returns the session cookie.
async fn sign_in(app: &Router) -> String {
    let start = visit(app, "/auth/github/start?age=1&lang=pt", "").await;
    let location = start.headers()[header::LOCATION].to_str().unwrap();
    let state = location.split("state=").nth(1).unwrap().to_string();
    let state_cookie = cookie_of(&start, "");
    let callback = format!("/auth/github/callback?code=code-alice&state={state}");
    let done = visit(app, &callback, &state_cookie).await;
    cookie_of(&done, "__Host-lambdaria_session=")
}

async fn visit(app: &Router, uri: &str, cookie: &str) -> Response {
    let request = Request::get(uri)
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    app.clone().oneshot(request).await.unwrap()
}

/// The `name=value` of the first cookie set whose text starts with `prefix`.
fn cookie_of(response: &Response, prefix: &str) -> String {
    response
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|value| value.to_str().unwrap())
        .find(|value| value.starts_with(prefix))
        .and_then(|value| value.split(';').next())
        .expect("the cookie is set")
        .to_string()
}
