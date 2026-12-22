//! The panel's logs carry no text, no name, no login and no id (M9 Tasks 7A
//! and 8).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::moderation::sanctions::NewSanction;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::moderation::{
    AppointRequest, ModMessage, ReportCategory, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::capture::capture;
use crate::support::chat::{CLIENT_ORIGIN, account, settings};
use crate::support::moderation::{DETAILS, SAID, github_id, report};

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
