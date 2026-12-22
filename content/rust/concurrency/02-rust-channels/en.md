+++
title = "Message passing with channels"
npc = "Master Nélio Calha"
hello = [
  "Welcome to the Sluice House. Here nobody shares a crate. Each crew passes its work down a channel, and one keeper at the far end puts it away.",
  "Today you learn to send values between threads, to end a loop by closing the channel, to keep a queue from growing without limit, and to give one task the job of owning the data.",
]
after = "Well channelled. Every sender had its turn, the queue never ran away, and the keeper closed the book when the last hand let go."

[techniques.share-by-communicating]
name = "Share by communicating"
desc = "Instead of letting many threads or tasks lock the same data, give the data to one owner and send it messages. Ask it a question with a `oneshot` channel that carries the answer back."

[techniques.bounded-channels-push-back]
name = "Bounded channels push back"
desc = "A channel with a fixed size makes a fast sender wait, or lets it refuse, when the receiver is behind. An unbounded one keeps every message in memory until the program runs out."

[techniques.drop-the-sender-to-end-the-loop]
name = "Drop the sender to end the loop"
desc = "A receiver loop ends only when every sender is gone. Drop the one you kept, and let each clone drop when its thread ends, or the loop waits forever."
+++

# `mpsc` with several producers

- `mpsc` means many producers, one consumer: `channel()` gives a sender and a receiver.
- Clone the sender so that each thread has one of its own.
- `send` moves the value into the channel, and `recv` waits for the next one.

## ideia.md

```md
# `mpsc` with several producers
- A channel is a pipe between threads. `mpsc::channel()` returns a `Sender` and a `Receiver`: many senders, one receiver ("multiple producer, single consumer").
- To have several producers, call `tx.clone()` and move one clone into each thread. Every clone feeds the same queue.
- `send` puts a value in the queue and gives up ownership of it. The compiler refuses any later use of that value in the sender.
- `recv` waits until a message arrives and returns it. Messages from one sender arrive in the order sent, but messages from different senders mix in any order.
- So a program that prints in arrival order has no fixed output. Collect first and sort, or print only what does not depend on the order.
- Passing a message instead of locking shared data is the idea of this master: the value has one owner at a time.
- See Rust Book ch. 16.2.
```

## several_producers.rs

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for dock in 1..=3 {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for load in 1..=2 {
                tx.send((dock, load * 10)).unwrap();
            }
        }));
    }
    let mut seen = Vec::new();
    for _ in 0..6 {
        seen.push(rx.recv().unwrap());
    }
    for handle in handles {
        handle.join().unwrap();
    }
    seen.sort();
    println!("{seen:?}");
    println!("received: {}", seen.len());
}
```

```output
[(1, 10), (1, 20), (2, 10), (2, 20), (3, 10), (3, 20)]
received: 6
```

```notes
5 = "The channel has two ends: `tx` sends and `rx` receives."
8 = "Each thread gets a clone of the sender, and every clone feeds the same queue."
11 = "`send` moves the pair into the channel."
17 = "`recv` waits for a message, from any of the three threads."
22 = "Arrival order is not fixed, so the program sorts before it prints."
```

## moved_value.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel();
    let ticket = String::from("berth 4");
    tx.send(ticket).unwrap();
    println!("sent {ticket}");
    println!("{}", rx.recv().unwrap());
}
```

```output
error[E0382]: borrow of moved value: `ticket`
 --> moved_value.rs:7:21
  |
5 |     let ticket = String::from("berth 4");
  |         ------ move occurs because `ticket` has type `String`, which does not implement the `Copy` trait
6 |     tx.send(ticket).unwrap();
  |             ------ value moved here
7 |     println!("sent {ticket}");
  |                     ^^^^^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
6 |     tx.send(ticket.clone()).unwrap();
  |                   ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `moved_value` (bin "moved_value") due to 1 previous error
```

```notes
6 = "`send` takes `ticket` by value, so the receiver is its only owner now."
```

# Dropping senders ends the loop

- A receiver knows the work is over when every sender is gone.
- `for line in rx` ends then, and `recv` returns an `Err`.
- One sender that nobody dropped keeps the loop waiting forever.

## ideia.md

