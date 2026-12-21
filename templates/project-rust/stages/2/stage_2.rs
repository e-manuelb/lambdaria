//! Stage 2: cursor pagination of `GET /tickets` and idempotency keys on
//! `POST /tickets`, as `stages/openapi.yaml` describes.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.
//! Book ch. 16.1 (threads): the concurrency test sends requests from
//! several threads at once with `std::thread::scope`.

use std::collections::HashSet;
use std::thread;

use serde_json::{Value, json};
use stage_tests::{Response, Service};

/// Creates a ticket without an idempotency key and returns its JSON.
fn create(service: &Service, title: &str) -> Value {
    let body = json!({ "title": title }).to_string();
    let response = service.post("/tickets", &body);
    assert_eq!(
        response.status, 201,
        "POST /tickets {body}: {}",
        response.body
    );
    response.json()
}

/// Creates `count` tickets titled `t1`, `t2`, … and returns their ids.
fn create_many(service: &Service, count: usize) -> Vec<u64> {
    (1..=count)
        .map(|n| id_of(&create(service, &format!("t{n}"))))
        .collect()
}

fn id_of(ticket: &Value) -> u64 {
    ticket["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {ticket}"))
}

/// The `error.code` of an error answer, after checking its status.
fn error_code(response: &Response, status: u16) -> String {
    assert_eq!(response.status, status, "body: {}", response.body);
    let body = response.json();
    body["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no error.code string in {body}"))
        .to_string()
}

/// One page of the list: its ticket ids and its `next_cursor`.
struct Page {
    ids: Vec<u64>,
    next_cursor: Option<String>,
}

fn page(service: &Service, query: &str) -> Page {
    let path = format!("/tickets{query}");
    let response = service.get(&path);
    assert_eq!(response.status, 200, "GET {path}: {}", response.body);
    let body = response.json();
    let items = body["items"]
        .as_array()
        .unwrap_or_else(|| panic!("GET {path}: no `items` list in {body}"));
    let next_cursor = match &body["next_cursor"] {
        Value::Null => None,
        Value::String(cursor) => {
            let url_safe = !cursor.is_empty()
                && cursor
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "-_.~".contains(c));
            assert!(
                url_safe,
                "a cursor uses only A-Z a-z 0-9 - _ . ~: {cursor:?}"
            );
            Some(cursor.clone())
        }
        other => panic!("GET {path}: next_cursor is a string or null, got {other}"),
    };
    assert!(
        body.get("next_cursor").is_some(),
        "GET {path}: every page has `next_cursor`, null on the last one"
    );
    Page {
        ids: items.iter().map(id_of).collect(),
        next_cursor,
    }
}

/// Follows `next_cursor` from the first page to the last, with `limit`, and
/// returns every id seen, in order.
fn walk(service: &Service, limit: usize) -> Vec<u64> {
    let mut seen = Vec::new();
    let mut query = format!("?limit={limit}");
    // A guard against a cursor that never ends.
    for _ in 0..1000 {
        let page = page(service, &query);
        assert!(page.ids.len() <= limit, "a page has at most {limit} items");
        seen.extend(page.ids);
        match page.next_cursor {
            Some(cursor) => query = format!("?limit={limit}&cursor={cursor}"),
            None => return seen,
        }
    }
    panic!("next_cursor never became null");
}

// --- Pagination ---------------------------------------------------------

#[test]
fn the_default_page_has_20_tickets() {
    let service = Service::start();
    let ids = create_many(&service, 25);

    let first = page(&service, "");

    assert_eq!(first.ids, ids[..20], "the 20 oldest, oldest first");
    assert!(first.next_cursor.is_some(), "5 more tickets come after");
}

#[test]
fn following_the_cursor_visits_every_ticket_once_in_order() {
    let service = Service::start();
    let ids = create_many(&service, 23);

    for limit in [1, 5, 10, 23, 100] {
        assert_eq!(walk(&service, limit), ids, "with limit={limit}");
    }
}

#[test]
fn the_last_page_has_a_null_cursor() {
    let service = Service::start();
    let ids = create_many(&service, 4);

    let first = page(&service, "?limit=2");
    assert_eq!(first.ids, ids[..2]);
    let cursor = first.next_cursor.expect("a second page exists");

    let second = page(&service, &format!("?limit=2&cursor={cursor}"));
    assert_eq!(second.ids, ids[2..]);
    assert_eq!(second.next_cursor, None, "no ticket after the 4th");

    let empty = page(&service, "");
    assert_eq!(empty.next_cursor, None, "all 4 fit in the default page");
}

#[test]
fn an_empty_list_is_one_page_with_a_null_cursor() {
    let service = Service::start();

    let only = page(&service, "?limit=10");

    assert!(only.ids.is_empty());
    assert_eq!(only.next_cursor, None);
}

#[test]
fn pages_stay_right_when_tickets_change_between_requests() {
    let service = Service::start();
    let ids = create_many(&service, 6);

    let first = page(&service, "?limit=3");
    assert_eq!(first.ids, ids[..3]);
    let cursor = first.next_cursor.expect("a second page exists");

    // Between the two pages: the last ticket of the first page and one not
    // seen yet are deleted, and a new ticket is created.
    assert_eq!(service.delete(&format!("/tickets/{}", ids[2])).status, 204);
    assert_eq!(service.delete(&format!("/tickets/{}", ids[4])).status, 204);
    let newer = id_of(&create(&service, "created between pages"));

    let rest = page(&service, &format!("?limit=3&cursor={cursor}"));
    assert_eq!(
        rest.ids,
        vec![ids[3], ids[5], newer],
        "no ticket repeated, none skipped, the deleted one gone"
    );
}

