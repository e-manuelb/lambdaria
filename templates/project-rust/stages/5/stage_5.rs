//! Stage 5: events. Every ticket change writes an event to an outbox in the
//! same transaction, a relay delivers the outbox to `EVENT_SINK_URL` at
//! least once, and `POST /events` consumes assignment events exactly once
//! in effect, even when they come twice or out of order, as
//! `stages/openapi.yaml` and `stages/5/README.md` describe.
//!
//! These tests need `DATABASE_URL` (see the README of stage 3).
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use stage_tests::{Auth, Delivery, EVENT_SINK_URL, EventSink, Response, Service, TestDatabase};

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

fn id_of(ticket: &Value) -> u64 {
    ticket["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {ticket}"))
}

fn error_code(response: &Response, status: u16) -> String {
    assert_eq!(response.status, status, "body: {}", response.body);
    let body = response.json();
    body["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no error.code string in {body}"))
        .to_string()
}

/// A service whose events go to `sink`, on a database the test owns.
fn start_with_sink(database: &TestDatabase, sink: &EventSink) -> Service {
    Service::start_on_with_env(database, &[(EVENT_SINK_URL, &sink.url())])
}

/// Whether a delivery is an accepted event of this type about this ticket.
fn is_event(delivery: &Delivery, kind: &str, ticket_id: u64) -> bool {
    if !delivery.accepted() {
        return false;
    }
    let event: Value = serde_json::from_str(&delivery.body).unwrap_or_default();
    event["type"] == kind && event["ticket_id"] == ticket_id
}

/// How many rows of `outbox` have this event type, read with SQL.
fn outbox_rows(database: &TestDatabase, kind: &str) -> i64 {
    database
        .connect()
        .query_one(
            "SELECT count(*) FROM outbox WHERE event_type = $1",
            &[&kind],
        )
        .expect("count the rows of the outbox table")
        .get(0)
}

// --- The outbox ---------------------------------------------------------

#[test]
fn a_change_writes_its_event_to_the_outbox() {
    let database = TestDatabase::create();
    // No EVENT_SINK_URL: nothing is delivered, so the events stay put.
    let service = Service::start_on(&database);

    let ticket = create(&service, "in the outbox");
    let path = format!("/tickets/{}", id_of(&ticket));
    assert_eq!(service.patch(&path, r#"{"status":"closed"}"#).status, 200);
    assert_eq!(service.delete(&path).status, 204);

    assert_eq!(outbox_rows(&database, "ticket.created"), 1);
    assert_eq!(outbox_rows(&database, "ticket.updated"), 1);
    assert_eq!(outbox_rows(&database, "ticket.deleted"), 1);
}

#[test]
fn no_event_no_change() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    // The test makes the database refuse the event itself. Written in the
    // same transaction, the ticket must be refused with it.
    database
        .connect()
        .batch_execute(
            "ALTER TABLE outbox ADD CONSTRAINT stage_5_refuses_created \
             CHECK (event_type <> 'ticket.created')",
        )
        .expect("add a check constraint to the outbox table");

    let response = service.post("/tickets", r#"{"title":"never stored"}"#);

    assert_eq!(error_code(&response, 500), "internal");
    let rows: i64 = database
        .connect()
        .query_one("SELECT count(*) FROM tickets", &[])
        .expect("count the tickets")
        .get(0);
    assert_eq!(rows, 0, "the ticket was rolled back with its event");
}

/// Makes the database refuse every outbox row of this event type, so a
/// change that writes such an event in its transaction must fail whole.
fn refuse_events(database: &TestDatabase, kind: &str) {
    database
        .connect()
        .batch_execute(&format!(
            "ALTER TABLE outbox ADD CONSTRAINT stage_5_refuses_event \
             CHECK (event_type <> '{kind}')"
        ))
        .expect("add a check constraint to the outbox table");
}

#[test]
fn no_event_no_update() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    let ticket = create(&service, "stays open");
    let path = format!("/tickets/{}", id_of(&ticket));
    refuse_events(&database, "ticket.updated");

    let response = service.patch(&path, r#"{"status":"closed"}"#);

    assert_eq!(error_code(&response, 500), "internal");
    let now = service.get(&path);
    assert_eq!(now.status, 200, "GET {path}: {}", now.body);
    assert_eq!(
        now.json(),
        ticket,
        "the change was rolled back with its event"
    );
}

#[test]
fn no_event_no_delete() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    let ticket = create(&service, "still here");
    let path = format!("/tickets/{}", id_of(&ticket));
    refuse_events(&database, "ticket.deleted");

    let response = service.delete(&path);

    assert_eq!(error_code(&response, 500), "internal");
    let now = service.get(&path);
    assert_eq!(
        now.status, 200,
        "the delete was rolled back with its event: {}",
        now.body
    );
    assert_eq!(now.json(), ticket);
}

#[test]
fn a_batch_writes_one_event_per_ticket() {
    let database = TestDatabase::create();
    let ids: Vec<u64> = {
        // No EVENT_SINK_URL yet, so the outbox rows stay put to be counted.
        let service = Service::start_on(&database);
        let batch =
            json!({ "items": [{ "title": "one" }, { "title": "two" }, { "title": "three" }] });
        let response = service.post("/tickets/batch", &batch.to_string());
        assert_eq!(
            response.status, 201,
            "POST /tickets/batch: {}",
            response.body
        );
        let body = response.json();
        body["items"]
            .as_array()
            .unwrap_or_else(|| panic!("no items array in {body}"))
            .iter()
            .map(id_of)
            .collect()
    };
    assert_eq!(ids.len(), 3, "three tickets: {ids:?}");
    assert_eq!(outbox_rows(&database, "ticket.created"), 3);

    // Now with a sink: the relay delivers the three events.
    let sink = EventSink::start();
    let _service = start_with_sink(&database, &sink);
    sink.wait_for(
        "a ticket.created event for each ticket of the batch",
        |all| {
            ids.iter()
                .all(|&id| all.iter().any(|d| is_event(d, "ticket.created", id)))
        },
    );
}

#[test]
fn a_rolled_back_batch_sends_no_event() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    let service = start_with_sink(&database, &sink);
    database
        .connect()
        .batch_execute(
            "ALTER TABLE tickets ADD CONSTRAINT stage_5_refuses_boom CHECK (title <> 'boom')",
        )
        .expect("add a check constraint to the tickets table");
    let batch = json!({ "items": [{ "title": "before boom" }, { "title": "boom" }] });

    let response = service.post("/tickets/batch", &batch.to_string());
    assert_eq!(error_code(&response, 500), "internal");
    // Events go out in order, so once the event of a later ticket arrived,
    // an event of the failed batch would have arrived before it.
    let later = create(&service, "later");
    let deliveries = sink.wait_for("the event of the later ticket", |all| {
        all.iter()
            .any(|d| is_event(d, "ticket.created", id_of(&later)))
    });

    for delivery in &deliveries {
        assert!(
            !delivery.body.contains("before boom"),
            "an event of the rolled-back batch was sent: {}",
            delivery.body
        );
    }
}

