+++
title = "Async and await"
npc = "Master Irene Bandeira"
hello = [
  "Welcome to the Signal Tower. Here no job starts until someone raises its flag, and one keeper watches many lamps without leaving her chair.",
  "Today you learn what a future is, how a runtime drives it, how to run several jobs together, and why one call that blocks the thread darkens the whole tower.",
]
after = "Well signalled. Every future was awaited, no thread was held for nothing, and the tower stayed lit."

[techniques.futures-are-lazy]
name = "Futures are lazy"
desc = "Calling an `async fn` only builds a future. Its body runs when something awaits it or a runtime drives it, so a future that nobody awaits does no work."

[techniques.never-block-the-runtime]
name = "Never block the runtime"
desc = "A runtime has few threads, and a blocking call holds one. Use `tokio::time::sleep` and other async calls, and send unavoidable blocking work to `spawn_blocking`."

[techniques.join-for-all-select-for-first]
name = "`join!` for all, `select!` for the first"
desc = "Use `join!` to run futures together and wait for all of them. Use `select!` to wait for the first one that is ready, and drop the rest."
+++

# Lazy futures and `async fn`

- An `async fn` returns a future: a value that describes work, and does none yet.
- Nothing runs until something awaits the future.
- The result of the call is a `Future<Output = T>`, not a `T`.

## ideia.md

```md
# Lazy futures and `async fn`
- An `async fn` does not run when you call it. It returns a future, a value that stands for work not done yet. The body starts only when something drives the future.
- `.await` is the usual way to drive it. It runs the future until it has a result and gives you that result, so `weigh(4).await` has the type the function declares.
- Without `.await` the call is only a value. A future that is made and dropped never runs one line of its body, and the compiler warns about a future that is left unused.
- Because a future is a value, you can build it now, keep it in a variable and drive it later. Nothing happens in between, as the first example shows by printing in order.
- The type of `weigh(4)` is a hidden type that implements `Future<Output = u32>`. Using it where a `u32` is expected is an error, and the compiler suggests adding `.await`.
- `async` is a promise about the type of the result, not about threads. Calling an `async fn` starts no thread.
- See Rust Book ch. 17.
```

## lazy_call.rs

```rust
async fn weigh(sack: u32) -> u32 {
    println!("weighing sack {sack}");
    sack * 3
}

#[tokio::main]
async fn main() {
    let pending = weigh(4);
    println!("future made");
    let kilos = pending.await;
    println!("kilos: {kilos}");
}
```

```output
future made
weighing sack 4
kilos: 12
```

```notes
1 = "Calling this function builds a future. No line of its body runs yet."
6 = "`#[tokio::main]` is explained in the next chapter. Here it only lets `main` use `.await`."
8 = "`pending` is a future, and `weigh` has printed nothing yet."
10 = "`.await` runs the body now. The result is a plain `u32`."
```

## no_await.rs

```rust
async fn weigh(sack: u32) -> u32 {
    sack * 3
}

#[tokio::main]
async fn main() {
    let kilos: u32 = weigh(4);
    println!("kilos: {kilos}");
}
```

```output
error[E0308]: mismatched types
 --> no_await.rs:7:22
  |
7 |     let kilos: u32 = weigh(4);
  |                ---   ^^^^^^^^ expected `u32`, found future
  |                |
  |                expected due to this
  |
note: calling an async function returns a future
 --> no_await.rs:7:22
  |
7 |     let kilos: u32 = weigh(4);
  |                      ^^^^^^^^
help: consider `await`ing on the `Future`
  |
7 |     let kilos: u32 = weigh(4).await;
  |                              ++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `no_await` (bin "no_await") due to 1 previous error
```

```notes
7 = "`weigh(4)` is a future, not a `u32`. The compiler suggests `.await`."
```

## incidente-lembretes.log

{{quiz:c1-incident-1}}

# A runtime, `#[tokio::main]` and `.await`

