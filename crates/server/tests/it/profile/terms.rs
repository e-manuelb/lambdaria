//! Accepting the terms after they changed (M9 Task 19, ADR 049): who is
//! asked, what `POST /me/terms` stores and refuses, and what an account does
//! until it accepts.
//!
//! What the panel answers a moderator with old terms is in
//! `tests/it/moderation.rs`.

use super::*;

use lambdaria_shared::moderation::SanctionLength;
use lambdaria_shared::protocol::ChatAccess;

use crate::support::chat::{
    account, join as join_room, say_and_read, settings as chat_settings,
    spawn_server as spawn_chat_server,
};
use crate::support::moderation::{ban, lift_now};

/// A version nobody can accept any more.
const OLD: &str = "2000-01-01";

/// An account that finished its profile under the terms before the current
/// ones; returns its cookie.
async fn old_account(pool: &PgPool) -> String {
    let cookie = signed_in_account(pool, true).await;
    let (status, _) = post_profile(pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    age_terms(pool).await;
    cookie
}

/// Makes every account one that accepted [`OLD`], a year ago.
async fn age_terms(pool: &PgPool) {
    sqlx::query(
        "UPDATE accounts SET terms_version = $1, terms_accepted_at = now() - interval '1 year'",
    )
    .bind(OLD)
    .execute(pool)
    .await
    .unwrap();
}

async fn post_terms(pool: &PgPool, cookie: &str, version: &str) -> (StatusCode, Value) {
    let body = json!({ "version": version });
    post_from(pool, "/me/terms", cookie, &body, CLIENT_ORIGIN).await
}

/// `(needs_profile, needs_terms)` as `/me` says them.
async fn asked(pool: &PgPool, cookie: &str) -> (Value, Value) {
    let me = me(pool, cookie).await;
    (me["needs_profile"].clone(), me["needs_terms"].clone())
}

const NOTHING: (Value, Value) = (Value::Bool(false), Value::Bool(false));
const PROFILE: (Value, Value) = (Value::Bool(true), Value::Bool(false));
const TERMS: (Value, Value) = (Value::Bool(false), Value::Bool(true));

#[sqlx::test]
async fn old_version_needs_terms(pool: PgPool) {
    let cookie = signed_in_account(&pool, true).await;
    // The profile's form asks for the terms too: one question, not two.
    assert_eq!(asked(&pool, &cookie).await, PROFILE);
    let (status, _) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked(&pool, &cookie).await, NOTHING);

    age_terms(&pool).await;
    assert_eq!(asked(&pool, &cookie).await, TERMS);
    // No version at all is not the current one either.
    sqlx::query("UPDATE accounts SET terms_version = NULL, terms_accepted_at = NULL")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(asked(&pool, &cookie).await, TERMS);

    // A track that is gone brings the profile's form back, and it is enough
    // for both.
    sqlx::query("UPDATE accounts SET track = NULL")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(asked(&pool, &cookie).await, PROFILE);
    let (status, _) = post_profile(&pool, &cookie, &profile()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(asked(&pool, &cookie).await, NOTHING);
}

/// A guest until it accepts, and then itself again, with its own name, look
/// and plaza.
#[sqlx::test]
async fn accepting_restores_the_account(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let look: Look = serde_json::from_str(&stored_look(&pool).await.unwrap()).unwrap();
    let addr = spawn_server(pool.clone()).await;
    let (name, _, lang) = join(addr, &cookie).await;
    assert_ne!(name, "Ana Clara");
    // The plaza the page asked for, as for any guest.
    assert_eq!(lang, Lang::Pt);

    let (status, answer) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["needs_terms"], false);
    assert_eq!(answer, me(&pool, &cookie).await);
    // The same server, not started again.
    assert_eq!(
        join(addr, &cookie).await,
        ("Ana Clara".to_string(), look, Lang::En)
    );
}

