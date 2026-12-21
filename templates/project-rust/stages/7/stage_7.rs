//! Stage 7: observability. Every line on stdout is a JSON log record,
//! every request gets a trace id (from the caller's `traceparent` or a new
//! one) that comes back in `X-Trace-Id`, appears in the request's log line
//! and in the events the request causes, and `GET /metrics` counts and
//! times the answers, as `stages/openapi.yaml` and `stages/7/README.md`
//! describe.
//!
//! These tests need `DATABASE_URL`, and one of them Toxiproxy (see the
//! READMEs of stages 3 and 6). The helpers keep what the service writes to
//! stdout and stderr, so the tests read its logs.
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use std::collections::BTreeMap;
use std::thread;
use std::time::Duration;

use serde_json::{Value, json};
use stage_tests::{
    Auth, EVENT_SINK_URL, EventSink, Metrics, Response, Service, TestDatabase, Toxiproxy,
    random_hex,
};

/// The answer header with the trace id.
const TRACE_HEADER: &str = "X-Trace-Id";

/// The levels a log line may have.
const LEVELS: [&str; 5] = ["trace", "debug", "info", "warn", "error"];

/// A request body just over the 64 KiB limit of stage 4.
fn oversized_body() -> String {
    format!(r#"{{"title":"{}"}}"#, "x".repeat(65_537))
}

/// A fresh, valid `traceparent` and the trace id inside it.
fn traceparent() -> (String, String) {
    let trace_id = random_hex();
    let parent_id = &random_hex()[..16];
    (format!("00-{trace_id}-{parent_id}-01"), trace_id)
}

/// Sends a request with a fresh `traceparent` and returns the answer and
/// the trace id that was sent.
fn traced(
    service: &Service,
    auth: Auth<'_>,
    method: &str,
    path: &str,
    body: Option<&str>,
) -> (Response, String) {
    let (header, trace_id) = traceparent();
    let response = service.request_as(auth, method, path, &[("traceparent", &header)], body);
    (response, trace_id)
}

/// 32 lowercase hex characters, not all zeros.
fn is_trace_id(text: &str) -> bool {
    text.len() == 32
        && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && text.bytes().any(|b| b != b'0')
}

/// The `X-Trace-Id` of an answer; fails the test when it is missing or
/// not a trace id.
fn trace_header(response: &Response, what: &str) -> String {
    let value = response
        .header(TRACE_HEADER)
        .unwrap_or_else(|| panic!("{what}: no {TRACE_HEADER} header in the answer"));
    assert!(
        is_trace_id(value),
        "{what}: {TRACE_HEADER} is not 32 lowercase hex characters: {value:?}"
    );
    value.to_string()
}

/// Whether a log record is the request line of this trace id.
fn is_request_line(record: &Value, trace_id: &str) -> bool {
    record["trace_id"] == trace_id && record.get("status").is_some()
}

/// Waits for the request line of this trace id and returns it.
fn request_line(service: &Service, trace_id: &str) -> Value {
    service.wait_for_log(&format!("trace_id {trace_id} and a status"), |record| {
        is_request_line(record, trace_id)
    })
}

fn create(service: &Service, title: &str) -> u64 {
    let body = json!({ "title": title }).to_string();
    let response = service.post("/tickets", &body);
    assert_eq!(response.status, 201, "POST /tickets: {}", response.body);
    response.json()["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {}", response.body))
}

// --- Log lines ----------------------------------------------------------

#[test]
fn every_stdout_line_is_a_json_object_with_a_level_and_a_message() {
    let service = Service::start();
    let id = create(&service, "logged");
    service.get(&format!("/tickets/{id}"));
    service.get("/tickets/999999999");
    service.request_as(Auth::None, "GET", "/tickets", &[], None);
    let (_, last) = traced(&service, Auth::Seed, "GET", "/health", None);
    request_line(&service, &last);

    let lines = service.stdout_lines();
    for line in &lines {
        let record: Value = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("a stdout line that is not JSON ({e}): {line:?}"));
        assert!(
            record.is_object(),
            "a stdout line that is not an object: {line}"
        );
        let level = record["level"].as_str().unwrap_or_default();
        assert!(
            LEVELS.contains(&level),
            "`level` must be one of {LEVELS:?}: {line}"
        );
        assert!(
            record["msg"].as_str().is_some_and(|msg| !msg.is_empty()),
            "`msg` must be a non-empty string: {line}"
        );
    }
}