- A future needs a runtime to drive it, and the runtime is a library, not part of the language.
- `#[tokio::main]` builds a runtime and runs `main` on it.
- `.await` works only inside async code, and it lets the thread do other work while it waits.

## ideia.md

```md
# A runtime, `#[tokio::main]` and `.await`
- The language gives you `async` and `.await`, but not the engine that drives futures. That engine is a runtime, supplied by a library. Tokio is the usual one.
- A runtime polls futures: it asks each one to make progress, and a future that cannot go on says "not ready" so that the thread can move to another. Chapter 5 shows this loop by hand.
- `#[tokio::main]` is a shortcut. It turns `async fn main` into a plain `main` that builds a runtime with `Builder` and calls `block_on` on your code. The first example writes that by hand.
- `block_on` is the bridge from plain code to async code: it runs one future to the end and returns its result.
- `.await` is allowed only inside an `async fn` or an `async` block. In a plain function it is an error, as the second example shows.
- While a future waits at `.await`, the thread is free to run other tasks. That is the gain: many waits, few threads. It works only when the waiting future hands the thread back.
- See it in Lambdaria: `main` in `crates/server/src/main.rs` is an `async fn` marked `#[tokio::main]`. It reads the command line, then awaits `run()` to serve or `run_import` to import the content.
- See Rust Book ch. 17.
```

## own_runtime.rs

```rust
use tokio::runtime::Builder;

async fn count_crates() -> u32 {
    12
}

fn main() {
    let runtime = Builder::new_current_thread().build().unwrap();
    let total = runtime.block_on(async {
        let first = count_crates().await;
        let second = count_crates().await;
        first + second
    });
    println!("total: {total}");
}
```

```output
total: 24
```

```notes
8 = "`Builder` makes a runtime with one thread. `#[tokio::main]` does this for you."
9 = "`block_on` runs a future to the end from plain code, and returns its result."
10 = "`.await` is allowed here because it sits inside an `async` block."
```

## await_outside.rs

```rust
async fn count_crates() -> u32 {
    12
}

fn main() {
    let total = count_crates().await;
    println!("total: {total}");
}
```

```output
error[E0728]: `await` is only allowed inside `async` functions and blocks
 --> await_outside.rs:6:32
  |
