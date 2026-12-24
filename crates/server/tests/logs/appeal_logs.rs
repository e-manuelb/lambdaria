//! The logs carry no appeal, no name and no id (M9 Task 13).

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::moderation::{AppealEntry, AppealRequest, AppealText, SanctionLength};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use tower::ServiceExt;

use crate::support::capture::capture;
use crate::support::chat::{CLIENT_ORIGIN, account, settings};
use crate::support::moderation::{DETAILS, ban, github_id, mute, report};

const TEXT: &str = "marmot-compass-2296";

/// One request; the status and the body.
async fn call(
    app: &Router,
    origin: &str,
    method: &str,
    uri: &str,
    cookie: &str,
    body: &str,
) -> (StatusCode, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::ORIGIN, origin)
        .header(header::COOKIE, cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

/// Makes every later write to `sanctions` fail with an error that quotes the
/// row, appeal and all.
async fn break_sanctions(pool: &PgPool) {
    sqlx::query("ALTER TABLE sanctions ADD CONSTRAINT broken CHECK (id < 0) NOT VALID")
        .execute(pool)
        .await
        .unwrap();
}

#[sqlx::test]
async fn no_appeal_text_in_logs(pool: PgPool) {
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

    let (owner, owner_cookie) = account(&pool, "Olga", Lang::Pt, 0).await;
    let (ana, ana_cookie) = account(&pool, "Anastacia", Lang::Pt, 0).await;
    let (bia, bia_cookie) = account(&pool, "Bianca", Lang::Pt, 0).await;
    let owner_github = github_id(&pool, owner).await;
    let settings = Settings {
        owners: [owner_github].into_iter().collect(),
        ..settings()
    };
    let app = app_with(settings, Some(pool.clone()));
    let muted = mute(&pool, ana, SanctionLength::Hour1).await;
    let made = report(&pool, ana, bia).await;
    let post = async |uri: &str, cookie: &str, body: &str| {
        call(&app, CLIENT_ORIGIN, "POST", uri, cookie, body).await.0
    };
    let get =
        async |uri: &str, cookie: &str| call(&app, CLIENT_ORIGIN, "GET", uri, cookie, "").await;
    let send = async |sanction: i64, cookie: &str| {
        let body = format!(r#"{{"sanction": {sanction}, "text": "{TEXT}"}}"#);
        post("/me/appeal", cookie, &body).await
    };

    // The appeal, with its refusals.
    let odd = format!(r#"{{"sanction": {muted}, "text": "{TEXT}", "{TEXT}": 1}}"#);
    let refused = post("/me/appeal", &ana_cookie, &odd).await;
    assert_eq!(refused, StatusCode::BAD_REQUEST);
    assert_eq!(send(muted, &bia_cookie).await, StatusCode::NOT_FOUND);
    assert_eq!(send(muted, &ana_cookie).await, StatusCode::NO_CONTENT);
    assert_eq!(send(muted, &ana_cookie).await, StatusCode::CONFLICT);

    // The owner's side.
    let (status, page) = get("/mod/appeals", &owner_cookie).await;
    assert_eq!(status, StatusCode::OK);
    assert!(page.contains(TEXT), "{page}");
    let decide = format!("/mod/appeals/{muted}/decide");
    let odd = format!(r#"{{"outcome": "{TEXT}"}}"#);
    let refused = post(&decide, &owner_cookie, &odd).await;
    assert_eq!(refused, StatusCode::BAD_REQUEST);
    let lifted = r#"{"outcome": "lifted"}"#;
    let refused = post(&decide, &ana_cookie, lifted).await;
    assert_eq!(refused, StatusCode::FORBIDDEN);
    let decided = post(&decide, &owner_cookie, lifted).await;
    assert_eq!(decided, StatusCode::NO_CONTENT);
    let again = post(&decide, &owner_cookie, lifted).await;
    assert_eq!(again, StatusCode::CONFLICT);

    // What the player reads back, and the reporter's side.
    for uri in ["/me", "/me/export", "/me/reports"] {
        assert_eq!(get(uri, &ana_cookie).await.0, StatusCode::OK);
    }
    let evil = "https://evil.example";
    let refused = call(&app, evil, "GET", "/me/reports", &ana_cookie, "").await;
    assert_eq!(refused.0, StatusCode::FORBIDDEN);
    let ids = format!(r#"{{"ids": [{made}, {muted}]}}"#);
    let marked = post("/me/reports/seen", &ana_cookie, &ids).await;
    assert_eq!(marked, StatusCode::NO_CONTENT);
    let odd = format!(r#"{{"ids": ["{made}"]}}"#);
    let refused = post("/me/reports/seen", &ana_cookie, &odd).await;
    assert_eq!(refused, StatusCode::BAD_REQUEST);

    // The database refuses each write, with an error that quotes the row:
    // the appeal, the decision and the deletion of the account.
    let banned = ban(&pool, bia, SanctionLength::Day1).await;
    let waits = ban(&pool, ana, SanctionLength::Day1).await;
    assert_eq!(send(waits, &ana_cookie).await, StatusCode::NO_CONTENT);
    break_sanctions(&pool).await;
    let failed = StatusCode::INTERNAL_SERVER_ERROR;
    assert_eq!(send(banned, &bia_cookie).await, failed);
    let decide = format!("/mod/appeals/{waits}/decide");
    assert_eq!(post(&decide, &owner_cookie, lifted).await, failed);
    let delete = post("/me/delete", &ana_cookie, r#"{"confirm": true}"#).await;
    assert_eq!(delete, failed);
    // And a read of the reports.
    sqlx::query("ALTER TABLE reports RENAME COLUMN outcome_seen_at TO gone")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(get("/me/export", &ana_cookie).await.0, failed);

    // And the types that hold the text, if someone ever logs them.
    let text = AppealText::parse(TEXT).unwrap();
    tracing::info!("{text:?}");
    let request = AppealRequest {
        sanction: muted,
        text,
    };
    tracing::info!("{request:?}");
    let entries: Vec<AppealEntry> = serde_json::from_str(&page).unwrap();
    tracing::info!("{entries:?}");

    let logs = captured.text();
    for expected in [
        "an appeal was sent",
        "an appeal was decided",
        "refused a request from another origin",
        "a moderation query failed",
        "a personal data query failed",
        "AppealText",
        "AppealRequest",
        "AppealEntry",
    ] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    // It failed for another reason, so the log must not blame the time.
    assert!(!logs.contains("out of time"), "{logs}");
    let mut secrets: Vec<String> = [TEXT, DETAILS, "Olga", "Anastacia", "Bianca"]
        .map(String::from)
        .to_vec();
    for number in [owner, ana, bia, muted, made, banned, waits, owner_github] {
        secrets.push(number.to_string());
    }
    for secret in secrets {
        let line = logs.lines().find(|line| line.contains(&secret));
        assert_eq!(line, None, "{secret:?} in the logs");
    }
}
