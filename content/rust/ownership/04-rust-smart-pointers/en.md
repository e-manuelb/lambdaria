+++
title = "Smart Pointers"
npc = "Master Íris Ponteira"
hello = [
  "Come in, and mind the ropes. Some of these knots tie one thing to one owner, and some tie many hands to a single prize.",
  "Today you learn where a Box puts things, how Rc counts its owners, when RefCell lets you change what is shared, and why two pointers that hold each other never let go.",
]
after = "Counted, shared and let go. You can now tell who owns a thing and who only points at it."

[techniques.box-the-recursion]
name = "Box the recursion"
desc = "A type that contains itself needs a `Box` in the loop, so the compiler knows its size: one pointer. Put the `Box` on the field that leads to the next value."

[techniques.share-with-rc-clone]
name = "Share with `Rc::clone`"
desc = "When several parts must own one value, give each an `Rc::clone`. It copies a pointer, not the data, and the value lives until the last owner is gone. Across threads, use `Arc`."

[techniques.short-refcell-borrows]
name = "Keep `RefCell` borrows short"
desc = "A `RefCell` checks the borrow rule while the program runs. Take `borrow_mut()` for one statement, drop the guard before calling other code, and use `try_borrow_mut` when a clash is possible."

[techniques.weak-for-back-links]
name = "`Weak` for the way back"
desc = "Where links run both ways, the owning side holds `Rc` and the way back holds `Weak`. No cycle forms, and `upgrade` tells you whether the other side is still alive."
+++

# `Box<T>`: a value on the heap

- `Box<T>` puts a value on the heap and keeps a pointer to it on the stack.
- A type that contains itself needs a `Box`, or its size would have no end.
- A `Box` owns its value: when the box is dropped, the value is freed.

## ideia.md

```md
# `Box<T>`: a value on the heap
- A smart pointer is a struct that acts like a pointer and also owns something. `Box<T>` is the simplest: it keeps a `T` on the heap and a pointer of fixed size on the stack.
- A `Box` owns what it points to. When the `Box` goes out of scope, the value is dropped and its memory is freed, with no call from you.
- `*boxed` follows the pointer to the value. Method calls follow it for you, so you rarely write the `*`.
- The compiler must know the size of every type. An `enum` that holds itself, like a chain link that holds the next link, has no size: error E0072, "recursive type has infinite size".
- `Box<Chain>` has a known size, one pointer, so `Link(u32, Box<Chain>)` fits. The chain grows on the heap, one box per link.
- Other uses: moving a big value without copying its bytes, and `Box<dyn Trait>` when the concrete type is chosen at run time.
- A `Box` is a single owner. To share one value among several owners, see the next chapter.
- See Rust Book ch. 15.1.
```

## box_chain.rs

```rust
use std::mem::size_of;

#[derive(Debug)]
enum Chain {
    Link(u32, Box<Chain>),
    End,
}

fn total(chain: &Chain) -> u32 {
    match chain {
        Chain::Link(coins, rest) => coins + total(rest),
        Chain::End => 0,
    }
}

fn main() {
    let chain = Chain::Link(5, Box::new(Chain::Link(3, Box::new(Chain::End))));
    println!("{}", total(&chain));
    println!("{chain:?}");
    println!("{} {}", size_of::<Box<Chain>>(), size_of::<Chain>());
    let boxed = Box::new(40);
    println!("{}", *boxed + 2);
}
```

```output
8
Link(5, Link(3, End))
8 16
42
```

```notes
5 = "The link holds the next link behind a `Box`, so its size is known: a `u32` and a pointer."
11 = "`rest` is a reference to a `Box<Chain>`, and it is accepted where `&Chain` is expected."
20 = "A `Box<Chain>` is one pointer, 8 bytes on a 64-bit machine; a `Chain` is 16, the `u32` and that pointer."
22 = "`*boxed` reads the `40` behind the box."
```

## endless_chain.rs

```rust
enum Chain {
    Link(u32, Chain),
    End,
}

fn main() {
    let _chain = Chain::End;
}
```

```output
error[E0072]: recursive type `Chain` has infinite size
 --> endless_chain.rs:1:1
  |
1 | enum Chain {
  | ^^^^^^^^^^
2 |     Link(u32, Chain),
  |               ----- recursive without indirection
  |
help: insert some indirection (e.g., a `Box`, `Rc`, or `&`) to break the cycle
  |
2 |     Link(u32, Box<Chain>),
  |               ++++     +

For more information about this error, try `rustc --explain E0072`.
error: could not compile `endless_chain` (bin "endless_chain") due to 1 previous error
```

