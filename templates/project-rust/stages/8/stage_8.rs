//! Stage 8: closing the track. One long test walks the whole service as a
//! client would, through every earlier stage: sign up, CRUD, pagination,
//! idempotency, events in and out, a database fault and the recovery, and
//! the logs and metrics of all of it. A second test checks the design
//! notes, `DESIGN.md`, as `stages/8/README.md` describes.
//!
//! These tests need `DATABASE_URL` and Toxiproxy (see the READMEs of
//! stages 3 and 6).
//!
//! Book ch. 11.3 (integration tests): the flow test starts one service and
//! keeps it for every step, like a real client session.

use std::fs;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use stage_tests::{
    Auth, EVENT_SINK_URL, EventSink, Response, Service, Toxiproxy, project_root, random_hex,
};

/// The sections `DESIGN.md` must have, as level-2 headings.
const DESIGN_SECTIONS: [&str; 5] = [
    "Architecture",
    "Data",
    "Reliability",
    "Observability",
    "Trade-offs",
];

/// A client session: every call goes through `call`, which checks what
/// every answer of the finished service has.
struct Client<'a> {
    service: &'a Service,
}

impl Client<'_> {
    /// Sends a request and checks the status and the `X-Trace-Id` header
    /// (stage 7) of the answer.
    fn call(
        &self,
        auth: Auth<'_>,
        method: &str,
        path: &str,
        headers: &[(&str, &str)],
        body: Option<&str>,
        status: u16,
    ) -> Response {
        let response = self.service.request_as(auth, method, path, headers, body);
        assert_eq!(
            response.status, status,
            "{method} {path}: {}",
            response.body
        );
        let trace_id = response.header("X-Trace-Id").unwrap_or_default();
        assert!(
            trace_id.len() == 32 && trace_id.bytes().all(|b| b.is_ascii_hexdigit()),
            "{method} {path}: no trace id in X-Trace-Id, got {trace_id:?}"
        );
        response
    }

    fn sign_up(&self, name: &str) -> String {
        let body = json!({ "name": name }).to_string();
        let response = self.call(Auth::None, "POST", "/users", &[], Some(&body), 201);
        response.json()["token"]
            .as_str()
            .unwrap_or_else(|| panic!("POST /users answers a token: {}", response.body))
            .to_string()
    }

    /// Every ticket the user sees, following `next_cursor` two at a time.
    fn all_tickets(&self, token: &str) -> Vec<Value> {
        let mut tickets = Vec::new();
        let mut path = "/tickets?limit=2".to_string();
        for _ in 0..100 {
            let body = self
                .call(Auth::Bearer(token), "GET", &path, &[], None, 200)
                .json();
            tickets.extend(body["items"].as_array().cloned().unwrap_or_default());
            match body["next_cursor"].as_str() {
                Some(cursor) => path = format!("/tickets?limit=2&cursor={cursor}"),
                None => return tickets,
            }
        }
        panic!("next_cursor never became null");
    }
}