// --- The relay ----------------------------------------------------------

#[test]
fn every_change_reaches_the_sink_in_order() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    let service = start_with_sink(&database, &sink);

    let created = create(&service, "watched");
    let id = id_of(&created);
    let path = format!("/tickets/{id}");
    let updated = service.patch(&path, r#"{"status":"in_progress"}"#);
    assert_eq!(updated.status, 200, "PATCH: {}", updated.body);
    assert_eq!(service.delete(&path).status, 204);
    sink.wait_for("the ticket.deleted event", |all| {
        all.iter().any(|d| is_event(d, "ticket.deleted", id))
    });

    // At least once: a repeat is allowed, so only the first copy of each
    // event id counts.
    let mut seen = Vec::new();
    let mut events = Vec::new();
    for event in sink.accepted_events() {
        let event_id = event["id"].as_str().unwrap_or_default().to_string();
        assert!(!event_id.is_empty(), "every event has an id: {event}");
        if !seen.contains(&event_id) {
            seen.push(event_id);
            events.push(event);
        }
    }
    let summary: Vec<(String, u64)> = events
        .iter()
        .map(|e| {
            (
                e["type"].as_str().unwrap_or_default().to_string(),
                e["version"].as_u64().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("ticket.created".to_string(), 1),
            ("ticket.updated".to_string(), 2),
            ("ticket.deleted".to_string(), 3),
        ],
        "events in the order the changes happened: {events:#?}"
    );
    assert!(events.iter().all(|e| e["ticket_id"] == id));
    assert_eq!(events[0]["ticket"], created, "the ticket as created");
    assert_eq!(events[1]["ticket"], updated.json(), "the ticket as changed");
    assert_eq!(events[2]["ticket"], Value::Null, "a deleted ticket is null");
}

#[test]
fn a_failing_sink_gets_the_event_again_until_it_accepts() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    sink.fail_next(3);
    let service = start_with_sink(&database, &sink);

    let id = id_of(&create(&service, "retried"));
    let deliveries = sink.wait_for("an accepted ticket.created event", |all| {
        all.iter().any(|d| is_event(d, "ticket.created", id))
    });

    assert!(
        deliveries.len() >= 4,
        "three refusals, then a fourth try: {deliveries:#?}"
    );
    let first_id = deliveries[0].event()["id"].clone();
    for delivery in &deliveries[..4] {
        assert_eq!(
            delivery.event()["id"],
            first_id,
            "every try sends the same event, with the same id"
        );
    }
}

