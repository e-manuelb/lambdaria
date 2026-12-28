//! The panel's logs carry no text, no name, no login and no id (M9 Tasks 7A,
//! 8, 7B, 15, 19 and 26A).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::config::HoldKeys;
use lambdaria_server::moderation::sanctions::NewSanction;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::account::TERMS_VERSION;
use lambdaria_shared::moderation::{
    AppointRequest, ModMessage, ReportCategory, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::support::capture::capture;
use crate::support::chat::{CLIENT_ORIGIN, account, settings};
use crate::support::moderation::{DETAILS, HOLD_KEY, SAID, github_id, report};

const MESSAGE: &str = "pelican-anvil-7714";

/// The logins: one account's, nobody's, and one that two accounts have.
const LOGIN: &str = "ocelot-trumpet-3308";
const UNKNOWN: &str = "badger-parasol-6142";
const TWICE: &str = "heron-spindle-8857";

async fn call(app: &Router, method: &str, uri: &str, cookie: &str, body: &str) -> StatusCode {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, CLIENT_ORIGIN)
        .header(header::COOKIE, cookie)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    app.clone().oneshot(request).await.unwrap().status()
}

#[sqlx::test]
async fn no_text_name_login_or_id_in_logs(pool: PgPool) {
    // Ids that no count or duration in a log line can be taken for. Before
    // the capture starts, since this SQL has them in its text.
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
        "ALTER TABLE sanctions ALTER COLUMN id RESTART WITH 950000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let (_guard, captured) = capture();

    let (owner, cookie) = account(&pool, "Olga", Lang::Pt, 0).await;
    let (ana, _) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let owner_github = github_id(&pool, owner).await;
    let settings = Settings {
        owners: [owner_github].into_iter().collect(),
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let id = report(&pool, bia, ana).await;
    let ban = format!(
        r#"{{"type": "sanction", "kind": "ban", "length": "day1", "rule": "spam",
             "message": "{MESSAGE}"}}"#
    );
    let decide = format!("/mod/reports/{id}/decide");
    let post = async |uri: &str, body: &str| call(&app, "POST", uri, &cookie, body).await;
    let get = async |uri: &str| call(&app, "GET", uri, &cookie, "").await;

    assert_eq!(get("/mod/reports").await, StatusCode::OK);
    assert_eq!(get(&format!("/mod/reports/{id}")).await, StatusCode::OK);
    assert_eq!(post(&decide, &ban).await, StatusCode::NO_CONTENT);
    assert_eq!(post(&decide, &ban).await, StatusCode::CONFLICT);
    assert_eq!(get("/mod/history").await, StatusCode::OK);
    let sanction: i64 = sqlx::query_scalar("SELECT id FROM sanctions")
        .fetch_one(&pool)
        .await
        .unwrap();
    let lift = format!("/mod/sanctions/{sanction}/lift");
    assert_eq!(post(&lift, "").await, StatusCode::NO_CONTENT);

    // Appointing and removing, with every refusal the login can get.
    for (account, login) in [(ana, LOGIN), (bia, TWICE), (owner, TWICE)] {
        sqlx::query("UPDATE auth_identities SET login = $2 WHERE account_id = $1")
            .bind(account)
            .bind(login)
            .execute(&pool)
            .await
            .unwrap();
    }
    let ask = async |login: &str, confirm: bool| {
        let body = format!(r#"{{"login": "{login}", "confirm": {confirm}}}"#);
        post("/mod/moderators", &body).await
    };
    let unread = format!(r#"{{"login": "{LOGIN}", "odd": 1}}"#);
    assert_eq!(
        post("/mod/moderators", &unread).await,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(ask(UNKNOWN, true).await, StatusCode::NOT_FOUND);
    assert_eq!(ask(TWICE, true).await, StatusCode::CONFLICT);
    assert_eq!(ask(LOGIN, false).await, StatusCode::OK);
    assert_eq!(ask(LOGIN, true).await, StatusCode::OK);
    assert_eq!(ask(LOGIN, true).await, StatusCode::CONFLICT);
    assert_eq!(get("/mod/moderators").await, StatusCode::OK);
    let handle: String = sqlx::query_scalar("SELECT handle::text FROM moderators")
        .fetch_one(&pool)
        .await
        .unwrap();
    let remove = format!("/mod/moderators/{handle}/remove");
    assert_eq!(post(&remove, "").await, StatusCode::NO_CONTENT);
    assert_eq!(post(&remove, "").await, StatusCode::NOT_FOUND);
    // An error of the database that quotes the row.
    sqlx::query("ALTER TABLE moderators ADD CHECK (account_id < 0) NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let failed = ask(LOGIN, true).await;
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);

    // A write the database refuses, whose error quotes the row.
    sqlx::query("ALTER TABLE sanctions ADD CHECK (kind <> 'ban') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let again = report(&pool, bia, ana).await;
    let decide = format!("/mod/reports/{again}/decide");
    let failed = post(&decide, &ban).await;
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);

    // And the structs that hold all of it, if someone ever logs them.
    let request = AppointRequest {
        login: LOGIN.to_string(),
        confirm: true,
    };
    tracing::info!("{request:?}");
    let new = NewSanction {
        target: ana,
        report: Some(again),
        kind: SanctionKind::Ban,
        rule: ReportCategory::Spam,
        message: ModMessage::parse(MESSAGE).unwrap(),
        length: SanctionLength::Day1,
        actor: owner,
        actor_role: Role::Owner,
    };
    tracing::info!("{new:?}");

    let logs = captured.text();
    for expected in [
        "a report was decided",
        "a sanction was lifted",
        "a moderation query failed",
        "NewSanction",
        "a moderator was appointed",
        "a moderator was removed",
        "AppointRequest",
    ] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    // It failed for another reason, so the log must not blame the time.
    assert!(!logs.contains("out of time"), "{logs}");
    let mut secrets: Vec<String> = [
        DETAILS,
        SAID,
        MESSAGE,
        "Olga",
        "Anastacia",
        "Bianca",
        LOGIN,
        UNKNOWN,
        TWICE,
        &handle,
    ]
    .map(String::from)
    .to_vec();
    for number in [owner, ana, bia, id, again, sanction, owner_github] {
        secrets.push(number.to_string());
    }
    for secret in secrets {
        let line = logs.lines().find(|line| line.contains(&secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}

/// Accepting the terms, and every way it fails: the logs have neither the
/// version, nor a name or an id. The answer to a wrong one says only `terms`.
#[sqlx::test]
async fn no_version_name_or_id_of_the_terms_in_logs(pool: PgPool) {
    const OLD: &str = "osprey-lantern-2291";
    sqlx::query("ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001")
        .execute(&pool)
        .await
        .unwrap();
    // Before the capture starts: the SQL of this test has the version in it.
    let (id, cookie) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    sqlx::query("UPDATE accounts SET terms_version = $1")
        .bind(OLD)
        .execute(&pool)
        .await
        .unwrap();
    let owners = [github_id(&pool, id).await].into_iter().collect();

    let (_guard, captured) = capture();
    let settings = Settings {
        owners,
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let accept = async |version: &str| {
        let body = format!(r#"{{"version": "{version}"}}"#);
        call(&app, "POST", "/me/terms", &cookie, &body).await
    };
    let ok = StatusCode::OK;
    assert_eq!(call(&app, "GET", "/me", &cookie, "").await, ok);
    // Its panel is closed until it accepts.
    let panel = call(&app, "GET", "/mod/reports", &cookie, "").await;
    assert_eq!(panel, StatusCode::FORBIDDEN);
    assert_eq!(accept(OLD).await, StatusCode::BAD_REQUEST);
    assert_eq!(accept(TERMS_VERSION).await, ok);
    // A write the database refuses, whose error quotes the row.
    sqlx::query("ALTER TABLE accounts ADD CHECK (id < 0) NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let failed = StatusCode::INTERNAL_SERVER_ERROR;
    assert_eq!(accept(TERMS_VERSION).await, failed);

    let logs = captured.text();
    for expected in ["terms accepted", "profile refused"] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    for secret in [OLD, TERMS_VERSION, "Anastacia", id.to_string().as_str()] {
        let line = logs.lines().find(|line| line.contains(secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}

/// Resetting a name, and the player saving another, and every way they fail:
/// none of the three names is logged, nor what the moderator wrote.
#[sqlx::test]
async fn no_name_or_message_of_a_reset_in_logs(pool: PgPool) {
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let (_guard, captured) = capture();

    let (owner, cookie) = account(&pool, "Olga", Lang::Pt, 0).await;
    let (ana, ana_cookie) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let settings = Settings {
        owners: [github_id(&pool, owner).await].into_iter().collect(),
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let reset = format!(r#"{{"type": "reset_name", "message": "{MESSAGE}"}}"#);
    let decide = async |id: i64| {
        let uri = format!("/mod/reports/{id}/decide");
        call(&app, "POST", &uri, &cookie, &reset).await
    };
    let save = async |name: &str| {
        let body = format!(r#"{{"name": "{name}"}}"#);
        call(&app, "POST", "/me/name", &ana_cookie, &body).await
    };

    let id = report(&pool, bia, ana).await;
    assert_eq!(decide(id).await, StatusCode::NO_CONTENT);
    assert_eq!(decide(id).await, StatusCode::CONFLICT);
    let neutral: String = sqlx::query_scalar("SELECT display_name FROM accounts WHERE id = $1")
        .bind(ana)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        call(&app, "GET", "/me", &ana_cookie, "").await,
        StatusCode::OK
    );
    assert_eq!(save("idiota").await, StatusCode::BAD_REQUEST);
    assert_eq!(save("Marcelina").await, StatusCode::OK);
    // A write the database refuses, whose error quotes the row.
    sqlx::query("ALTER TABLE accounts ADD CHECK (id < 0) NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let again = report(&pool, bia, ana).await;
    let failed = StatusCode::INTERNAL_SERVER_ERROR;
    assert_eq!(decide(again).await, failed);
    assert_eq!(save("Marcelina").await, failed);

    let logs = captured.text();
    for expected in [
        "a report was decided",
        "a moderation query failed",
        "name saved after a reset",
        "name_filtered",
    ] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    let names = ["Anastacia", "Marcelina", "idiota", "Olga", "Bianca"];
    let mut secrets: Vec<String> = names.map(String::from).to_vec();
    secrets.extend([MESSAGE.to_string(), neutral]);
    for number in [owner, ana, bia, id, again] {
        secrets.push(number.to_string());
    }
    for secret in secrets {
        let line = logs.lines().find(|line| line.contains(&secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}

/// Holding, opening, deciding and releasing a report, and every way they fail, log
/// neither the content nor who is in it, nor anything of the key.
#[sqlx::test]
async fn no_content_id_or_key_of_a_held_report_in_logs(pool: PgPool) {
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let (_guard, captured) = capture();

    let (owner, cookie) = account(&pool, "Olga", Lang::Pt, 0).await;
    let (ana, _) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let settings = Settings {
        owners: [github_id(&pool, owner).await].into_iter().collect(),
        hold_keys: HoldKeys::parse(HOLD_KEY).unwrap(),
        ..settings()
    };
    // As if someone logged the settings.
    tracing::info!("{:?}", settings.hold_keys);
    let without_key = Settings {
        hold_keys: HoldKeys::default(),
        ..settings.clone()
    };
    let without_key = app_with(without_key, Some(pool.clone()));
    let app = app_with(settings, Some(pool.clone()));
    let id = report(&pool, bia, ana).await;
    let uri = format!("/mod/reports/{id}");
    let (hold, release) = (format!("{uri}/hold"), format!("{uri}/release"));
    let post = async |app: &Router, uri: &str| call(app, "POST", uri, &cookie, "").await;
    let open = async |app: &Router| call(app, "GET", &uri, &cookie, "").await;

    let unavailable = StatusCode::SERVICE_UNAVAILABLE;
    assert_eq!(post(&without_key, &hold).await, unavailable);
    assert_eq!(post(&app, &hold).await, StatusCode::NO_CONTENT);
    assert_eq!(post(&app, &hold).await, StatusCode::CONFLICT);
    assert_eq!(open(&app).await, StatusCode::OK);
    assert_eq!(open(&without_key).await, unavailable);
    let decide = format!("{uri}/decide");
    let dismiss = r#"{"type": "dismiss"}"#;
    let decided = call(&app, "POST", &decide, &cookie, dismiss).await;
    assert_eq!(decided, StatusCode::NO_CONTENT);
    let again = call(&app, "POST", &decide, &cookie, dismiss).await;
    assert_eq!(again, StatusCode::CONFLICT);
    let key_id: String = sqlx::query_scalar("SELECT key_id FROM held_reports")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(post(&app, &release).await, StatusCode::NO_CONTENT);
    assert_eq!(post(&app, &hold).await, StatusCode::NO_CONTENT);
    sqlx::query("UPDATE held_reports SET sealed = '\\x00'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(open(&app).await, StatusCode::INTERNAL_SERVER_ERROR);
    // An error of the database that quotes the row.
    sqlx::query("ALTER TABLE held_reports ADD CHECK (report_id < 0) NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let again = report(&pool, bia, ana).await;
    let failed = post(&app, &format!("/mod/reports/{again}/hold")).await;
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);

    let logs = captured.text();
    for expected in [
        "a report was held",
        "a held report was opened",
        "a report was decided",
        "a report was released",
        "a held report failed: no_hold_key",
        "a held report failed: cannot_open",
        "a moderation query failed",
        "HoldKeys",
    ] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    // It failed for another reason, so the log must not blame the time.
    assert!(!logs.contains("out of time"), "{logs}");
    let mut secrets: Vec<String> = [DETAILS, SAID, "Olga", "Anastacia", "Bianca", &key_id]
        .map(String::from)
        .to_vec();
    // Its first digits are enough to know the key was printed.
    secrets.push(HOLD_KEY[..12].to_string());
    for number in [owner, ana, bia, id, again] {
        secrets.push(number.to_string());
    }
    for secret in secrets {
        let line = logs.lines().find(|line| line.contains(&secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}

/// Hiding a message, and every way it fails, logs neither what it says nor
/// which one it is, nor who is in it.
#[sqlx::test]
async fn hiding_leaves_nothing_in_the_logs(pool: PgPool) {
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
        "ALTER TABLE messages ALTER COLUMN id RESTART WITH 960000000001",
        "ALTER TABLE direct_messages ALTER COLUMN id RESTART WITH 970000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let (_guard, captured) = capture();

    let (owner, cookie) = account(&pool, "Olga", Lang::Pt, 0).await;
    let (ana, _) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, _) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let settings = Settings {
        owners: [github_id(&pool, owner).await].into_iter().collect(),
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let hide = async |report: i64| {
        let uri = format!("/mod/reports/{report}/hide-message");
        call(&app, "POST", &uri, &cookie, "").await
    };
    // A report of Bianca's about message `message` of `room`.
    let report_on = async |room: &str, message: i64| {
        let id = report(&pool, bia, ana).await;
        sqlx::query("UPDATE reports SET room = $2, message_id = $3 WHERE id = $1")
            .bind(id)
            .bind(room)
            .bind(message)
            .execute(&pool)
            .await
            .unwrap();
        id
    };
    let mut messages: Vec<i64> = Vec::new();
    for _ in 0..2 {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO messages (room, account_id, text)
             VALUES ('plaza:pt:1', $1, $2) RETURNING id",
        )
        .bind(ana)
        .bind(SAID)
        .fetch_one(&pool)
        .await
        .unwrap();
        messages.push(id);
    }
    let direct: i64 = sqlx::query_scalar(
        "INSERT INTO direct_messages (sender_id, recipient_id, text)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(ana)
    .bind(bia)
    .bind(SAID)
    .fetch_one(&pool)
    .await
    .unwrap();

    let in_room = report_on("plaza:pt:1", messages[0]).await;
    let between = report_on("direct", direct).await;
    for id in [in_room, in_room, between] {
        assert_eq!(hide(id).await, StatusCode::NO_CONTENT);
    }
    // Without a message, and with one that is not there.
    let card = report(&pool, bia, ana).await;
    assert_eq!(hide(card).await, StatusCode::CONFLICT);
    sqlx::query("UPDATE reports SET message_id = NULL WHERE id = $1")
        .bind(card)
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(hide(card).await, StatusCode::CONFLICT);
    // An error of the database that quotes the row.
    sqlx::query("ALTER TABLE mod_actions ADD CHECK (kind <> 'message_hidden') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let failing = report_on("plaza:pt:1", messages[1]).await;
    assert_eq!(hide(failing).await, StatusCode::INTERNAL_SERVER_ERROR);

    let logs = captured.text();
    for expected in ["a reported message was hidden", "a moderation query failed"] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    assert!(!logs.contains("out of time"), "{logs}");
    let mut secrets: Vec<String> = [DETAILS, SAID, "Olga", "Anastacia", "Bianca"]
        .map(String::from)
        .to_vec();
    let ids = [owner, ana, bia, in_room, between, card, failing, direct];
    for number in ids.into_iter().chain(messages) {
        secrets.push(number.to_string());
    }
    for secret in secrets {
        let line = logs.lines().find(|line| line.contains(&secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}
