+++
title = "Routes with Axum"
npc = "Master Tobias Rota"
hello = [
  "Welcome to the Crossroads. Every cart that arrives asks the way, and the signalman reads the request, checks the load and sends each one down the right road without leaving his post.",
  "Today you learn to tie paths to handlers, to let extractors read the request, to share one state among all the roads, and to answer every failure with the status it deserves.",
]
after = "Well signposted. Every road led to the right handler, every error came back with its own status, and no request was left without an answer."

[techniques.extract-before-the-handler]
name = "Let extractors read the request"
desc = "Ask for what the handler needs in its arguments: `Path`, `Query`, `State` and, last, `Json`. Axum extracts in order, and a bad request is refused before the handler runs."

[techniques.share-state-behind-arc]
name = "Share state behind an `Arc`"
desc = "`State` hands the handler a copy of the state on every request. For all requests to see the same changes, keep the data in an `Arc`, with atomics or a `Mutex` when it changes."

[techniques.answer-errors-with-a-status]
name = "Every error answers with a status"
desc = "Make the handler return `Result` and give the error an `IntoResponse` with the right status (400, 404, 500). An error answered with 200 hides the failure from the caller."
+++

# `Router` and handlers

- A `Router` ties a path and an HTTP method to a handler.
- A handler is an `async fn`, and what it returns becomes the response.
- An unknown path gives 404 and a wrong method gives 405, with no code of yours.

## ideia.md

```md
# `Router` and handlers
- `Router::new().route("/greeting", get(greeting))` registers the path `/greeting` for the GET method. A handler is a plain `async fn`, and what it returns becomes the response: a `&'static str` is already a 200 response with text.
- A segment in braces, like `{number}`, captures part of the path. In axum 0.8 the old `:number` syntax no longer works.
- The `Router` opens no port: it is a tower service. To test it, `ServiceExt::oneshot` hands it a `Request` and returns the `Response`, all in process, as the first example does. Cloning a `Router` is cheap, so each call can have its own.
- What really serves hands the router to a listener with `axum::serve`, but that is networking, not routing.
- If no route matches the path, the router answers 404 by itself. If the path matches and the method does not, it answers 405 and lists the accepted methods in the `allow` header, as the second example shows. `fallback` replaces the 404 handler.
- See it in Lambdaria: `router()` in `crates/server/src/content/routes.rs` registers `/content/outline`, `/content/master/{master_id}` and `/content/techniques`, each with a `get(...)`.
- See Rust Book ch. 21 (the web server project, as an idea).
```

## first_route.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::Path;
use axum::http::Request;
use axum::routing::get;
use axum::Router;
use tower::ServiceExt;

async fn greeting() -> &'static str {
    "good morning, port"
}

async fn dock(Path(number): Path<u32>) -> String {
    format!("dock {number}")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/greeting", get(greeting))
        .route("/docks/{number}", get(dock));
    for path in ["/greeting", "/docks/5"] {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{path} -> {status} {}", String::from_utf8_lossy(&body));
    }
}
```

```output
/greeting -> 200 OK good morning, port
/docks/5 -> 200 OK dock 5
```

```notes
8 = "A handler is a plain `async fn`. The text it returns becomes a 200 response."
19 = "`route` ties a path and a method to the handler."
20 = "`{number}` captures one path segment. The handler reads it with `Path`."
23 = "`oneshot` calls the router in process, with no port. The `clone` gives each call its own router."
```

## missing_route.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::http::{Method, Request, header};
use axum::routing::get;
use tower::ServiceExt;

