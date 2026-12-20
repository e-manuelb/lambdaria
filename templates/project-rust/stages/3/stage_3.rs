//! Stage 3: tickets in Postgres. They survive a restart, migrations build
//! the schema, an index serves the status filter, and a batch create is
//! all or nothing, as `stages/openapi.yaml` and `stages/3/README.md`
//! describe.
//!
//! These tests need `DATABASE_URL` (see the README). Each one gets a
//! fresh, empty database; a few of them look inside it with SQL.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use serde_json::{Value, json};
use stage_tests::{Response, Service, TestDatabase};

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

/// Follows `next_cursor` to the end and returns every ticket of the list.
fn all_tickets(service: &Service, query: &str) -> Vec<Value> {
    let mut tickets = Vec::new();
    let mut path = format!("/tickets?limit=2{query}");
    for _ in 0..1000 {
        let response = service.get(&path);
        assert_eq!(response.status, 200, "GET {path}: {}", response.body);
        let body = response.json();
        tickets.extend(body["items"].as_array().cloned().unwrap_or_default());
        match body["next_cursor"].as_str() {
            Some(cursor) => path = format!("/tickets?limit=2{query}&cursor={cursor}"),
            None => return tickets,
        }
    }
    panic!("next_cursor never became null");
}

fn titles(tickets: &[Value]) -> Vec<&str> {
    tickets
        .iter()
        .map(|t| t["title"].as_str().unwrap_or_default())
        .collect()
}

/// How many rows of `tickets` have this title, read with SQL.
fn rows_titled(database: &TestDatabase, title: &str) -> i64 {
    database
        .connect()
        .query_one("SELECT count(*) FROM tickets WHERE title = $1", &[&title])
        .expect("count the rows of the tickets table")
        .get(0)
}

// --- Migrations ---------------------------------------------------------

#[test]
fn startup_on_an_empty_database_creates_the_tickets_table() {
    let database = TestDatabase::create();
    let _service = Service::start_on(&database);

    let columns: Vec<String> = database
        .connect()
        .query(
            "SELECT column_name::text FROM information_schema.columns \
             WHERE table_schema = 'public' AND table_name = 'tickets'",
            &[],
        )
        .expect("read the columns of the tickets table")
        .iter()
        .map(|row| row.get(0))
        .collect();

    assert!(
        columns.iter().any(|c| c == "title"),
        "the service must create a table `tickets` with a column `title` \
         when it starts on an empty database; columns found: {columns:?}"
    );
}

#[test]
fn an_index_on_tickets_covers_the_status() {
    let database = TestDatabase::create();
    let _service = Service::start_on(&database);

    // Every index of `tickets` with `status` among its key columns.
    let indexes: Vec<String> = database
        .connect()
        .query(
            "SELECT i.relname::text \
             FROM pg_index x \
             JOIN pg_class i ON i.oid = x.indexrelid \
             JOIN pg_class t ON t.oid = x.indrelid \
             JOIN pg_namespace n ON n.oid = t.relnamespace \
             JOIN pg_attribute a ON a.attrelid = t.oid AND a.attnum = ANY(x.indkey) \
             WHERE n.nspname = 'public' AND t.relname = 'tickets' AND a.attname = 'status'",
            &[],
        )
        .expect("read the indexes of the tickets table")
        .iter()
        .map(|row| row.get(0))
        .collect();

    assert!(
        !indexes.is_empty(),
        "GET /tickets?status=... needs an index on tickets with the column `status`"
    );
}

// --- Persistence --------------------------------------------------------

#[test]
fn tickets_survive_a_restart() {
    let database = TestDatabase::create();
    let (kept, changed, last_id) = {
        let service = Service::start_on(&database);
        let kept = create(&service, "kept");
        let changed = create(&service, "changed");
        let gone = create(&service, "gone");
        let response = service.patch(
            &format!("/tickets/{}", id_of(&changed)),
            r#"{"status":"closed"}"#,
        );
        assert_eq!(response.status, 200, "PATCH: {}", response.body);
        let response = service.delete(&format!("/tickets/{}", id_of(&gone)));
        assert_eq!(response.status, 204, "DELETE: {}", response.body);
        (kept, response_json_of(&service, &changed), id_of(&gone))
        // The service stops here, at the end of the block.
    };

    let service = Service::start_on(&database);

    assert_eq!(
        service.get(&format!("/tickets/{}", id_of(&kept))).json(),
        kept,
        "a ticket created before the restart is still there"
    );
    assert_eq!(
        service.get(&format!("/tickets/{}", id_of(&changed))).json(),
        changed,
        "a change made before the restart is still there"
    );
    assert_eq!(titles(&all_tickets(&service, "")), ["kept", "changed"]);
    let new = create(&service, "after the restart");
    assert!(
        id_of(&new) > last_id,
        "ids keep growing after a restart and are never given out again"
    );
}