5 | fn main() {
  | --------- this is not `async`
6 |     let total = count_crates().await;
  |                                ^^^^^ only allowed inside `async` functions and blocks

For more information about this error, try `rustc --explain E0728`.
error: could not compile `await_outside` (bin "await_outside") due to 1 previous error
```

```notes
6 = "`main` is a plain function, so `.await` is an error here."
```

## incidente-fotos.log

{{quiz:c2-incident-1}}

# `join!`, `spawn` and `select!`

- `join!` runs several futures together and waits for all of them.
- `spawn` starts a task of its own and returns a handle.
- `select!` waits for the first future that is ready and drops the others.

## ideia.md

```md
# `join!`, `spawn` and `select!`
- Awaiting two futures one after the other makes them run one after the other. To overlap the waits, give them to `join!`: it drives all of them together and returns the results in the order you wrote them.
- Its futures share one task and take turns on one thread: concurrency with no extra thread.
- `tokio::spawn` takes a future and starts it as an independent task. It returns a `JoinHandle` at once. Awaiting the handle gives the task's result, or an `Err` if the task panicked.
- A spawned task must own what it uses, so write `async move`. It may run on any runtime thread, so what it holds must be `Send`.
- On a runtime with one thread, a spawned task starts only when the running task awaits. With several threads the print order between tasks varies, so these examples use one thread.
- `select!` waits on several futures and runs the branch of the first to finish. The others are dropped, and dropping a future cancels it where it stood.
- See it in Lambdaria: the loop in `handle` in `crates/server/src/ws.rs` uses `select!` to wait for the first of a client frame, a room message, news for the account or the idle deadline.
- See Rust Book ch. 17.
```

## join_three.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

async fn haul(name: &str, millis: u64, kilos: u32) -> u32 {
    sleep(Duration::from_millis(millis)).await;
    println!("{name} hauled");
    kilos
}

#[tokio::main]
async fn main() {
    let (rope, sail, keg) = tokio::join!(haul("rope", 60, 8), haul("sail", 40, 5), haul("keg", 20, 30));
    println!("kilos: {rope} {sail} {keg}");
}
```

```output
keg hauled
sail hauled
rope hauled
kilos: 8 5 30
```

```notes
5 = "The wait gives the thread back to the runtime, so the other hauls go on."
12 = "`join!` drives all three futures together and returns their results in the order written."
```

## spawn_tasks.rs

```rust
#[tokio::main(flavor = "current_thread")]
async fn main() {
    let mut handles = Vec::new();
    for lamp in 1..=3 {
        handles.push(tokio::spawn(async move {
            println!("lamp {lamp} lit");
            lamp * 100
        }));
    }
    println!("all spawned");
    let mut total = 0;
    for handle in handles {
        total += handle.await.unwrap();
    }
    println!("total: {total}");
}
```

```output
all spawned
lamp 1 lit
lamp 2 lit
lamp 3 lit
total: 600
```

```notes
5 = "`spawn` starts a task of its own and returns a handle at once."
10 = "No lamp is lit yet. The tasks run only when `main` awaits."
13 = "Awaiting the handle gives the task's result, or an `Err` if the task panicked."
```

## first_to_finish.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let winner = tokio::select! {
        _ = sleep(Duration::from_millis(200)) => "slow ferry",
        _ = sleep(Duration::from_millis(20)) => "fast ferry",
    };
    println!("first: {winner}");
}
```

```output
first: fast ferry
```

```notes
6 = "`select!` waits on several futures and runs the branch of the first one ready."
7 = "This branch is dropped when the other wins, and its wait is cancelled."
```

# Blocking in async: `sleep` and `spawn_blocking`

- `std::thread::sleep` holds the thread, while `tokio::time::sleep(..).await` gives it back.
- On a runtime with few threads, one blocking call stalls many tasks.
- `spawn_blocking` moves blocking work to a thread kept for it.

## ideia.md

```md
# Blocking in async: `sleep` and `spawn_blocking`
- A runtime has a small set of threads, often one per core. A task that does not `.await` keeps its thread until it returns, and the runtime cannot take it back.
- `std::thread::sleep` blocks the thread. Inside a task it stops that thread for the whole time, and every task waiting for it waits too, though none of them did anything wrong.
- `tokio::time::sleep(..).await` does not block. The task is parked, the thread runs other tasks, and the task is woken when the time is up. The two calls look alike and act very differently.
- The rule covers every blocking call: a synchronous file read, a blocking database driver, a heavy loop. The compiler does not warn you; latency rises for many requests at once.
- With several threads, other tasks go on until all are blocked. With one thread the stall is total, as in the first example.
- For blocking work you cannot avoid, `tokio::task::spawn_blocking` runs a closure on a separate set of threads made for it, and returns a handle you `.await`. The runtime threads stay free.
- A closure on that set cannot be cancelled once it has started, so use it for work that ends on its own.
- See Rust Book ch. 17.
```

## stalled_ticker.rs

```rust
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let worker = tokio::spawn(async {
        std::thread::sleep(Duration::from_millis(100));
        println!("worker done");
    });
    let ticker = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("tick");
    });
    worker.await.unwrap();
    ticker.await.unwrap();
}
```

```output
worker done
tick
```

```notes
6 = "A blocking sleep holds the only runtime thread for 100 ms."
10 = "This timer is ready after 10 ms, but nobody polls it until the thread is free."
```

## blocking_pool.rs

```rust
use std::time::Duration;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let worker = tokio::spawn(async {
        let report = tokio::task::spawn_blocking(|| {
            std::thread::sleep(Duration::from_millis(100));
            "report ready"
        })
        .await
        .unwrap();
        println!("{report}");
    });
    let ticker = tokio::spawn(async {
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("tick");
    });
    worker.await.unwrap();
    ticker.await.unwrap();
}
```

```output
tick
report ready
```

```notes
6 = "`spawn_blocking` runs the closure on a thread kept for blocking work."
10 = "`.await` waits for it without holding the runtime thread."
15 = "The tick now comes first, as the runtime thread stayed free."
```

## armadilha.rs

{{quiz:c4-trap-1}}

# Extra: futures as state machines, and `Pin`

- An `async fn` becomes a state machine: a value that remembers where it stopped.
- The runtime asks a future to go on by calling `poll`, which answers `Ready` or `Pending`.
- `Pin` keeps a paused future from moving in memory.

## ideia.md

```md
# Extra: futures as state machines, and `Pin`
- The compiler turns each `async fn` into a type with a state for each `.await`, and fields for the variables alive across it. Calling the function builds the first state and runs nothing.
- The `Future` trait has one method, `poll`. It works until it must wait and then returns `Poll::Pending`, or it finishes and returns `Poll::Ready(value)`. `.await` is a loop around `poll`.
- Before it returns `Pending`, a future must arrange to be woken: it keeps the `Waker` from its `Context` and calls it when it can go on. The first example wakes itself at once. Without a wake, the task hangs.
- A paused future may hold a reference to one of its own variables, and moving it would leave that reference pointing at the old place. `Pin` promises the value will not move, which is why `poll` takes `Pin<&mut Self>`. `.await` and `tokio::spawn` pin for you, so you meet `Pin` when you poll by hand or reuse a future in a loop.
- `pin!` pins a future on the stack, and `tokio::pin!` does the same for `select!`. Polling the same pinned future through `&mut` continues it, while a future built inside a branch starts over every turn.
- See it in Lambdaria: the loop in `handle` in `crates/server/src/ws.rs` builds the idle timer once and pins it with `tokio::pin!`, so every turn of `select!` polls the same timer.
- See Rust Book ch. 17.
```

## countdown.rs

```rust
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Countdown {
    left: u32,
    polls: u32,
}

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        self.polls += 1;
        if self.left == 0 {
            Poll::Ready(self.polls)
        } else {
            self.left -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[tokio::main]
async fn main() {
    let polls = Countdown { left: 3, polls: 0 }.await;
    println!("ready after {polls} polls");
}
```

```output
ready after 4 polls
```

```notes
13 = "The runtime calls `poll` again and again. `Pin<&mut Self>` is a `&mut` that promises the value stays in place."
19 = "Ask the runtime to call `poll` again soon."
```

## poll_by_hand.rs

```rust
use std::future::Future;
use std::pin::pin;
use std::task::{Context, Waker};

async fn two_steps() -> &'static str {
    tokio::task::yield_now().await;
    "done"
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut future = pin!(two_steps());
    println!("first poll: {:?}", future.as_mut().poll(&mut cx));
    println!("second poll: {:?}", future.as_mut().poll(&mut cx));
}
```

```output
first poll: Pending
second poll: Ready("done")
```

```notes
12 = "`pin!` fixes the future in place, so it can be polled."
13 = "The body runs up to the first `.await`, and `poll` returns `Pending`."
```

## pinned_timer.rs

```rust
use std::time::Duration;
use tokio::time::sleep;

#[tokio::main]
async fn main() {
    let deadline = sleep(Duration::from_millis(250));
    tokio::pin!(deadline);
    let mut ticks = 0;
    loop {
        tokio::select! {
            _ = &mut deadline => {
                println!("deadline after {ticks} ticks");
                break;
            }
            _ = sleep(Duration::from_millis(100)) => {
                ticks += 1;
                println!("tick {ticks}");
            }
        }
    }
}
```

```output
tick 1
tick 2
deadline after 2 ticks
```

```notes
7 = "`pin!` fixes the timer in place, so `&mut deadline` can be polled again on every turn."
15 = "A fresh 100 ms timer is built each turn, so it starts over every time."
```

## incidente-bloqueio.log

{{quiz:c5-incident-1}}
