+++
title = "Async in practice"
npc = "Master Tomás Quintela"
hello = [
  "Welcome to the Harbor Office. Every ship waits for its turn at the berth, no captain waits forever, and when the port closes, each one is told and lets go of its ropes cleanly.",
  "Today you learn how tasks share data, why a future must be Send, how to put a limit on a wait, and how to stop a whole fleet without losing work.",
]
after = "Well moored. The locks were short, every wait had a limit, and the port closed with no ship left half unloaded."

[techniques.pick-the-mutex-by-await]
name = "Pick the mutex by the `.await`"
desc = "Use a `std` mutex when the lock is short and nothing awaits while it is held. Use `tokio::sync::Mutex` only when the guard must live across an `.await`."

[techniques.keep-futures-send]
name = "Keep spawned futures `Send`"
desc = "A spawned task may change threads at an `.await`, so everything alive across it must be `Send`. End the scope of an `Rc` or a `std` guard before you await."

[techniques.bound-every-wait]
name = "Bound every wait"
desc = "Wrap a wait on a slow peer in `timeout` and treat `Err` as a normal outcome. To stop tasks, send a signal with `watch` or `broadcast` and await their handles."
+++

# Shared state between tasks: two mutexes

- Tasks share state with `Arc<Mutex<T>>`, as threads do.
- A `std::sync::Mutex` fits a short lock that is never held across an `.await`.
- A `tokio::sync::Mutex` can be held across an `.await`, and waiting for it does not block the thread.

## ideia.md

```md
# Shared state between tasks: two mutexes
- Spawned tasks may run on several threads, so shared data needs `Arc` and a lock, as with threads.
- The first example shares a counter among four tasks with `Arc<std::sync::Mutex<u32>>`. Each lock lasts one statement.
- A `std` mutex blocks the thread while it waits. That costs little when holders let go fast, and it is the cheapest choice.
- Trouble starts when a task keeps the lock over an `.await`: it is parked with the guard alive, and any task that calls `lock()` blocks its thread until the guard is gone.
- `tokio::sync::Mutex` fits that case. `lock().await` parks the task instead of the thread, and its guard may live across an `.await`, as in the second example.
- It is slower and has no poisoning, so use it only when the guard must cross an `.await`. Often you can shorten the locked part instead.
- See it in Lambdaria: `Rooms` in `crates/server/src/rooms.rs` keeps its plazas and seats in two `std` mutexes, and `ChatBuckets` in `crates/server/src/limit.rs` keeps its map in a third. All are locked inside plain functions, so no guard crosses an `.await`.
- See Rust Book ch. 16 and 17.
```

## shared_tally.rs

```rust
use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {
    let tally = Arc::new(Mutex::new(0u32));
    let mut tasks = Vec::new();
    for _ in 0..4 {
        let tally = Arc::clone(&tally);
        tasks.push(tokio::spawn(async move {
            for _ in 0..250 {
                *tally.lock().unwrap() += 1;
            }
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    println!("total: {}", tally.lock().unwrap());
}
```

```output
total: 1000
```

```notes
5 = "`Arc` shares the mutex among tasks, and `Mutex` lets one task change the number at a time."
11 = "The guard lives for this one statement, so no task keeps the lock for long."
18 = "Every task is done, and the total is exact."
```

## async_ledger.rs

```rust
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;
use tokio::time::sleep;

async fn post(ledger: Arc<Mutex<Vec<String>>>, entry: &'static str) {
    let mut book = ledger.lock().await;
    sleep(Duration::from_millis(20)).await;
    book.push(entry.to_string());
}

#[tokio::main]
async fn main() {
    let ledger = Arc::new(Mutex::new(Vec::new()));
    let a = tokio::spawn(post(Arc::clone(&ledger), "salt"));
    let b = tokio::spawn(post(Arc::clone(&ledger), "rum"));
    a.await.unwrap();
    b.await.unwrap();
    let mut book = ledger.lock().await;
    book.sort();
    println!("{book:?}");
}
```

```output
["rum", "salt"]
```