fn response_json_of(service: &Service, ticket: &Value) -> Value {
    service.get(&format!("/tickets/{}", id_of(ticket))).json()
}

#[test]
fn idempotency_keys_survive_a_restart() {
    let database = TestDatabase::create();
    let body = r#"{"title":"sent twice"}"#;
    let headers = [("Idempotency-Key", "restart-key")];
    let first = {
        let service = Service::start_on(&database);
        service.request_with_headers("POST", "/tickets", &headers, Some(body))
    };
    assert_eq!(first.status, 201, "first POST: {}", first.body);

    let service = Service::start_on(&database);
    let again = service.request_with_headers("POST", "/tickets", &headers, Some(body));

    assert_eq!(
        again.status, 201,
        "repeat after the restart: {}",
        again.body
    );
    assert_eq!(
        again.json(),
        first.json(),
        "the same answer as the first time"
    );
    assert_eq!(rows_titled(&database, "sent twice"), 1, "created only once");
}

// --- Status filter ------------------------------------------------------

#[test]
fn the_status_filter_keeps_only_that_status_page_by_page() {
    let service = Service::start();
    for n in 1..=7 {
        let ticket = create(&service, &format!("t{n}"));
        if n % 2 == 0 {
            let response = service.patch(
                &format!("/tickets/{}", id_of(&ticket)),
                r#"{"status":"closed"}"#,
            );
            assert_eq!(response.status, 200, "PATCH: {}", response.body);
        }
    }

    // `all_tickets` pages 2 at a time, so the cursor is used with the filter.
    assert_eq!(
        titles(&all_tickets(&service, "&status=closed")),
        ["t2", "t4", "t6"]
    );
    assert_eq!(
        titles(&all_tickets(&service, "&status=open")),
        ["t1", "t3", "t5", "t7"]
    );
    assert!(all_tickets(&service, "&status=in_progress").is_empty());
}

#[test]
fn an_unknown_status_filter_is_400() {
    let service = Service::start();
    for query in ["status=done", "status=", "status=OPEN"] {
        let response = service.get(&format!("/tickets?{query}"));
        assert_eq!(error_code(&response, 400), "invalid_query", "?{query}");
    }
}

// --- Batch create and transactions -------------------------------------

#[test]
fn a_batch_creates_every_ticket_in_order() {
    let service = Service::start();
    let body = json!({ "items": [
        { "title": "first" },
        { "title": "second", "priority": "high" },
        { "title": "third", "description": "more" },
    ] });

    let response = service.post("/tickets/batch", &body.to_string());

    assert_eq!(response.status, 201, "body: {}", response.body);
    let items = response.json()["items"]
        .as_array()
        .cloned()
        .unwrap_or_else(|| panic!("no `items` list in {}", response.body));
    assert_eq!(titles(&items), ["first", "second", "third"]);
    assert_eq!(items[1]["priority"], "high");
    assert!(items.iter().all(|t| t["status"] == "open"));
    let ids: Vec<u64> = items.iter().map(id_of).collect();
    assert!(ids.windows(2).all(|w| w[0] < w[1]), "ids grow: {ids:?}");
    for ticket in &items {
        assert_eq!(&response_json_of(&service, ticket), ticket);
    }
}

#[test]
fn an_invalid_batch_creates_nothing() {
    let service = Service::start();
    let too_many: Vec<Value> = (0..101)
        .map(|n| json!({ "title": n.to_string() }))
        .collect();
    let bad_batches = [
        json!({ "items": [{ "title": "fine" }, { "title": "" }] }),
        json!({ "items": [{ "title": "fine" }, { "title": "x", "color": "red" }] }),
        json!({ "items": [] }),
        json!({ "items": too_many }),
        json!({}),
    ];

    for batch in bad_batches {
        let response = service.post("/tickets/batch", &batch.to_string());
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "batch {batch}"
        );
    }
    assert!(
        all_tickets(&service, "").is_empty(),
        "no ticket was created"
    );
}

#[test]
fn a_batch_that_fails_half_way_leaves_nothing_behind() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    // The test makes the database itself refuse one title, so the second
    // row of the batch fails after the first one was written. Only a
    // transaction can take the first row back.
    database
        .connect()
        .batch_execute(
            "ALTER TABLE tickets ADD CONSTRAINT stage_3_refuses_boom CHECK (title <> 'boom')",
        )
        .expect("add a check constraint to the tickets table");
    let body = json!({ "items": [
        { "title": "before boom" },
        { "title": "boom" },
        { "title": "after boom" },
    ] });

    let response = service.post("/tickets/batch", &body.to_string());

    assert_eq!(error_code(&response, 500), "internal");
    assert_eq!(rows_titled(&database, "before boom"), 0, "rolled back");
    assert_eq!(rows_titled(&database, "after boom"), 0, "never written");
    assert!(all_tickets(&service, "").is_empty());
    // The service is still fine after the failure.
    create(&service, "still works");
}
