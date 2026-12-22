+++
title = "WebSocket and state"
npc = "Master Ulisses Soquete"
hello = [
  "Welcome to the Telegraph Station. Every client has a wire of its own, open all day long, and one client's message travels to everyone in the room without any wire holding up the others.",
  "Today you learn how the wire is opened, how the room talks to each connection, what goes in the log and what never does, where to put limits, and how to close the station without cutting a message in half.",
]
after = "Clean line. Every outbox had a limit, no secret ended up in the log, and the station closed after the last wire finished talking."

[techniques.bound-every-outbox]
name = "Bound every outbox"
desc = "Give each member a bounded outbox and broadcast with `try_send`. Whoever does not empty their outbox leaves the room, and the room never waits for a slow client."

[techniques.log-fields-not-secrets]
name = "Log fields, not secrets"
desc = "Use spans and fields to give the log context, and never put a cookie, token or password in a field. A type that hides its `Debug` guards against a slip."

[techniques.cap-size-and-rate]
name = "Cap size and rate per connection"
desc = "Cut a message's read at the size limit before you buffer it whole, and limit the rate with a token bucket. Close a client that stays over the limit for too long."

[techniques.drain-then-stop]
name = "Drain, then stop"
desc = "Close the door, signal every connection through `watch`, wait for the tasks in a `JoinSet` with a grace deadline, and cancel what is left."
+++

# The WebSocket upgrade and the two halves of a socket

- A WebSocket starts as a `GET` with `Upgrade: websocket`, and a `101` reply switches the protocol.
- A socket is split into a read half and a write half.
- A task that owns the write half, fed by an `mpsc` outbox, keeps the order.

## ideia.md

```md
# The WebSocket upgrade and the two halves of a socket
- A WebSocket starts as an ordinary HTTP request: a `GET` with the header `Upgrade: websocket`. If the server agrees, it answers `101 Switching Protocols`, and the same TCP connection carries messages both ways, with no new requests.
- In Axum, the handler takes the `WebSocketUpgrade` extractor and returns `ws.on_upgrade(...)`. The closure runs after the handshake, with the `WebSocket` already open. It needs the `ws` feature, which the course runner does not turn on, so the first example shows only the HTTP half: the handler answers `426` or `101` depending on the header.
- Reading and writing the same value at once would take two `&mut`. The way out is to split: `split` returns a read half and a write half. The second example uses `tokio::io::split` on a `duplex` pair. Axum's `WebSocket` is a `Stream` and a `Sink`, and the `split` of the `futures` crate divides it the same way.
- The usual design: a loop reads from the read half. Whoever wants to send something to the client puts the message in an `mpsc` outbox. A writer task is the only owner of the write half and empties the outbox, so the order of messages is the outbox's order.
- When the client closes, the read loop ends, drops the sender, and the writer finishes on its own.
- See it in Lambdaria: `upgrade` in `crates/server/src/ws.rs` extracts the `WebSocketUpgrade` and hands the socket to `handle` inside `on_upgrade`. `handle` does not split the socket: it gives every write a deadline in `send_text`.
- See Rust Book ch. 17.
```

## handshake.rs

```rust
use axum::Router;
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::routing::get;
use tower::ServiceExt;

async fn line(headers: HeaderMap) -> (StatusCode, &'static str) {
    let wants_switch = headers
        .get(header::UPGRADE)
        .is_some_and(|value| value.as_bytes().eq_ignore_ascii_case(b"websocket"));
    if wants_switch {
        (StatusCode::SWITCHING_PROTOCOLS, "")
    } else {
        (StatusCode::UPGRADE_REQUIRED, "use websocket")
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/line", get(line));
    let plain = Request::get("/line").body(String::new()).unwrap();
    let upgrade = Request::get("/line")
        .header("upgrade", "websocket")
        .body(String::new())
        .unwrap();
    for request in [plain, upgrade] {
        let response = app.clone().oneshot(request).await.unwrap();
        println!("{}", response.status());
    }
}
```

```output
426 Upgrade Required
101 Switching Protocols
```

