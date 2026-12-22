//! Incident "slow database": every answer from Postgres now takes 400 ms,
//! and reading one ticket must still be quick. The story is in the issue
//! labelled `lambdaria-incident:slow-database`.
//!
//! Needs `DATABASE_URL` and Toxiproxy, like the suite of stage 6.
//!
//! Book ch. 11.3 (integration tests): the test starts its own service.

use std::time::{Duration, Instant};

use serde_json::json;
use stage_tests::{Service, Toxiproxy};

/// The delay added to every answer of the database.
const LATENCY_MS: u64 = 400;

/// What a read of one ticket may take while the database is slow.
const BUDGET: Duration = Duration::from_millis(1000);

/// Reads enough tickets before the delay starts that every connection of
/// the service has been opened and used.
const WARM_UP: usize = 40;

/// The middle value: one unlucky request (a new connection, a busy CI
/// machine) does not decide the result.
fn median(mut times: Vec<Duration>) -> Duration {
    times.sort();
    times[times.len() / 2]
}

#[test]
fn reads_stay_quick_on_a_slow_database() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(
        &proxy,
        &[
            // Generous on purpose: a timeout is not the fix here.
            ("DB_TIMEOUT_MS", "5000"),
            ("BREAKER_THRESHOLD", "1000"),
        ],
    );
    let created = service.post("/tickets", r#"{"title": "checkout is slow"}"#);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let path = format!("/tickets/{}", created.json()["id"]);
    for _ in 0..WARM_UP {
        let response = service.get(&path);
        assert_eq!(response.status, 200, "GET {path}: {}", response.body);
    }

    proxy.add_toxic("slow", "latency", json!({ "latency": LATENCY_MS }));
    // Book ch. 13.2 (iterators): `map` and `collect` gather one time per
    // request.
    let times: Vec<Duration> = (0..9)
        .map(|_| {
            let start = Instant::now();
            let response = service.get(&path);
            let took = start.elapsed();
            assert_eq!(
                response.status, 200,
                "a slow database is not a broken one: {}",
                response.body
            );
            took
        })
        .collect();
    let typical = median(times.clone());
    assert!(
        typical < BUDGET,
        "with {LATENCY_MS} ms added to each answer of the database, a read of one ticket \
         takes {typical:?} (budget {BUDGET:?}). All reads: {times:?}"
    );

    // Whatever makes reads quick must not make them stale.
    let patched = service.patch(&path, r#"{"title": "checkout is fixed"}"#);
    assert_eq!(patched.status, 200, "PATCH {path}: {}", patched.body);
    let after = service.get(&path);
    assert_eq!(after.status, 200, "GET {path}: {}", after.body);
    assert_eq!(
        after.json()["title"],
        "checkout is fixed",
        "a read right after a change shows the change"
    );
}
