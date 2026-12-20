//! Stage 4: users and bearer tokens, tickets that belong to their creator,
//! and limits on what a client may send, as `stages/openapi.yaml` and
//! `stages/4/README.md` describe.
//!
//! These tests need `DATABASE_URL` (see the README of stage 3).
//!
//! Book ch. 11.3 (integration tests): every test starts its own service.

use serde_json::{Value, json};
use stage_tests::{Auth, Response, Service, TestDatabase};

/// Signs a user up and returns their token.
fn sign_up(service: &Service, name: &str) -> String {
    let body = json!({ "name": name }).to_string();
    let response = service.request_as(Auth::None, "POST", "/users", &[], Some(&body));
    assert_eq!(
        response.status, 201,
        "POST /users {body}: {}",
        response.body
    );
    let user = response.json();
    // Exactly these keys: no password, hash or other secret leaks out.
    let mut keys: Vec<&str> = user
        .as_object()
        .unwrap_or_else(|| panic!("POST /users answers an object: {user}"))
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["id", "name", "token"],
        "POST /users answers only `id`, `name` and `token`: {user}"
    );
    assert_eq!(user["name"], name, "the answer names the user: {user}");
    assert!(
        user["id"].as_u64().is_some_and(|id| id > 0),
        "an id: {user}"
    );
    user["token"]
        .as_str()
        .filter(|token| !token.is_empty())
        .unwrap_or_else(|| panic!("the answer carries a token: {user}"))
        .to_string()
}

/// A request as the user with this token.
fn as_user(
    service: &Service,
    token: &str,
    method: &str,
    path: &str,
    body: Option<&Value>,
) -> Response {
    let body = body.map(Value::to_string);
    service.request_as(Auth::Bearer(token), method, path, &[], body.as_deref())
}

fn create_as(service: &Service, token: &str, title: &str) -> u64 {
    let response = as_user(
        service,
        token,
        "POST",
        "/tickets",
        Some(&json!({ "title": title })),
    );
    assert_eq!(response.status, 201, "POST /tickets: {}", response.body);
    response.json()["id"]
        .as_u64()
        .unwrap_or_else(|| panic!("the ticket id is a positive integer: {}", response.body))
}

fn list_titles(service: &Service, token: &str) -> Vec<String> {
    let response = as_user(service, token, "GET", "/tickets?limit=100", None);
    assert_eq!(response.status, 200, "GET /tickets: {}", response.body);
    response.json()["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no `items` list in {}", response.body))
        .iter()
        .map(|t| t["title"].as_str().unwrap_or_default().to_string())
        .collect()
}

fn error_code(response: &Response, status: u16) -> String {
    assert_eq!(response.status, status, "body: {}", response.body);
    let body = response.json();
    body["error"]["code"]
        .as_str()
        .unwrap_or_else(|| panic!("no error.code string in {body}"))
        .to_string()
}

