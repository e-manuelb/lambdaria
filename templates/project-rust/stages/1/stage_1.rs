//! Stage 1: tickets. Create, read, list, update and delete them, with the
//! right status codes and validation, as `stages/openapi.yaml` describes.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service, so
//! each one begins with no tickets and the tests cannot disturb each other.

use serde_json::{Value, json};
use stage_tests::{Response, Service};

/// Creates a ticket and returns its JSON, failing the test on any other
/// answer than `201 Created`.
fn create(service: &Service, body: Value) -> Value {
    let response = service.post("/tickets", &body.to_string());
    assert_eq!(
        response.status, 201,
        "POST /tickets {body}: {}",
        response.body
    );
    response.json()
}

/// The `error.code` of an error answer, after checking the answer's status
/// and that the error body has the shape of the contract.
fn error_code(response: &Response, status: u16) -> String {
    assert_eq!(response.status, status, "body: {}", response.body);
    let body = response.json();
    assert!(
        body["error"]["message"].is_string(),
        "an error body is {{\"error\":{{\"code\":...,\"message\":...}}}}, got {body}"
    );
    body["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no error.code string in {body}"))
        .to_string()
}

/// The id of a ticket, as the service gave it.
fn id_of(ticket: &Value) -> u64 {
    ticket["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {ticket}"))
}

#[test]
fn create_answers_201_with_the_ticket_and_its_location() {
    let service = Service::start();

    let response = service.post(
        "/tickets",
        r#"{"title":"Printer on fire","description":"Third floor","priority":"high"}"#,
    );

    assert_eq!(response.status, 201, "body: {}", response.body);
    let content_type = response.header("content-type").unwrap_or_default();
    assert!(
        content_type.starts_with("application/json"),
        "Content-Type is {content_type:?}"
    );
    let ticket = response.json();
    let id = id_of(&ticket);
    assert!(id >= 1, "ids start at 1: {ticket}");
    assert_eq!(
        ticket,
        json!({
            "id": id,
            "title": "Printer on fire",
            "description": "Third floor",
            "status": "open",
            "priority": "high",
        })
    );
    assert_eq!(
        response.header("location"),
        Some(format!("/tickets/{id}").as_str()),
        "Location names the new ticket"
    );
}

#[test]
fn create_fills_the_defaults() {
    let service = Service::start();

    let ticket = create(&service, json!({ "title": "VPN is slow" }));

    assert_eq!(ticket["description"], "");
    assert_eq!(ticket["status"], "open");
    assert_eq!(ticket["priority"], "normal");
}

#[test]
fn later_tickets_get_larger_ids() {
    let service = Service::start();

    let first = id_of(&create(&service, json!({ "title": "one" })));
    let second = id_of(&create(&service, json!({ "title": "two" })));

    assert!(second > first, "{second} comes after {first}");

    // Ids are never given out again: after deleting the newest ticket, the
    // next one still gets a larger id.
    let deleted = service.delete(&format!("/tickets/{second}"));
    assert_eq!(deleted.status, 204, "body: {}", deleted.body);
    let third = id_of(&create(&service, json!({ "title": "three" })));
    assert!(
        third > second,
        "{third} comes after the deleted {second}: ids are not reused"
    );
}

#[test]
fn a_created_ticket_can_be_read() {
    let service = Service::start();
    let created = create(&service, json!({ "title": "Mouse missing" }));

    let response = service.get(&format!("/tickets/{}", id_of(&created)));

    assert_eq!(response.status, 200, "body: {}", response.body);
    assert_eq!(response.json(), created);
}

#[test]
fn an_unknown_ticket_is_404() {
    let service = Service::start();
    create(&service, json!({ "title": "the only ticket" }));

    for path in ["/tickets/999999", "/tickets/0", "/tickets/not-a-number"] {
        assert_eq!(
            error_code(&service.get(path), 404),
            "not_found",
            "GET {path}"
        );
    }
}

#[test]
fn the_list_has_every_ticket_oldest_first() {
    let service = Service::start();
    let empty = service.get("/tickets");
    assert_eq!(empty.status, 200, "body: {}", empty.body);
    assert_eq!(
        empty.json()["items"],
        json!([]),
        "a new service has no ticket"
    );

    let created: Vec<Value> = ["first", "second", "third"]
        .into_iter()
        .map(|title| create(&service, json!({ "title": title })))
        .collect();

    let response = service.get("/tickets");
    assert_eq!(response.status, 200, "body: {}", response.body);
    assert_eq!(response.json()["items"], Value::Array(created));
}