```notes
3 = "This is the mutex of Tokio, not the one of `std`."
7 = "`lock().await` parks the task while it waits. It does not block the thread."
8 = "The guard stays alive across this `.await`, which a `std` guard must not do."
20 = "The order of the two posts is not fixed, so the result is sorted before it is shown."
```

# `Send` futures and values across `.await`

- `tokio::spawn` needs a `Send` future, because a task may move between threads.
- A future is `Send` only if every value alive across an `.await` is `Send`.
- An `Rc` or a `std` guard is not `Send`, so end its scope before the `.await`.

## ideia.md

```md
# `Send` futures and values across `.await`
- On a multi-thread runtime a task may pause on one thread and resume on another. So `tokio::spawn` asks for `Future + Send + 'static`.
- The future of an `async` block holds every variable still alive at an `.await`. If one is not `Send`, the whole future is not.
- The first example gives a function with the bound of `spawn` an `async` block that keeps an `Rc` across an `.await`. The error names the value and the `.await`.
- Only values alive across an `.await` count. In the second example the `Rc` ends in an inner block, before the `.await`, and the future is `Send` again. A block ends a scope for sure. `Arc` is the `Send` version of `Rc`.
- `std::sync::MutexGuard` is not `Send` either, so a spawned task that holds a guard across an `.await` is rejected at compile time, which is the good case.
- A future that is not spawned, such as the branches of `join!`, faces no `Send` check. The code compiles, and a guard held across an `.await` can freeze the program: one future is parked with the lock, another blocks the thread in `lock()`, and nothing is left to run the first.
- The rule: lock, change, drop the guard, then await.
- See Rust Book ch. 16 and 17.
```

## rc_across_await.rs

```rust
use std::future::Future;
use std::rc::Rc;
use std::time::Duration;

// Same bound as `tokio::spawn`.
fn spawn_like<F: Future + Send + 'static>(_job: F) {}

fn main() {
    spawn_like(async {
        let note = Rc::new(String::from("low tide"));
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("{note}");
    });
}
```

```output
error: future cannot be sent between threads safely
  --> rc_across_await.rs:9:5
   |
 9 | /     spawn_like(async {
10 | |         let note = Rc::new(String::from("low tide"));
11 | |         tokio::time::sleep(Duration::from_millis(10)).await;
12 | |         println!("{note}");
13 | |     });
   | |______^ future created by async block is not `Send`
   |
   = help: within `{async block@rc_across_await.rs:9:16: 9:21}`, the trait `Send` is not implemented for `Rc<String>`
note: future is not `Send` as this value is used across an await
  --> rc_across_await.rs:11:55
   |
10 |         let note = Rc::new(String::from("low tide"));
   |             ---- has type `Rc<String>` which is not `Send`
11 |         tokio::time::sleep(Duration::from_millis(10)).await;
   |                                                       ^^^^^ await occurs here, with `note` maybe used later
note: required by a bound in `spawn_like`
  --> rc_across_await.rs:6:27
   |
 6 | fn spawn_like<F: Future + Send + 'static>(_job: F) {}
   |                           ^^^^ required by this bound in `spawn_like`

error: could not compile `rc_across_await` (bin "rc_across_await") due to 1 previous error
```

```notes
6 = "A function with the same bound as `tokio::spawn`: the future must be `Send`."
10 = "`Rc` is not `Send`, and it is still alive at the `.await` below."
```

## short_scope.rs

```rust
use std::rc::Rc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let task = tokio::spawn(async {
        let size = {
            let note = Rc::new(String::from("low tide"));
            note.len()
        };
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("note had {size} bytes");
    });
    task.await.unwrap();
}
```

```output
note had 8 bytes
```

```notes
7 = "The `Rc` lives only inside this inner block."
10 = "The block ends here, so the `Rc` is gone."
11 = "No value that is not `Send` crosses this `.await`, so `spawn` accepts the future."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Timeouts and cancellation

- `timeout(limit, future)` returns `Err(Elapsed)` if the future is not done in time.
- Cancelling a future means dropping it: it stops at its last `.await`.
- Every call to a slow peer needs a limit, or waiting tasks pile up.

## ideia.md