```notes
6 = "The handler reads only the request's headers."
9 = "Compares the value of `Upgrade` ignoring case."
11 = "`101` says the server agrees to switch protocols."
13 = "Without the header, `426` says the client must ask for an upgrade."
26 = "`oneshot` calls the router directly, with no port at all."
```

## two_halves.rs

```rust
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex, split};
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (client, server) = duplex(256);
    let (reading, mut writing) = split(server);
    let (outbox, mut queue) = mpsc::channel::<String>(8);

    let writer = tokio::spawn(async move {
        while let Some(line) = queue.recv().await {
            writing.write_all(line.as_bytes()).await.unwrap();
        }
    });
    let reader = tokio::spawn(async move {
        let mut lines = BufReader::new(reading).lines();
        while let Some(line) = lines.next_line().await.unwrap() {
            outbox.send(format!("got {line}\n")).await.unwrap();
        }
    });

    let (back, mut forth) = split(client);
    forth.write_all(b"walk north\nwalk east\n").await.unwrap();
    forth.shutdown().await.unwrap();
    reader.await.unwrap();
    writer.await.unwrap();

    let mut replies = BufReader::new(back).lines();
    while let Some(line) = replies.next_line().await.unwrap() {
        println!("{line}");
    }
}
```

```output
got walk north
got walk east
```

```notes
7 = "`split` separates the stream into a read half and a write half."
8 = "The outbox has room for eight lines."
10 = "The writer task is the only one that touches the write half."
18 = "The read loop answers each line by putting a text in the outbox."
24 = "Closing the client's write side lets the server's reader see the end."
25 = "When the reader ends, the outbox closes, and the writer finishes."
```

# One task per connection, and broadcasting to a room

- The room is a task that broadcasts by putting the message in each member's outbox. With `try_send`, a slow client does not hold up the others.
- `broadcast` delivers to all, and a slow listener gets `Lagged`.

## ideia.md

```md
# One task per connection, and broadcasting to a room
- Each connection runs in its own task, so a slow client only delays itself. The room is a task too: it keeps each member's outbox.
- To broadcast, the room puts the message in each member's outbox. With `send().await` on a full bounded outbox, the room waits for that member, and the others get nothing.
- The way out is `try_send`: with a full outbox, it returns `Full` at once, and the room removes the member, who is too slow. The first example has three members, and one never reads.
- `broadcast` is another way: one channel delivers each message to everyone and keeps only the last `capacity`. A listener that falls behind gets `Lagged(n)`, with how many it missed, and goes on with the newer ones, as in the second example. It suits notices that may be lost.
- See it in Lambdaria: `Room::broadcast` in `crates/server/src/room.rs` calls `try_send` on each member's `outbox` and, in `drop_members`, removes those with a full outbox.
- See Rust Book ch. 16 and 17.
```

## outbox_per_member.rs

```rust
use std::collections::BTreeMap;
use tokio::sync::mpsc::{self, error::TrySendError};

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut members = BTreeMap::new();
    let mut readers = Vec::new();
    let mut stalled = Vec::new();
    for (name, slow) in [("ana", false), ("caio", true), ("duda", false)] {
        let (outbox, mut queue) = mpsc::channel::<u32>(2);
        members.insert(name, outbox);
        if slow {
            stalled.push(queue);
            continue;
        }
        readers.push(tokio::spawn(async move {
            let mut seen = Vec::new();
            while let Some(notice) = queue.recv().await {
                seen.push(notice);
            }
            (name, seen)
        }));
    }

    for notice in 1..=4 {
        let mut full = Vec::new();
        for (name, outbox) in &members {
            if let Err(TrySendError::Full(_)) = outbox.try_send(notice) {
                full.push(*name);
            }
        }
        for name in full {
            members.remove(name);
            println!("notice {notice}: {name} dropped, outbox full");
        }
        tokio::task::yield_now().await;
    }

    drop(members);
    for reader in readers {
        let (name, seen) = reader.await.unwrap();
        println!("{name} saw {seen:?}");
    }
}
```

```output
notice 3: caio dropped, outbox full
ana saw [1, 2, 3, 4]
duda saw [1, 2, 3, 4]
```

