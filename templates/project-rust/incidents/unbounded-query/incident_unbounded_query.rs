//! Incident "unbounded query": the tickets table now holds a million rows,
//! and asking for a few of them must cost as little as before. The story is
//! in the issue labelled `lambdaria-incident:unbounded-query`.
//!
//! Needs `DATABASE_URL`. The rows are written straight into your `tickets`
//! table: each one is a copy of a ticket the service created, leaving out
//! the columns the database fills by itself (identity columns and columns
//! with a default, such as the id). So ids must come from the database.
//!
//! Book ch. 11.3 (integration tests): the test starts its own service.

use std::time::{Duration, Instant};

use serde_json::Value;
use stage_tests::{Auth, Response, Service, TestDatabase};

/// Rows copied into `tickets`.
const ROWS: i64 = 1_000_000;

/// How often each of the two small lists is asked for.
const ROUNDS: usize = 50;

/// What all those requests may take together. Each one asks for a handful
/// of rows.
const BUDGET: Duration = Duration::from_millis(1500);

fn ok(response: Response, what: &str) -> Value {
    assert_eq!(response.status, 200, "{what}: {}", response.body);
    response.json()
}

fn count(page: &Value) -> usize {
    page["items"]
        .as_array()
        .unwrap_or_else(|| panic!("a page has an \"items\" list: {page}"))
        .len()
}

/// Copies the only ticket in the table `ROWS` times.
fn fill(database: &TestDatabase) {
    let mut client = database.connect();
    let columns: Vec<String> = client
        .query(
            "SELECT quote_ident(column_name::text) FROM information_schema.columns \
             WHERE table_name = 'tickets' AND table_schema = current_schema() \
             AND column_default IS NULL AND is_identity = 'NO' AND is_generated = 'NEVER' \
             ORDER BY ordinal_position",
            &[],
        )
        .expect("read the columns of tickets")
        .iter()
        .map(|row| row.get(0))
        .collect();
    let list = columns.join(", ");
    // One statement, so the database does the loop: `generate_series` gives
    // one row per copy.
    client
        .batch_execute(&format!(
            "INSERT INTO tickets ({list}) SELECT {list} FROM \
             (SELECT * FROM tickets LIMIT 1) AS one, generate_series(1, {ROWS}); \
             ANALYZE tickets"
        ))
        .unwrap_or_else(|e| panic!("could not copy a ticket {ROWS} times ({list}): {e}"));
}

#[test]
fn small_answers_stay_quick_with_a_million_tickets() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    let created = service.post("/tickets", r#"{"title": "one of very many"}"#);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    fill(&database);

    // A second user, whose few tickets come after the million.
    let signup = service.request_as(
        Auth::None,
        "POST",
        "/users",
        &[],
        Some(r#"{"name":"rare"}"#),
    );
    assert_eq!(signup.status, 201, "POST /users: {}", signup.body);
    let token = signup.json()["token"]
        .as_str()
        .expect("a token for the new user")
        .to_string();
    let rare = Auth::Bearer(&token);
    for n in 0..3 {
        let body = format!(r#"{{"title": "rare {n}"}}"#);
        let response = service.request_as(rare, "POST", "/tickets", &[], Some(&body));
        assert_eq!(response.status, 201, "POST /tickets: {}", response.body);
    }
    // And one closed ticket of the first user, also the newest of theirs.
    let last = service.post("/tickets", r#"{"title": "the closed one"}"#);
    assert_eq!(last.status, 201, "POST /tickets: {}", last.body);
    let path = format!("/tickets/{}", last.json()["id"]);
    ok(service.patch(&path, r#"{"status": "closed"}"#), "PATCH");

    let start = Instant::now();
    // The first page of a list of a million.
    let page = ok(service.get("/tickets?limit=20"), "GET /tickets?limit=20");
    assert_eq!(count(&page), 20, "the first page is full: {page}");
    for round in 1..=ROUNDS {
        let theirs = ok(
            service.request_as(rare, "GET", "/tickets", &[], None),
            "GET /tickets as the second user",
        );
        assert_eq!(count(&theirs), 3, "the second user has 3 tickets: {theirs}");
        let closed = ok(
            service.get("/tickets?status=closed"),
            "GET /tickets?status=closed",
        );
        assert_eq!(count(&closed), 1, "one ticket is closed: {closed}");
        // Checked on every round, so a slow service fails in seconds.
        let took = start.elapsed();
        assert!(
            took < BUDGET,
            "{ROWS} rows in the table and {took:?} gone after {round} of {ROUNDS} rounds \
             (budget {BUDGET:?})"
        );
    }
}
