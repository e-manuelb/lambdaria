//! The panel's logs carry no text, no name and no id (M9 Task 7A).
//!
//! A test binary of its own, like `tests/report_logs.rs`: alone in its
//! binary, the captured subscriber sees every log line.

use std::io::Write;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use lambdaria_server::moderation::sanctions::NewSanction;
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::moderation::{
    ModMessage, ReportCategory, Role, SanctionKind, SanctionLength,
};
use lambdaria_shared::protocol::Lang;
use sqlx::PgPool;
use tower::ServiceExt;

mod support;

use support::chat::{CLIENT_ORIGIN, account, settings};
use support::moderation::{DETAILS, SAID, github_id, report};

const MESSAGE: &str = "pelican-anvil-7714";

/// A `Write` that appends to a shared buffer, to read the logs back.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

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
async fn no_text_name_or_id_in_logs(pool: PgPool) {
    // Ids that no count or duration in a log line can be taken for. Before
    // the capture starts, since this SQL has them in its text.
    for sql in [
        "ALTER TABLE accounts ALTER COLUMN id RESTART WITH 730000000001",
        "ALTER TABLE reports ALTER COLUMN id RESTART WITH 840000000001",
        "ALTER TABLE sanctions ALTER COLUMN id RESTART WITH 950000000001",
    ] {
        sqlx::query(sql).execute(&pool).await.unwrap();
    }

    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        // The time of a line has digits that could look like an id.
        .without_time()
        .with_writer(move || writer.clone())
        .finish();
    // `#[sqlx::test]` runs on a single-thread runtime, so this thread's
    // subscriber sees the server and sqlx.
    let _guard = tracing::subscriber::set_default(subscriber);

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

    // A write the database refuses, whose error quotes the row.
    sqlx::query("ALTER TABLE sanctions ADD CHECK (kind <> 'ban') NOT VALID")
        .execute(&pool)
        .await
        .unwrap();
    let again = report(&pool, bia, ana).await;
    let decide = format!("/mod/reports/{again}/decide");
    let failed = post(&decide, &ban).await;
    assert_eq!(failed, StatusCode::INTERNAL_SERVER_ERROR);

    // And the one struct that holds all of it, if someone ever logs it.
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

    let logs = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    for expected in [
        "a report was decided",
        "a sanction was lifted",
        "a moderation query failed",
        "NewSanction",
    ] {
        assert!(logs.contains(expected), "{expected:?} is not in the logs");
    }
    let mut secrets: Vec<String> = [DETAILS, SAID, MESSAGE, "Olga", "Anastacia", "Bianca"]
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