```notes
10 = "Each member has an outbox with room for two notices."
13 = "This queue is never read: the client froze."
28 = "`try_send` does not wait: with a full outbox, it returns `Full`."
33 = "The room removes the slow member, and the broadcast goes on."
36 = "Yields, so the readers empty their outboxes."
```

## lagging_bell.rs

```rust
use tokio::sync::broadcast::{self, error::RecvError};

#[tokio::main]
async fn main() {
    let (bell, mut listener) = broadcast::channel(2);
    for ring in 1..=5 {
        bell.send(ring).unwrap();
    }
    drop(bell);
    loop {
        match listener.recv().await {
            Ok(ring) => println!("ring {ring}"),
            Err(RecvError::Lagged(missed)) => println!("missed {missed} rings"),
            Err(RecvError::Closed) => break,
        }
    }
}
```

```output
missed 3 rings
ring 4
ring 5
```

```notes
5 = "The channel keeps only the last two messages."
13 = "`Lagged` says how many messages the listener missed."
```

## incidente-sala.log

{{quiz:c2-incident-1}}

# `tracing`: spans, fields, levels, and no secrets in logs

- An event is a log line with a level and fields, and a span is a context that lasts for a stretch of code.
- `%` records a field with `Display`, and `?` with `Debug`.
- A cookie, token or password never goes in a field.

## ideia.md

```md
# `tracing`: spans, fields, levels, and no secrets in logs
- A `tracing` event is a log line: `info!`, `warn!` and `debug!` give the level, and `field = value` becomes data you can filter and search. A bare name, such as `pending`, uses the variable of the same name.
- A span is a context that covers a stretch of code, and every event emitted while it is open inherits its fields. The first example opens the `connection` span with `id` and `room`, and the three lines show them.
- The levels, from most serious to noisiest: `error`, `warn`, `info`, `debug`, `trace`. The subscriber picks the minimum: with `INFO`, the `debug!` line does not appear.
- The subscriber picks the format and the destination. The example uses `tracing_subscriber::fmt()` with no time and no color, so the output is the same on every run.
- A field takes `%` to use `Display` and `?` to use `Debug`. That is where a secret escapes: whatever `Debug` prints goes to files, dashboards and backups. A session cookie, token or password never goes in a field, not even at `debug`.
- For a sensitive value, use a type whose `Debug` writes `[hidden]`, as in the second example. The value stays usable, and the log does not show it.
- See it in Lambdaria: `init_logging` in `crates/server/src/main.rs` caps the WebSocket library's level at `info`, since it prints frame contents at `debug`.
- See Rust Book ch. 17.
```

## span_log.rs

```rust
use tracing::{Level, debug, info, info_span, warn};

fn main() {
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .init();

    let connection = info_span!("connection", id = 7, room = "plaza");
    let _inside = connection.enter();
    info!("joined");
    debug!("only shows at debug level");
    let pending = 3;
    warn!(pending, "queue nearly full");
    let reason = "limit";
    info!(%reason, left = true, "closed");
}
```

```output
 INFO connection{id=7 room="plaza"}: joined
 WARN connection{id=7 room="plaza"}: queue nearly full pending=3
 INFO connection{id=7 room="plaza"}: closed reason=limit left=true
```

```notes
5 = "Only `INFO` events or more serious ones come out."
11 = "The `connection` span carries `id` and `room`."
12 = "While `_inside` lives, the span is open."
14 = "Below the minimum level: this line does not come out."
16 = "A bare `pending` uses the variable of the same name as a field."
18 = "`%` records the field with `Display`."
```

## hidden_secret.rs

```rust
use std::fmt;

struct Secret(String);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[hidden]")
    }
}

struct Request {
    path: &'static str,
    cookie: Secret,
}

fn main() {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .without_time()
        .with_target(false)
        .init();

    let request = Request {
        path: "/ws",
        cookie: Secret(String::from("session=example-not-real")),
    };
    tracing::info!(path = request.path, cookie = ?request.cookie, "request received");
    println!("cookie length: {}", request.cookie.0.len());
}
```

```output
 INFO request received path="/ws" cookie=[hidden]
cookie length: 24
```

