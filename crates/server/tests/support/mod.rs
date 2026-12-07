//! A stand-in for GitHub's OAuth endpoints, shared by the integration tests
//! of the GitHub login (M2 Task 7). It listens on 127.0.0.1, so no test
//! reaches the network.

// Each test binary uses a different part of this module.
#![allow(dead_code, reason = "not every test file uses every helper")]

pub mod chat;
pub mod content;
pub mod study;

use std::collections::HashMap;
use std::net::SocketAddr;

use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Form, Json, Router};
use lambdaria_server::auth::github::{AUTHORIZE_URL, GitHubSettings};
use tokio::net::TcpListener;

/// An obviously fake secret: the tests check it never reaches a log.
pub const FAKE_SECRET: &str = "fake-secret-for-tests-7f3a9c";
pub const CLIENT_ID: &str = "test-client-id";

/// The mock's users: code, access token, GitHub id, login. Alice's
/// second code returns her account under a renamed login.
pub const USERS: [(&str, &str, i64, &str); 3] = [
    ("code-alice", "tok-alice-5e1d", 101, "alice"),
    (
        "code-alice-renamed",
        "tok-alice-renamed",
        101,
        "alice-renamed",
    ),
    ("code-bob", "tok-bob-77c2", 102, "bob"),
];

/// A stand-in for GitHub's token and user endpoints.
pub async fn spawn_mock_github() -> SocketAddr {
    async fn token(Form(form): Form<HashMap<String, String>>) -> Response {
        let field = |name: &str| form.get(name).map(String::as_str);
        if field("client_id") != Some(CLIENT_ID) || field("client_secret") != Some(FAKE_SECRET) {
            return Json(serde_json::json!({"error": "incorrect_client_credentials"}))
                .into_response();
        }
        if field("code") == Some("boom") {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
        match USERS.iter().find(|user| Some(user.0) == field("code")) {
            Some((_, token, _, _)) => Json(serde_json::json!({
                "access_token": token, "token_type": "bearer", "scope": ""
            }))
            .into_response(),
            // GitHub answers a bad code with 200 and an `error` field.
            None => Json(serde_json::json!({"error": "bad_verification_code"})).into_response(),
        }
    }
    async fn user(headers: HeaderMap) -> Response {
        let bearer = headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "));
        match USERS.iter().find(|user| Some(user.1) == bearer) {
            Some((_, _, id, login)) => {
                Json(serde_json::json!({"id": id, "login": login, "email": null})).into_response()
            }
            None => StatusCode::UNAUTHORIZED.into_response(),
        }
    }
    let mock = Router::new()
        .route("/login/oauth/access_token", post(token))
        .route("/user", get(user));
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    addr
}

/// GitHub settings with the mock's URLs and the fake credentials.
pub fn github(mock: SocketAddr) -> GitHubSettings {
    GitHubSettings {
        client_id: CLIENT_ID.to_string(),
        client_secret: FAKE_SECRET.to_string(),
        authorize_url: AUTHORIZE_URL.to_string(),
        token_url: format!("http://{mock}/login/oauth/access_token"),
        user_url: format!("http://{mock}/user"),
    }
}
