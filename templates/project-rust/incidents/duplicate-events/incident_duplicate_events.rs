//! Incident "duplicate events": two copies of the service run on the same
//! database, as during a deploy, and the receiver must still get each event
//! once. The story is in the issue labelled
//! `lambdaria-incident:duplicate-events`.
//!
//! Needs `DATABASE_URL`. The receiver is an [`EventSink`] that takes its
//! time, so the two copies overlap.
//!
//! Book ch. 11.3 (integration tests): the test starts its own services.

use std::collections::{HashMap, HashSet};
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use stage_tests::{Delivery, EVENT_SINK_URL, EventSink, Service, TestDatabase};

/// Tickets created, each changed once: two events per ticket.
const TICKETS: usize = 10;

fn change(service: &Service, title: &str) {
    let body = json!({ "title": title }).to_string();
    let created = service.post("/tickets", &body);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let path = format!("/tickets/{}", created.json()["id"]);
    let patched = service.patch(&path, r#"{"status": "in_progress"}"#);
    assert_eq!(patched.status, 200, "PATCH {path}: {}", patched.body);
}

#[test]
fn two_copies_of_the_service_deliver_each_event_once() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    sink.answer_after(Duration::from_millis(100));
    let url = sink.url();
    let env = [(EVENT_SINK_URL, url.as_str())];
    // One after the other, so only the first one applies the migrations.
    let old = Service::start_on_with_env(&database, &env);
    let new = Service::start_on_with_env(&database, &env);

    for n in 0..TICKETS {
        let service = if n % 2 == 0 { &old } else { &new };
        change(service, &format!("during the deploy {n}"));
    }

    let events = 2 * TICKETS;
    sink.wait_for("every event", |seen| {
        let ids: HashSet<Value> = seen.iter().map(|d| d.event()["id"].clone()).collect();
        ids.len() >= events
    });
    // Time for a late second copy to show up.
    thread::sleep(Duration::from_secs(2));

    let delivered: Vec<Value> = sink.deliveries().iter().map(Delivery::event).collect();
    let ids: HashSet<&Value> = delivered.iter().map(|event| &event["id"]).collect();
    assert_eq!(ids.len(), events, "no event lost and none made up");
    assert_eq!(
        delivered.len(),
        events,
        "{events} events happened, the receiver got {} calls: some came twice",
        delivered.len()
    );

    // Each ticket's events in order: version 1, then 2.
    let mut last: HashMap<u64, u64> = HashMap::new();
    for event in &delivered {
        let ticket = event["ticket_id"].as_u64().expect("a ticket_id");
        let version = event["version"].as_u64().expect("a version");
        let before = last.insert(ticket, version).unwrap_or(0);
        assert!(
            before < version,
            "ticket {ticket}: version {version} arrived after version {before}"
        );
    }
}