```notes
5 = "The `Debug` of this type never shows the content."
27 = "`?` uses `Debug`, so the log shows only `[hidden]`."
28 = "The value stays whole and usable in the code."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# Limits per connection: size and rate

- Every limit is per connection, so one client cannot spend the memory and time of the others.
- The size limit acts while the message is read, before it is buffered whole.
- A token bucket limits the rate, and a client that stays over the limit for too long is disconnected.

## ideia.md

```md
# Limits per connection: size and rate
- A client can send one enormous message or thousands per second. With no limits, one connection costs everyone memory and CPU. Each connection carries its own limits, and the server decides what to do when they are exceeded.
- The size limit applies before the message is buffered whole. The first example wraps the input in `take(LIMIT + 1)`: the reader never reads more than that, and one byte past the limit is enough to refuse. Reading everything and measuring afterwards has already spent the memory. In the WebSocket library, that is the job of `max_message_size`.
- For the rate, a token bucket: it holds up to `max` tokens, gains `per_tick` each tick, and each message spends one. With no token, the message is dropped. A full bucket allows a short burst and keeps the average pace in check. In the second example, the clock is a tick counter passed as an argument, so the output is always the same and a test does not have to wait.
- Dropping in silence is enough for a slip. A connection that stays over the limit for a long time is abuse, and the server closes it.
- Limits are a server rule: the client can be any program, so do not count on it to respect anything.
- See it in Lambdaria: `RateLimit` in `crates/server/src/limit.rs` is a token bucket whose `check` takes the instant as an argument and returns `Allow`, `Drop` or `Close`. `Flood` counts how long the connection has been over the limit.
- See Rust Book ch. 17.
```

## size_cap.rs

```rust
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

const LIMIT: usize = 8;

async fn read(input: &[u8]) -> Result<String, String> {
    let mut reader = BufReader::new(input.take(LIMIT as u64 + 1));
    let mut raw = Vec::new();
    reader.read_until(b'\n', &mut raw).await.unwrap();
    if raw.len() > LIMIT {
        return Err(format!("over {LIMIT} bytes"));
    }
    Ok(String::from_utf8_lossy(&raw).trim_end().to_string())
}

#[tokio::main]
async fn main() {
    for frame in [&b"hi\n"[..], &b"walk\n"[..], &b"very long and endless"[..]] {
        println!("{:?}", read(frame).await);
    }
}
```

```output
Ok("hi")
Ok("walk")
Err("over 8 bytes")
```

```notes
3 = "The limit: eight bytes per message."
6 = "`take` cuts the read off one byte past the limit."
9 = "Over the limit: refuses without reading the rest."
17 = "The third frame has no end, and the read stops at the limit."
```

## token_bucket.rs

```rust
struct Bucket {
    tokens: u32,
    max: u32,
    per_tick: u32,
    last: u32,
}

impl Bucket {
    fn new(max: u32, per_tick: u32) -> Bucket {
        Bucket { tokens: max, max, per_tick, last: 0 }
    }

    fn allow(&mut self, tick: u32) -> bool {
        let fresh = (tick - self.last) * self.per_tick;
        self.tokens = (self.tokens + fresh).min(self.max);
        self.last = tick;
        if self.tokens == 0 {
            return false;
        }
        self.tokens -= 1;
        true
    }
}