fn id_of(ticket: &Value) -> u64 {
    ticket["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("a ticket id is a positive integer: {ticket}"))
}

#[test]
fn the_whole_service_works_end_to_end() {
    let proxy = Toxiproxy::start();
    let sink = EventSink::start();
    let sink_url = sink.url();
    let service = Service::start_through(
        &proxy,
        &[
            (EVENT_SINK_URL, sink_url.as_str()),
            ("DB_TIMEOUT_MS", "500"),
            ("DB_RETRY_ATTEMPTS", "1"),
            ("DB_RETRY_BASE_MS", "50"),
            ("BREAKER_THRESHOLD", "1000"),
        ],
    );
    let client = Client { service: &service };
    let before = service.metrics();

    // Stage 0 and 4: the service is up, and two people sign up.
    client.call(Auth::None, "GET", "/health", &[], None, 200);
    let suffix = &random_hex()[..8];
    let ana = client.sign_up(&format!("ana{suffix}"));
    let bruno = client.sign_up(&format!("bruno{suffix}"));
    client.call(Auth::None, "GET", "/tickets", &[], None, 401);

    // Stage 1 and 2: Ana creates tickets, one of them with an idempotency
    // key sent twice, which creates it once.
    let key = [("Idempotency-Key", "e2e-first-ticket")];
    let first = r#"{"title":"Printer on fire","priority":"high"}"#;
    let created = client.call(
        Auth::Bearer(&ana),
        "POST",
        "/tickets",
        &key,
        Some(first),
        201,
    );
    let replayed = client.call(
        Auth::Bearer(&ana),
        "POST",
        "/tickets",
        &key,
        Some(first),
        201,
    );
    assert_eq!(
        replayed.json(),
        created.json(),
        "the replay is the same ticket"
    );
    let mut ids = vec![id_of(&created.json())];
    for title in ["Mouse lost", "Screen flickers"] {
        let body = json!({ "title": title }).to_string();
        let ticket = client.call(
            Auth::Bearer(&ana),
            "POST",
            "/tickets",
            &[],
            Some(&body),
            201,
        );
        ids.push(id_of(&ticket.json()));
    }

    // Stage 3: a batch creates two more.
    let batch = r#"{"items":[{"title":"Badge broken"},{"title":"Chair squeaks"}]}"#;
    let batch = client.call(
        Auth::Bearer(&ana),
        "POST",
        "/tickets/batch",
        &[],
        Some(batch),
        201,
    );
    let items = batch.json()["items"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert_eq!(
        items.len(),
        2,
        "the batch answers both tickets: {}",
        batch.body
    );
    ids.extend(items.iter().map(id_of));

    // Stage 2: the pages, in order, hold Ana's five tickets once each.
    let listed: Vec<u64> = client.all_tickets(&ana).iter().map(id_of).collect();
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), listed.len(), "no ticket twice: {listed:?}");
    let mut expected = ids.clone();
    expected.sort_unstable();
    assert_eq!(sorted, expected, "every ticket of Ana's, and only hers");

    // Stage 1 and 4: Ana changes and deletes; Bruno sees none of it.
    let path = format!("/tickets/{}", ids[0]);
    let gone = format!("/tickets/{}", ids[1]);
    let patched = client.call(
        Auth::Bearer(&ana),
        "PATCH",
        &path,
        &[],
        Some(r#"{"status":"closed"}"#),
        200,
    );
    assert_eq!(patched.json()["status"], "closed");
    client.call(Auth::Bearer(&ana), "DELETE", &gone, &[], None, 204);
    client.call(Auth::Bearer(&ana), "GET", &gone, &[], None, 404);
    client.call(Auth::Bearer(&bruno), "GET", &path, &[], None, 404);
    assert!(
        client.all_tickets(&bruno).is_empty(),
        "Bruno has no tickets"
    );

    // Stage 5, events out: the sink receives every change, versions
    // counting up per ticket, each with the trace id of its request.
    sink.wait_for("the ticket.deleted event", |all| {
        all.iter()
            .any(|d| d.accepted() && d.event()["type"] == "ticket.deleted")
    });
    let mut events: Vec<Value> = Vec::new();
    for event in sink.accepted_events() {
        if !events.iter().any(|seen| seen["id"] == event["id"]) {
            events.push(event);
        }
    }
    let of_first: Vec<(Value, Value)> = events
        .iter()
        .filter(|e| e["ticket_id"] == ids[0])
        .map(|e| (e["type"].clone(), e["version"].clone()))
        .collect();
    assert_eq!(
        of_first,
        [
            (json!("ticket.created"), json!(1)),
            (json!("ticket.updated"), json!(2)),
        ],
        "the first ticket was created once (the replay made no event) and changed once"
    );
    for id in &ids {
        assert!(
            events
                .iter()
                .any(|e| e["type"] == "ticket.created" && e["ticket_id"] == *id),
            "a ticket.created event for ticket {id}: {events:#?}"
        );
    }
    for event in &events {
        let trace_id = event["trace_id"].as_str().unwrap_or_default();
        assert_eq!(trace_id.len(), 32, "every event has a trace id: {event}");
    }

    // Stage 5, events in: Ana's system assigns her ticket; the event is
    // applied once and its repeat is a duplicate.
    let assignment = json!({
        "id": format!("e2e-{suffix}"),
        "type": "ticket.assigned",
        "ticket_id": ids[2],
        "version": 1,
        "assignee": "ana",
    })
    .to_string();
    for expected in ["applied", "duplicate"] {
        let answer = client.call(
            Auth::Bearer(&ana),
            "POST",
            "/events",
            &[],
            Some(&assignment),
            200,
        );
        assert_eq!(
            answer.json()["status"],
            expected,
            "POST /events: {}",
            answer.body
        );
    }
    let assigned = format!("/tickets/{}/assignment", ids[2]);
    let current = client.call(Auth::Bearer(&ana), "GET", &assigned, &[], None, 200);
    assert_eq!(current.json()["assignee"], "ana", "{}", current.body);

    // Stage 6: Postgres gets far too slow. The service answers 503 fast,
    // then recovers by itself once Postgres is back.
    let read = format!("/tickets/{}", ids[2]);
    proxy.add_toxic("stuck", "latency", json!({ "latency": 4000 }));
    let started = Instant::now();
    let failed = client.call(Auth::Bearer(&ana), "GET", &read, &[], None, 503);
    let took = started.elapsed();
    proxy.remove_toxic("stuck");
    assert!(
        took < Duration::from_millis(2500),
        "the 503 took {took:?}; with DB_TIMEOUT_MS=500 it should come in about 1 s"
    );
    assert!(
        failed.header("Retry-After").is_some(),
        "a 503 has Retry-After"
    );
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let response = service.request_as(Auth::Bearer(&ana), "GET", &read, &[], None);
        if response.status == 200 {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "GET {read} still answers {} 20 s after Postgres came back",
            response.status
        );
        std::thread::sleep(Duration::from_millis(200));
    }

    // Stage 7: the metrics counted all of it.
    let after = service.metrics();
    let grew = |method: &str, route: &str, status: &str| {
        let labels = [("method", method), ("route", route), ("status", status)];
        after.value("http_requests_total", &labels) - before.value("http_requests_total", &labels)
    };
    assert_eq!(grew("POST", "/users", "201"), 2.0, "two sign-ups");
    assert_eq!(
        grew("POST", "/tickets", "201"),
        4.0,
        "three creates and a replay"
    );
    assert_eq!(grew("POST", "/tickets/batch", "201"), 1.0, "one batch");
    assert_eq!(grew("DELETE", "/tickets/{id}", "204"), 1.0, "one delete");
    assert_eq!(
        grew("GET", "/tickets", "401"),
        1.0,
        "one call without a token"
    );
    assert_eq!(
        grew("GET", "/tickets/{id}", "503"),
        1.0,
        "the 503 of the fault"
    );
    assert_eq!(
        grew("POST", "/events", "200"),
        2.0,
        "an event and its repeat"
    );

    // Stage 7: the logs are JSON, and no token is in them.
    for line in service.stdout_lines() {
        let record: Value = serde_json::from_str(&line)
            .unwrap_or_else(|e| panic!("a stdout line that is not JSON ({e}): {line:?}"));
        assert!(
            record["level"].is_string() && record["msg"].is_string(),
            "{line}"
        );
    }
    let output = [service.stdout_lines(), service.stderr_lines()].concat();
    for token in [ana.as_str(), bruno.as_str(), service.seed_token()] {
        assert!(
            output.iter().all(|line| !line.contains(token)),
            "a token is in the service's output"
        );
    }
}

#[test]
fn the_design_notes_cover_every_section() {
    let path = project_root().join("DESIGN.md");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "write your design notes in {} ({e}); stages/8/README.md lists the sections",
            path.display()
        )
    });
    let lines: Vec<&str> = text.lines().map(str::trim_end).collect();

    for section in DESIGN_SECTIONS {
        let heading = format!("## {section}");
        let start = lines
            .iter()
            .position(|line| *line == heading)
            .unwrap_or_else(|| panic!("DESIGN.md has no `{heading}` heading"));
        // Book ch. 13.2 (iterators): the lines after the heading, up to
        // the next heading, must hold some text.
        let has_text = lines[start + 1..]
            .iter()
            .take_while(|line| !line.starts_with('#'))
            .any(|line| !line.trim().is_empty());
        assert!(has_text, "the `{heading}` section of DESIGN.md is empty");
    }
}