```md
# Dropping senders ends the loop
- A `Receiver` can be used as an iterator: `for line in rx` calls `recv` again and again. The loop ends when `recv` returns an `Err`.
- `recv` returns an `Err` only when the queue is empty and every `Sender` has been dropped. Messages still queued are delivered first.
- A thread's clone is dropped when the thread ends. The original sender, the one you cloned from, lives in `main` until you call `drop(tx)` or it goes out of scope.
- So the rule is: after the last clone is made, drop the original. Otherwise the loop waits for a message that nobody can send.
- The other end works too: when the receiver is dropped, `send` returns an `Err` with your value inside, so a producer can stop.
- A program that hangs with idle CPU and no error may be waiting on a sender kept alive by mistake. Look for the clone that is still in scope.
- See Rust Book ch. 16.2.
```

## end_of_loop.rs

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    let mut handles = Vec::new();
    for crane in ["north", "south"] {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            for n in 1..=3 {
                tx.send(format!("{crane} lifted {n}")).unwrap();
            }
        }));
    }
    drop(tx);
    let mut log = Vec::new();
    for line in rx {
        log.push(line);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    log.sort();
    println!("{} lines", log.len());
    println!("first: {}", log[0]);
    println!("last: {}", log[5]);
}
```

```output
6 lines
first: north lifted 1
last: south lifted 3
```

```notes
8 = "Each thread owns a clone, and it is dropped when the thread ends."
15 = "Drop the original now. Without this line `main` keeps a sender, and the loop never ends."
17 = "The loop ends when the queue is empty and every sender is gone."
```

## closed_channel.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::channel::<u32>();
    tx.send(5).unwrap();
    drop(tx);
    println!("{:?}", rx.recv());
    println!("{:?}", rx.recv());

    let (tx, rx) = mpsc::channel::<&str>();
    drop(rx);
    let failed = tx.send("late");
    println!("{failed:?}");
}
```

```output
Ok(5)
Err(RecvError)
Err(SendError { .. })
```

```notes
6 = "Dropping the only sender closes the channel. The queued message still arrives."
8 = "The queue is empty and no sender is left, so `recv` returns an `Err`."
12 = "With no receiver, `send` fails, and the error carries the value back."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Bounded channels and backpressure

- `channel()` has no limit, so a fast producer can fill the queue.
- `sync_channel(n)` holds at most `n` messages and makes the sender wait.
- That wait is called backpressure: the slow side sets the pace.

## ideia.md

```md
# Bounded channels and backpressure
- The queue of `mpsc::channel()` has no limit: `send` never waits. If the producer is faster than the consumer, the queue grows, and so does the memory it uses.
- `mpsc::sync_channel(n)` makes a queue of at most `n` messages. When it is full, `send` waits until the receiver takes one.
- That wait is backpressure: the slow consumer slows the fast producer, and memory stays flat.
- `try_send` never waits. It returns an `Err` at once, and `TrySendError::Full` says the queue is full. Use it when waiting is worse than dropping or reporting the work.
- A bound is a decision about what to do under load: wait, refuse, or drop. An unbounded queue decides nothing, and the decision falls to the machine's memory.
- Choose a size from what the receiver can hold, not from a guess of "big enough".
- See Rust Book ch. 16.2.
```

## try_send.rs

```rust
use std::sync::mpsc;

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    println!("{:?}", tx.try_send("a"));
    println!("{:?}", tx.try_send("b"));
    println!("{:?}", tx.try_send("c"));
    println!("took {}", rx.recv().unwrap());
    println!("{:?}", tx.try_send("c"));
}
```

```output
Ok(())
Ok(())
Err(TrySendError::Full(..))
took a
Ok(())
```

```notes
4 = "Room for two messages. Past that, the sender must wait or give up."
7 = "The queue is full, so `try_send` refuses at once with `Full`."
8 = "`recv` takes one message and frees one place."
```

## slow_consumer.rs

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for sack in 1..=6 {
            tx.send(sack).unwrap();
        }
    });
    let consumer = thread::spawn(move || {
        let mut total = 0;
        for sack in rx {
            thread::sleep(Duration::from_millis(5));
            total += sack;
        }
        total
    });
    producer.join().unwrap();
    println!("unloaded: {}", consumer.join().unwrap());
}
```