fn main() {
    let mut bucket = Bucket::new(2, 1);
    for tick in [0, 0, 0, 1, 1, 5] {
        let verdict = if bucket.allow(tick) { "allow" } else { "drop" };
        println!("tick {tick}: {verdict}");
    }
}
```

```output
tick 0: allow
tick 0: allow
tick 0: drop
tick 1: allow
tick 1: drop
tick 5: allow
```

```notes
13 = "`tick` is a number passed as an argument, not a clock."
15 = "Gains tokens for the time that passed, never above the maximum."
17 = "With no token, the message is dropped."
26 = "The bucket starts full, with two tokens."
```

# Extra: graceful shutdown that drains connections

- A graceful shutdown closes the door, lets the open connections finish, and only then exits.
- A `watch` signals each connection, and a `JoinSet` says when all are done.
- Waiting without a limit is risky, so a grace deadline cancels what is left.

## ideia.md

```md
# Extra: graceful shutdown that drains connections
- Shutting the server down with open connections cuts the messages in flight. A graceful shutdown first closes the door, accepting no new connections. Then it drains: it lets the open connections finish what they are sending, and only then exits.
- The stop signal comes from the system, with Ctrl-C or SIGTERM, and reaches each connection through a `watch`, as in the async master. Each connection puts `changed()` in a `select!` next to its work. On the signal, it finishes the message in flight, sends the close frame and returns.
- To know when all are done, keep the tasks in a `JoinSet` and call `join_next()` until it empties. The first example closes the door with three connections open and shows the end of each. The output is sorted, because the order they finish in is not fixed.
- Waiting without a limit is risky: a stuck connection, from a client that does not answer the close, would hold the shutdown forever. Give a grace deadline with `timeout`. If it runs out, `abort_all()` cancels what is left, as in the second example. Whoever is aborted loses the message in flight, so the deadline should be longer than a message normally takes and shorter than the orchestrator's limit, which sends `SIGKILL` after a while.
- The order matters: stop accepting, signal the connections, wait with a deadline, abort the rest, and exit.
- See it in Lambdaria: `main` in `crates/server/src/main.rs` calls `with_graceful_shutdown(shutdown_signal())` on `axum::serve`, and `shutdown_signal` completes on Ctrl-C or SIGTERM. That closes the door and waits for the requests in flight. Signaling each WebSocket connection, with this chapter's design, is the next step.
- See Rust Book ch. 17.
```

## drain_door.rs

```rust
use std::time::Duration;
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::sleep;

async fn connection(id: u32, mut close: watch::Receiver<bool>) -> String {
    // every lap is one message in flight
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(15)) => {}
            _ = close.changed() => break,
        }
    }
    sleep(Duration::from_millis(10 * u64::from(id))).await;
    format!("connection {id} finished sending")
}

#[tokio::main]
async fn main() {
    let (close_tx, close_rx) = watch::channel(false);
    let mut connections = JoinSet::new();
    for id in 1..=3 {
        connections.spawn(connection(id, close_rx.clone()));
    }
    sleep(Duration::from_millis(50)).await;
    println!("door closed");
    close_tx.send(true).unwrap();
    let mut finals = Vec::new();
    while let Some(done) = connections.join_next().await {
        finals.push(done.unwrap());
    }
    finals.sort();
    for done in finals {
        println!("{done}");
    }
}
```

```output
door closed
connection 1 finished sending
connection 2 finished sending
connection 3 finished sending
```

```notes
6 = "Each connection gets its own receiver of the signal."
11 = "The close signal wins the wait and takes the connection out of the loop."
14 = "Finishes the message in flight before returning. Each connection takes a different time."
21 = "The `JoinSet` keeps the tasks and says when all are done."
26 = "The door closes here: no new connection after this."
29 = "`join_next` returns each task as it finishes, until the set is empty."
```

## grace_deadline.rs

```rust
use std::future::pending;
use std::time::Duration;
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};

#[tokio::main]
async fn main() {
    let mut connections = JoinSet::new();
    connections.spawn(async {
        sleep(Duration::from_millis(20)).await;
        "quick"
    });
    connections.spawn(async {
        pending::<()>().await;
        "stuck"
    });

    let grace = Duration::from_millis(150);
    let finished = timeout(grace, async {
        while let Some(name) = connections.join_next().await {
            println!("{} left on its own", name.unwrap());
        }
    })
    .await;
    if finished.is_err() {
        println!("deadline hit, {} left", connections.len());
        connections.abort_all();
    }
    while connections.join_next().await.is_some() {}
    println!("door empty: {}", connections.is_empty());
}
```

```output
quick left on its own
deadline hit, 1 left
door empty: true
```

```notes
14 = "This connection never finishes on its own."
18 = "The grace deadline: 150 ms for everything to empty."
19 = "`timeout` gives `Err` if the drain goes past the deadline."
26 = "One stuck connection is left."
27 = "`abort_all` cancels what remained."
```

## incidente-cotacoes.log

{{quiz:c5-incident-1}}

## incidente-leilao.log

{{quiz:c5-incident-2}}