```notes
2 = "A `Chain` inside a `Chain` inside a `Chain`: the size has no end."
```

# `Rc<T>`: many owners, one value

- `Rc<T>` lets several owners share one value, and a count says how many there are.
- `Rc::clone` copies the pointer and adds one to the count, never the data.
- The value is freed when the count reaches zero. An `Rc` gives read-only access.

## ideia.md

```md
# `Rc<T>`: many owners, one value
- With `Box<T>` there is one owner. When two parts of a program must keep the same value alive, and neither can say which one ends last, use `Rc<T>`, a reference-counting pointer.
- `Rc::new(value)` starts the count at 1. `Rc::clone(&rc)` makes another owner and adds 1. It copies a pointer, not the data, so it is cheap.
- Each `Rc` that goes out of scope takes 1 away. At 0 the value is dropped. `Rc::strong_count(&rc)` shows the number.
- Write `Rc::clone(&a)` instead of `a.clone()`: the long form tells the reader that no data is copied.
- An `Rc<T>` gives only `&T`. Many owners may read, and none may change the value, or the one-writer rule would break. Error E0596 says so.
- `Rc` is for one thread. The compiler refuses to send it to another one; for threads, see `Arc` in the extra chapter.
- See it in Lambdaria: `ContentCache` in `crates/client/src/content.rs` keeps each outline and each lesson as an `Rc<Outline>` or `Rc<LessonView>`. `put_lesson` stores one `Rc` and returns a clone, so the cache and the caller read the same lesson without copying it.
- See Rust Book ch. 15.4.
```

## shared_scroll.rs

```rust
use std::rc::Rc;

fn main() {
    let scroll = Rc::new(String::from("meet at dawn"));
    println!("{}", Rc::strong_count(&scroll));
    let for_scout = Rc::clone(&scroll);
    {
        let for_guard = Rc::clone(&scroll);
        println!("{} {}", Rc::strong_count(&scroll), for_guard.len());
    }
    println!("{}", Rc::strong_count(&scroll));
    drop(for_scout);
    println!("{} {}", Rc::strong_count(&scroll), scroll);
}
```

```output
1
3 12
2
1 meet at dawn
```

```notes
4 = "Count 1: `scroll` is the only owner."
6 = "A clone: the same text, count 2."
8 = "A third owner, inside the braces."
9 = "Count 3. The length is read through the clone."
11 = "The braces ended and `for_guard` was dropped: back to 2."
12 = "`drop` ends `for_scout` early."
13 = "Back to 1. The text is freed only when `scroll` goes too."
```

## rc_read_only.rs

```rust
use std::rc::Rc;

fn main() {
    let roster = Rc::new(vec![String::from("lia")]);
    let copy = Rc::clone(&roster);
    roster.push(String::from("mia"));
    println!("{}", copy.len());
}
```

```output
error[E0596]: cannot borrow data in an `Rc` as mutable
 --> rc_read_only.rs:6:5
  |
6 |     roster.push(String::from("mia"));
  |     ^^^^^^ cannot borrow as mutable
  |
  = help: trait `DerefMut` is required to modify through a dereference, but it is not implemented for `Rc<Vec<String>>`

For more information about this error, try `rustc --explain E0596`.
error: could not compile `rc_read_only` (bin "rc_read_only") due to 1 previous error
```

```notes
6 = "`roster` is shared with `copy`, so the `Rc` gives no `&mut`."
```

# `RefCell<T>`: the borrow rules at run time

- `RefCell<T>` lets you change a value through a shared `&`, and checks the borrow rules at run time.
- `borrow()` and `borrow_mut()` return guards, and each guard is a borrow until it is dropped.
- Break the rule and the program panics instead of failing to compile.

## ideia.md

```md
# `RefCell<T>`: the borrow rules at run time
- The compiler's rule is: many readers or one writer. Sometimes it cannot prove that the rule holds, even though it does. `RefCell<T>` moves the check to run time.
- `cell.borrow()` returns a `Ref<T>` guard, and `cell.borrow_mut()` a `RefMut<T>`. The guard is the borrow: it ends when the guard is dropped.
- This is interior mutability: a method that takes `&self` can still change what is inside a `RefCell`.
- Any number of `borrow()` guards, or one `borrow_mut()` guard, never both.
- Break it and the call panics, with `RefCell already borrowed` or `RefCell already mutably borrowed` as the message. `try_borrow` and `try_borrow_mut` return a `Result` instead.
- A panic in production is a bug the compiler did not catch. Keep guards short: take `borrow_mut()` for one statement.
- `Rc<RefCell<T>>` is a common pair: many owners, and each can change the value.
- See Rust Book ch. 15.5.
```

