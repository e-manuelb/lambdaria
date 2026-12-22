//! The account's own mutes and blocks over HTTP (M2 Task 17b): `GET
//! /me/blocks` lists the people the signed-in account muted or blocked,
//! each with an opaque handle, and `POST /me/blocks/{handle}/remove` undoes
//! one, even when that person is no longer in the room.
//!
//! The tests need a PostgreSQL through `DATABASE_URL`, as in
//! `tests/it/chat.rs`; each gets a fresh database with the migrations applied.

use std::net::SocketAddr;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::Response;
use lambdaria_server::app_with;
use lambdaria_server::auth::session::COOKIE_NAME;
use lambdaria_shared::protocol::{ClientMsg, Lang, PlayerId};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tower::ServiceExt;

use crate::support;
use crate::support::chat::{CLIENT_ORIGIN, account, join, next_hidden, send, settings};

const OTHER_ORIGIN: &str = "https://evil.example";

/// Sends one request to the router, without a socket.
async fn call(app: &Router, request: Request<Body>) -> Response {
    app.clone().oneshot(request).await.unwrap()
}

/// `GET /me/blocks` with the cookie, if any, from the client's page.
fn list_req(cookie: Option<&str>) -> Request<Body> {
    let mut request = Request::get("/me/blocks").header(header::ORIGIN, CLIENT_ORIGIN);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.body(Body::empty()).unwrap()
}

/// `POST /me/blocks/{handle}/remove` with the cookie, if any, from the
/// client's page.
fn remove_req(cookie: Option<&str>, handle: &str) -> Request<Body> {
    let mut request =
        Request::post(format!("/me/blocks/{handle}/remove")).header(header::ORIGIN, CLIENT_ORIGIN);
    if let Some(cookie) = cookie {
        request = request.header(header::COOKIE, cookie);
    }
    request.body(Body::empty()).unwrap()
}

async fn body_text(response: Response) -> String {
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    String::from_utf8(bytes.to_vec()).unwrap()
}

/// The list `cookie`'s account gets, as JSON items.
async fn list(app: &Router, cookie: &str) -> Vec<serde_json::Value> {
    let response = call(app, list_req(Some(cookie))).await;
    assert_eq!(response.status(), StatusCode::OK);
    let text = body_text(response).await;
    serde_json::from_str(&text).unwrap()
}

