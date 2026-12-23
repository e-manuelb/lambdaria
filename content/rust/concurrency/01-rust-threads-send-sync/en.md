+++
title = "Threads, Send and Sync"
npc = "Master Davi Cais"
hello = [
  "Welcome to the Dockyard. Many hands work here at once, and every crane has one rule: who may touch the cargo, and when.",
  "Today you learn to start threads and wait for them, to share data with a lock, and to read the two marks, Send and Sync, that the compiler checks before any thread runs.",
]
after = "Well docked. Every thread was joined, every lock was taken in order, and no cargo was touched by two hands at once."

[techniques.join-every-handle]
name = "Join every handle"
desc = "Keep the `JoinHandle` that `spawn` returns and call `join` on it. Without it, `main` may end first and cut the thread short, and a panic in the thread goes unseen."

[techniques.arc-mutex-for-shared-state]
name = "`Arc<Mutex<T>>` for shared state"
desc = "To change one value from several threads, share it with `Arc` and guard it with `Mutex`. Keep each guard for as short a time as you can, and do the slow work outside it."

[techniques.lock-in-one-order]
name = "Lock in one order"
desc = "When code needs two locks, every thread takes them in the same order, such as by id. Two threads that take them in opposite orders can wait for each other forever."
+++

# Threads, `move` and `join`

- `thread::spawn` starts a thread that runs a closure, and it returns a handle.
- The closure needs `move`, because the thread may live longer than the function that started it.
- `join` waits for the thread and gives back what it returned.

## ideia.md

```md
# Threads, `move` and `join`
- A thread is a line of work that runs next to the others. `thread::spawn` takes a closure, starts a thread to run it and returns a `JoinHandle`.
- The thread may outlive the function that started it, so the closure may not borrow that function's variables. `move` gives the closure ownership of what it uses.
- `handle.join()` waits for the thread to end and returns a `Result` with the value the closure returned. It is an `Err` if the thread panicked.
- A thread that nobody joins may still be running when `main` returns, and the program ends anyway. Join every handle you start.
- Threads run in any order, so a program that prints from several threads has no fixed output. Join them first and print the results in the order you choose.
- See Rust Book ch. 16.1.
```

## first_thread.rs

```rust
use std::thread;

fn main() {
    let loads = vec![12, 7, 30, 5, 18, 9];
    let mut handles = Vec::new();
    for chunk in loads.chunks(2) {
        let part = chunk.to_vec();
        let handle = thread::spawn(move || {
            let total: u32 = part.iter().sum();
            total
        });
        handles.push(handle);
    }
    let mut totals = Vec::new();
    for handle in handles {
        totals.push(handle.join().unwrap());
    }
    println!("{totals:?}");
    println!("all: {}", totals.iter().sum::<u32>());
}
```

```output
[19, 35, 27]
all: 81
```

```notes
7 = "Each thread gets its own copy of its chunk, so nothing is shared."
8 = "`move` gives the closure ownership of `part`, and `spawn` returns a handle."
16 = "`join` waits for the thread and gives back its value inside a `Result`."
```

## no_move.rs

```rust
use std::thread;

fn main() {
    let crates = vec![4, 8, 15];
    let handle = thread::spawn(|| {
        println!("crates: {crates:?}");
    });
    handle.join().unwrap();
}
```

```output
error[E0373]: closure may outlive the current function, but it borrows `crates`, which is owned by the current function
 --> no_move.rs:5:32
  |
5 |     let handle = thread::spawn(|| {
  |                                ^^ may outlive borrowed value `crates`
6 |         println!("crates: {crates:?}");
  |                            ------ `crates` is borrowed here
  |
note: function requires argument type to outlive `'static`
 --> no_move.rs:5:18
  |
5 |       let handle = thread::spawn(|| {
  |  __________________^
6 | |         println!("crates: {crates:?}");
7 | |     });
  | |______^
help: to force the closure to take ownership of `crates` (and any other referenced variables), use the `move` keyword
  |
