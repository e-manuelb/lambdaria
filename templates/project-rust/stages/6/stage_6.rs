//! Stage 6: reliability. Calls to the database have a timeout, a failed
//! read is retried with backoff, and a circuit breaker stops calling a
//! database that keeps failing, as `stages/openapi.yaml` and
//! `stages/6/README.md` describe.
//!
//! These tests need `DATABASE_URL` and Toxiproxy (see the README). Each
//! one starts a service whose database connection goes through Toxiproxy,
//! then breaks that connection on purpose. They share the one proxy, so
//! they run one after the other.
//!
//! The service's timing settings are environment variables; the tests set
//! small values so the whole suite takes seconds. The time limits checked
//! here are generous, so a slow CI machine does not fail them.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use stage_tests::{Response, Service, Toxiproxy};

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

fn path_of(ticket: &Value) -> String {
    let id = ticket["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {ticket}"));
    format!("/tickets/{id}")
}

/// Sends `GET <path>` and returns the answer and how long it took.
fn timed_get(service: &Service, path: &str) -> (Response, Duration) {
    let start = Instant::now();
    let response = service.get(path);
    (response, start.elapsed())
}

/// Checks the answer of a database that is not there: `503`, code
/// `unavailable`, and a `Retry-After` in whole seconds.
fn assert_unavailable(response: &Response) {
    assert_eq!(response.status, 503, "body: {}", response.body);
    let body = response.json();
    assert_eq!(body["error"]["code"], "unavailable", "body: {body}");
    let retry_after = response.header("Retry-After").unwrap_or_default();
    assert!(
        retry_after.parse::<u64>().is_ok(),
        "a Retry-After header in seconds, got {retry_after:?}"
    );
}

/// Asks `GET <path>` again and again until it answers `200`, and returns
/// that answer; fails after `limit`.
fn wait_for_200(service: &Service, path: &str, limit: Duration) -> Response {
    let deadline = Instant::now() + limit;
    loop {
        let response = service.get(path);
        if response.status == 200 {
            return response;
        }
        assert!(
            Instant::now() < deadline,
            "GET {path} still answers {} after {} s: {}",
            response.status,
            limit.as_secs(),
            response.body
        );
        thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn a_slow_database_gets_a_fast_503() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(
        &proxy,
        &[
            ("DB_TIMEOUT_MS", "500"),
            ("DB_RETRY_ATTEMPTS", "2"),
            ("DB_RETRY_BASE_MS", "50"),
            // Out of the way: this test is about the timeout alone.
            ("BREAKER_THRESHOLD", "1000"),
        ],
    );
    let ticket = create(&service, "slow");
    let path = path_of(&ticket);

    // Every answer from Postgres now takes 6 s, far over the timeout.
    proxy.add_toxic("slow", "latency", json!({ "latency": 6000 }));
    let (response, took) = timed_get(&service, &path);

    assert_unavailable(&response);
    // Two tries of 0.5 s and a short pause: well under 4 s. A service
    // without a timeout would wait at least the 6 s of the latency.
    assert!(
        took < Duration::from_secs(4),
        "the 503 took {took:?}; with DB_TIMEOUT_MS=500 it should come in about 1 s"
    );

    proxy.remove_toxic("slow");
    let response = wait_for_200(&service, &path, Duration::from_secs(20));
    assert_eq!(
        response.json(),
        ticket,
        "the same ticket once the database is fast again"
    );
}

#[test]
fn a_short_reset_is_retried_and_succeeds() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(
        &proxy,
        &[
            ("DB_TIMEOUT_MS", "1000"),
            ("DB_RETRY_ATTEMPTS", "6"),
            ("DB_RETRY_BASE_MS", "200"),
            ("BREAKER_THRESHOLD", "1000"),
        ],
    );
    let ticket = create(&service, "reset");
    let path = path_of(&ticket);

    // Every connection to Postgres is reset as soon as data flows, until
    // the toxic goes away 0.5 s later. The read started in between must
    // keep trying (pauses of 0.2, 0.4, 0.8 s, ...) and then succeed.
    proxy.add_toxic("reset", "reset_peer", json!({ "timeout": 0 }));
    let (response, took) = thread::scope(|scope| {
        let request = scope.spawn(|| timed_get(&service, &path));
        thread::sleep(Duration::from_millis(500));
        proxy.remove_toxic("reset");
        request.join().expect("the request thread panicked")
    });

    assert_eq!(
        response.status, 200,
        "a read during a short reset is retried until it works: {}",
        response.body
    );
    assert_eq!(response.json(), ticket);
    // It could not succeed before the toxic was gone; a faster answer means
    // the database connection does not go through Toxiproxy.
    assert!(
        took >= Duration::from_millis(400),
        "the answer came after {took:?}, while every connection was being reset: \
         does the service use the DATABASE_URL it was given?"
    );
}

#[test]
fn repeated_failures_open_the_breaker_until_the_cool_down_ends() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(
        &proxy,
        &[
            ("DB_TIMEOUT_MS", "800"),
            ("DB_RETRY_ATTEMPTS", "1"),
            ("DB_RETRY_BASE_MS", "50"),
            ("BREAKER_THRESHOLD", "3"),
            ("BREAKER_COOL_DOWN_MS", "4000"),
        ],
    );
    let ticket = create(&service, "breaker");
    let path = path_of(&ticket);

    // Postgres stops answering; Toxiproxy closes each connection after 3 s,
    // so the service's own 0.8 s timeout ends every call first.
    proxy.add_toxic("silent", "timeout", json!({ "timeout": 3000 }));

    // The first calls wait for the timeout. After 3 failures the breaker
    // opens, and the next answer comes at once, without asking Postgres.
    let mut fast = None;
    for attempt in 1..=8 {
        let (response, took) = timed_get(&service, &path);
        assert_unavailable(&response);
        if took < Duration::from_millis(400) {
            fast = Some(attempt);
            break;
        }
    }
    let opened_at = fast.unwrap_or_else(|| {
        panic!("after 8 failed calls every 503 still waited for the timeout: no open breaker")
    });
    assert!(
        opened_at > 1,
        "the first call failed fast, before any timeout: is the toxic reaching the service?"
    );

    // Postgres is fine again, yet the breaker stays open until the
    // cool-down ends: these answers prove the service is not calling it.
    proxy.remove_toxic("silent");
    for _ in 0..3 {
        let (response, took) = timed_get(&service, &path);
        assert_unavailable(&response);
        assert!(
            took < Duration::from_millis(400),
            "an open breaker answers at once"
        );
    }

    // After the cool-down one call goes through, it works, and the breaker
    // closes again.
    let response = wait_for_200(&service, &path, Duration::from_secs(20));
    assert_eq!(response.json(), ticket);
    for _ in 0..3 {
        let (response, _) = timed_get(&service, &path);
        assert_eq!(response.status, 200, "closed again: {}", response.body);
    }
}

#[test]
fn health_does_not_depend_on_the_database() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(&proxy, &[("DB_TIMEOUT_MS", "500")]);

    proxy.add_toxic("silent", "timeout", json!({ "timeout": 0 }));
    let (response, took) = timed_get(&service, "/health");

    assert_eq!(response.status, 200, "body: {}", response.body);
    assert!(took < Duration::from_secs(1), "GET /health took {took:?}");
}