/// The `(name, kind)` of every item, sorted.
fn names_and_kinds(items: &[serde_json::Value]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = items
        .iter()
        .map(|item| {
            (
                item["name"].as_str().unwrap().to_string(),
                item["kind"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    pairs.sort();
    pairs
}

/// The handle of the item naming `name` with `kind`.
fn handle_of(items: &[serde_json::Value], name: &str, kind: &str) -> String {
    items
        .iter()
        .find(|item| item["name"] == name && item["kind"] == kind)
        .unwrap_or_else(|| panic!("no {kind} of {name} in {items:?}"))["handle"]
        .as_str()
        .unwrap()
        .to_string()
}

async fn mute(pool: &PgPool, by: i64, of: i64) {
    sqlx::query("INSERT INTO mutes (muter_id, muted_id) VALUES ($1, $2)")
        .bind(by)
        .bind(of)
        .execute(pool)
        .await
        .unwrap();
}

async fn block(pool: &PgPool, by: i64, of: i64) {
    sqlx::query("INSERT INTO blocks (blocker_id, blocked_id) VALUES ($1, $2)")
        .bind(by)
        .bind(of)
        .execute(pool)
        .await
        .unwrap();
}

/// `(muter, muted)` rows of `mutes`, sorted.
async fn mutes(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT muter_id, muted_id FROM mutes ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// `(blocker, blocked)` rows of `blocks`, sorted.
async fn blocks(pool: &PgPool) -> Vec<(i64, i64)> {
    sqlx::query_as("SELECT blocker_id, blocked_id FROM blocks ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

/// Whether `text` is a UUID in its usual form: 8-4-4-4-12 lowercase hex.
fn looks_like_uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    groups.iter().map(|g| g.len()).collect::<Vec<_>>() == [8, 4, 4, 4, 12]
        && groups
            .iter()
            .all(|g| g.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
}

/// Starts `app` on a random port; requests sent to clones of `app` share
/// its state, so they reach the same connections as the sockets.
async fn serve(app: &Router) -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let app = app.clone();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    addr
}

#[sqlx::test]
async fn list_shows_only_own_rows(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    // Ana mutes and blocks Bia (two rows), blocks Caio. Bia mutes Ana and
    // Caio blocks Ana: rows about Ana, which are not hers to see. Caio
    // mutes Bia: nothing to do with Ana at all.
    mute(&pool, ana, bia).await;
    block(&pool, ana, bia).await;
    block(&pool, ana, caio).await;
    mute(&pool, bia, ana).await;
    block(&pool, caio, ana).await;
    mute(&pool, caio, bia).await;
    let app = app_with(settings(), Some(pool.clone()));

    let response = call(&app, list_req(Some(&ana_cookie))).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("application/json")
    );
    assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    let items: Vec<serde_json::Value> = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(
        names_and_kinds(&items),
        [
            ("Bia".to_string(), "block".to_string()),
            ("Bia".to_string(), "mute".to_string()),
            ("Caio".to_string(), "block".to_string()),
        ]
    );
    // Each item holds exactly a name, a kind and a handle.
    for item in &items {
        let mut keys: Vec<&String> = item.as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(keys, ["handle", "kind", "name"]);
    }
    // Muted and blocked: two rows, two different handles.
    assert_ne!(
        handle_of(&items, "Bia", "mute"),
        handle_of(&items, "Bia", "block")
    );

    // Bia sees only her own mute of Ana.
    let bia_items = list(&app, &bia_cookie).await;
    assert_eq!(
        names_and_kinds(&bia_items),
        [("Ana".to_string(), "mute".to_string())]
    );
}

#[sqlx::test]
async fn handle_reveals_no_id(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    mute(&pool, ana, bia).await;
    block(&pool, ana, caio).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let addr = serve(&app).await;
    // Bia online, so a player id exists for her too.
    let b = join(addr, Some(&bia_cookie), Lang::Pt).await;

    let response = call(&app, list_req(Some(&ana_cookie))).await;
    let text = body_text(response).await;
    let items: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap();
    assert_eq!(items.len(), 2);
    for item in &items {
        let handle = item["handle"].as_str().unwrap();
        assert!(looks_like_uuid(handle), "{handle}");
        for id in [ana, bia, caio, i64::from(b.id.0)] {
            assert_ne!(handle, id.to_string());
        }
    }
    // No field of the answer carries an account id: only names, kinds and
    // handles, none of them a number.
    for item in &items {
        for value in item.as_object().unwrap().values() {
            assert!(value.is_string(), "{value}");
        }
    }
}

#[sqlx::test]
async fn remove_own_mute_updates_open_socket(pool: PgPool) {
    let (_, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (_, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let addr = serve(&app).await;
    let mut a = join(addr, Some(&ana_cookie), Lang::Pt).await;
    let b = join(addr, Some(&bia_cookie), Lang::Pt).await;
    send(&mut a, ClientMsg::Mute { id: b.id }).await;
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);

    let handle = handle_of(&list(&app, &ana_cookie).await, "Bia", "mute");
    let response = call(&app, remove_req(Some(&ana_cookie), &handle)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);
    assert!(body_text(response).await.is_empty());

    // The row is gone, and Ana's open socket re-read her list.
    assert!(mutes(&pool).await.is_empty());
    assert!(list(&app, &ana_cookie).await.is_empty());
    assert_eq!(next_hidden(&mut a.client).await, Vec::<PlayerId>::new());
}

#[sqlx::test]
async fn remove_own_block_updates_both_sides(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    // Ana also mutes Bia: removing the block leaves the mute.
    mute(&pool, ana, bia).await;
    block(&pool, ana, bia).await;
    let app = app_with(settings(), Some(support::server_pool(&pool)));
    let addr = serve(&app).await;
    let mut a = join(addr, Some(&ana_cookie), Lang::Pt).await;
    let mut b = join(addr, Some(&bia_cookie), Lang::Pt).await;
    // Bia's join changes Ana's room: she gets a fresh list naming Bia.
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(b.hidden, vec![a.id]);

    let handle = handle_of(&list(&app, &ana_cookie).await, "Bia", "block");
    let response = call(&app, remove_req(Some(&ana_cookie), &handle)).await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    assert!(blocks(&pool).await.is_empty());
    assert_eq!(mutes(&pool).await, vec![(ana, bia)]);
    // Ana still mutes Bia; Bia hears Ana again (a block hides both ways,
    // a mute only one).
    assert_eq!(next_hidden(&mut a.client).await, vec![b.id]);
    assert_eq!(next_hidden(&mut b.client).await, Vec::<PlayerId>::new());
}

#[sqlx::test]
async fn foreign_and_unknown_handles_get_the_same_404(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    mute(&pool, bia, ana).await;
    block(&pool, bia, ana).await;
    let app = app_with(settings(), Some(pool.clone()));
    let bia_items = list(&app, &bia_cookie).await;
    let bia_mute = handle_of(&bia_items, "Ana", "mute");
    let bia_block = handle_of(&bia_items, "Ana", "block");

    // Ana tries Bia's handles, one that exists nowhere, and junk.
    let mut answers = Vec::new();
    for handle in [
        bia_mute.as_str(),
        bia_block.as_str(),
        "00000000-0000-4000-8000-000000000000",
        "not-a-handle",
        "1",
    ] {
        let response = call(&app, remove_req(Some(&ana_cookie), handle)).await;
        let status = response.status();
        answers.push((status, body_text(response).await));
    }
    for answer in &answers {
        assert_eq!(answer, &answers[0]);
    }
    assert_eq!(answers[0].0, StatusCode::NOT_FOUND);

    // Bia's rows survive.
    assert_eq!(mutes(&pool).await, vec![(bia, ana)]);
    assert_eq!(blocks(&pool).await, vec![(bia, ana)]);
    assert_eq!(list(&app, &bia_cookie).await.len(), 2);
}

#[sqlx::test]
async fn removing_twice_is_404_the_second_time(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    mute(&pool, ana, bia).await;
    let app = app_with(settings(), Some(pool.clone()));
    let handle = handle_of(&list(&app, &ana_cookie).await, "Bia", "mute");

    let first = call(&app, remove_req(Some(&ana_cookie), &handle)).await;
    assert_eq!(first.status(), StatusCode::NO_CONTENT);
    let second = call(&app, remove_req(Some(&ana_cookie), &handle)).await;
    assert_eq!(second.status(), StatusCode::NOT_FOUND);
}

#[sqlx::test]
async fn without_session_both_endpoints_are_401(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    mute(&pool, ana, bia).await;
    let app = app_with(settings(), Some(pool.clone()));
    let handle = handle_of(&list(&app, &ana_cookie).await, "Bia", "mute");

    let bad_cookie = format!("{COOKIE_NAME}={}", "00".repeat(32));
    let bad_cookie = bad_cookie.as_str();
    for cookie in [None, Some(bad_cookie)] {
        let listed = call(&app, list_req(cookie)).await;
        assert_eq!(listed.status(), StatusCode::UNAUTHORIZED);
        let removed = call(&app, remove_req(cookie, &handle)).await;
        assert_eq!(removed.status(), StatusCode::UNAUTHORIZED);
    }
    // Without a database there are no sessions either.
    let no_db = app_with(settings(), None);
    assert_eq!(
        call(&no_db, list_req(Some(&ana_cookie))).await.status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(mutes(&pool).await, vec![(ana, bia)]);
}

#[sqlx::test]
async fn other_origin_is_refused(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    mute(&pool, ana, bia).await;
    let app = app_with(settings(), Some(pool.clone()));
    let handle = handle_of(&list(&app, &ana_cookie).await, "Bia", "mute");

    // The list is personal data: another site's page gets 403, as for the
    // export. The removal is a POST, so the general `Origin` check stops it.
    let listed = Request::get("/me/blocks")
        .header(header::ORIGIN, OTHER_ORIGIN)
        .header(header::COOKIE, &ana_cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(call(&app, listed).await.status(), StatusCode::FORBIDDEN);
    let removed = Request::post(format!("/me/blocks/{handle}/remove"))
        .header(header::ORIGIN, OTHER_ORIGIN)
        .header(header::COOKIE, &ana_cookie)
        .body(Body::empty())
        .unwrap();
    assert_eq!(call(&app, removed).await.status(), StatusCode::FORBIDDEN);
    assert_eq!(mutes(&pool).await, vec![(ana, bia)]);
}

#[sqlx::test]
async fn deleted_account_leaves_no_rows_either_side(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    // Ana as owner and as target, plus a row without her.
    mute(&pool, ana, bia).await;
    block(&pool, ana, caio).await;
    mute(&pool, bia, ana).await;
    block(&pool, bia, ana).await;
    mute(&pool, bia, caio).await;
    let app = app_with(settings(), Some(pool.clone()));

    let delete = Request::post("/me/delete")
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::COOKIE, &ana_cookie)
        .body(Body::from(r#"{"confirm": true}"#))
        .unwrap();
    assert_eq!(call(&app, delete).await.status(), StatusCode::NO_CONTENT);

    assert_eq!(mutes(&pool).await, vec![(bia, caio)]);
    assert!(blocks(&pool).await.is_empty());
    // Bia's list no longer names Ana.
    assert_eq!(
        names_and_kinds(&list(&app, &bia_cookie).await),
        [("Caio".to_string(), "mute".to_string())]
    );
    // And Ana's old cookie lists nothing.
    assert_eq!(
        call(&app, list_req(Some(&ana_cookie))).await.status(),
        StatusCode::UNAUTHORIZED
    );
}

#[sqlx::test]
async fn export_handles_match_the_list(pool: PgPool) {
    let (ana, ana_cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bia", Lang::Pt, 0).await;
    let (caio, _) = account(&pool, "Caio", Lang::Pt, 0).await;
    mute(&pool, ana, bia).await;
    block(&pool, ana, caio).await;
    let app = app_with(settings(), Some(pool.clone()));
    let items = list(&app, &ana_cookie).await;

    let export = Request::get("/me/export")
        .header(header::COOKIE, &ana_cookie)
        .body(Body::empty())
        .unwrap();
    let response = call(&app, export).await;
    assert_eq!(response.status(), StatusCode::OK);
    let export: serde_json::Value = serde_json::from_str(&body_text(response).await).unwrap();
    assert_eq!(
        export["mutes"][0]["handle"].as_str().unwrap(),
        handle_of(&items, "Bia", "mute")
    );
    assert_eq!(
        export["blocks"][0]["handle"].as_str().unwrap(),
        handle_of(&items, "Caio", "block")
    );
}