#[test]
fn patch_changes_only_the_given_fields() {
    let service = Service::start();
    let created = create(
        &service,
        json!({ "title": "Old title", "description": "keep me", "priority": "low" }),
    );
    let path = format!("/tickets/{}", id_of(&created));

    let response = service.patch(&path, r#"{"title":"New title","status":"in_progress"}"#);

    assert_eq!(response.status, 200, "body: {}", response.body);
    let expected = json!({
        "id": created["id"],
        "title": "New title",
        "description": "keep me",
        "status": "in_progress",
        "priority": "low",
    });
    assert_eq!(response.json(), expected);
    assert_eq!(service.get(&path).json(), expected, "the change is stored");

    let response = service.patch(&path, r#"{"priority":"high"}"#);

    assert_eq!(response.status, 200, "body: {}", response.body);
    let expected = json!({
        "id": created["id"],
        "title": "New title",
        "description": "keep me",
        "status": "in_progress",
        "priority": "high",
    });
    assert_eq!(response.json(), expected);
    assert_eq!(
        service.get(&path).json(),
        expected,
        "the priority is stored"
    );
}

#[test]
fn an_empty_patch_changes_nothing() {
    let service = Service::start();
    let created = create(&service, json!({ "title": "Stays the same" }));

    let response = service.patch(&format!("/tickets/{}", id_of(&created)), "{}");

    assert_eq!(response.status, 200, "body: {}", response.body);
    assert_eq!(response.json(), created);
}

#[test]
fn patch_of_an_unknown_ticket_is_404() {
    let service = Service::start();

    let response = service.patch("/tickets/424242", r#"{"status":"closed"}"#);

    assert_eq!(error_code(&response, 404), "not_found");
}

#[test]
fn delete_answers_204_and_the_ticket_is_gone() {
    let service = Service::start();
    let kept = create(&service, json!({ "title": "keep" }));
    let doomed = create(&service, json!({ "title": "delete me" }));
    let path = format!("/tickets/{}", id_of(&doomed));

    let response = service.delete(&path);

    assert_eq!(response.status, 204, "body: {}", response.body);
    assert_eq!(response.body, "", "204 has no body");
    assert_eq!(error_code(&service.get(&path), 404), "not_found");
    assert_eq!(service.get("/tickets").json()["items"], json!([kept]));
    assert_eq!(
        error_code(&service.delete(&path), 404),
        "not_found",
        "a second delete finds nothing"
    );
}

#[test]
fn a_body_that_is_not_json_is_400() {
    let service = Service::start();

    let response = service.post("/tickets", r#"{"title": "unfinished"#);

    assert_eq!(error_code(&response, 400), "invalid_json");
    assert_eq!(service.get("/tickets").json()["items"], json!([]));

    // PATCH reads its body the same way.
    let created = create(&service, json!({ "title": "Untouched" }));
    let path = format!("/tickets/{}", id_of(&created));
    let response = service.patch(&path, r#"{"title": "unfinished"#);

    assert_eq!(error_code(&response, 400), "invalid_json", "PATCH {path}");
    assert_eq!(service.get(&path).json(), created);
}

#[test]
fn create_refuses_bad_tickets_with_422() {
    let service = Service::start();
    let too_long_title = "x".repeat(201);
    let too_long_description = "x".repeat(5001);
    let bad_bodies = [
        json!({}),
        json!({ "title": "" }),
        json!({ "title": "   " }),
        json!({ "title": 42 }),
        json!({ "title": too_long_title }),
        json!({ "title": "ok", "description": too_long_description }),
        json!({ "title": "ok", "priority": "urgent" }),
        json!({ "title": "ok", "status": "closed" }),
        json!({ "title": "ok", "owner": "someone" }),
        json!({ "title": "ok", "priority": 1 }),
        json!("a string, not an object"),
    ];

    for body in bad_bodies {
        let response = service.post("/tickets", &body.to_string());
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "POST /tickets {body}"
        );
    }
    assert_eq!(
        service.get("/tickets").json()["items"],
        json!([]),
        "a refused request creates nothing"
    );
}

#[test]
fn limits_count_characters_not_bytes() {
    let service = Service::start();
    // 200 characters, but 400 bytes in UTF-8: still a valid title.
    let title = "é".repeat(200);

    let ticket = create(&service, json!({ "title": title }));

    assert_eq!(ticket["title"], title);

    // 5000 characters, but 10000 bytes: still a valid description.
    let description = "é".repeat(5000);
    let ticket = create(
        &service,
        json!({ "title": "ok", "description": description }),
    );
    assert_eq!(ticket["description"], description);

    // One character more is too long, for title and description alike.
    let too_long = [
        ("a title of 201", json!({ "title": "é".repeat(201) })),
        (
            "a description of 5001",
            json!({ "title": "ok", "description": "é".repeat(5001) }),
        ),
    ];
    for (what, body) in too_long {
        let response = service.post("/tickets", &body.to_string());
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "POST /tickets with {what} characters \"é\""
        );
    }
}

#[test]
fn patch_refuses_bad_changes_with_422_and_keeps_the_ticket() {
    let service = Service::start();
    let created = create(&service, json!({ "title": "Untouched" }));
    let path = format!("/tickets/{}", id_of(&created));
    let bad_bodies = [
        json!({ "title": "" }),
        json!({ "title": "x".repeat(201) }),
        json!({ "status": "done" }),
        json!({ "priority": 3 }),
        json!({ "id": 99 }),
        json!("not an object"),
    ];

    for body in bad_bodies {
        let response = service.patch(&path, &body.to_string());
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "PATCH {path} {body}"
        );
    }
    assert_eq!(service.get(&path).json(), created);
}
