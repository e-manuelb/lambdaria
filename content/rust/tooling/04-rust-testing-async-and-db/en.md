+++
title = "Testing async code and databases"
npc = "Master Leontina Cobaia"
hello = [
  "Welcome to the Test Basin. Here every hull floats in still water before it meets the sea, nothing is trusted until it has been tried, and a trial that depends on the weather proves nothing.",
  "Today you learn to write async tests, to call a router with no port, to swap the clock and the keys for fakes, to give each test its own database, and to stop waiting for time the test does not need.",
]
after = "Good trials. Each test ran alone, stood on its own water, and never waited on the weather."

[techniques.tokio-test-attribute]
name = "`#[tokio::test]` for async tests"
desc = "An async test carries `#[tokio::test]`, which builds a runtime and runs the body on it. A plain `#[test]` cannot be `async`. Work the test spawns must be awaited before the test ends."

[techniques.oneshot-the-router]
name = "Call the router with `oneshot`"
desc = "A handler test sends a `Request` straight into the `Router` with `oneshot` and reads the status and the body, with no port and no server. Each test builds its own router and state."

[techniques.fake-behind-a-trait]
name = "Fake the edges behind a trait"
desc = "What changes between runs, like the clock or a key, is read through a trait. Production passes the real one and the test passes a fake it controls, so no test waits for time or reads the machine."

[techniques.fresh-database-per-test]
name = "A fresh database per test"
desc = "Each test works on a database no other test touches: `#[sqlx::test]` makes one per test, and a transaction that is never committed gives the same isolation on a shared one. Tests never share rows."

[techniques.wait-for-the-event]
name = "Wait for the event, not for the clock"
desc = "A test waits for what it needs (a channel message, a join) with a `timeout` as a safety net, never a `sleep` that hopes the work is done. Time moves by hand: a fake clock, or Tokio's `pause` and `advance`."
+++

# `#[tokio::test]`

- The test harness runs plain functions, and a plain `#[test]` cannot be `async`.
- `#[tokio::test]` builds a runtime for the test and runs the body on it.
- The default runtime has one thread, and `flavor = "multi_thread"` asks for more.

## ideia.md

```md
# `#[tokio::test]`
- The harness calls each test as an ordinary function and knows nothing about futures. An `async fn` marked `#[test]` does not build: calling it only creates a future that nobody polls.
- `#[tokio::test]` rewrites the function. It builds a runtime, runs the body to the end with `block_on`, and returns. A panic or a failed `assert_eq!` fails the test as usual. It needs the `macros` and `rt` features, which `full` includes.
- Each test gets a new runtime, so no task from one test reaches another. When the body ends, the runtime is dropped and every task still running is cancelled. A test that spawns work must wait for it, with the `JoinHandle` or a channel.
- The default runtime has a single thread. `flavor = "multi_thread"` with `worker_threads` asks for a pool, and a test needs it only when the code under test needs real parallelism.
- See it in Lambdaria: the tests in `crates/server/tests/` are `async` and start with `#[tokio::test]`.
- See Rust Book ch. 11 and 17.
```

## async_test.rs

```rust
use tokio::sync::oneshot;