```output
unloaded: 21
```

```notes
6 = "At most two sacks wait in the queue."
9 = "`send` waits here while the queue is full, so the producer cannot run far ahead."
14 = "The loop ends when the producer thread ends and drops `tx`."
15 = "The slow consumer sets the pace."
```

## incidente-importacao.log

{{quiz:c3-incident-1}}

# Tokio `mpsc` and `oneshot`

- Tokio's `mpsc::channel(n)` is bounded, and `send(..).await` waits for a free place.
- One task owns the data and receives orders, so no lock is needed.
- A `oneshot` channel carries one answer back to whoever asked.

## ideia.md

```md
# Tokio `mpsc` and `oneshot`
- Async code uses the channels of `tokio::sync`. `mpsc::channel(n)` is bounded: `send(..).await` waits for a free place without blocking the thread, and `try_send` refuses at once. The next master explains `async` and `.await`; here it is enough that `.await` waits for a result and lets other tasks run meanwhile.
- A common design gives the data to one task, an owner. Other tasks do not lock it: they send it orders, and it handles them one at a time. Nothing else can touch the data, so there is no race.
- To ask a question, put a `oneshot::Sender` inside the order. The owner answers on it, and the asker waits on the matching receiver. `oneshot` carries one value, and `send` takes the sender by value, so it can answer only once. If the owner drops the sender without answering, the asker's `.await` returns an `Err` instead of hanging.
- The owner's loop `while let Some(order) = orders.recv().await` ends when every sender is dropped, as with threads.
- The room's inbox is unbounded on purpose: the limit comes from the senders. If you cannot bound them, bound the queue.
- See it in Lambdaria: each room is a task that owns its members, and connections send it `Command`s (`spawn` in `crates/server/src/room.rs`, ADR 010). A `oneshot` carries back the answer to a door request, and each member's outbox is bounded and written with `try_send`, so a slow player never stalls the room.
- See Rust Book ch. 17.
```

## owner_task.rs

```rust
use tokio::sync::{mpsc, oneshot};

enum Order {
    Add(u32),
    Total(oneshot::Sender<u32>),
}

#[tokio::main]
async fn main() {
    let (inbox, mut orders) = mpsc::channel(8);
    let keeper = tokio::spawn(async move {
        let mut total = 0;
        while let Some(order) = orders.recv().await {
            match order {
                Order::Add(n) => total += n,
                Order::Total(reply) => {
                    let _ = reply.send(total);
                }
            }
        }
        println!("keeper stops");
    });
    let mut clients = Vec::new();
    for n in [4, 7, 9] {
        let inbox = inbox.clone();
        clients.push(tokio::spawn(async move {
            inbox.send(Order::Add(n)).await.unwrap();
        }));
    }
    for client in clients {
        client.await.unwrap();
    }
    let (reply, answer) = oneshot::channel();
    inbox.send(Order::Total(reply)).await.unwrap();
    println!("total: {}", answer.await.unwrap());
    drop(inbox);
    keeper.await.unwrap();
}
```

```output
total: 20
keeper stops
```

```notes
12 = "`total` belongs to this task alone, so it needs no `Mutex`."
13 = "The task handles one order at a time, in the order they arrived."
17 = "The `oneshot` sender carries the answer back to whoever asked."
25 = "Each client task gets its own clone of the sender."
35 = "`answer.await` waits for the reply without blocking the thread."
36 = "Dropping the last sender ends the keeper's loop."
```

## lost_reply.rs

```rust
use tokio::sync::oneshot;

#[tokio::main]
async fn main() {
    let (reply, answer) = oneshot::channel::<u32>();
    drop(reply);
    println!("{:?}", answer.await);
    let (reply, answer) = oneshot::channel();
    drop(answer);
    println!("{:?}", reply.send(7));
}
```

```output
Err(RecvError(()))
Err(7)
```

```notes
6 = "The owner dropped the sender without answering, so the asker gets an `Err` and never hangs."
10 = "With the asker gone, `send` fails and gives the value back."
```

# Extra: `broadcast`, `watch` and queue limits