async fn greeting() -> &'static str {
    "good morning, port"
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/greeting", get(greeting));
    let cases = [("GET", "/sea"), ("POST", "/greeting"), ("GET", "/greeting")];
    for (method, path) in cases {
        let request = Request::builder()
            .method(Method::from_bytes(method.as_bytes()).unwrap())
            .uri(path)
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let allowed = response.headers().get(header::ALLOW).map(|v| v.to_str().unwrap().to_string());
        println!("{method} {path} -> {} allow={:?}", response.status(), allowed);
    }
}
```

```output
GET /sea -> 404 Not Found allow=None
POST /greeting -> 405 Method Not Allowed allow=Some("GET,HEAD")
GET /greeting -> 200 OK allow=None
```

```notes
13 = "Only `/greeting` with GET is registered."
17 = "Each case's method comes from the text in the list."
22 = "The 405 carries an `allow` header. The 404 carries none."
```

## incidente-app.log

{{quiz:c1-incident-1}}

# Extractors: `Path`, `Query` and `Json`

- Extractors are handler arguments that axum builds from the request.
- `Path` reads the path, `Query` reads the query string and `Json` reads the body.
- A request that does not fit is refused by a rejection, before the handler runs.

## ideia.md

```md
# Extractors: `Path`, `Query` and `Json`
- A handler argument whose type implements `FromRequestParts` or `FromRequest` is an extractor. Axum builds them before it calls the function, so the handler only runs with the data already read.
- `Path<u32>` converts the captured segment to the requested type. `Query<Filter>` converts the query string to a struct that derives `Deserialize`, and an `Option` field may be missing.
- `Json<NewCargo>` reads the whole body and converts it to the type. Because it consumes the body, it must be the last argument. The others only look at the path and the headers.
- Extractors run in the order of the arguments, and the first one that fails ends the request: the handler is not even called.
- Each failure is a rejection that already is a response. A path that does not convert gives 400, a cut-off JSON gives 400, a JSON without the type's fields gives 422 and a `content-type` that is not JSON gives 415. The third example shows all four.
- To handle the rejection yourself, ask for `Result<Json<T>, JsonRejection>` instead of the plain type.
- See it in Lambdaria: the handlers in `crates/server/src/content/routes.rs` ask for `State`, `Path` and `Query`. `Query<LangQuery>` answers 400 by itself when the query does not convert.
```

## path_and_query.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Query};
use axum::http::Request;
use axum::routing::get;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct Filter {
    minimum: Option<u32>,
    quay: Option<String>,
}

async fn list_sacks(Path(warehouse): Path<u32>, Query(filtro): Query<Filter>) -> String {
    format!("warehouse {warehouse}, minimum {:?}, quay {:?}", filtro.minimum, filtro.quay)
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/warehouses/{warehouse}/sacks", get(list_sacks));
    for path in ["/warehouses/3/sacks?minimum=20&quay=north", "/warehouses/3/sacks"] {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{}", String::from_utf8_lossy(&body));
    }
}
```

```output
warehouse 3, minimum Some(20), quay Some("north")
warehouse 3, minimum None, quay None
```

```notes
10 = "A struct that derives `Deserialize` describes the query string. `Option` fields may be missing."
15 = "`Path` and `Query` are extractors: axum builds them before it calls the handler."
22 = "With the query, both fields arrive filled in."
```

## json_body.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Path, Json};
use axum::http::{Request, header};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct NewCargo {
    product: String,
    kilos: u32,
}

async fn register(Path(dock): Path<u32>, Json(cargo): Json<NewCargo>) -> String {
    format!("dock {dock}: {} with {} kg", cargo.product, cargo.kilos)
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/docks/{dock}/cargoes", post(register));
    let request = Request::builder()
        .method("POST")
        .uri("/docks/2/cargoes")
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"product":"salt","kilos":40}"#))
        .unwrap();
    let response = app.oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    println!("{}", String::from_utf8_lossy(&body));
}
```

```output
dock 2: salt with 40 kg
```

```notes
15 = "`Json` is the last argument, because it reads the whole body."
25 = "`Json` only accepts a body whose `content-type` is JSON."
```

## rejections.rs

```rust
use axum::body::{Body, to_bytes};
use axum::extract::{Json, Path};
use axum::http::{Request, header};
use axum::routing::post;
use axum::Router;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize)]
struct NewCargo {
    product: String,
    kilos: u32,
}

async fn register(Path(dock): Path<u32>, Json(cargo): Json<NewCargo>) -> String {
    format!("dock {dock}: {} with {} kg", cargo.product, cargo.kilos)
}