#[test]
fn a_bad_limit_is_400() {
    let service = Service::start();
    create_many(&service, 2);

    for query in [
        "?limit=0",
        "?limit=101",
        "?limit=-1",
        "?limit=ten",
        "?limit=",
    ] {
        let response = service.get(&format!("/tickets{query}"));
        assert_eq!(
            error_code(&response, 400),
            "invalid_query",
            "GET /tickets{query}"
        );
    }
}

#[test]
fn a_cursor_the_service_did_not_make_is_400() {
    let service = Service::start();
    create_many(&service, 2);

    for cursor in ["not-a-real-cursor", "~~~"] {
        let response = service.get(&format!("/tickets?cursor={cursor}"));
        assert_eq!(
            error_code(&response, 400),
            "invalid_cursor",
            "GET /tickets?cursor={cursor}"
        );
    }
}

// --- Idempotency keys ---------------------------------------------------

/// `POST /tickets` with an `Idempotency-Key`.
fn post_with_key(service: &Service, key: &str, body: &str) -> Response {
    service.request_with_headers("POST", "/tickets", &[("Idempotency-Key", key)], Some(body))
}

fn ticket_count(service: &Service) -> usize {
    walk(service, 100).len()
}

#[test]
fn a_repeated_request_gets_the_same_answer_and_creates_one_ticket() {
    let service = Service::start();
    let body = r#"{"title":"Charge me once","priority":"high"}"#;

    let first = post_with_key(&service, "order-7f3a", body);
    let again = post_with_key(&service, "order-7f3a", body);
    let third = post_with_key(&service, "order-7f3a", body);

    assert_eq!(first.status, 201, "body: {}", first.body);
    for repeat in [&again, &third] {
        assert_eq!(repeat.status, 201, "body: {}", repeat.body);
        assert_eq!(
            repeat.json(),
            first.json(),
            "the same ticket, not a new one"
        );
        assert_eq!(repeat.header("location"), first.header("location"));
    }
    assert_eq!(ticket_count(&service), 1);
}

#[test]
fn a_replay_answers_the_ticket_as_it_was_created() {
    let service = Service::start();
    let body = r#"{"title":"Snapshot"}"#;
    let first = post_with_key(&service, "snap-1", body);
    let path = first.header("location").expect("Location").to_string();
    assert_eq!(service.patch(&path, r#"{"status":"closed"}"#).status, 200);

    let again = post_with_key(&service, "snap-1", body);

    assert_eq!(again.status, 201, "body: {}", again.body);
    assert_eq!(again.json(), first.json(), "the stored answer, replayed");
    assert_eq!(ticket_count(&service), 1);
}

#[test]
fn different_keys_create_different_tickets() {
    let service = Service::start();
    let body = r#"{"title":"Same body"}"#;

    let a = post_with_key(&service, "key-a", body).json();
    let b = post_with_key(&service, "key-b", body).json();

    assert_ne!(id_of(&a), id_of(&b));
    assert_eq!(ticket_count(&service), 2);
}

#[test]
fn without_a_key_every_request_creates_a_ticket() {
    let service = Service::start();

    create(&service, "twice");
    create(&service, "twice");

    assert_eq!(ticket_count(&service), 2);
}

#[test]
fn a_key_reused_with_another_body_is_422() {
    let service = Service::start();
    let first = post_with_key(&service, "reuse-me", r#"{"title":"First"}"#);
    assert_eq!(first.status, 201, "body: {}", first.body);

    let other = post_with_key(&service, "reuse-me", r#"{"title":"Something else"}"#);

    assert_eq!(error_code(&other, 422), "idempotency_key_reused");
    assert_eq!(ticket_count(&service), 1);
    let replay = post_with_key(&service, "reuse-me", r#"{"title":"First"}"#);
    assert_eq!(
        replay.json(),
        first.json(),
        "the key still holds the first answer"
    );
}

#[test]
fn a_bad_key_is_400() {
    let service = Service::start();
    let too_long = "k".repeat(256);

    for key in ["", too_long.as_str()] {
        let response = post_with_key(&service, key, r#"{"title":"x"}"#);
        assert_eq!(
            error_code(&response, 400),
            "invalid_idempotency_key",
            "a key of {} characters",
            key.len()
        );
    }
    assert_eq!(ticket_count(&service), 0);

    let longest = "k".repeat(255);
    assert_eq!(
        post_with_key(&service, &longest, r#"{"title":"x"}"#).status,
        201
    );
}

#[test]
fn parallel_requests_with_one_key_create_one_ticket() {
    let service = Service::start();
    let body = r#"{"title":"Clicked many times"}"#;

    // Book ch. 16.1 (scoped threads): `thread::scope` lets every thread
    // borrow `service`, because all of them end before the scope returns.
    let answers: Vec<Response> = thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| post_with_key(&service, "double-click", body)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("a request thread panicked"))
            .collect()
    });

    let mut ids = HashSet::new();
    for answer in &answers {
        match answer.status {
            201 => {
                ids.insert(id_of(&answer.json()));
            }
            // Allowed: the same key is still being processed.
            409 => assert_eq!(error_code(answer, 409), "conflict"),
            other => panic!("expected 201 or 409, got {other}: {}", answer.body),
        }
    }
    assert_eq!(ids.len(), 1, "every 201 names the same ticket");
    assert_eq!(ticket_count(&service), 1);
}
