//! The ticket service. Stage 0 has a single route, `GET /health`; the next
//! stages add tickets, comments, users and events.

use axum::Router;
use axum::routing::get;

/// All the routes of the service. `main.rs` serves it; keeping it here lets
/// tests build the same router.
pub fn app() -> Router {
    Router::new().route("/health", get(routes::health))
}

mod routes {
    use axum::Json;
    use serde_json::{Value, json};

    /// `GET /health`: answers `200 OK` with `{"status":"ok"}` while the
    /// service runs, so tools (and the stage 0 suite) know it is up.
    pub async fn health() -> Json<Value> {
        Json(json!({ "status": "ok" }))
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[tokio::test]
        async fn health_says_ok() {
            let Json(body) = health().await;
            assert_eq!(body, json!({ "status": "ok" }));
        }
    }
}