/// The version is read when a connection opens: the ones that are open when
/// the terms change go on as the account.
#[sqlx::test]
async fn new_terms_leave_a_live_connection_alone(pool: PgPool) {
    let (_, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    let addr = spawn_chat_server(chat_settings(), Some(pool.clone())).await;
    let mut ana = join_room(addr, Some(&cookie), Lang::Pt).await;
    assert_eq!(ana.access, ChatAccess::Open);
    age_terms(&pool).await;
    let answer = say_and_read(&mut ana, "oi").await;
    assert!(matches!(answer, ServerMsg::Said { .. }), "{answer:?}");
    // A second connection is a guest's.
    let again = join_room(addr, Some(&cookie), Lang::Pt).await;
    assert_eq!(again.access, ChatAccess::Guest);
}

#[sqlx::test]
async fn stale_version_refused(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let before = stored_account(&pool).await;
    let spaced = format!(" {TERMS_VERSION}");
    // The one it has, none, one that is not out yet, and almost the right one.
    for version in [OLD, "", "9999-12-31", spaced.as_str()] {
        let (status, answer) = post_terms(&pool, &cookie, version).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{version:?}");
        assert_eq!(answer, json!({"reason": "terms"}), "{version:?}");
    }
    assert_eq!(stored_account(&pool).await, before);
    assert_eq!(asked(&pool, &cookie).await, TERMS);
}

/// Only the version and its date change: not the name, the look, nor the day
/// the profile was finished, from which a new account's chat wait counts.
#[sqlx::test]
async fn profile_and_wait_untouched(pool: PgPool) {
    const TWO_HOURS: u64 = 2 * 60 * 60;
    let (_, cookie) = account(&pool, "Ana", Lang::Pt, TWO_HOURS).await;
    // A reset name waits for its own form, after this one.
    reset(&pool).await;
    age_terms(&pool).await;
    let others = "SELECT to_jsonb(a) - 'terms_version' - 'terms_accepted_at' FROM accounts a";
    let before: Value = sqlx::query_scalar(others).fetch_one(&pool).await.unwrap();

    let (status, answer) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(answer["name_reset"], "Pick another.");
    let after: Value = sqlx::query_scalar(others).fetch_one(&pool).await.unwrap();
    assert_eq!(after, before);

    let settings = Settings {
        new_account_chat_wait: Duration::from_secs(60 * 60),
        ..chat_settings()
    };
    let addr = spawn_chat_server(settings, Some(pool.clone())).await;
    let ana = join_room(addr, Some(&cookie), Lang::Pt).await;
    assert_eq!(ana.access, ChatAccess::Open);
}

/// Sent again, because the first answer was lost: the same answer, and the
/// date stays the one of the first.
#[sqlx::test]
async fn accepting_twice_keeps_the_first_date(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let first = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(first.0, StatusCode::OK);
    let recent: bool =
        sqlx::query_scalar("SELECT terms_accepted_at > now() - interval '1 hour' FROM accounts")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(recent, "the date of the old terms stayed");

    let stored = stored_account(&pool).await;
    assert_eq!(post_terms(&pool, &cookie, TERMS_VERSION).await, first);
    assert_eq!(stored_account(&pool).await, stored);
}

#[sqlx::test]
async fn terms_need_session_origin_age_and_an_object(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let before = stored_account(&pool).await;
    let (status, _) = post_terms(&pool, "", TERMS_VERSION).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let body = json!({ "version": TERMS_VERSION });
    let (status, _) = post_from(&pool, "/me/terms", &cookie, &body, OTHER_ORIGIN).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    // The value in order, without its name; and no value.
    for body in [json!([TERMS_VERSION]), json!({})] {
        let (status, _) = post_from(&pool, "/me/terms", &cookie, &body, CLIENT_ORIGIN).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    }
    assert_eq!(stored_account(&pool).await, before);

    sqlx::query("UPDATE accounts SET age_confirmed_at = NULL")
        .execute(&pool)
        .await
        .unwrap();
    let before = stored_account(&pool).await;
    let (status, reply) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(reply["reason"], "age");
    assert_eq!(stored_account(&pool).await, before);
}

/// The ban comes first, and it is not a way around the question: once over,
/// the account is asked again.
#[sqlx::test]
async fn banned_with_old_terms_cannot_accept(pool: PgPool) {
    let (id, cookie) = account(&pool, "Ana", Lang::Pt, 0).await;
    age_terms(&pool).await;
    let given = ban(&pool, id, SanctionLength::Days7).await;
    let seen = me(&pool, &cookie).await;
    assert!(seen["ban"].is_object());
    assert_eq!(seen["needs_terms"], true);

    let before = stored_account(&pool).await;
    let (status, reply) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(reply["reason"], "banned");
    assert_eq!(stored_account(&pool).await, before);

    lift_now(&pool, given).await;
    assert_eq!(asked(&pool, &cookie).await, TERMS);
    let (status, _) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::OK);
}

/// What the player may do without accepting: take their data and leave.
#[sqlx::test]
async fn old_terms_still_export_and_delete(pool: PgPool) {
    let cookie = old_account(&pool).await;
    assert_eq!(export(&pool, &cookie).await["terms_version"], OLD);
    let confirm = json!({"confirm": true});
    let (status, _) = post_from(&pool, "/me/delete", &cookie, &confirm, CLIENT_ORIGIN).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let left: i64 = sqlx::query_scalar("SELECT count(*) FROM accounts")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

/// The `account` of the export file.
async fn export(pool: &PgPool, cookie: &str) -> Value {
    let request = Request::get("/me/export")
        .header(header::COOKIE, cookie)
        .body(Body::empty())
        .unwrap();
    let response = app_with(settings(), Some(pool.clone()))
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    let mut file: Value = serde_json::from_slice(&bytes).unwrap();
    file["account"].take()
}

#[sqlx::test]
async fn export_shows_the_new_version(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let before = export(&pool, &cookie).await;
    assert_eq!(before["terms_version"], OLD);
    let (status, _) = post_terms(&pool, &cookie, TERMS_VERSION).await;
    assert_eq!(status, StatusCode::OK);
    let after = export(&pool, &cookie).await;
    assert_eq!(after["terms_version"], TERMS_VERSION);
    assert!(after["terms_accepted_at"].is_string());
    assert_ne!(after["terms_accepted_at"], before["terms_accepted_at"]);
}

/// As `profile_does_not_wait_for_a_locked_row`.
#[sqlx::test]
async fn terms_do_not_wait_for_a_locked_row(pool: PgPool) {
    let cookie = old_account(&pool).await;
    let small = pool_of(&pool, 1);
    let first = connection(&small).await;
    let before = stored_account(&pool).await;
    let mut held = pool.begin().await.unwrap();
    sqlx::query("SELECT 1 FROM accounts FOR UPDATE")
        .execute(&mut *held)
        .await
        .unwrap();
    let answer = tokio::time::timeout(LIMIT, post_terms(&small, &cookie, TERMS_VERSION)).await;
    assert_eq!(answer, Ok(FAILED));
    assert_eq!(connection(&small).await, first);
    held.rollback().await.unwrap();
    assert_eq!(stored_account(&pool).await, before);
    small.close().await;
}
