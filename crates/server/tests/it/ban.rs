//! The ban (M9 Task 6): a banned account plays only as a guest and reaches
//! only what is needed to see the ban, take its data and leave; its live
//! connection ends; and once the ban is over it plays on as before.
//!
//! The tests store the sanctions themselves and send the notice the panel's
//! routes send (`tests/it/moderation.rs` tests those). They need a PostgreSQL
//! through `DATABASE_URL`, as in `tests/it/chat.rs`; each gets a fresh database
//! with the migrations applied.

use std::path::Path;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use axum::response::Response;
use futures_util::{SinkExt, StreamExt};
use lambdaria_server::config::Allowlist;
use lambdaria_server::moderation::sanctions::{Standing, standing};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::{
    BossId, CLOSE_NO_RECONNECT, ChatAccess, ClientMsg, ErrorCode, Gesture, Lang, MasterId,
    PlayerId, ServerMsg, TilePos, decode, encode,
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

/// No notice, and the player says nothing: the connection finds the ban by
/// itself, so nobody walks and studies on under one.
#[sqlx::test]
async fn ban_with_a_lost_notice_ends_a_silent_connection(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let settings = Settings {
        sanctions_check: Duration::from_millis(200),
        ..settings()
    };
    let addr = spawn_server(settings, Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    ban(&pool, ana_id, SanctionLength::Days7).await;
    assert_closed_by_ban(&mut a.client).await;
}

/// Everything a banned player could still do on an open connection ends with
/// it, one period later: gestures, lessons, bosses, reports and blocks. The
/// second tab, which joined as a guest beside it, is the only one left.
#[sqlx::test]
async fn a_lost_ban_leaves_only_the_guest_of_the_second_tab(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let settings = Settings {
        sanctions_check: Duration::from_secs(1),
        ..settings()
    };
    let addr = spawn_server(settings, Some(pool.clone())).await;
    let mut a = join_as_account(addr, &ana).await;
    let mut b = join_as_account(addr, &bia).await;
    ban(&pool, ana_id, SanctionLength::Days7).await;
    let mut tab = join(addr, Some(&ana), Lang::Pt).await;
    assert_eq!(tab.access, ChatAccess::Guest);

    assert_closed_by_ban(&mut a.client).await;
    wait_for_left(&mut b, a.id).await;
    // What the closed tab still sends is not played.
    for msg in [
        ClientMsg::Gesture {
            gesture: Gesture::Wave,
        },
        ClientMsg::StartChapter {
            master: MasterId::new("dns").unwrap(),
            chapter: 1,
        },
        ClientMsg::StartBoss {
            boss: BossId::new("networking-boss").unwrap(),
        },
        ClientMsg::Report {
            id: b.id,
            msg: None,
            category: None,
            details: None,
            also_mute: false,
        },
        ClientMsg::Block { id: b.id },
    ] {
        // The connection may refuse the frame already.
        let _ = a.client.send(Message::text(encode(&msg))).await;
    }
    assert_nothing_from(&mut b, a.id).await;
    let (stored,): (i64,) =
        sqlx::query_as("SELECT (SELECT count(*) FROM reports) + (SELECT count(*) FROM blocks)")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(stored, 0);

    // Who is in the plaza, as a newcomer is told.
    let mut newcomer = connect(addr, None, Lang::Pt).await;
    let players = loop {
        if let ServerMsg::Welcome { players, .. } = next_msg(&mut newcomer).await {
            break players;
        }
    };
    let there: Vec<_> = players.iter().map(|player| player.id).collect();
    assert!(!there.contains(&a.id), "{players:?}");
    assert!(there.contains(&tab.id) && there.contains(&b.id));
    assert!(!players.iter().any(|player| player.name == "Ana"));
    // The guest plays on, and is still a guest after further checks.
    let _ = heard(&mut tab).await;
}

/// A longer ban under a short mute, and its notice lost: the end of the mute
/// ends the connection instead of opening the chat. The periodic check is
/// out of the way, so only the mute's own timer can do it.
#[sqlx::test]
async fn ban_under_a_short_mute_never_shows_as_open(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let settings = Settings {
        sanctions_check: Duration::from_secs(3_600),
        ..settings()
    };
    let addr = spawn_server(settings, Some(pool.clone())).await;
    let id = mute(&pool, ana_id, SanctionLength::Hour1).await;
    sqlx::query(
        "UPDATE sanctions SET ends_at = clock_timestamp() + interval '10 seconds' WHERE id = $1",
    )
    .bind(id)
    .execute(&pool)
    .await
    .unwrap();
    let mut a = join_as_account(addr, &ana).await;
    assert!(matches!(a.access, ChatAccess::Muted { .. }));

    ban(&pool, ana_id, SanctionLength::Days7).await;
    let before = assert_closed_by_ban(&mut a.client).await;
    assert!(
        !before
            .iter()
            .any(|msg| matches!(msg, ServerMsg::ChatAccess { .. })),
        "{before:?}"
    );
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

/// Who a route answers.
// Book ch. 6 (enums): the status travels only with the case that has one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Access {
    /// Needs an account, and a banned one gets 403 `banned`.
    Closed,
    /// Needs an account, and a banned one is answered too: with this status
    /// here, so that it is not merely refused for another reason.
    OpenToABan(StatusCode),
    /// Needs no account; a ban changes nothing.
    Public,
}

/// One request a route answers.
struct Row {
    method: &'static str,
    path: &'static str,
    body: String,
    access: Access,
}

const UNLINK: &str = r#"{"track": "rust"}"#;
const HIDE: &str = r#"{"track": "rust", "show": false}"#;
const SHOW: &str = r#"{"track": "rust", "show": true}"#;

/// The route that exists only with `--features dev-login`.
const DEV_LOGIN: &str = "/auth/dev";

/// Every route of the server. A new one fails the tests below until someone
/// decides here what a banned account gets from it.
fn routes() -> Vec<Row> {
    use Access::{Closed, OpenToABan, Public};
    let row = |method, path, body: &str, access| Row {
        method,
        path,
        body: body.to_string(),
        access,
    };
    // axum checks a typed body before the handler runs, so the profile needs
    // one it accepts.
    vec![
        row("GET", "/me", "", OpenToABan(StatusCode::OK)),
        row("GET", "/me/export", "", OpenToABan(StatusCode::OK)),
        // Without its confirmation, so nobody is deleted here.
        row(
            "POST",
            "/me/delete",
            "{}",
            OpenToABan(StatusCode::BAD_REQUEST),
        ),
        row("POST", "/me/profile", &profile_body(), Closed),
        row("GET", "/me/blocks", "", Closed),
        row("POST", "/me/blocks/{handle}/remove", "{}", Closed),
        // Without a sanction, so nothing is appealed here.
        row(
            "POST",
            "/me/appeal",
            "{}",
            OpenToABan(StatusCode::BAD_REQUEST),
        ),
        row("GET", "/me/reports", "", Closed),
        row("POST", "/me/reports/seen", "{}", Closed),
        row("POST", "/me/progress/claim", "{}", Closed),
        row("GET", "/me/build", "", Closed),
        row("POST", "/me/build/link", "{}", Closed),
        row("POST", "/me/build/check", "{}", Closed),
        row("POST", "/me/build/incident/offer", "{}", Closed),
        row(
            "POST",
            "/me/build/unlink",
            UNLINK,
            OpenToABan(StatusCode::NO_CONTENT),
        ),
        // Hiding the page is open, and there is none to hide here. Showing it
        // is closed, and so is a body that asks for neither.
        row(
            "POST",
            "/me/build/visibility",
            HIDE,
            OpenToABan(StatusCode::NOT_FOUND),
        ),
        row("POST", "/me/build/visibility", SHOW, Closed),
        row("POST", "/me/build/visibility", "{}", Closed),
        row("GET", "/mod/reports", "", Closed),
        row("GET", "/mod/reports/{id}", "", Closed),
        row("POST", "/mod/reports/{id}/decide", "{}", Closed),
        row("POST", "/mod/sanctions/{id}/lift", "{}", Closed),
        row("GET", "/mod/appeals", "", Closed),
        row("POST", "/mod/appeals/{id}/decide", "{}", Closed),
        row("GET", "/mod/history", "", Closed),
        row("GET", "/mod/moderators", "", Closed),
        row("POST", "/mod/moderators", "{}", Closed),
        row("POST", "/mod/moderators/{handle}/remove", "{}", Closed),
        row("GET", "/build/profile/{handle}", "", Public),
        row("GET", "/content/outline", "", Public),
        row("GET", "/content/master/{master_id}", "", Public),
        row("GET", "/content/techniques", "", Public),
        row("GET", "/content/workshop/{track}", "", Public),
        row("GET", "/health", "", Public),
        // A banned account plays as a guest (`banned_joins_as_guest`).
        row("GET", "/ws", "", Public),
        row("GET", "/auth/github/start", "", Public),
        row("GET", "/auth/github/callback", "", Public),
        row("GET", DEV_LOGIN, "", Public),
        // The last one: it ends the session the others need.
        row(
            "POST",
            "/auth/logout",
            "",
            OpenToABan(StatusCode::NO_CONTENT),
        ),
    ]
}

/// A profile the route accepts.
fn profile_body() -> String {
    json!({"name": "Ana", "lang": "pt", "track": "rust", "accept_terms": TERMS_VERSION}).to_string()
}

/// The path with a value for each parameter. Any does: a ban is refused
/// before it counts.
fn filled(path: &str) -> String {
    path.split('/')
        .map(|part| if part.starts_with('{') { "1" } else { part })
        .collect::<Vec<_>>()
        .join("/")
}

/// Whether this build of the server has the route.
fn is_built(path: &str) -> bool {
    path != DEV_LOGIN || cfg!(feature = "dev-login")
}

/// Every path in the server's code, read from its `.route("...")` calls, as
/// axum cannot list a router's routes. A path behind a feature is there
/// whether the feature is on or not.
fn paths_in_the_source() -> Vec<String> {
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
            // A unit test may build a router of its own; the tests are the
            // end of their file.
            let source = source
                .split_once("#[cfg(test)]\nmod tests {")
                .map_or(source.as_str(), |(code, _)| code);
            // Ways to add a route that this test would not see.
            for hidden in [".nest(", ".nest_service(", ".route_service(", ".fallback"] {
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
                paths.push(route.to_string());
            }
        }
    }
    paths
}