async fn oil_for(lantern: u32) -> u32 {
    tokio::task::yield_now().await;
    lantern * 100
}

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn oil_for_lantern_three() {
        assert_eq!(oil_for(3).await, 300);
    }

    #[tokio::test]
    async fn spawned_task_answers() {
        let (tx, rx) = oneshot::channel();
        tokio::spawn(async move {
            tx.send(oil_for(2).await).unwrap();
        });
        assert_eq!(rx.await.unwrap(), 200);
    }
}
```

```output
running 2 tests
test tests::oil_for_lantern_three ... ok
test tests::spawned_task_answers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
4 = "`yield_now` gives the runtime a turn, so this `async fn` really suspends once."
16 = "`#[tokio::test]` builds a runtime and runs this body on it."
18 = "`.await` works because the body is `async`."
23 = "A `oneshot` channel carries one value from the task to the test."
27 = "The test waits for the answer before it ends. Without this line, the runtime could go away with the task unfinished."
```

## runtime_flavors.rs

```rust
fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use tokio::runtime::{Handle, RuntimeFlavor};

    #[tokio::test]
    async fn default_runs_on_one_thread() {
        assert_eq!(Handle::current().runtime_flavor(), RuntimeFlavor::CurrentThread);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn multi_thread_only_on_request() {
        assert_eq!(Handle::current().runtime_flavor(), RuntimeFlavor::MultiThread);
    }

    #[tokio::test]
    async fn spawn_runs_on_the_test_runtime() {
        let handle = tokio::spawn(async { 7 });
        assert_eq!(handle.await.unwrap(), 7);
    }
}
```

```output
running 3 tests
test tests::default_runs_on_one_thread ... ok
test tests::multi_thread_only_on_request ... ok
test tests::spawn_runs_on_the_test_runtime ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
9 = "No argument: a runtime with a single thread."
14 = "The arguments ask for a pool of 2 worker threads."
21 = "`spawn` puts the task on this test's own runtime."
22 = "The test collects the task's result before it ends."
```

# Testing Axum handlers with `oneshot`

- A `Router` is a service, so a test can call it in process, with no port.
- `oneshot` sends one `Request` and gives back the `Response` to read.
- Each test builds its own router and state, so tests share nothing.

## ideia.md

```md
# Testing Axum handlers with `oneshot`
- A handler test needs no socket. The `Router` is a Tower service, and `ServiceExt::oneshot` (from the `util` feature of `tower`) sends it one `Request` and returns the `Response` as a future.
- The request comes from `Request::builder()`: a method, a `uri`, headers and a `Body`. For JSON it must carry `content-type`, or the `Json` extractor refuses it.
- The test reads `response.status()` and collects the body with `to_bytes`. Check the status first: it is the contract.
- `oneshot` takes the router by value. To send several requests, `clone` it: clones share the state kept behind an `Arc`, which is how one test follows a change across two calls.
- Build the router and its state inside each test, with a function like `app()`. A router shared across tests makes them depend on the order they run.
- Test the refusals: 404 for an unregistered path, 422 for a body that does not fit the type.
- See it in Lambdaria: `health.rs`, in `crates/server/tests/it/`, sends `GET /health` through the router with `oneshot`.
- See Rust Book ch. 11.
```

## handler_tests.rs

```rust
use axum::Json;
use axum::Router;
use axum::http::StatusCode;
use axum::routing::{get, post};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct NewLantern {
    name: String,
    oil_ml: u32,
}

#[derive(Serialize)]
struct Lit {
    name: String,
    lit: bool,
}

async fn health() -> &'static str {
    "ok"
}

async fn light(Json(new): Json<NewLantern>) -> (StatusCode, Json<Lit>) {
    let lit = new.oil_ml > 0;
    (StatusCode::CREATED, Json(Lit { name: new.name, lit }))
}

fn app() -> Router {
    Router::new().route("/health", get(health)).route("/lanterns", post(light))
}

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::{Request, header};
    use tower::ServiceExt;

    async fn call(request: Request<Body>) -> (StatusCode, String) {
        let response = app().oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, String::from_utf8(bytes.to_vec()).unwrap())
    }

    #[tokio::test]
    async fn health_says_ok() {
        let request = Request::builder().uri("/health").body(Body::empty()).unwrap();
        assert_eq!(call(request).await, (StatusCode::OK, "ok".to_string()));
    }

    #[tokio::test]
    async fn light_a_lantern() {
        let request = Request::builder()
            .method("POST")
            .uri("/lanterns")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"name":"reef","oil_ml":250}"#))
            .unwrap();
        let (status, body) = call(request).await;
        assert_eq!(status, StatusCode::CREATED);
        assert_eq!(body, r#"{"name":"reef","lit":true}"#);
    }

    #[tokio::test]
    async fn unknown_path_is_404() {
        let request = Request::builder().uri("/sea").body(Body::empty()).unwrap();
        assert_eq!(call(request).await.0, StatusCode::NOT_FOUND);
    }
}
```

```output
running 3 tests
test tests::health_says_ok ... ok
test tests::light_a_lantern ... ok
test tests::unknown_path_is_404 ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
28 = "The router comes from a plain function, so every test can make its own."
43 = "The helper sends one request and gives back the status and the body text."
44 = "`oneshot` calls the router in process. `app()` is new on every call."
61 = "Without the `content-type` header, `Json` would refuse the body."
72 = "A path nobody registered answers 404, and the test says so."
```

## state_per_test.rs

```rust
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use serde::Deserialize;