/// Every ticket route, with a body where the route takes one.
fn ticket_routes(id: u64) -> Vec<(&'static str, String, Option<&'static str>)> {
    vec![
        ("GET", "/tickets".to_string(), None),
        ("POST", "/tickets".to_string(), Some(r#"{"title":"x"}"#)),
        (
            "POST",
            "/tickets/batch".to_string(),
            Some(r#"{"items":[{"title":"x"}]}"#),
        ),
        ("GET", format!("/tickets/{id}"), None),
        ("PATCH", format!("/tickets/{id}"), Some(r#"{"title":"y"}"#)),
        ("DELETE", format!("/tickets/{id}"), None),
    ]
}

// --- Authentication -----------------------------------------------------

#[test]
fn ticket_routes_without_a_token_are_401() {
    let service = Service::start();
    let ticket = service.post("/tickets", r#"{"title":"mine"}"#);
    assert_eq!(ticket.status, 201, "with the seed token: {}", ticket.body);
    let id = ticket.json()["id"].as_u64().unwrap_or(1);

    for (method, path, body) in ticket_routes(id) {
        let response = service.request_as(Auth::None, method, &path, &[], body);
        assert_eq!(
            error_code(&response, 401),
            "unauthorized",
            "{method} {path}"
        );
        let challenge = response.header("WWW-Authenticate").unwrap_or_default();
        assert!(
            challenge.starts_with("Bearer"),
            "{method} {path}: a 401 says `WWW-Authenticate: Bearer`, got {challenge:?}"
        );
    }
    // Nothing above changed the ticket.
    assert_eq!(
        service.get(&format!("/tickets/{id}")).json()["title"],
        "mine"
    );
}

#[test]
fn bad_credentials_are_401() {
    let service = Service::start();
    let unknown = format!("{}x", service.seed_token());
    let basic = format!("Basic {}", service.seed_token());
    let long = "t".repeat(5000);
    let bad = [
        Auth::Bearer(&unknown),
        Auth::Bearer("not-a-token"),
        Auth::Raw("Bearer"),
        Auth::Raw("Bearer "),
        Auth::Raw(&basic),
        Auth::Raw(service.seed_token()),
        Auth::Bearer(&long),
    ];

    for auth in bad {
        let response = service.request_as(auth, "GET", "/tickets", &[], None);
        assert_eq!(error_code(&response, 401), "unauthorized", "{auth:?}");
        let challenge = response.header("WWW-Authenticate").unwrap_or_default();
        assert!(
            challenge.starts_with("Bearer"),
            "{auth:?}: a 401 says `WWW-Authenticate: Bearer`, got {challenge:?}"
        );
    }
}

#[test]
fn health_needs_no_token() {
    let service = Service::start();
    let response = service.request_as(Auth::None, "GET", "/health", &[], None);
    assert_eq!(response.status, 200, "body: {}", response.body);
}

#[test]
fn a_new_user_gets_a_token_that_works() {
    let service = Service::start();
    let token = sign_up(&service, "ana");

    assert!(
        list_titles(&service, &token).is_empty(),
        "a new user has no tickets"
    );
    create_as(&service, &token, "first of ana");
    assert_eq!(list_titles(&service, &token), ["first of ana"]);
}

#[test]
fn each_user_gets_another_token() {
    let service = Service::start();
    let ana = sign_up(&service, "ana");
    let bruno = sign_up(&service, "bruno");
    assert_ne!(ana, bruno);
}

#[test]
fn a_taken_name_is_409() {
    let service = Service::start();
    sign_up(&service, "ana");
    let response = service.request_as(Auth::None, "POST", "/users", &[], Some(r#"{"name":"ana"}"#));
    assert_eq!(error_code(&response, 409), "name_taken");
}

#[test]
fn bad_user_names_are_422() {
    let service = Service::start();
    let long = "a".repeat(51);
    let bad = [
        json!({}),
        json!({ "name": "" }),
        json!({ "name": long }),
        json!({ "name": "has space" }),
        json!({ "name": "ana", "admin": true }),
        json!({ "name": 7 }),
    ];
    for body in bad {
        let response =
            service.request_as(Auth::None, "POST", "/users", &[], Some(&body.to_string()));
        assert_eq!(error_code(&response, 422), "validation_failed", "{body}");
    }
    // The longest name allowed is fine.
    sign_up(&service, &"a".repeat(50));
}

#[test]
fn tokens_are_not_stored_as_plain_text() {
    let database = TestDatabase::create();
    let service = Service::start_on(&database);
    let token = sign_up(&service, "ana");
    let mut client = database.connect();

    // Every text-like column of every table: none may hold the token (or
    // the seed token) as it is.
    let columns = client
        .query(
            "SELECT table_name::text, column_name::text FROM information_schema.columns \
             WHERE table_schema = 'public' \
             AND data_type IN ('text', 'character varying', 'character', 'bytea', 'json', 'jsonb')",
            &[],
        )
        .expect("read the columns of the database");
    for column in columns {
        let (table, name): (String, String) = (column.get(0), column.get(1));
        for secret in [token.as_str(), service.seed_token()] {
            let sql = format!(
                "SELECT count(*) FROM \"{table}\" \
                 WHERE position($1 IN \"{name}\"::text) > 0"
            );
            let found: i64 = client
                .query_one(&sql, &[&secret])
                .unwrap_or_else(|e| panic!("search {table}.{name}: {e}"))
                .get(0);
            assert_eq!(
                found, 0,
                "{table}.{name} holds a token as plain text; store a hash"
            );
        }
    }
}

// --- Authorization per ticket -------------------------------------------

#[test]
fn another_users_ticket_is_404_and_stays_untouched() {
    let service = Service::start();
    let ana = sign_up(&service, "ana");
    let bruno = sign_up(&service, "bruno");
    let id = create_as(&service, &ana, "ana's secret");
    let path = format!("/tickets/{id}");

    let read = as_user(&service, &bruno, "GET", &path, None);
    assert_eq!(error_code(&read, 404), "not_found", "GET as another user");
    let change = as_user(
        &service,
        &bruno,
        "PATCH",
        &path,
        Some(&json!({ "title": "mine" })),
    );
    assert_eq!(
        error_code(&change, 404),
        "not_found",
        "PATCH as another user"
    );
    let delete = as_user(&service, &bruno, "DELETE", &path, None);
    assert_eq!(
        error_code(&delete, 404),
        "not_found",
        "DELETE as another user"
    );

    let response = as_user(&service, &ana, "GET", &path, None);
    assert_eq!(
        response.status, 200,
        "the owner still reads it: {}",
        response.body
    );
    assert_eq!(response.json()["title"], "ana's secret");
}

#[test]
fn each_user_lists_only_their_own_tickets() {
    let service = Service::start();
    let ana = sign_up(&service, "ana");
    let bruno = sign_up(&service, "bruno");
    create_as(&service, &ana, "a1");
    create_as(&service, &bruno, "b1");
    create_as(&service, &ana, "a2");

    assert_eq!(list_titles(&service, &ana), ["a1", "a2"]);
    assert_eq!(list_titles(&service, &bruno), ["b1"]);
    assert!(list_titles(&service, service.seed_token()).is_empty());
}

#[test]
fn idempotency_keys_belong_to_their_user() {
    let service = Service::start();
    let ana = sign_up(&service, "ana");
    let bruno = sign_up(&service, "bruno");
    let post = |token: &str, title: &str| {
        let body = json!({ "title": title }).to_string();
        service.request_as(
            Auth::Bearer(token),
            "POST",
            "/tickets",
            &[("Idempotency-Key", "same-key")],
            Some(&body),
        )
    };

    let first = post(&ana, "from ana");
    let other = post(&bruno, "from bruno");
    let again = post(&ana, "from ana");

    assert_eq!(first.status, 201, "ana: {}", first.body);
    assert_eq!(
        other.status, 201,
        "the same key, another user: {}",
        other.body
    );
    assert_ne!(first.json()["id"], other.json()["id"]);
    assert_eq!(
        again.json(),
        first.json(),
        "ana's repeat replays her answer"
    );
    assert_eq!(list_titles(&service, &bruno), ["from bruno"]);
}

// --- Input limits -------------------------------------------------------

/// The most bytes a body may have: 64 KiB.
const MAX_BODY: usize = 65_536;

/// `prefix`, then `fill` repeated, then `suffix`: exactly `size` bytes.
fn padded(prefix: &str, fill: char, suffix: &str, size: usize) -> String {
    let count = size - prefix.len() - suffix.len();
    let body = format!("{prefix}{}{suffix}", fill.to_string().repeat(count));
    assert_eq!(body.len(), size);
    body
}

/// Every route that takes a body, with a body of exactly `size` bytes
/// (valid JSON, whatever the field rules say about it).
fn routes_with_a_body_of(
    id: u64,
    size: usize,
) -> Vec<(Auth<'static>, &'static str, String, String)> {
    let ticket = |size| padded(r#"{"title":"t","description":""#, 'd', r#""}"#, size);
    let batch = padded(
        r#"{"items":[{"title":"t","description":""#,
        'd',
        r#""}]}"#,
        size,
    );
    let user = padded(r#"{"name":""#, 'n', r#""}"#, size);
    vec![
        (Auth::Seed, "POST", "/tickets".to_string(), ticket(size)),
        (Auth::Seed, "PATCH", format!("/tickets/{id}"), ticket(size)),
        (Auth::Seed, "POST", "/tickets/batch".to_string(), batch),
        (Auth::None, "POST", "/users".to_string(), user),
    ]
}

#[test]
fn a_body_over_64_kib_is_413() {
    let service = Service::start();
    let created = service.post("/tickets", r#"{"title":"mine"}"#);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let id = created.json()["id"].as_u64().unwrap_or(1);

    // One byte over the limit, and well over it, on every route.
    for size in [MAX_BODY + 1, 70_000] {
        for (auth, method, path, body) in routes_with_a_body_of(id, size) {
            let response = service.request_as(auth, method, &path, &[], Some(&body));
            assert_eq!(
                error_code(&response, 413),
                "payload_too_large",
                "{method} {path} with {size} bytes"
            );
        }
    }

    // Nothing above was stored or changed.
    assert_eq!(list_titles(&service, service.seed_token()), ["mine"]);
}

#[test]
fn a_body_of_exactly_64_kib_is_not_413() {
    let service = Service::start();
    let created = service.post("/tickets", r#"{"title":"mine"}"#);
    assert_eq!(created.status, 201, "POST /tickets: {}", created.body);
    let id = created.json()["id"].as_u64().unwrap_or(1);

    // 65 536 bytes is still allowed: the body is read, and the field rules
    // answer (any status but 413).
    for (auth, method, path, body) in routes_with_a_body_of(id, MAX_BODY) {
        let response = service.request_as(auth, method, &path, &[], Some(&body));
        assert_ne!(
            response.status, 413,
            "{method} {path} with {MAX_BODY} bytes is within the limit: {}",
            response.body
        );
    }
}

#[test]
fn a_body_just_under_the_limit_is_read() {
    let service = Service::start();
    // About 60 000 bytes: under the limit, so the field rules answer (the
    // description is too long for a ticket).
    let body = json!({ "title": "t", "description": "d".repeat(60_000) }).to_string();
    let response = service.post("/tickets", &body);
    assert_eq!(error_code(&response, 422), "validation_failed");
}

#[test]
fn overlong_fields_are_422_with_a_valid_token() {
    let service = Service::start();
    let token = sign_up(&service, "ana");
    let id = create_as(&service, &token, "short");
    let long_title = json!({ "title": "t".repeat(201) });
    let long_description = json!({ "title": "t", "description": "d".repeat(5001) });

    for body in [&long_title, &long_description] {
        let response = as_user(&service, &token, "POST", "/tickets", Some(body));
        assert_eq!(
            error_code(&response, 422),
            "validation_failed",
            "POST {body}"
        );
    }
    let response = as_user(
        &service,
        &token,
        "PATCH",
        &format!("/tickets/{id}"),
        Some(&long_title),
    );
    assert_eq!(error_code(&response, 422), "validation_failed", "PATCH");
}

#[test]
fn text_that_looks_like_sql_is_stored_as_it_is() {
    let service = Service::start();
    let token = sign_up(&service, "ana");
    let title = "x'); DROP TABLE tickets; --";

    let id = create_as(&service, &token, title);

    let response = as_user(&service, &token, "GET", &format!("/tickets/{id}"), None);
    assert_eq!(response.json()["title"], title);
    assert_eq!(list_titles(&service, &token), [title]);
}