5 |     let handle = thread::spawn(move || {
  |                                ++++

For more information about this error, try `rustc --explain E0373`.
error: could not compile `no_move` (bin "no_move") due to 1 previous error
```

```notes
5 = "Without `move` the closure only borrows `crates`, and the thread could outlive it."
```

## incidente-exportacao.log

{{quiz:c1-incident-1}}

# Scoped threads

- `thread::scope` starts threads that may borrow local variables.
- The scope waits for every thread inside it before it returns.
- Borrow rules still apply: two threads cannot both write the same variable.

## ideia.md

```md
# Scoped threads
- `thread::scope` runs a closure that receives a scope value `s`. A thread started with `s.spawn` may borrow variables from outside the scope, with no `move` and no copy.
- That is safe because the scope does not return until every thread inside it has ended. The borrows end with it.
- Threads you do not join by hand are joined for you when the scope ends. A handle is only needed when you want the value, as in `first.join().unwrap()`.
- Reading the same data from several threads is fine. `chunks_mut` splits a slice into pieces that do not overlap, so each thread can write its own piece.
- Two threads that write the same variable are refused by the borrow checker, as they would be on one thread.
- Prefer a scope when the threads end before the function does. Use `spawn` and `move` when they must live longer.
- See Rust Book ch. 16.1.
```

## scoped.rs

```rust
use std::thread;

fn main() {
    let loads = [14, 3, 22, 8, 11, 6];
    let (left, right) = loads.split_at(3);
    let (a, b) = thread::scope(|s| {
        let first = s.spawn(|| left.iter().sum::<u32>());
        let second = s.spawn(|| right.iter().sum::<u32>());
        (first.join().unwrap(), second.join().unwrap())
    });
    println!("left {a}, right {b}");
    println!("loads still ours: {}", loads.len());
}
```

```output
left 39, right 25
loads still ours: 6
```

```notes
6 = "`scope` returns only after every thread started inside it has ended."
7 = "The closure borrows `left`, with no `move`, because the scope outlives the thread."
12 = "The borrows are over, so `loads` is whole again."
```

## scoped_write.rs

```rust
use std::thread;

fn main() {
    let mut fuel = vec![10, 20, 30, 40, 50, 60];
    thread::scope(|s| {
        for part in fuel.chunks_mut(2) {
            s.spawn(move || {
                for litres in part.iter_mut() {
                    *litres += 5;
                }
            });
        }
    });
    println!("{fuel:?}");
}
```

```output
[15, 25, 35, 45, 55, 65]
```

```notes
6 = "`chunks_mut` gives pieces that do not overlap, so each thread has a `&mut` of its own."
13 = "The scope joins every thread here, and no handle was kept."
```

## two_writers.rs

```rust
use std::thread;

fn main() {
    let mut count = 0;
    thread::scope(|s| {
        s.spawn(|| count += 1);
        s.spawn(|| count += 1);
    });
    println!("{count}");
}
```

```output
error[E0499]: cannot borrow `count` as mutable more than once at a time
 --> two_writers.rs:7:17
  |
5 |     thread::scope(|s| {
  |                    - has type `&'1 Scope<'1, '_>`
6 |         s.spawn(|| count += 1);
  |         ----------------------
  |         |       |  |
  |         |       |  first borrow occurs due to use of `count` in closure
  |         |       first mutable borrow occurs here
  |         argument requires that `count` is borrowed for `'1`
7 |         s.spawn(|| count += 1);
  |                 ^^ ----- second borrow occurs due to use of `count` in closure
  |                 |
  |                 second mutable borrow occurs here
  |
note: requirement that the value outlives `'1` introduced here
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/scoped.rs:203:34

For more information about this error, try `rustc --explain E0499`.
error: could not compile `two_writers` (bin "two_writers") due to 1 previous error
```

```notes
7 = "A second thread would write `count` too, so the second `&mut` borrow is refused."
```

# `Arc<Mutex<T>>`, guards and poisoning

- `Arc` shares ownership of a value between threads, and `Mutex` lets one thread at a time change it.
- `lock` returns a guard, and dropping the guard frees the lock.
- A thread that panics with a guard in hand poisons the lock.

## ideia.md

```md
# `Arc<Mutex<T>>`, guards and poisoning
- A thread started with `spawn` cannot borrow, so shared data needs several owners. `Arc` is a reference count that is safe across threads, and `Arc::clone` makes a new owner of the same value.
- `Arc` alone gives only read access. `Mutex<T>` adds a lock, and `lock()` waits for its turn and returns a guard.
- The guard works like a `&mut T`, and the lock is freed when it goes out of scope. Hold it briefly, and do the slow work, such as sleeping, before you take it or after you drop it.
- `lock()` is an `Err` when another thread panicked with the guard in hand: the lock is poisoned, a warning that the data may be half changed.
- `into_inner()` on that error still hands over the guard. Use it only if you can check the data.
- See it in Lambdaria: `run_with_timeout` in `crates/content/src/run/mod.rs` polls a child process with `thread::sleep`, and a comment there says why it avoids an `Arc<Mutex<Child>>`.
- See Rust Book ch. 16.3.
```

## shared_counter.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let tally = Arc::new(Mutex::new(0u32));
    let mut handles = Vec::new();
    for _ in 0..4 {
        let tally = Arc::clone(&tally);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut guard = tally.lock().unwrap();
                *guard += 1;
            }
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    println!("total: {}", *tally.lock().unwrap());
    println!("owners left: {}", Arc::strong_count(&tally));
}
```

```output
total: 4000
owners left: 1
```

```notes
5 = "`Arc` shares the owner role, and `Mutex` lets one thread at a time change the number."
8 = "Each thread gets its own `Arc`, a new owner of the same `Mutex`."
11 = "`lock` waits for its turn and returns a guard."
13 = "The guard is dropped at the end of each pass, and that frees the lock."
20 = "Every thread is joined and gone, so one owner is left."
```

## poisoned.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let ledger = Arc::new(Mutex::new(vec![5, 10]));
    let shared = Arc::clone(&ledger);
    let worker = thread::spawn(move || {
        let mut guard = shared.lock().unwrap();
        guard.push(15);
        panic!("worker failed");
    });
    println!("worker ended with error: {}", worker.join().is_err());
    println!("poisoned: {}", ledger.is_poisoned());
    match ledger.lock() {
        Ok(_) => println!("lock ok"),
        Err(poisoned) => {
            let guard = poisoned.into_inner();
            println!("recovered: {:?}", *guard);
        }
    }
}
```

```output
worker ended with error: true
poisoned: true
recovered: [5, 10, 15]
```

```notes
10 = "The thread panics while it holds the guard, and that poisons the lock."
12 = "`join` gives an `Err` when the thread panicked."
16 = "A poisoned lock still carries its value, inside the error."
17 = "`into_inner` takes the guard out of the error. Use it only if the data is still sound."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# `Send` and `Sync`

- `Send` means a value may move to another thread, and `Sync` means a reference to it may be shared between threads.
- The compiler marks most types by itself, from the types inside them.
- `Rc` is neither `Send` nor `Sync`, so it cannot cross into a thread.

## ideia.md

```md
# `Send` and `Sync`
- `Send` is a mark on a type: its values may be moved to another thread. `Sync` is the mark for sharing: `&T` may be used by several threads, which means `T` is `Sync` when `&T` is `Send`.
- You rarely write them. The compiler gives a type the marks when every field has them, and `thread::spawn` asks for `Send` in its signature.
- A `Cell` is `Send`: a thread may take it by value. A `Cell` and a `RefCell` are not `Sync`, because two threads could change them at once with no lock. A `Mutex<T>` is `Sync`, because the lock makes the sharing safe.
- `Rc` counts its owners with plain arithmetic. Two threads could update the count together and lose one, so `Rc` is neither `Send` nor `Sync`. `Arc` counts with atomic steps and is both, when its content is.
- The error shows up at compile time: "`Rc<String>` cannot be sent between threads safely", and it points at the closure that holds the `Rc`.
- Fix it by changing the type, `Rc` to `Arc`, not by hiding the error.
- See Rust Book ch. 16.4.
```

## send_and_sync.rs

```rust
use std::cell::Cell;
use std::sync::Mutex;
use std::thread;

fn main() {
    let cell = Cell::new(7);
    let moved = thread::spawn(move || {
        cell.set(cell.get() + 1);
        cell.get()
    });
    println!("cell, moved: {}", moved.join().unwrap());

    let berths = Mutex::new(vec![1, 2]);
    thread::scope(|s| {
        s.spawn(|| berths.lock().unwrap().push(3));
        s.spawn(|| berths.lock().unwrap().push(4));
    });
    let mut all = berths.into_inner().unwrap();
    all.sort();
    println!("mutex, shared by reference: {all:?}");
}
```

```output
cell, moved: 8
mutex, shared by reference: [1, 2, 3, 4]
```

```notes
7 = "A `Cell` is `Send`: the thread takes it by value, and only that thread uses it."
14 = "A `Mutex` is `Sync`, so both threads may hold a `&Mutex` at once."
18 = "`into_inner` consumes the mutex, so no lock is needed."
19 = "Sorting fixes the order, because the two threads push in any order."
```

## rc_in_thread.rs

```rust
use std::rc::Rc;
use std::thread;

fn main() {
    let manifest = Rc::new(String::from("cargo A-7"));
    let copy = Rc::clone(&manifest);
    let handle = thread::spawn(move || {
        println!("{copy}");
    });
    handle.join().unwrap();
    println!("{manifest}");
}
```

```output
error[E0277]: `Rc<String>` cannot be sent between threads safely
 --> rc_in_thread.rs:7:32
  |
7 |       let handle = thread::spawn(move || {
  |                    ------------- ^------
  |                    |             |
  |  __________________|_____________within this `{closure@rc_in_thread.rs:7:32: 7:39}`
  | |                  |
  | |                  required by a bound introduced by this call
8 | |         println!("{copy}");
9 | |     });
  | |_____^ `Rc<String>` cannot be sent between threads safely
  |
  = help: within `{closure@rc_in_thread.rs:7:32: 7:39}`, the trait `Send` is not implemented for `Rc<String>`
note: required because `copy` is used within this closure
 --> rc_in_thread.rs:8:20
  |
8 |         println!("{copy}");
  |                    ^^^^
note: required by a bound in `spawn`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/std/src/thread/functions.rs:125:0

For more information about this error, try `rustc --explain E0277`.
error: could not compile `rc_in_thread` (bin "rc_in_thread") due to 1 previous error
```

```notes
7 = "`Rc` counts owners without atomic steps, so the compiler will not let it into another thread."
```

# Extra: lock order, `RwLock` and atomics

- Two locks taken in opposite orders by two threads can end in a deadlock.
- Taking locks in one fixed order, such as by id, prevents it.
- `RwLock` lets many readers in, and an atomic changes one number with no lock.

## ideia.md

```md
# Extra: lock order, `RwLock` and atomics
- A deadlock is two threads that each hold a lock and wait for the other's. Nothing fails and nothing moves: the program just stops, and the CPU goes quiet.
- The cure is an order. If every thread takes the lower id first, no thread can hold the higher one while it waits for the lower. Sort the two locks before you take them.
- Also avoid taking a lock while you wait for another thread, for example inside a `join`. Take the locks you need, do the work, and let the guards go.
- `RwLock<T>` has `read()` for any number of readers at once and `write()` for one writer alone. It fits data that is read often and changed rarely.
- An atomic, such as `AtomicUsize`, changes a single number in one indivisible step. `fetch_add` needs no lock, `load` reads the number and `store` writes it, and `Ordering::Relaxed` is enough for a plain count.
- Use a `Mutex` as the default. Reach for `RwLock` or an atomic only when you know why.
- See Rust Book ch. 16.3.
```

## lock_order.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

struct Tank {
    id: u32,
    litres: Mutex<i64>,
}

fn transfer(from: &Tank, to: &Tank, amount: i64) {
    let (low, high) = if from.id < to.id { (from, to) } else { (to, from) };
    let mut low_guard = low.litres.lock().unwrap();
    let mut high_guard = high.litres.lock().unwrap();
    if from.id < to.id {
        *low_guard -= amount;
        *high_guard += amount;
    } else {
        *high_guard -= amount;
        *low_guard += amount;
    }
}

fn main() {
    let a = Arc::new(Tank { id: 1, litres: Mutex::new(1000) });
    let b = Arc::new(Tank { id: 2, litres: Mutex::new(1000) });
    let (a1, b1) = (Arc::clone(&a), Arc::clone(&b));
    let (a2, b2) = (Arc::clone(&a), Arc::clone(&b));
    let forward = thread::spawn(move || {
        for _ in 0..500 {
            transfer(&a1, &b1, 3);
        }
    });
    let backward = thread::spawn(move || {
        for _ in 0..500 {
            transfer(&b2, &a2, 2);
        }
    });
    forward.join().unwrap();
    backward.join().unwrap();
    println!("tank 1: {}", a.litres.lock().unwrap());
    println!("tank 2: {}", b.litres.lock().unwrap());
}
```

```output
tank 1: 500
tank 2: 1500
```

```notes
10 = "Both threads sort the two tanks by `id`, so each one locks the lower id first."
12 = "Holding one lock while it takes the next is safe only because of that fixed order."
34 = "This thread moves litres the other way, and it still locks in the same order."
```

## locks_and_atomics.rs

```rust
use std::sync::RwLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

fn main() {
    let routes = RwLock::new(vec!["north", "east"]);
    let visits = AtomicUsize::new(0);
    thread::scope(|s| {
        for _ in 0..3 {
            s.spawn(|| {
                for _ in 0..100 {
                    let list = routes.read().unwrap();
                    if list.len() >= 2 {
                        visits.fetch_add(1, Ordering::Relaxed);
                    }
                }
            });
        }
    });
    routes.write().unwrap().push("south");
    println!("visits: {}", visits.load(Ordering::Relaxed));
    println!("routes: {:?}", routes.read().unwrap());
}
```

```output
visits: 300
routes: ["north", "east", "south"]
```

```notes
6 = "An `RwLock` lets in many readers at once, or one writer alone."
7 = "An atomic changes in one indivisible step, with no lock."
14 = "`fetch_add` adds to the number. `Relaxed` is enough for a plain count."
20 = "A writer waits until no reader is left."
```

## incidente-impasse.log

{{quiz:c5-incident-1}}

## incidente-separacao.log

{{quiz:c5-incident-2}}