```md
# Timeouts and cancellation
- `tokio::time::timeout` wraps a future. It returns `Ok(value)` if the future finishes in time and `Err(Elapsed)` if not. The first example shows both.
- When time runs out, the inner future is dropped. Its body goes no further than its last `.await`, and its local values are dropped, so their `Drop` runs. In the second example the line after the wait never prints, while the mark does.
- So code after an `.await` may never run. Work that must happen anyway belongs in a `Drop`.
- A call to a network service or any peer may hang. With no limit a task waits as long as the peer does, and the waiting tasks pile up, each holding memory.
- Choose the limit from what the caller can wait, and handle `Err` as a normal outcome: answer with an error. Do not `unwrap` it.
- Dropping a `JoinHandle` only detaches its task; to stop it, call `abort()`.
- See Rust Book ch. 17.
```

## give_up_late.rs

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

async fn tide_table() -> &'static str {
    sleep(Duration::from_millis(300)).await;
    "high at noon"
}

#[tokio::main]
async fn main() {
    match timeout(Duration::from_millis(50), tide_table()).await {
        Ok(text) => println!("got: {text}"),
        Err(elapsed) => println!("gave up: {elapsed}"),
    }
    let patient = timeout(Duration::from_millis(600), tide_table()).await;
    println!("{patient:?}");
}
```

```output
gave up: deadline has elapsed
Ok("high at noon")
```

```notes
11 = "`timeout` wraps the future. After 50 ms it gives up and returns `Err`."
13 = "The `Err` holds an `Elapsed` value."
15 = "A longer limit lets the future finish, and `Ok` carries its answer."
```

## drop_cancels.rs

```rust
use std::time::Duration;
use tokio::time::{sleep, timeout};