#[derive(Clone, Default)]
struct Harbor {
    lit: Arc<Mutex<Vec<String>>>,
}

#[derive(Deserialize)]
struct NewLantern {
    name: String,
}

async fn light(State(harbor): State<Harbor>, Json(new): Json<NewLantern>) -> StatusCode {
    harbor.lit.lock().unwrap().push(new.name);
    StatusCode::CREATED
}

fn app(harbor: Harbor) -> Router {
    Router::new().route("/lanterns", post(light)).with_state(harbor)
}

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, header};
    use tower::ServiceExt;

    fn post_json(body: &'static str) -> Request<Body> {
        Request::builder()
            .method("POST")
            .uri("/lanterns")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .unwrap()
    }

    #[tokio::test]
    async fn two_calls_share_the_harbor() {
        let harbor = Harbor::default();
        let router = app(harbor.clone());
        router.clone().oneshot(post_json(r#"{"name":"reef"}"#)).await.unwrap();
        router.oneshot(post_json(r#"{"name":"old mill"}"#)).await.unwrap();
        assert_eq!(*harbor.lit.lock().unwrap(), vec!["reef", "old mill"]);
    }

    #[tokio::test]
    async fn a_new_harbor_starts_empty() {
        let harbor = Harbor::default();
        assert!(harbor.lit.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn missing_field_is_422() {
        let response = app(Harbor::default()).oneshot(post_json(r#"{}"#)).await.unwrap();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
```

```output
running 3 tests
test tests::a_new_harbor_starts_empty ... ok
test tests::missing_field_is_422 ... ok
test tests::two_calls_share_the_harbor ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
10 = "The state is a list behind `Arc` and `Mutex`. Clones share it."
25 = "`with_state` hands the harbor to every handler of the router."
51 = "`app` takes the state, so the test keeps its own handle to it."
52 = "`clone` gives a second call to the same router: both reach the same list."
54 = "The test reads the shared list right after the calls."
59 = "A test that builds a new `Harbor` starts from nothing."
65 = "A body without `name` is refused with 422 before the handler runs."
```

# Fakes through traits: a clock and a key source

- What changes between runs, like the time or a secret key, is hard to test.
- Read it through a trait: the real one in production, a fake in the test.
- A fake clock moves when the test says, so nothing waits for real time.

## ideia.md

```md
# Fakes through traits: a clock and a key source
- A function that calls `SystemTime::now()` answers differently every second, and a test of "valid for one hour" would take an hour. The fix is code that does not read the system directly.
- Define a trait for what the code needs, like `Clock` with `now`. The function takes `&impl Clock`: the program passes the real clock, and the test passes a fake it holds in its hand.
- A fake clock is a number the test moves with `advance`. It uses `AtomicU64`, so a shared reference can move it and no lock is needed.
- A key source is the same idea: a `KeySource` trait, the real reader (an environment variable, the database) and a fake with a few fixed keys. The test can also try the missing key.
- A `sleep` in a test is a sign that the code could not be faked. Waiting for real time makes the test slow and not exact.
- See it in Lambdaria: `crates/server/src/clock.rs` holds a clock the tests keep still and move by hand, and the `KeySource` trait is in `crates/server/src/receipt.rs`.
- See Rust Book ch. 10.2.
```

## fake_clock.rs

```rust
use std::time::{SystemTime, UNIX_EPOCH};

trait Clock {
    fn now(&self) -> u64;
}

struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs()
    }
}

struct Pass {
    issued_at: u64,
    valid_for: u64,
}

fn is_valid(pass: &Pass, clock: &impl Clock) -> bool {
    clock.now() < pass.issued_at + pass.valid_for
}

fn main() {
    let pass = Pass { issued_at: SystemClock.now(), valid_for: 3600 };
    println!("valid now: {}", is_valid(&pass, &SystemClock));
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    struct FakeClock(AtomicU64);

    impl FakeClock {
        fn at(second: u64) -> Self {
            FakeClock(AtomicU64::new(second))
        }

        fn advance(&self, seconds: u64) {
            self.0.fetch_add(seconds, Ordering::SeqCst);
        }
    }

    impl Clock for FakeClock {
        fn now(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn valid_until_the_last_second() {
        let clock = FakeClock::at(1_000);
        let pass = Pass { issued_at: 1_000, valid_for: 60 };
        clock.advance(59);
        assert!(is_valid(&pass, &clock));
    }

    #[test]
    fn expires_after_an_hour_without_waiting() {
        let clock = FakeClock::at(1_000);
        let pass = Pass { issued_at: 1_000, valid_for: 3_600 };
        clock.advance(3_600);
        assert!(!is_valid(&pass, &clock));
    }
}
```

```output
running 2 tests
test tests::expires_after_an_hour_without_waiting ... ok
test tests::valid_until_the_last_second ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "The trait names only what the code needs: the time now."
11 = "The real clock reads the system. Only `main` uses it."
20 = "The function receives the clock, so the caller chooses which one."
35 = "The fake is a number the test holds."
42 = "`advance` moves the fake forward. `&self` is enough, thanks to the atomic."
57 = "59 seconds pass in no time."
65 = "An hour passes, and the test does not wait."
```

## fake_key_source.rs

```rust
use std::collections::HashMap;

trait KeySource {
    fn key(&self, id: &str) -> Option<String>;
}

struct EnvKeys;

impl KeySource for EnvKeys {
    fn key(&self, id: &str) -> Option<String> {
        std::env::var(format!("HARBOR_KEY_{id}")).ok()
    }
}

#[derive(Debug, PartialEq)]
enum SignError {
    UnknownKey(String),
}

fn sign(keys: &impl KeySource, id: &str, message: &str) -> Result<String, SignError> {
    let key = keys.key(id).ok_or_else(|| SignError::UnknownKey(id.to_string()))?;
    Ok(format!("{id}:{}", key.len() * message.len()))
}

fn main() {
    match sign(&EnvKeys, "north", "open the gate") {
        Ok(tag) => println!("signed: {tag}"),
        Err(error) => println!("not signed: {error:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeKeys(HashMap<&'static str, &'static str>);

    impl KeySource for FakeKeys {
        fn key(&self, id: &str) -> Option<String> {
            self.0.get(id).map(|key| key.to_string())
        }
    }

    #[test]
    fn signs_with_a_known_key() {
        let keys = FakeKeys(HashMap::from([("north", "abcd")]));
        assert_eq!(sign(&keys, "north", "hi"), Ok("north:8".to_string()));
    }

    #[test]
    fn unknown_key_is_an_error() {
        let keys = FakeKeys(HashMap::new());
        assert_eq!(sign(&keys, "south", "hi"), Err(SignError::UnknownKey("south".to_string())));
    }
}
```

```output
running 2 tests
test tests::signs_with_a_known_key ... ok
test tests::unknown_key_is_an_error ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "The trait has one method: the key for an id, or nothing."
11 = "The real source reads an environment variable of the machine."
20 = "`sign` takes any source, so a test passes its own."
36 = "The fake holds a few fixed keys."
52 = "An empty fake tests the missing key, which no real machine gives on demand."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# A fresh database per test with `#[sqlx::test]`

- Tests that share a database share rows.
- `#[sqlx::test]` gives each test its own new database and passes it a `PgPool`.
- A transaction that is never committed isolates too.

## ideia.md

```md
# A fresh database per test with `#[sqlx::test]`
- Two tests that write to the same table see each other's rows. The result depends on which ran first.
- `#[sqlx::test]` fixes it at the root. For each test it creates an empty database on the server of `DATABASE_URL` and hands the test a `PgPool` connected to that database. Nobody else touches it.
- The macro needs the sqlx `macros` feature and a `DATABASE_URL` whose user may create databases. With the `migrate` feature it applies the `migrations/` folder to each new database; `migrations = false` turns that off, as in the second example.
- The first example does it by hand: each test calls `pool.begin()`, creates what it needs and never calls `commit`. At the end, `Drop` undoes everything, even the `CREATE TABLE`.
- The manual way fails for code that opens its own connection or commits. A database per test has no such hole.
- See it in Lambdaria: `review.rs`, in `crates/server/tests/it/`, marks its tests with `#[sqlx::test]`.
- See Rust Book ch. 11.
```

## rollback_isolation.rs

```rust
use sqlx::postgres::PgPoolOptions;
use sqlx::{Postgres, Transaction};

async fn begin_test() -> Transaction<'static, Postgres> {
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL is set");
    let pool = PgPoolOptions::new().max_connections(1).connect(&url).await.unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL)")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx
}

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn count(tx: &mut Transaction<'static, Postgres>) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM lanterns")
            .fetch_one(&mut **tx)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn first_inserts_one_row() {
        let mut tx = begin_test().await;
        sqlx::query("INSERT INTO lanterns VALUES (1, 'reef')").execute(&mut *tx).await.unwrap();
        assert_eq!(count(&mut tx).await, 1);
    }

    #[tokio::test]
    async fn second_still_sees_an_empty_table() {
        let mut tx = begin_test().await;
        assert_eq!(count(&mut tx).await, 0);
    }
}
```

```output
running 2 tests
test tests::first_inserts_one_row ... ok
test tests::second_still_sees_an_empty_table ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
7 = "`begin` opens the transaction. Nothing below is ever committed."
8 = "The `CREATE TABLE` runs inside the transaction, so no other test sees this table."
12 = "The helper returns the open transaction. When the test ends, `Drop` undoes it all."
40 = "This transaction starts with an empty table: nothing another test did reaches here, because none of them is committed."
```

## sqlx_test_attr.rs

```rust
use sqlx::PgPool;

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn schema(pool: &PgPool) {
        sqlx::query("CREATE TABLE lanterns (id BIGINT PRIMARY KEY, name TEXT NOT NULL)")
            .execute(pool)
            .await
            .unwrap();
    }

    #[sqlx::test(migrations = false)]
    async fn first_commits_its_row(pool: PgPool) {
        schema(&pool).await;
        sqlx::query("INSERT INTO lanterns VALUES (1, 'reef')").execute(&pool).await.unwrap();
        let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lanterns")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(rows, 1);
    }

    #[sqlx::test(migrations = false)]
    async fn second_has_its_own_database(pool: PgPool) {
        schema(&pool).await;
        let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM lanterns")
            .fetch_one(&pool)
            .await
            .unwrap();
        assert_eq!(rows, 0);
    }
}
```

```output
running 2 tests
test tests::first_commits_its_row ... ok
test tests::second_has_its_own_database ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
18 = "The attribute makes a new empty database and gives it to the test as `pool`."
29 = "Same table name, another database: no clash."
36 = "The row of the first test is not here."
```

## incidente-teste-instavel.log

{{quiz:c4-incident-1}}

# Going deeper: controlling time and flaky tests

- A flaky test passes and fails with the same code.
- The usual causes: real time, shared state, the order of tasks, and the machine.
- Tokio's `pause` and `advance` move only Tokio's own timers.

## ideia.md

```md
# Going deeper: controlling time and flaky tests
- A flaky test passes on one run and fails on the next, with the same code. It is almost always one of four causes: the test waits for real time; two tests share state (a database, a file, a global); the test assumes an order between tasks that nothing guarantees; or it depends on the machine (load, clock, ports).
- A `sleep` followed by "it should be done by now" is the commonest. A slow machine breaks it, a fast one wastes the time. Wait for the event: a `JoinHandle`, or a channel. Wrap the wait in a `timeout` large enough never to fire on a good run, so a hang becomes a failure and not a stuck job.
- To test code that depends on Tokio timers, Tokio has a paused clock: `#[tokio::test(start_paused = true)]` or `tokio::time::pause()`. While it is paused, `tokio::time::advance` moves time forward at once, and a `sleep` of an hour ends in no real time. It needs the `test-util` feature, which `full` leaves out, so it goes in the dev-dependencies: `tokio = { version = "1", features = ["test-util"] }`. The pin used by these examples has no `test-util`, so they show the same idea by hand.
- The paused clock moves only the timers of Tokio. `SystemTime::now()` and the `now()` of the database stay on real time. When the code reads those, use a clock trait, as in chapter 3.
- A fake you drive by hand, like the channel of ticks in the second example, needs no feature: the test is the clock.
- See it in Lambdaria: `start_paused` in `crates/server/tests/it/ws.rs`, and `test-util` in `crates/server/Cargo.toml`.
- See Rust Book ch. 17.
```

## wait_for_event.rs

```rust
use std::time::Duration;

use tokio::sync::oneshot;
use tokio::time::timeout;

async fn ring_bell(done: oneshot::Sender<u32>) {
    tokio::task::yield_now().await;
    let _ = done.send(3);
}

fn main() {
    println!("run the tests with cargo test");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn waits_for_the_event_not_for_the_clock() {
        let (done, rung) = oneshot::channel();
        tokio::spawn(ring_bell(done));
        let strokes = timeout(Duration::from_secs(5), rung).await.unwrap().unwrap();
        assert_eq!(strokes, 3);
    }

    #[tokio::test]
    async fn a_silent_bell_fails_the_test_fast() {
        let (done, rung) = oneshot::channel::<u32>();
        drop(done);
        let answer = timeout(Duration::from_secs(5), rung).await.unwrap();
        assert!(answer.is_err());
    }
}
```

```output
running 2 tests
test tests::a_silent_bell_fails_the_test_fast ... ok
test tests::waits_for_the_event_not_for_the_clock ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
22 = "The worker runs apart from the test, which must not guess when it ends."
23 = "The test waits for the message. `timeout` turns a hang into a failure after 5 seconds, and never fires on a good run."
30 = "A worker that dies without answering closes the channel."
31 = "The wait ends at once with an error, not after 5 seconds."
```

## ticks_by_hand.rs

```rust
use tokio::sync::mpsc;

async fn run_bell(mut ticks: mpsc::Receiver<()>) -> Vec<u32> {
    let mut seen = 0;
    let mut strokes = Vec::new();
    while ticks.recv().await.is_some() {
        seen += 1;
        if seen % 2 == 0 {
            strokes.push(seen);
        }
    }
    strokes
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(1);
    let bell = tokio::spawn(run_bell(rx));
    let mut tide = tokio::time::interval(std::time::Duration::from_millis(10));
    for _ in 0..4 {
        tide.tick().await;
        tx.send(()).await.unwrap();
    }
    drop(tx);
    println!("strokes: {:?}", bell.await.unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn rings_on_every_second_tick() {
        let (tx, rx) = mpsc::channel(8);
        let bell = tokio::spawn(run_bell(rx));
        for _ in 0..5 {
            tx.send(()).await.unwrap();
        }
        drop(tx);
        assert_eq!(bell.await.unwrap(), vec![2, 4]);
    }

    #[tokio::test]
    async fn no_ticks_no_strokes() {
        let (tx, rx) = mpsc::channel(8);
        let bell = tokio::spawn(run_bell(rx));
        drop(tx);
        assert!(bell.await.unwrap().is_empty());
    }
}
```

```output
running 2 tests
test tests::no_ticks_no_strokes ... ok
test tests::rings_on_every_second_tick ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

```notes
3 = "The worker only reacts to ticks. It does not know where they come from."
19 = "In `main`, a real timer makes the ticks."
37 = "In the test, the test is the tide: one send is one tick."
40 = "Five ticks, two strokes, and no waiting at all."
```
