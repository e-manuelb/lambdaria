//! The Lambdaria game server: HTTP routes and the WebSocket endpoint.
//!
//! The server is the judge: it decides every result and never trusts what
//! the client claims.

pub mod config;
mod ws;

use axum::Router;
use axum::routing::get;
use axum::{Json, response::IntoResponse};
use lambdaria_shared::crate_version;
use lambdaria_shared::protocol::PROTOCOL_VERSION;

/// Builds the router with every route the server exposes.
pub fn app() -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/ws", get(ws::upgrade))
}

/// `GET /health`: liveness check for the deploy, with the versions running.
///
/// Book ch. 17 (async): handlers are `async fn`s; axum awaits them for each
/// request.
async fn health() -> impl IntoResponse {
    // Book ch. 10 (traits): `impl IntoResponse` means "some type that can
    // become an HTTP response", here a JSON body with status 200.
    Json(serde_json::json!({
        "status": "ok",
        "version": crate_version(),
        "protocol": PROTOCOL_VERSION,
    }))
}