#[test]
fn a_delivered_event_is_not_sent_again() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    let service = start_with_sink(&database, &sink);

    let id = id_of(&create(&service, "sent once"));
    let deliveries = sink.wait_for("an accepted ticket.created event", |all| {
        all.iter().any(|d| is_event(d, "ticket.created", id))
    });
    let event_id = deliveries
        .iter()
        .find(|d| is_event(d, "ticket.created", id))
        .map(|d| d.event()["id"].clone())
        .unwrap_or_default();
    let copies = |all: &[Delivery]| all.iter().filter(|d| d.event()["id"] == event_id).count();
    let before = copies(&deliveries);

    // Long enough for many rounds of a relay that looks at its outbox a
    // few times a second; a 2xx means delivered, so nothing more comes.
    thread::sleep(Duration::from_millis(1500));

    let after = copies(&sink.deliveries());
    assert_eq!(
        after,
        before,
        "the sink accepted the event, yet it came again: {:#?}",
        sink.deliveries()
    );
}

#[test]
fn undelivered_events_survive_a_restart() {
    let database = TestDatabase::create();
    let id = {
        // A sink that refuses everything: the event stays in the outbox.
        let refusing = EventSink::start();
        refusing.fail_next(usize::MAX);
        let service = start_with_sink(&database, &refusing);
        let id = id_of(&create(&service, "kept for later"));
        refusing.wait_for("a first try", |all| !all.is_empty());
        id
        // The service and the refusing sink stop here.
    };

    let sink = EventSink::start();
    let _service = start_with_sink(&database, &sink);

    sink.wait_for("the event created before the restart", |all| {
        all.iter().any(|d| is_event(d, "ticket.created", id))
    });
}

// --- The consumer: POST /events -----------------------------------------

fn assignment(id: &str, ticket_id: u64, version: u64, assignee: Option<&str>) -> Value {
    json!({
        "id": id,
        "type": "ticket.assigned",
        "ticket_id": ticket_id,
        "version": version,
        "assignee": assignee,
    })
}

/// Sends one event and returns the `status` word of the answer.
fn consume(service: &Service, event: &Value) -> String {
    let response = service.post("/events", &event.to_string());
    assert_eq!(
        response.status, 200,
        "POST /events {event}: {}",
        response.body
    );
    let body = response.json();
    body["status"]
        .as_str()
        .unwrap_or_else(|| panic!("no status string in {body}"))
        .to_string()
}

fn assignment_of(service: &Service, ticket_id: u64) -> Value {
    let response = service.get(&format!("/tickets/{ticket_id}/assignment"));
    assert_eq!(response.status, 200, "GET assignment: {}", response.body);
    response.json()
}

#[test]
fn a_ticket_starts_unassigned() {
    let service = Service::start();
    let id = id_of(&create(&service, "nobody yet"));

    assert_eq!(
        assignment_of(&service, id),
        json!({ "ticket_id": id, "assignee": null, "version": 0 })
    );
}

#[test]
fn an_assignment_event_is_applied() {
    let service = Service::start();
    let id = id_of(&create(&service, "for ana"));

    assert_eq!(
        consume(&service, &assignment("e1", id, 1, Some("ana"))),
        "applied"
    );
    assert_eq!(
        assignment_of(&service, id),
        json!({ "ticket_id": id, "assignee": "ana", "version": 1 })
    );
    assert_eq!(consume(&service, &assignment("e2", id, 2, None)), "applied");
    assert_eq!(assignment_of(&service, id)["assignee"], Value::Null);
}

#[test]
fn a_repeated_event_is_applied_once() {
    let service = Service::start();
    let id = id_of(&create(&service, "sent twice"));
    let first = assignment("e1", id, 1, Some("ana"));

    assert_eq!(consume(&service, &first), "applied");
    assert_eq!(consume(&service, &first), "duplicate");
    assert_eq!(
        consume(&service, &assignment("e2", id, 2, Some("bruno"))),
        "applied"
    );
    // The first event again, after a newer one: it must not undo it.
    assert_eq!(consume(&service, &first), "duplicate");

    assert_eq!(
        assignment_of(&service, id),
        json!({ "ticket_id": id, "assignee": "bruno", "version": 2 })
    );
}