/// One request of the table below: who sends it, what, and what must
/// come back.
struct Case {
    auth: Auth<'static>,
    method: &'static str,
    path: String,
    body: Option<String>,
    status: u16,
    /// The route template the log line and the metrics name.
    route: &'static str,
}

fn case(
    method: &'static str,
    path: &str,
    body: Option<&str>,
    status: u16,
    route: &'static str,
) -> Case {
    Case {
        auth: Auth::Seed,
        method,
        path: path.to_string(),
        body: body.map(str::to_string),
        status,
        route,
    }
}

/// A request to every operation of the contract, with good and bad
/// answers alike.
fn every_operation(service: &Service) -> Vec<Case> {
    let id = create(service, "to watch");
    let doomed = create(service, "to delete");
    let user = json!({ "name": format!("u{}", &random_hex()[..12]) }).to_string();
    let event = json!({
        "id": random_hex(),
        "type": "ticket.assigned",
        "ticket_id": id,
        "version": 1,
        "assignee": "ana",
    })
    .to_string();
    let ticket = format!("/tickets/{id}");
    let oversized = oversized_body();
    let mut cases = vec![
        case("GET", "/health", None, 200, "/health"),
        case("GET", "/metrics", None, 200, "/metrics"),
        case("POST", "/users", Some(&user), 201, "/users"),
        case("POST", "/users", Some(&user), 409, "/users"),
        case("POST", "/users", Some(r#"{"name":""}"#), 422, "/users"),
        case(
            "POST",
            "/tickets",
            Some(r#"{"title":"new"}"#),
            201,
            "/tickets",
        ),
        case("POST", "/tickets", Some("{not json"), 400, "/tickets"),
        case("POST", "/tickets", Some(r#"{"title":""}"#), 422, "/tickets"),
        case("POST", "/tickets", Some(&oversized), 413, "/tickets"),
        case("GET", "/tickets", None, 200, "/tickets"),
        case("GET", "/tickets?limit=0", None, 400, "/tickets"),
        case(
            "POST",
            "/tickets/batch",
            Some(r#"{"items":[{"title":"b1"},{"title":"b2"}]}"#),
            201,
            "/tickets/batch",
        ),
        case("GET", &ticket, None, 200, "/tickets/{id}"),
        case(
            "PATCH",
            &ticket,
            Some(r#"{"status":"closed"}"#),
            200,
            "/tickets/{id}",
        ),
        case("GET", "/tickets/999999999", None, 404, "/tickets/{id}"),
        case(
            "DELETE",
            &format!("/tickets/{doomed}"),
            None,
            204,
            "/tickets/{id}",
        ),
        case("POST", "/events", Some(&event), 200, "/events"),
        case(
            "GET",
            &format!("{ticket}/assignment"),
            None,
            200,
            "/tickets/{id}/assignment",
        ),
    ];
    let mut without_token = case("GET", "/tickets", None, 401, "/tickets");
    without_token.auth = Auth::None;
    cases.push(without_token);
    let mut bad_token = case("GET", &ticket, None, 401, "/tickets/{id}");
    bad_token.auth = Auth::Raw("Bearer not-a-token");
    cases.push(bad_token);
    cases
}

#[test]
fn every_answer_carries_the_callers_trace_id_and_writes_one_request_line() {
    let service = Service::start();
    let cases = every_operation(&service);

    let mut traces = Vec::new();
    for case in &cases {
        let what = format!(
            "{} {} ({})",
            case.method,
            case.path.chars().take(60).collect::<String>(),
            case.status
        );
        let (response, trace_id) = traced(
            &service,
            case.auth,
            case.method,
            &case.path,
            case.body.as_deref(),
        );
        assert_eq!(response.status, case.status, "{what}: {}", response.body);
        // A valid traceparent is honoured: the answer names its trace id.
        assert_eq!(
            trace_header(&response, &what),
            trace_id,
            "{what}: {TRACE_HEADER} must be the trace id of the request's traceparent"
        );

        let line = request_line(&service, &trace_id);
        assert_eq!(line["method"], case.method, "{what}: method in {line}");
        assert_eq!(
            line["path"], case.route,
            "{what}: `path` is the route template, not the raw path: {line}"
        );
        assert_eq!(line["status"], case.status, "{what}: status in {line}");
        assert!(
            line["duration_ms"].as_f64().is_some_and(|ms| ms >= 0.0),
            "{what}: `duration_ms` is a number of milliseconds: {line}"
        );
        traces.push(trace_id);
    }

    // A moment for any extra line to arrive, then: exactly one request
    // line per request.
    thread::sleep(Duration::from_millis(300));
    let records = service.log_records();
    for trace_id in &traces {
        let count = records
            .iter()
            .filter(|record| is_request_line(record, trace_id))
            .count();
        assert_eq!(count, 1, "request lines with trace_id {trace_id}: {count}");
    }
}

#[test]
fn without_a_traceparent_the_service_makes_a_new_trace_id() {
    let service = Service::start();
    let id = create(&service, "untraced");
    let path = format!("/tickets/{id}");

    let first = service.get(&path);
    let second = service.get(&path);
    let first_id = trace_header(&first, "GET without traceparent");
    let second_id = trace_header(&second, "GET without traceparent");
    assert_ne!(first_id, second_id, "each request gets its own trace id");

    for trace_id in [first_id, second_id] {
        let line = request_line(&service, &trace_id);
        assert_eq!(line["path"], "/tickets/{id}", "{line}");
    }
}

#[test]
fn an_invalid_traceparent_gets_a_new_trace_id() {
    let service = Service::start();
    let trace = random_hex();
    let parent = &random_hex()[..16];
    let upper = trace.to_uppercase();
    let invalid = [
        format!("00-{}-{parent}-01", "0".repeat(32)),
        format!("00-{trace}-{}-01", "0".repeat(16)),
        format!("00-{upper}-{parent}-01"),
        format!("00-{trace}-AB{}-01", &parent[..14]),
        format!("00-{trace}-{}g-01", &parent[..15]),
        format!("00-{trace}-{parent}-zz"),
        format!("00-{trace}-{parent}-0A"),
        format!("00-{}-{parent}-01", &trace[..31]),
        format!("00-{trace}-{}-01", &parent[..15]),
        format!("00-{trace}-{parent}-1"),
        format!("01-{trace}-{parent}-01"),
        format!("ff-{trace}-{parent}-01"),
        format!("00-{trace}-{parent}-01-extra"),
        format!("00-{trace}-{parent}"),
        "garbage".to_string(),
    ];

    for header in &invalid {
        let what = format!("GET /health with traceparent {header:?}");
        let response = service.request_as(
            Auth::Seed,
            "GET",
            "/health",
            &[("traceparent", header)],
            None,
        );
        assert_eq!(response.status, 200, "{what}");
        let trace_id = trace_header(&response, &what);
        assert_ne!(
            trace_id, trace,
            "{what}: an invalid traceparent is not honoured"
        );
        assert_ne!(trace_id, upper.to_lowercase(), "{what}");
        let line = request_line(&service, &trace_id);
        assert_eq!(line["path"], "/health", "{what}: {line}");
    }
}

#[test]
fn no_token_reaches_the_logs() {
    let service = Service::start();
    let name = format!("u{}", &random_hex()[..12]);
    let response = service.request_as(
        Auth::None,
        "POST",
        "/users",
        &[],
        Some(&json!({ "name": name }).to_string()),
    );
    assert_eq!(response.status, 201, "POST /users: {}", response.body);
    let user_token = response.json()["token"]
        .as_str()
        .unwrap_or_else(|| panic!("a token in {}", response.body))
        .to_string();
    let unknown_token = random_hex();
    let basic = "dXNlcjpzZWNyZXQtcGFzc3dvcmQ=";

    service.get("/tickets");
    service.request_as(
        Auth::Bearer(&user_token),
        "POST",
        "/tickets",
        &[],
        Some(r#"{"title":"mine"}"#),
    );
    let (bad, _) = traced(
        &service,
        Auth::Bearer(&unknown_token),
        "GET",
        "/tickets",
        None,
    );
    assert_eq!(bad.status, 401, "an unknown token: {}", bad.body);
    let (_, last) = traced(
        &service,
        Auth::Raw(&format!("Basic {basic}")),
        "GET",
        "/tickets",
        None,
    );
    request_line(&service, &last);
    thread::sleep(Duration::from_millis(300));

    let output = [service.stdout_lines(), service.stderr_lines()].concat();
    for (secret, what) in [
        (service.seed_token(), "the seed token"),
        (user_token.as_str(), "a token POST /users answered"),
        (unknown_token.as_str(), "an unknown bearer token"),
        (basic, "Basic credentials"),
    ] {
        if let Some(line) = output.iter().find(|line| line.contains(secret)) {
            panic!("{what} is in the service's output: {line}");
        }
    }
    for record in service.log_records() {
        assert!(
            !has_key(&record, "authorization"),
            "a log line has an Authorization field: {record}"
        );
    }
}

/// Whether `value` has a key named `name` (any case), at any depth.
fn has_key(value: &Value, name: &str) -> bool {
    match value {
        Value::Object(map) => map
            .iter()
            .any(|(key, inner)| key.eq_ignore_ascii_case(name) || has_key(inner, name)),
        Value::Array(items) => items.iter().any(|item| has_key(item, name)),
        _ => false,
    }
}

// --- Metrics ------------------------------------------------------------

const REQUESTS: &str = "http_requests_total";
const DURATION: &str = "http_request_duration_seconds";

fn requests(metrics: &Metrics, method: &str, route: &str, status: &str) -> f64 {
    metrics.value(
        REQUESTS,
        &[("method", method), ("route", route), ("status", status)],
    )
}

fn histogram(metrics: &Metrics, part: &str, method: &str, route: &str) -> f64 {
    metrics.value(
        &format!("{DURATION}_{part}"),
        &[("method", method), ("route", route)],
    )
}

/// The `(le, value)` buckets of one histogram series, in the order of
/// their bounds.
fn buckets(metrics: &Metrics, method: &str, route: &str) -> Vec<(f64, f64)> {
    let name = format!("{DURATION}_bucket");
    let mut found: Vec<(f64, f64)> = metrics
        .named(&name)
        .filter(|s| s.label("method") == Some(method) && s.label("route") == Some(route))
        .map(|s| {
            let le = s.label("le").unwrap_or_default();
            let bound = if le == "+Inf" {
                f64::INFINITY
            } else {
                le.parse()
                    .unwrap_or_else(|_| panic!("`le` is not a number: {s:?}"))
            };
            (bound, s.value)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

#[test]
fn metrics_need_no_token_and_use_the_prometheus_text_format() {
    let service = Service::start();
    let response = service.request_as(Auth::None, "GET", "/metrics", &[], None);
    assert_eq!(response.status, 200, "GET /metrics: {}", response.body);
    let content_type = response.header("Content-Type").unwrap_or_default();
    assert!(
        content_type.starts_with("text/plain"),
        "GET /metrics answers text/plain, got {content_type:?}"
    );
    let metrics = Metrics::parse(&response.body).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(metrics.type_of(REQUESTS), Some("counter"));
    assert_eq!(metrics.type_of(DURATION), Some("histogram"));
}

#[test]
fn the_request_counter_counts_answers_by_method_route_and_status() {
    let service = Service::start();
    let before = service.metrics();
    let first = create(&service, "counted");
    let second = create(&service, "counted too");
    for id in [first, second, first] {
        assert_eq!(service.get(&format!("/tickets/{id}")).status, 200);
    }
    for _ in 0..2 {
        assert_eq!(service.get("/tickets/999999999").status, 404);
    }
    let after = service.metrics();

    let grew = |method: &str, route: &str, status: &str| {
        requests(&after, method, route, status) - requests(&before, method, route, status)
    };
    assert_eq!(grew("POST", "/tickets", "201"), 2.0, "POST /tickets 201");
    assert_eq!(
        grew("GET", "/tickets/{id}", "200"),
        3.0,
        "GET /tickets/{{id}} 200"
    );
    assert_eq!(
        grew("GET", "/tickets/{id}", "404"),
        2.0,
        "GET /tickets/{{id}} 404"
    );

    assert!(
        after.named(REQUESTS).next().is_some(),
        "no {REQUESTS} samples"
    );
    for sample in after.named(REQUESTS) {
        assert_eq!(
            sample.label_names(),
            ["method", "route", "status"],
            "{REQUESTS} has exactly the labels method, route and status: {sample:?}"
        );
    }
    // One series per route, not one per ticket: no label holds an id.
    for sample in after.samples() {
        for id in [first, second] {
            let raw = format!("/tickets/{id}");
            assert!(
                sample.labels.values().all(|value| value != &raw),
                "a label holds the raw path {raw}: {sample:?}"
            );
        }
    }
}

#[test]
fn request_durations_go_into_a_histogram() {
    let service = Service::start();
    let id = create(&service, "timed");
    let path = format!("/tickets/{id}");
    let before = service.metrics();
    for _ in 0..3 {
        assert_eq!(service.get(&path).status, 200);
    }
    let after = service.metrics();

    let route = "/tickets/{id}";
    let grew =
        |part: &str| histogram(&after, part, "GET", route) - histogram(&before, part, "GET", route);
    assert_eq!(grew("count"), 3.0, "{DURATION}_count of GET {route}");
    assert!(grew("sum") >= 0.0, "{DURATION}_sum never goes down");

    let name = format!("{DURATION}_bucket");
    for sample in after.named(&name) {
        assert_eq!(
            sample.label_names(),
            ["le", "method", "route"],
            "buckets have exactly the labels method, route and le: {sample:?}"
        );
    }
    for part in ["sum", "count"] {
        let name = format!("{DURATION}_{part}");
        assert!(after.named(&name).next().is_some(), "no {name} samples");
        for sample in after.named(&name) {
            assert_eq!(
                sample.label_names(),
                ["method", "route"],
                "{name} has exactly the labels method and route: {sample:?}"
            );
        }
    }

    // Buckets are cumulative, and the last one, `+Inf`, is the count.
    let series = buckets(&after, "GET", route);
    let last = series
        .last()
        .copied()
        .unwrap_or_else(|| panic!("no buckets for GET {route}"));
    assert_eq!(
        last.0,
        f64::INFINITY,
        "the last bucket is le=\"+Inf\": {series:?}"
    );
    assert_eq!(
        last.1,
        histogram(&after, "count", "GET", route),
        "+Inf equals the count"
    );
    assert!(
        series.windows(2).all(|pair| pair[0].1 <= pair[1].1),
        "bucket values never go down as `le` grows: {series:?}"
    );
}

#[test]
fn every_route_and_status_is_counted() {
    let service = Service::start();
    let cases = every_operation(&service);
    // Book ch. 8.3 (hash maps): how many requests of the table share each
    // (method, route, status). A BTreeMap is the sorted sibling of
    // HashMap, so failures list the routes in a stable order.
    let mut expected: BTreeMap<(&str, &str, String), f64> = BTreeMap::new();
    for case in &cases {
        *expected
            .entry((case.method, case.route, case.status.to_string()))
            .or_insert(0.0) += 1.0;
    }

    let before = service.metrics();
    for case in &cases {
        let response = service.request_as(
            case.auth,
            case.method,
            &case.path,
            &[],
            case.body.as_deref(),
        );
        assert_eq!(
            response.status, case.status,
            "{} {}: {}",
            case.method, case.route, response.body
        );
    }
    let after = service.metrics();

    for ((method, route, status), count) in &expected {
        let grew =
            requests(&after, method, route, status) - requests(&before, method, route, status);
        if *route == "/metrics" {
            // The two scrapes of this test may count themselves too,
            // depending on when the service counts a request.
            assert!(
                (*count..=*count + 2.0).contains(&grew),
                "{REQUESTS} for {method} {route} {status} grew by {grew}, expected {count} \
                 (plus at most the two scrapes)"
            );
        } else {
            assert_eq!(
                grew, *count,
                "{REQUESTS} for {method} {route} {status} grew by {grew}, expected {count}"
            );
        }
    }
}

#[test]
fn a_slow_answer_is_timed_and_a_503_is_traced() {
    let proxy = Toxiproxy::start();
    let service = Service::start_through(
        &proxy,
        &[
            ("DB_TIMEOUT_MS", "2000"),
            ("DB_RETRY_ATTEMPTS", "1"),
            ("BREAKER_THRESHOLD", "1000"),
        ],
    );
    let id = create(&service, "slow");
    let path = format!("/tickets/{id}");
    let route = "/tickets/{id}";

    // Every answer from Postgres now takes 0.3 s more: slow, yet well
    // inside the timeout.
    let before = service.metrics();
    proxy.add_toxic("slow", "latency", json!({ "latency": 300 }));
    let (response, trace_id) = traced(&service, Auth::Seed, "GET", &path, None);
    proxy.remove_toxic("slow");
    assert_eq!(
        response.status, 200,
        "a slow read still works: {}",
        response.body
    );
    let after = service.metrics();

    let line = request_line(&service, &trace_id);
    let ms = line["duration_ms"].as_f64().unwrap_or_default();
    assert!(
        ms >= 300.0,
        "the request took over 300 ms, the log says {ms}: {line}"
    );
    let sum = histogram(&after, "sum", "GET", route) - histogram(&before, "sum", "GET", route);
    assert!(
        sum >= 0.3,
        "{DURATION}_sum grew by {sum} s; the request took over 0.3 s"
    );
    let (old, new) = (
        buckets(&before, "GET", route),
        buckets(&after, "GET", route),
    );
    for (bound, value) in &new {
        let earlier = old
            .iter()
            .find(|(b, _)| b == bound)
            .map_or(0.0, |(_, v)| *v);
        let expected = if *bound < 0.3 { 0.0 } else { 1.0 };
        if *bound < 0.3 || bound.is_infinite() {
            assert_eq!(
                value - earlier,
                expected,
                "bucket le={bound} after one request of over 0.3 s"
            );
        }
    }

    // Now Postgres is far too slow: a 503, still traced, logged and
    // counted.
    let before = service.metrics();
    proxy.add_toxic("stuck", "latency", json!({ "latency": 6000 }));
    let (response, trace_id) = traced(&service, Auth::Seed, "GET", &path, None);
    proxy.remove_toxic("stuck");
    assert_eq!(
        response.status, 503,
        "a database over the timeout: {}",
        response.body
    );
    assert_eq!(trace_header(&response, "the 503"), trace_id);
    let line = request_line(&service, &trace_id);
    assert_eq!(line["status"], 503, "{line}");
    let after = service.metrics();
    assert_eq!(
        requests(&after, "GET", route, "503") - requests(&before, "GET", route, "503"),
        1.0,
        "the 503 is counted"
    );
}

// --- Events -------------------------------------------------------------

#[test]
fn events_carry_the_trace_id_of_the_request_that_made_them() {
    let database = TestDatabase::create();
    let sink = EventSink::start();
    let service = Service::start_on_with_env(&database, &[(EVENT_SINK_URL, &sink.url())]);

    let (created, create_trace) = traced(
        &service,
        Auth::Seed,
        "POST",
        "/tickets",
        Some(r#"{"title":"followed"}"#),
    );
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let id = created.json()["id"].as_u64().expect("a ticket id");
    let path = format!("/tickets/{id}");
    let (updated, update_trace) = traced(
        &service,
        Auth::Seed,
        "PATCH",
        &path,
        Some(r#"{"priority":"high"}"#),
    );
    assert_eq!(updated.status, 200, "PATCH: {}", updated.body);
    let (batch, batch_trace) = traced(
        &service,
        Auth::Seed,
        "POST",
        "/tickets/batch",
        Some(r#"{"items":[{"title":"b1"},{"title":"b2"}]}"#),
    );
    assert_eq!(batch.status, 201, "POST /tickets/batch: {}", batch.body);
    let (deleted, delete_trace) = traced(&service, Auth::Seed, "DELETE", &path, None);
    assert_eq!(deleted.status, 204, "DELETE: {}", deleted.body);

    let deliveries = sink.wait_for("the ticket.deleted event", |all| {
        all.iter()
            .any(|d| d.accepted() && d.event()["type"] == "ticket.deleted")
    });
    // At least once: only the first copy of each event id counts.
    let mut events: Vec<Value> = Vec::new();
    for event in deliveries
        .iter()
        .filter(|d| d.accepted())
        .map(|d| d.event())
    {
        if !events.iter().any(|seen| seen["id"] == event["id"]) {
            events.push(event);
        }
    }
    let trace_of = |kind: &str, ticket: u64| -> Vec<Value> {
        events
            .iter()
            .filter(|e| e["type"] == kind && e["ticket_id"] == ticket)
            .map(|e| e["trace_id"].clone())
            .collect()
    };
    assert_eq!(
        trace_of("ticket.created", id),
        [json!(create_trace)],
        "{events:#?}"
    );
    assert_eq!(
        trace_of("ticket.updated", id),
        [json!(update_trace)],
        "{events:#?}"
    );
    assert_eq!(
        trace_of("ticket.deleted", id),
        [json!(delete_trace)],
        "{events:#?}"
    );
    for item in batch.json()["items"].as_array().expect("batch items") {
        let ticket = item["id"].as_u64().expect("a ticket id");
        assert_eq!(
            trace_of("ticket.created", ticket),
            [json!(batch_trace)],
            "every event of a batch has the batch's trace id: {events:#?}"
        );
    }
}
