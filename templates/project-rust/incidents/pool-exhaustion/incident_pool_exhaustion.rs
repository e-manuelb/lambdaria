//! Incident "pool exhaustion": something else holds a lock on your tickets,
//! many writes arrive meanwhile, and reads, which need no lock, must go on
//! working. The story is in the issue labelled
//! `lambdaria-incident:pool-exhaustion`.
//!
//! Needs `DATABASE_URL`. The test plays the batch job that holds the lock:
//! it locks every row of `tickets` with `SELECT ... FOR UPDATE` in a
//! transaction of its own.
//!
//! Book ch. 11.3 (integration tests): the test starts its own service.

use std::thread;
use std::time::{Duration, Instant};

use stage_tests::{Service, TestDatabase};

/// Writes sent at once while the rows are locked.
const WRITES: usize = 32;

/// How long the service has with the writes before the reads start.
const SETTLE: Duration = Duration::from_secs(4);

/// What a read may take while the lock is still held.
const BUDGET: Duration = Duration::from_secs(1);

#[test]
fn reads_go_on_while_writes_wait_for_a_lock() {
    let database = TestDatabase::create();
    let service = Service::start_on_with_env(
        &database,
        &[("DB_TIMEOUT_MS", "3000"), ("BREAKER_THRESHOLD", "1000")],
    );
    let created = service.post("/tickets", r#"{"title": "the busy one"}"#);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let path = format!("/tickets/{}", created.json()["id"]);

    // The batch job: locks the rows and does not finish.
    let mut job = database.connect();
    job.batch_execute("BEGIN; SELECT * FROM tickets FOR UPDATE")
        .expect("lock the tickets");

    // Book ch. 16.1 (scoped threads): the writers borrow `service` and
    // `path`; `scope` waits for all of them before it returns.
    thread::scope(|scope| {
        let writers: Vec<_> = (0..WRITES)
            .map(|_| scope.spawn(|| service.patch(&path, r#"{"priority": "high"}"#)))
            .collect();

        thread::sleep(SETTLE);
        for read in 1..=3 {
            let start = Instant::now();
            let response = service.get(&path);
            let took = start.elapsed();
            assert_eq!(
                response.status, 200,
                "read {read}, {SETTLE:?} after {WRITES} writes started waiting on a lock: {}",
                response.body
            );
            assert!(
                took < BUDGET,
                "read {read} took {took:?} (budget {BUDGET:?})"
            );
        }

        // None of the writes may claim success: the row is still locked.
        for writer in writers {
            let response = writer.join().expect("a writer thread panicked");
            assert!(
                response.status >= 400,
                "a write that could not happen answers an error, got {}: {}",
                response.status,
                response.body
            );
        }
    });

    // The job ends, and writing works again.
    job.batch_execute("ROLLBACK").expect("release the lock");
    let start = Instant::now();
    let response = service.patch(&path, r#"{"priority": "high"}"#);
    assert_eq!(
        response.status, 200,
        "PATCH after the lock: {}",
        response.body
    );
    assert!(
        start.elapsed() < BUDGET,
        "the write took {:?}",
        start.elapsed()
    );
}