## door_visits.rs

```rust
use std::cell::RefCell;

struct Door {
    name: String,
    visits: RefCell<Vec<String>>,
}

impl Door {
    fn knock(&self, who: &str) {
        self.visits.borrow_mut().push(who.to_string());
    }
}

fn main() {
    let door = Door { name: String::from("east"), visits: RefCell::new(Vec::new()) };
    door.knock("lia");
    door.knock("mia");
    println!("{}: {:?}", door.name, door.visits.borrow());
    let reading = door.visits.borrow();
    println!("{}", door.visits.try_borrow_mut().is_err());
    println!("{}", reading.len());
}
```

```output
east: ["lia", "mia"]
true
2
```

```notes
5 = "A `RefCell` field: `&self` is enough to change it."
19 = "`reading` stays alive until the end of `main`."
20 = "While it is alive, `try_borrow_mut` gives an error, not a panic."
```

## borrow_twice.rs

```rust
use std::cell::RefCell;

fn main() {
    let ledger = RefCell::new(vec![10, 20]);
    let first = ledger.borrow();
    println!("{}", first.len());
    ledger.borrow_mut().push(30);
    println!("{}", first.len());
}
```

```output
2

thread 'main' panicked at borrow_twice.rs:7:12:
RefCell already borrowed
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
5 = "`first` is a reader that stays alive."
7 = "A writer is requested while a reader exists: panic."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-emprestimo-ocupado.log

{{quiz:c3-incident-1}}

# `Weak<T>`, cycles and `Drop`

- Two `Rc` values that hold each other never reach zero: the memory leaks.
- `Weak<T>` points at a value without owning it.
- `Drop` runs a function when a value is freed.

## ideia.md

```md
# `Weak<T>`, cycles and `Drop`
- The trait `Drop` has one method, `drop`, that runs when a value is freed. It shows the end of a value.
- If `a` holds an `Rc` to `b` and `b` holds an `Rc` to `a`, each count stays at 1 after the variables are gone. Neither value is dropped: a reference cycle.
- A leak is memory that is never freed. Safe Rust allows it, and a server that leaks at each request keeps growing.
- `Rc::downgrade(&rc)` makes a `Weak<T>`. It does not add to the strong count, so it does not keep the value alive.
- `weak.upgrade()` returns an `Option<Rc<T>>`: `Some` if the value is alive, `None` if it was dropped.
- The owning side holds `Rc`, and the way back holds `Weak`: a parent owns its children, a child only knows its parent.
- `drop(value)` drops a value early. A struct's `drop` runs first, and then its fields are dropped.
- See Rust Book ch. 15.3 and 15.6.
```

## back_link.rs

```rust
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Room {
    name: String,
    parent: RefCell<Weak<Room>>,
    doors: RefCell<Vec<Rc<Room>>>,
}

impl Drop for Room {
    fn drop(&mut self) {
        println!("{} closed", self.name);
    }
}

fn room(name: &str) -> Rc<Room> {
    Rc::new(Room {
        name: name.to_string(),
        parent: RefCell::new(Weak::new()),
        doors: RefCell::new(Vec::new()),
    })
}

fn main() {
    let hall = room("hall");
    let cellar = room("cellar");
    *cellar.parent.borrow_mut() = Rc::downgrade(&hall);
    hall.doors.borrow_mut().push(Rc::clone(&cellar));
    println!("{} {}", Rc::strong_count(&cellar), Rc::weak_count(&hall));
    if let Some(up) = cellar.parent.borrow().upgrade() {
        println!("parent: {}", up.name);
    }
    drop(hall);
    println!("{}", cellar.parent.borrow().upgrade().is_none());
}
```

```output
2 1
parent: hall
hall closed
true
cellar closed
```

```notes
6 = "The way up is a `Weak`: it does not own the parent."
29 = "`cellar` has 2 owners; `hall` has 1 weak pointer."
33 = "`hall` has no other owner, so it closes here."
34 = "Now `upgrade` gives `None`, and nothing dangles."
```

## cycle_leak.rs

```rust
use std::cell::RefCell;
use std::rc::Rc;

struct Post {
    name: String,
    next: RefCell<Option<Rc<Post>>>,
}