async fn send(app: &Router, path: &str, kind: &str, body: &str) {
    let request = Request::builder()
        .method("POST")
        .uri(path)
        .header(header::CONTENT_TYPE, kind)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let text = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    println!("{status}: {}", String::from_utf8_lossy(&text));
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/docks/{dock}/cargoes", post(register));
    let json = "application/json";
    send(&app, "/docks/x/cargoes", json, r#"{"product":"salt","kilos":40}"#).await;
    send(&app, "/docks/2/cargoes", json, r#"{"product":"salt"}"#).await;
    send(&app, "/docks/2/cargoes", json, r#"{"product":"salt""#).await;
    send(&app, "/docks/2/cargoes", "text/plain", r#"{"product":"salt","kilos":40}"#).await;
}
```

```output
400 Bad Request: Invalid URL: Cannot parse `x` to a `u32`
422 Unprocessable Entity: Failed to deserialize the JSON body into the target type: missing field `kilos` at line 1 column 18
400 Bad Request: Failed to parse the request body as JSON: EOF while parsing an object at line 1 column 17
415 Unsupported Media Type: Expected request with `Content-Type: application/json`
```

```notes
36 = "The segment `x` is not a `u32`: `Path` refuses with 400."
37 = "Valid JSON, but the field `kilos` is missing: 422."
38 = "JSON cut in the middle: 400."
39 = "Another `content-type`: 415."
```

## incidente-balsas.log

{{quiz:c2-incident-1}}

# `State` with `Arc`

- `State` hands the handler the state the router keeps.
- Axum clones the state for every request, so the type must be `Clone`.
- For all requests to see the same changes, the data sits behind an `Arc`.

## ideia.md

```md
# `State` with `Arc`
- `Router::with_state(state)` keeps a value, and the `State<T>` extractor hands the handler a clone of it on every request. That is why `T` must be `Clone`.
- If `T` is a plain struct with the data inside, each request gets a copy, and what the handler changes dies with it. The second example shows a counter that never leaves zero.
- Cloning an `Arc` only adds 1 to the reference count: all the copies point to the same value. That is why shared state is usually `State<Arc<Warehouse>>`, or a `Clone` struct whose fields are `Arc`.
- Inside the `Arc` nothing changes without synchronization. Use an atomic type like `AtomicU32`, or a `Mutex` when the data is compound. A `std::sync::Mutex` guard must not cross an `.await`.
- The router keeps one copy of the `Arc`, and you can keep another to look at the state from outside, as the first example does at the end.
- See it in Lambdaria: `AppState` in `crates/server/src/lib.rs` is `Clone` and keeps the rooms, the settings and the limits in `Arc`. Cloning the state per request only copies pointers.
- See Rust Book ch. 17.
```

## shared_state.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::Request;
use axum::routing::post;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use tower::ServiceExt;

struct Warehouse {
    sacks: AtomicU32,
}

async fn store(State(warehouse): State<Arc<Warehouse>>) -> String {
    let total = warehouse.sacks.fetch_add(10, Ordering::SeqCst) + 10;
    format!("stored: {total}")
}

async fn count(State(warehouse): State<Arc<Warehouse>>) -> String {
    format!("in the warehouse: {}", warehouse.sacks.load(Ordering::SeqCst))
}

async fn call(app: &Router, method: &str, path: &str) -> String {
    let request = Request::builder().method(method).uri(path).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&body).into_owned()
}

#[tokio::main]
async fn main() {
    let state = Arc::new(Warehouse { sacks: AtomicU32::new(0) });
    let app = Router::new()
        .route("/sacks", post(store).get(count))
        .with_state(state.clone());
    println!("{}", call(&app, "POST", "/sacks").await);
    println!("{}", call(&app, "POST", "/sacks").await);
    println!("{}", call(&app, "GET", "/sacks").await);
    println!("directly in the state: {}", state.sacks.load(Ordering::SeqCst));
}
```

```output
stored: 10
stored: 20
in the warehouse: 20
directly in the state: 20
```

```notes
10 = "Requests touch the same atomic counter, so it sits inside the `Arc`."
14 = "`State<Arc<Warehouse>>` hands over a clone of the `Arc`, which points to the same `Warehouse`."
35 = "The router keeps one copy of the `Arc`. `main` keeps the other."
39 = "`main` sees what the handlers did, because there is only one piece of data."
```

## lost_copy.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::State;
use axum::http::Request;
use axum::routing::post;
use tower::ServiceExt;

#[derive(Clone)]
struct Warehouse {
    sacks: u32,
}

async fn store(State(mut warehouse): State<Warehouse>) -> String {
    warehouse.sacks += 10;
    format!("stored: {}", warehouse.sacks)
}

async fn count(State(warehouse): State<Warehouse>) -> String {
    format!("in the warehouse: {}", warehouse.sacks)
}

async fn call(app: &Router, method: &str, path: &str) -> String {
    let request = Request::builder().method(method).uri(path).body(Body::empty()).unwrap();
    let response = app.clone().oneshot(request).await.unwrap();
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&body).into_owned()
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/sacks", post(store).get(count))
        .with_state(Warehouse { sacks: 0 });
    println!("{}", call(&app, "POST", "/sacks").await);
    println!("{}", call(&app, "POST", "/sacks").await);
    println!("{}", call(&app, "GET", "/sacks").await);
}
```

```output
stored: 10
stored: 10
in the warehouse: 0
```

```notes
8 = "Without an `Arc`, the whole state is copied for every request."
13 = "The handler changes its own copy, which is gone when the request ends."
31 = "The router's counter stays at zero."
```

# `IntoResponse`, status and errors

- A handler can return any type that implements `IntoResponse`.
- A `(StatusCode, body)` tuple picks the status, and without it the status is 200.
- An error becomes a response when the error type implements `IntoResponse`.

## ideia.md

```md
# `IntoResponse`, status and errors
- `IntoResponse` is the trait that converts a value into a `Response`. `&str`, `String`, `Json<T>`, `StatusCode` and tuples already implement it, so a handler can return a text, a JSON or a status.
- By default the status is 200. To pick another, return a tuple with a `StatusCode` in front: `(StatusCode::CREATED, Json(..))`. Headers go in as an array of pairs, as the first example does with `LOCATION`.
- A handler that returns `Result<T, E>` works when `T` and `E` are `IntoResponse`: the `Ok` and the `Err` both become responses. That way `?` works inside the handler, if the error of the `?` converts to `E` through `From`, or if you use `map_err`.
- For the error, make a domain enum and implement `IntoResponse` on it, mapping each variant to a status: bad input is 400, a missing item is 404, an internal failure is 500 (`StatusCode::INTERNAL_SERVER_ERROR`). The second example does this.
- Clients, proxies and monitors decide by the code, so a failure answered with 200 looks like success to all of them.
- See it in Lambdaria: `serve` in `crates/server/src/content/routes.rs` returns `StatusCode::NOT_FOUND.into_response()` when it finds no content, and 503 when there is no catalog.
- See Rust Book ch. 21 (the web server project, as an idea).
```

## status_and_body.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::Json;
use serde_json::{Value, json};
use tower::ServiceExt;

async fn create() -> impl IntoResponse {
    (StatusCode::CREATED, [(header::LOCATION, "/boats/9")], Json(json!({ "id": 9 })))
}

async fn remove() -> StatusCode {
    StatusCode::NO_CONTENT
}

async fn read() -> Json<Value> {
    Json(json!({ "boat": "Aurora", "draft": 4 }))
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/boats", post(create))
        .route("/boats/9", get(read).delete(remove));
    for (method, path) in [("POST", "/boats"), ("GET", "/boats/9"), ("DELETE", "/boats/9")] {
        let request = Request::builder().method(method).uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let content_type = response.headers().get(header::CONTENT_TYPE).map(|v| v.to_str().unwrap().to_string());
        println!("{method} {path} -> {} content-type={:?}", response.status(), content_type);
    }
}
```

```output
POST /boats -> 201 Created content-type=Some("application/json")
GET /boats/9 -> 200 OK content-type=Some("application/json")
DELETE /boats/9 -> 204 No Content content-type=None
```

```notes
10 = "A tuple picks the status, and the array of pairs sets a header."
15 = "A bare `StatusCode` is already a response, with no body."
19 = "`Json` sets the `content-type` for you, and the status is 200."
```

## error_becomes_response.rs

```rust
use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Path;
use axum::http::{Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Json;
use serde_json::json;
use tower::ServiceExt;

enum ApiError {
    Invalid(String),
    NotFound(u32),
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, text) = match self {
            ApiError::Invalid(value) => (StatusCode::BAD_REQUEST, format!("invalid code: {value}")),
            ApiError::NotFound(code) => (StatusCode::NOT_FOUND, format!("no batch {code}")),
        };
        (status, Json(json!({ "error": text }))).into_response()
    }
}

async fn batch(Path(text): Path<String>) -> Result<String, ApiError> {
    let code: u32 = text.parse().map_err(|_| ApiError::Invalid(text.clone()))?;
    if code > 100 {
        return Err(ApiError::NotFound(code));
    }
    Ok(format!("batch {code} checks out"))
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/batches/{code}", get(batch));
    for path in ["/batches/42", "/batches/4x", "/batches/500"] {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        println!("{status} {}", String::from_utf8_lossy(&body));
    }
}
```

```output
200 OK batch 42 checks out
400 Bad Request {"error":"invalid code: 4x"}
404 Not Found {"error":"no batch 500"}
```

```notes
11 = "Each variant of the error is a case of the domain."
16 = "The error becomes a response: each variant picks its own status."
26 = "`Ok` and `Err` are `IntoResponse`, so the handler may return `Result`."
27 = "`map_err` swaps the `parse` error for the `ApiError`, so `?` works."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: tower layers, deadline and body limit

- A layer wraps the router and acts before and after the handler.
- `DefaultBodyLimit` limits the body extractors read, and going over gives 413.
- A layer with a `timeout` puts a deadline on the response and returns 504 if it passes.

## ideia.md

```md
# Extra: tower layers, deadline and body limit
- Axum is built on tower: a `Router` is a service, and a layer wraps one service in another. `Router::layer` applies the layer to every route registered up to that point.
- `DefaultBodyLimit::max(n)` limits the body extractors accept to `n` bytes (axum's default is 2 MB). Over the limit, the extractor refuses with 413 and the handler does not run.
- `middleware::from_fn` turns an `async fn(Request, Next)` into a layer. Calling `next.run(request)` runs the rest of the stack, so the code before the call acts on the way in and the code after it acts on the way out.
- A deadline is just that: wrap `next.run` in `tokio::time::timeout` and return `StatusCode::GATEWAY_TIMEOUT` if time runs out. When it passes, the handler's future is dropped, and its wait is cancelled where it stood.
- Order matters: each `.layer` wraps everything that came before, so the last layer added is the first to see the request, as the third example shows.
- Ready-made layers live in the `tower-http` crate (`TimeoutLayer`, `RequestBodyLimitLayer`, `TraceLayer`, `CorsLayer`), which the examples do not have. Here we write by hand what they do.
- See it in Lambdaria: `crates/server/src/lib.rs` applies `middleware::from_fn_with_state` to the content and account routes, and `cors`, in `crates/server/src/content/routes.rs`, is a layer of this kind.
- See Rust Book ch. 17.
```

## body_limit.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Json};
use axum::http::{Request, header};
use axum::routing::post;
use serde_json::Value;
use tower::ServiceExt;

async fn receive(Json(cargo): Json<Value>) -> String {
    format!("received: {cargo}")
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/cargoes", post(receive))
        .layer(DefaultBodyLimit::max(24));
    for body in [r#"{"a":1}"#, r#"{"product":"sea salt","kilos":4000}"#] {
        let request = Request::builder()
            .method("POST")
            .uri("/cargoes")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        println!("{} bytes -> {}", body.len(), response.status());
    }
}
```

```output
7 bytes -> 200 OK
35 bytes -> 413 Payload Too Large
```

```notes
9 = "`Json` is what reads the body, so it is what refuses a large one."
17 = "A limit of 24 bytes, small for the example, covers every route registered above this layer."
18 = "The second body is over 24 bytes."
```

## layer_deadline.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use std::time::Duration;
use tower::ServiceExt;

async fn fast() -> &'static str {
    "ready"
}

async fn slow() -> &'static str {
    tokio::time::sleep(Duration::from_millis(300)).await;
    "ready"
}

async fn deadline(request: Request, next: Next) -> Response {
    match tokio::time::timeout(Duration::from_millis(50), next.run(request)).await {
        Ok(response) => response,
        Err(_) => StatusCode::GATEWAY_TIMEOUT.into_response(),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/fast", get(fast))
        .route("/slow", get(slow))
        .layer(middleware::from_fn(deadline));
    for path in ["/fast", "/slow"] {
        let request = Request::builder().uri(path).body(Body::empty()).unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        println!("{path} -> {}", response.status());
    }
}
```

```output
/fast -> 200 OK
/slow -> 504 Gateway Timeout
```

```notes
20 = "An `async fn(Request, Next)` becomes a layer with `from_fn`."
21 = "`next.run` runs the rest of the stack, here with a 50 ms deadline."
23 = "The deadline passed: the handler is dropped and the layer answers 504."
32 = "The layer wraps both routes above it."
```

## layer_order.rs

```rust
use axum::Router;
use axum::body::Body;
use axum::extract::Request;
use axum::middleware::{self, Next};
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt;

async fn first(request: Request, next: Next) -> Response {
    println!("first: entering");
    let response = next.run(request).await;
    println!("first: leaving");
    response
}

async fn second(request: Request, next: Next) -> Response {
    println!("second: entering");
    let response = next.run(request).await;
    println!("second: leaving");
    response
}

async fn dock() -> &'static str {
    println!("handler: running");
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/dock", get(dock))
        .layer(middleware::from_fn(first))
        .layer(middleware::from_fn(second));
    let request = Request::builder().uri("/dock").body(Body::empty()).unwrap();
    let response = app.oneshot(request).await.unwrap();
    println!("status: {}", response.status());
}
```

```output
second: entering
first: entering
handler: running
first: leaving
second: leaving
status: 200 OK
```

```notes
9 = "What comes before `next.run` runs on the way in. What comes after runs on the way out."
32 = "This layer was added first, so it sits inside."
33 = "This one wraps everything before it, so it sees the request first."
```

## incidente-panico.log

{{quiz:c5-incident-1}}
