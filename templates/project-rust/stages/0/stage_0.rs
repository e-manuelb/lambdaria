//! Stage 0: the skeleton runs and answers `GET /health`.
//!
//! Book ch. 11.3 (integration tests): this file is copied into
//! `stage-tests/tests/`, where Cargo compiles each file as its own test
//! crate. It uses only the public helpers of `stage_tests`, and it talks to
//! your service over real HTTP, as any client would.

use stage_tests::Service;

#[test]
fn health_answers_ok() {
    let service = Service::start();

    let response = service.get("/health");

    assert_eq!(response.status, 200, "GET /health: {}", response.body);
    assert_eq!(response.json(), serde_json::json!({ "status": "ok" }));
}