impl Drop for Post {
    fn drop(&mut self) {
        println!("{} dropped", self.name);
    }
}

fn post(name: &str) -> Rc<Post> {
    Rc::new(Post { name: name.to_string(), next: RefCell::new(None) })
}

fn main() {
    let north = post("north");
    let south = post("south");
    *north.next.borrow_mut() = Some(Rc::clone(&south));
    *south.next.borrow_mut() = Some(Rc::clone(&north));
    println!("{} {}", Rc::strong_count(&north), Rc::strong_count(&south));
    drop(north);
    drop(south);
    println!("end of main");
}
```

```output
2 2
end of main
```

```notes
23 = "Each post now owns the other: a cycle."
26 = "Both counts stay at 1, and no `dropped` line appears."
```

## incidente-ciclo-vazando.log

{{quiz:c4-incident-1}}

# Extra: `Arc`, `Cell`, and when `Rc<RefCell<T>>` is a warning

- `Arc<T>` is `Rc<T>` for threads: its count is atomic.
- `Cell<T>` changes small `Copy` values through `&`, by copying them in and out.
- Many `Rc<RefCell<T>>` in one design often mean that nobody owns the data.

## ideia.md

```md
# Extra: `Arc`, `Cell`, and when `Rc<RefCell<T>>` is a warning
- `Arc<T>` is `Rc<T>` with an atomic count, safe to share between threads. Each clone costs a little more. An `Rc` moved into `thread::spawn` fails with "cannot be sent between threads safely" (E0277).
- `Arc<T>` gives only `&T`, like `Rc`. To change the value from several threads, pair it with a lock: `Arc<Mutex<T>>`.
- `thread::spawn` needs data that the thread owns, so each thread gets its own `Arc::clone`, moved in.
- See it in Lambdaria: `ContentStore::load_active` in `crates/server/src/content/store.rs` returns an `Option<Arc<Catalog>>`, and `AppState` in `crates/server/src/lib.rs` keeps it in the field `catalog`. A request that needs the catalog clones the pointer, never the catalog, and the catalog is freed when the last clone is dropped.
- `Cell<T>` is interior mutability for small `Copy` values: `get` copies the value out and `set` puts a new one in. There is no guard, no panic and no reference into the cell.
- `RefCell<T>` is for bigger values and lets you borrow into them, at the price of the run-time check.
- `Rc<RefCell<T>>` works, but a lot of it is a warning: nobody clearly owns the data, and any code can change it at any time. A double borrow panic is where the design shows.
- Before you reach for it, try one owner that passes `&mut` down, moving the data into the struct that uses it, or sending messages instead of sharing.
- Share mutable data on purpose, in a small place, not as the default.
- See Rust Book ch. 15.4 and 16.3.
```

## arc_counter.rs

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let score = Arc::new(Mutex::new(0));
    let mut workers = Vec::new();
    for round in 1..=3 {
        let score = Arc::clone(&score);
        workers.push(thread::spawn(move || {
            *score.lock().unwrap() += round * 10;
        }));
    }
    for worker in workers {
        worker.join().unwrap();
    }
    println!("{} {}", *score.lock().unwrap(), Arc::strong_count(&score));
}
```

```output
60 1
```

```notes
5 = "A `Mutex` inside an `Arc`: shared, and one writer at a time."
8 = "A new `Arc` for each thread, a clone of the pointer."
9 = "`move` hands that clone to the thread."
10 = "`lock()` lets one thread at a time change the number."
16 = "After the joins only `score` owns the value, so the count is 1 and the sum is 10 + 20 + 30."
```

## cell_flag.rs

```rust
use std::cell::Cell;

struct Lamp {
    lit: Cell<bool>,
    flips: Cell<u32>,
}

impl Lamp {
    fn toggle(&self) {
        self.lit.set(!self.lit.get());
        self.flips.set(self.flips.get() + 1);
    }
}

fn main() {
    let lamp = Lamp { lit: Cell::new(false), flips: Cell::new(0) };
    lamp.toggle();
    lamp.toggle();
    lamp.toggle();
    println!("{} {}", lamp.lit.get(), lamp.flips.get());
}
```

```output
true 3
```

```notes
4 = "A `Cell` holds a small `Copy` value."
9 = "`&self` is enough: no `&mut` is needed."
10 = "`get` copies the value out and `set` writes a new one in: no guard exists."
```

## incidente-rc-na-thread.log

{{quiz:c5-incident-1}}