struct Mark(&'static str);

impl Drop for Mark {
    fn drop(&mut self) {
        println!("{} dropped", self.0);
    }
}

async fn copy_chart() {
    let _mark = Mark("chart copy");
    println!("copy started");
    sleep(Duration::from_millis(300)).await;
    println!("copy finished");
}

#[tokio::main]
async fn main() {
    let result = timeout(Duration::from_millis(50), copy_chart()).await;
    println!("timed out: {}", result.is_err());
}
```

```output
copy started
chart copy dropped
timed out: true
```

```notes
15 = "The copy is cancelled while it waits here."
16 = "This line never runs. The future was dropped at the `.await` above."
```

## incidente-cotacao.log

{{quiz:c3-incident-1}}

# Graceful shutdown with `watch` and `broadcast`

- A shutdown is a signal that each task listens for beside its normal work.
- `watch` keeps the latest value, and `broadcast` delivers every message to every receiver.
- Tasks that get the signal finish what they started and return, and `main` awaits their handles.

## ideia.md

```md
# Graceful shutdown with `watch` and `broadcast`
- Killing the program stops tasks half way. A graceful shutdown tells the tasks to finish, and then waits for them.
- The pattern: make a channel, give each task a receiver, and put the receiver in a `select!` beside the work. When the signal comes, the task leaves its loop, tidies up and returns.
- `watch` holds one value, always the latest. `changed().await` completes when the sender writes. In the first example the flag goes from `false` to `true`, and each task has its own receiver from `clone`. `borrow()` reads the latest value.
- `broadcast` sends each message to all receivers, and the message type must be `Clone`. A receiver made after a message was sent does not see it, so subscribe before. `send` returns how many receivers it reached. Use it when the signal carries data, such as a reason.
- Then `main` must wait: await every `JoinHandle`, or the process may exit before the tasks tidy up.
- A task also ends when its channel closes: once every sender is dropped, `recv` says so, as in the channels master.
- See it in Lambdaria: when a plaza empties, `Rooms` in `crates/server/src/rooms.rs` spawns a task that sleeps for the time to live and then calls `drop_if_still_empty`. Dropping the inbox sender of a room is what ends its task.
- See Rust Book ch. 17.
```

## watch_close.rs

```rust
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::sleep;

async fn worker(name: &'static str, mut stop: watch::Receiver<bool>) -> &'static str {
    loop {
        tokio::select! {
            _ = sleep(Duration::from_millis(20)) => {}
            _ = stop.changed() => return name,
        }
    }
}

#[tokio::main]
async fn main() {
    let (stop_tx, stop_rx) = watch::channel(false);
    let mut tasks = Vec::new();
    for name in ["docks", "market", "lighthouse"] {
        tasks.push(tokio::spawn(worker(name, stop_rx.clone())));
    }
    sleep(Duration::from_millis(100)).await;
    println!("closing time");
    stop_tx.send(true).unwrap();
    for task in tasks {
        println!("{} stopped", task.await.unwrap());
    }
}
```

```output
closing time
docks stopped
market stopped
lighthouse stopped
```

```notes
5 = "Each worker gets its own `watch::Receiver`."
9 = "`changed()` completes when the sender writes a value, and the worker returns."
19 = "`clone` gives every task a receiver of the same channel."
23 = "One send reaches all three workers."
```

## bell_all.rs

```rust
use tokio::sync::broadcast;

async fn keeper(id: u32, mut bell: broadcast::Receiver<&'static str>) -> String {
    let reason = bell.recv().await.unwrap();
    format!("keeper {id} heard: {reason}")
}

#[tokio::main]
async fn main() {
    let (bell, _) = broadcast::channel(4);
    let mut tasks = Vec::new();
    for id in 1..=3 {
        tasks.push(tokio::spawn(keeper(id, bell.subscribe())));
    }
    let heard = bell.send("storm coming").unwrap();
    println!("rang for {heard} keepers");
    for task in tasks {
        println!("{}", task.await.unwrap());
    }
}
```

```output
rang for 3 keepers
keeper 1 heard: storm coming
keeper 2 heard: storm coming
keeper 3 heard: storm coming
```

```notes
13 = "`subscribe` runs before the signal, so each keeper will see it."
15 = "`send` returns how many receivers the message reached."
```

# Extra: streams

- A stream is an async sequence: you await the next item until none is left.
- The `Stream` trait lives in crates this course does not use, and `recv().await` has the same shape.
- `interval` gives a steady beat that does not drift.

## ideia.md

```md
# Extra: streams
- An iterator gives the next item at once. A stream gives a future for the next item: you await it and get `Some(item)`, or `None` when the stream ends.
- The `Stream` trait and its helpers, such as `map` and `filter`, come from the `futures` and `tokio-stream` crates. The runner of this course has neither, so the examples use what Tokio gives by itself.
- A channel receiver is the commonest source. `while let Some(x) = rx.recv().await` reads items until every sender is dropped, as the first example does.
- A bounded channel gives backpressure for free: when the reader is slow, the producer waits in `send`.
- `tokio::time::interval` is a timer that fires on a steady beat. `tick().await` completes once per period, and the first tick is immediate. Ticks are planned from the start, so the beat does not drift when the loop body takes time.
- To combine a source with a shutdown signal or a limit, put its `recv()` or `tick()` in a `select!`, as in the last chapter.
- See Rust Book ch. 17.
```

## recv_stream.rs

```rust
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(2);
    tokio::spawn(async move {
        for reading in [12, 15, 19, 14] {
            tx.send(reading).await.unwrap();
            sleep(Duration::from_millis(10)).await;
        }
    });
    let mut sum = 0;
    while let Some(reading) = rx.recv().await {
        println!("reading {reading}");
        sum += reading;
    }
    println!("stream ended, sum {sum}");
}
```

```output
reading 12
reading 15
reading 19
reading 14
stream ended, sum 60
```

```notes
15 = "`recv().await` gives the next item, and `None` when every sender is dropped."
19 = "The loop ended on its own, as the sender went away with its task."
```

## steady_tick.rs

```rust
use std::time::Duration;
use tokio::time::interval;

#[tokio::main]
async fn main() {
    let mut beat = interval(Duration::from_millis(40));
    let mut count = 0;
    while count < 3 {
        beat.tick().await;
        count += 1;
        println!("beat {count}");
    }
}
```

```output
beat 1
beat 2
beat 3
```

```notes
6 = "A timer that fires every 40 ms."
9 = "The first tick comes at once, and the next ones follow the beat."
```

## incidente-desligamento.log

{{quiz:c5-incident-2}}

## incidente-pedidos.log

{{quiz:c5-incident-1}}
