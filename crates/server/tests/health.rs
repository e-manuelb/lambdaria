//! `GET /health` without a database (M2 Task 4). These tests need no
//! PostgreSQL.

use axum::body::Body;
use axum::http::{Request, StatusCode};
use lambdaria_server::{Settings, app_with};
use lambdaria_shared::protocol::PROTOCOL_VERSION;
use tower::ServiceExt;

#[tokio::test]
async fn health_reports_db_off_without_url() {
    // Book ch. 17 (async): `oneshot` sends one request through the router
    // as a future, with no socket; `.await` runs it to the response.
    let response = app_with(Settings::default(), None)
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = axum::body::to_bytes(response.into_body(), 4096)
        .await
        .unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["db"], "off");
    // The deploy check reads `protocol`; it must still be there.
    assert_eq!(json["protocol"], PROTOCOL_VERSION);
    assert_eq!(json["status"], "ok");
}