- `broadcast` gives every receiver its own copy of each message.
- `watch` keeps only the latest value.
- Both have limits, and an unbounded queue has none.

## ideia.md

```md
# Extra: `broadcast`, `watch` and queue limits
- `broadcast::channel(n)` has many senders and many receivers, and each receiver sees every message sent after it subscribed. Use it for news that all must hear, such as "shut down".
- It keeps the last `n` messages. A receiver that falls behind loses the oldest ones, and its next `recv` returns `RecvError::Lagged(k)`, which says how many it missed. It then goes on with the oldest message that is left.
- `watch::channel(first)` holds one value. A new `send` replaces it, and a receiver sees only the latest, never the ones in between. Use it for state such as a setting or a level.
- `changed().await` waits until the value changes after the last time you looked. `borrow_and_update()` reads the value and marks it seen.
- When every sender is dropped, receivers get `Closed`, and loops end as before.
- `mpsc::unbounded_channel()` is the dangerous one. `send` never waits, so a consumer that stalls lets the queue grow until the process is killed. Prefer a bounded queue, and choose what happens when it is full.
- See Rust Book ch. 17.
```

## fan_out.rs

```rust
use tokio::sync::{broadcast, watch};

#[tokio::main]
async fn main() {
    let (news, mut first) = broadcast::channel(8);
    let mut second = news.subscribe();
    news.send("tide is low").unwrap();
    news.send("fog at noon").unwrap();
    println!("first: {} / {}", first.recv().await.unwrap(), first.recv().await.unwrap());
    println!("second: {}", second.recv().await.unwrap());
    let (level, mut watcher) = watch::channel(10);
    level.send(12).unwrap();
    level.send(15).unwrap();
    watcher.changed().await.unwrap();
    println!("latest: {}", *watcher.borrow_and_update());
    println!("changed again? {}", watcher.has_changed().unwrap());
}
```

```output
first: tide is low / fog at noon
second: tide is low
latest: 15
changed again? false
```

```notes
5 = "Every receiver gets its own copy of every message."
11 = "`watch` keeps only the latest value."
13 = "The 12 was replaced before anyone looked, so nobody sees it."
15 = "`borrow_and_update` reads the latest value and marks it seen."
```

## lagged.rs

```rust
use tokio::sync::broadcast::{self, error::RecvError};

#[tokio::main]
async fn main() {
    let (tx, mut rx) = broadcast::channel(2);
    for n in 1..=4 {
        tx.send(n).unwrap();
    }
    match rx.recv().await {
        Err(RecvError::Lagged(missed)) => println!("missed {missed}"),
        other => println!("unexpected {other:?}"),
    }
    println!("next: {}", rx.recv().await.unwrap());
    println!("next: {}", rx.recv().await.unwrap());
    drop(tx);
    println!("end: {:?}", rx.recv().await);
}
```

```output
missed 2
next: 3
next: 4
end: Err(Closed)
```

```notes
5 = "Only two messages fit, and newer ones overwrite the oldest."
10 = "A slow receiver is told how many messages it missed."
15 = "With every sender gone, the channel ends here too."
```

## queues.rs

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    let (tx, mut rx) = mpsc::channel(2);
    tx.send("a").await.unwrap();
    tx.send("b").await.unwrap();
    println!("{:?}", tx.try_send("c"));
    println!("free places: {}", tx.capacity());
    println!("got {:?}", rx.recv().await);
    println!("free places: {}", tx.capacity());

    let (tx, rx) = mpsc::unbounded_channel();
    for n in 0..5000 {
        tx.send(n).unwrap();
    }
    println!("waiting, unread: {}", rx.len());
}
```

```output
Err("Full(..)")
free places: 0
got Some("a")
free places: 1
waiting, unread: 5000
```

```notes
5 = "A bounded channel with two places."
8 = "No place is free, so `try_send` says `Full`. `send(..).await` would wait instead."
13 = "An unbounded channel has no limit, so `send` never waits and never refuses."
17 = "Nothing reads, so all 5000 messages stay in memory."
```

## incidente-memoria.log

{{quiz:c5-incident-1}}

## incidente-consulta.log

{{quiz:c5-incident-2}}