#[test]
fn the_same_event_at_the_same_time_is_applied_once() {
    let service = Service::start();
    let id = id_of(&create(&service, "raced"));
    let event = assignment("raced-event", id, 1, Some("ana"));

    // Book ch. 16.1 (scoped threads): eight copies of the event at once.
    let answers: Vec<String> = thread::scope(|scope| {
        let handles: Vec<_> = (0..8)
            .map(|_| scope.spawn(|| consume(&service, &event)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("a request thread panicked"))
            .collect()
    });

    let applied = answers.iter().filter(|a| *a == "applied").count();
    assert_eq!(applied, 1, "exactly one copy applies: {answers:?}");
    assert!(
        answers.iter().all(|a| a == "applied" || a == "duplicate"),
        "the others are duplicates: {answers:?}"
    );
}

#[test]
fn an_older_event_after_a_newer_one_changes_nothing() {
    let service = Service::start();
    let id = id_of(&create(&service, "out of order"));

    assert_eq!(
        consume(&service, &assignment("e3", id, 3, Some("carla"))),
        "applied"
    );
    assert_eq!(
        consume(&service, &assignment("e2", id, 2, Some("bruno"))),
        "stale"
    );
    assert_eq!(
        consume(&service, &assignment("e1", id, 1, Some("ana"))),
        "stale"
    );
    assert_eq!(
        assignment_of(&service, id),
        json!({ "ticket_id": id, "assignee": "carla", "version": 3 })
    );
    // A stale event still counts as seen.
    assert_eq!(
        consume(&service, &assignment("e2", id, 2, Some("bruno"))),
        "duplicate"
    );
    assert_eq!(
        consume(&service, &assignment("e4", id, 4, Some("dani"))),
        "applied"
    );
    assert_eq!(assignment_of(&service, id)["assignee"], "dani");
}

#[test]
fn a_bad_event_is_refused() {
    let service = Service::start();
    let id = id_of(&create(&service, "target"));
    let long_id = "e".repeat(256);
    let bad_events = [
        json!({ "type": "ticket.assigned", "ticket_id": id, "version": 1, "assignee": "ana" }),
        assignment("", id, 1, Some("ana")),
        assignment(&long_id, id, 1, Some("ana")),
        assignment("e1", id, 0, Some("ana")),
        assignment("e1", id, 1, Some("has space")),
        assignment("e1", id, 1, Some("")),
        json!({ "id": "e1", "type": "ticket.closed", "ticket_id": id, "version": 1, "assignee": "ana" }),
        json!({ "id": "e1", "type": "ticket.assigned", "ticket_id": id, "version": 1, "assignee": "ana", "extra": 1 }),
    ];

    for event in bad_events {
        let response = service.post("/events", &event.to_string());
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "event {event}"
        );
    }
    let response = service.post("/events", "not json");
    assert_eq!(error_code(&response, 400), "invalid_json");
    assert_eq!(assignment_of(&service, id)["version"], 0, "nothing applied");
}

#[test]
fn events_follow_the_rules_of_tickets() {
    let service = Service::start();
    let id = id_of(&create(&service, "mine"));
    let event = assignment("e1", id, 1, Some("ana")).to_string();

    let unknown = assignment("e1", id + 1000, 1, Some("ana")).to_string();
    assert_eq!(
        error_code(&service.post("/events", &unknown), 404),
        "not_found"
    );
    let response = service.request_as(Auth::None, "POST", "/events", &[], Some(&event));
    assert_eq!(error_code(&response, 401), "unauthorized");
    let response = service.request_as(
        Auth::None,
        "GET",
        &format!("/tickets/{id}/assignment"),
        &[],
        None,
    );
    assert_eq!(error_code(&response, 401), "unauthorized");

    // Another user can neither assign the ticket nor read its assignment.
    let signed_up =
        service.request_as(Auth::None, "POST", "/users", &[], Some(r#"{"name":"eve"}"#));
    assert_eq!(signed_up.status, 201, "POST /users: {}", signed_up.body);
    let token = signed_up.json()["token"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let response = service.request_as(Auth::Bearer(&token), "POST", "/events", &[], Some(&event));
    assert_eq!(error_code(&response, 404), "not_found");
    let response = service.request_as(
        Auth::Bearer(&token),
        "GET",
        &format!("/tickets/{id}/assignment"),
        &[],
        None,
    );
    assert_eq!(error_code(&response, 404), "not_found");

    // Event ids belong to their user: once `eve` used `e1` on a ticket of
    // her own, the owner's `e1` is still new.
    let created = service.request_as(
        Auth::Bearer(&token),
        "POST",
        "/tickets",
        &[],
        Some(r#"{"title":"eve's"}"#),
    );
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let eves = assignment("e1", id_of(&created.json()), 1, Some("eve")).to_string();
    let response = service.request_as(Auth::Bearer(&token), "POST", "/events", &[], Some(&eves));
    assert_eq!(response.status, 200, "eve's event: {}", response.body);
    assert_eq!(response.json()["status"], "applied");
    assert_eq!(
        consume(&service, &assignment("e1", id, 1, Some("ana"))),
        "applied"
    );
    assert_eq!(
        error_code(&service.get("/tickets/999999/assignment"), 404),
        "not_found"
    );
}
