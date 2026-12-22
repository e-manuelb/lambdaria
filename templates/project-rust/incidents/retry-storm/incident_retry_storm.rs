//! Incident "retry storm": the system that receives your events is in
//! trouble, and your relay must not make it worse. The story is in the
//! issue labelled `lambdaria-incident:retry-storm`.
//!
//! Needs `DATABASE_URL`. The receiver is an [`EventSink`] that fails on
//! purpose and counts every call it gets.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use stage_tests::{Delivery, EVENT_SINK_URL, EventSink, Service};

/// The pause the receiver asks for, in seconds.
const RETRY_AFTER: u64 = 3;

/// How long the receiver is watched while it is down.
const OUTAGE: Duration = Duration::from_secs(4);

/// The most calls a polite sender makes in that time, however many events
/// it has to send.
const MAX_CALLS: usize = 8;

fn create(service: &Service, title: &str) -> Value {
    let body = json!({ "title": title }).to_string();
    let response = service.post("/tickets", &body);
    assert_eq!(response.status, 201, "POST /tickets: {}", response.body);
    response.json()["id"].clone()
}

#[test]
fn the_relay_waits_as_long_as_the_receiver_asks() {
    let sink = EventSink::start();
    // Set before the first event exists, so the first call gets it.
    sink.fail_next_retry_after(1, RETRY_AFTER);
    let service = Service::start_with_env(&[(EVENT_SINK_URL, &sink.url())]);
    create(&service, "asked to wait");

    let deliveries = sink.wait_for("a second try", |seen| seen.len() >= 2);
    let pause = deliveries[1].at.duration_since(deliveries[0].at);
    // A little under the 3 s, for the clock and the timer.
    let least = Duration::from_secs(RETRY_AFTER) - Duration::from_millis(200);
    assert!(
        pause >= least,
        "the receiver answered 503 with `Retry-After: {RETRY_AFTER}` and got the next call \
         after {pause:?}"
    );
    assert!(deliveries[1].accepted(), "the second try works");
}

#[test]
fn an_outage_does_not_become_a_flood_of_calls() {
    let sink = EventSink::start();
    sink.fail_next(usize::MAX);
    let service = Service::start_with_env(&[(EVENT_SINK_URL, &sink.url())]);
    let created: Vec<Value> = (0..5)
        .map(|n| create(&service, &format!("during the outage {n}")))
        .collect();

    thread::sleep(OUTAGE);
    let calls = sink.deliveries().len();
    assert!(calls >= 1, "the relay tries to deliver");
    assert!(
        calls <= MAX_CALLS,
        "{calls} calls in {OUTAGE:?} to a receiver that fails every one (at most {MAX_CALLS})"
    );

    // The receiver is back: every event arrives, oldest first.
    sink.fail_next(0);
    sink.wait_for("the 5 events", |seen| {
        seen.iter().filter(|d| Delivery::accepted(d)).count() >= 5
    });
    let delivered: Vec<Value> = sink
        .accepted_events()
        .iter()
        .map(|event| event["ticket_id"].clone())
        .collect();
    assert_eq!(delivered, created, "every event, in the order it happened");
}