/// The table is complete: it has every path of the source, with every method
/// the path answers, and nothing else.
#[sqlx::test]
async fn every_route_is_in_the_table(pool: PgPool) {
    let app = app(&pool);
    let rows = routes();
    let paths = paths_in_the_source();
    for row in &rows {
        assert!(
            paths.iter().any(|path| path == row.path),
            "{} is in the table and not in the source",
            row.path
        );
    }
    let mut missing = Vec::new();
    for path in &paths {
        if !rows.iter().any(|row| row.path == path) {
            missing.push(path.clone());
        }
        if !is_built(path) {
            continue;
        }
        for method in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            let (status, _) = call(&app, method, &filled(path), "", "").await;
            let listed = rows
                .iter()
                .any(|row| row.path == path && row.method == method);
            if status != StatusCode::METHOD_NOT_ALLOWED && !listed {
                missing.push(format!("{method} {path}"));
            }
        }
    }
    assert!(missing.is_empty(), "routes not in the table: {missing:?}");
}

#[sqlx::test]
async fn banned_reaches_only_the_listed_routes(pool: PgPool) {
    let (ana_id, ana) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia) = account(&pool, "Bia", Lang::Pt, 0).await;
    let app = app(&pool);
    ban(&pool, ana_id, SanctionLength::Days7).await;

    for row in routes().iter().filter(|row| is_built(row.path)) {
        let Row {
            method,
            path,
            body,
            access,
        } = row;
        let uri = filled(path);
        let name = format!("{method} {path} {body}");
        let banned = call(&app, method, &uri, &ana, body).await;
        assert_ne!(banned.0, StatusCode::METHOD_NOT_ALLOWED, "{name}");
        match access {
            Access::Closed => {
                assert_eq!(banned, refusal(), "{name}");
                // It does need an account: it is not a public route that a
                // ban happens to close.
                let (status, _) = call(&app, method, &uri, "", body).await;
                assert_eq!(status, StatusCode::UNAUTHORIZED, "{name}");
            }
            Access::OpenToABan(status) => {
                assert_eq!(banned.0, *status, "{name}: {}", banned.1);
            }
            Access::Public => assert_ne!(banned, refusal(), "{name}"),
        }
        // Someone who is not banned never gets that refusal.
        let free = call(&app, method, &uri, &bia, body).await;
        assert_ne!(free, refusal(), "{name}");
    }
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
            json!({"id": id, "kind": kind, "rule": "spam", "message": TOLD, "ends_at": ends_at})
        );
    }
    // The rest of the answer is as it was.
    assert_eq!(me["name"], "Ana");
    assert_eq!(me["needs_profile"], false);

    // A muted player who is not banned saves the profile, and its answer is
    // the same view.
    lift_now(&pool, banned).await;
    let (status, saved) = call(&app, "POST", "/me/profile", &ana, &profile_body()).await;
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
