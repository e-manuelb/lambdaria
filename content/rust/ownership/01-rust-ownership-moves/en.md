+++
title = "Ownership and moves"
npc = "Master Caio Chaveiro"
hello = [
  "Come in, and mind the keys. Every value in Rust has exactly one keyholder, and the compiler counts the keys.",
  "Today you learn who holds what, what happens when a key changes hands, and when the door locks by itself.",
]
after = "Good. One keyholder per value, and you never have to hunt for a leak again."

[techniques.moved-means-gone]
name = "Moved means gone"
desc = "After a move, the old name holds nothing. Use the new owner, take the value back from the function that returns it, or clone on purpose when you need two."

[techniques.borrow-instead-of-clone]
name = "Borrow instead of clone"
desc = "When code only needs to read, pass a reference (`&str`, `&String`) and keep the owner. A clone allocates and copies the data every time, so it does not belong in a hot loop."

[techniques.copy-only-for-plain-data]
name = "`Copy` only for plain data"
desc = "Let a type be `Copy` only when its whole value is a few plain bytes, like numbers and points. A type that owns heap data is moved or cloned, never copied silently."
+++

# Stack and heap, String and &str

- The stack holds values of a fixed size, such as numbers. The heap holds data that can grow, such as text.
- A `String` owns its text on the heap. A `&str` only looks at text that someone else owns.
- Every value has one owner, and the value is dropped when its owner goes out of scope.

## ideia.md

```md
# Stack and heap, String and &str
- The stack holds values of a fixed size, such as numbers, `bool` and `char`. It is fast, and a function's values vanish when it returns.
- The heap holds data that can grow, such as text. A value there is reached through a pointer, and someone must free it.
- A `String` is a small value on the stack (pointer, length, capacity) that points to its text on the heap. It owns that text.
- A `&str` is a borrowed view: a pointer and a length into text that lives elsewhere, such as a literal or a `String`. It owns nothing.
- One rule frees the heap for you: every value has exactly one owner, and when the owner goes out of scope, the value is dropped.
- For a parameter that only reads text, prefer `&str`: it takes a literal and a `&String` alike.
- See it in Lambdaria: `folder_name`, called by `load_tree` in `crates/content/src/lesson.rs`, takes a borrowed folder path and returns the folder's name as an owned `String`, using `into_owned()`. `load_tree` also stores `root.to_path_buf()`, an owned copy of the path, in the tree it returns.
- See Rust Book ch. 4.
```

```notes
5 = "No garbage collector runs behind the scenes: the owner's scope decides when the heap is freed."
```

```panel
kind = "table"
title = "Where each value lives"
header = ["Value", "On the stack", "Elsewhere"]
rows = [
  ["`u32`", "the number itself", "nothing"],
  ["`String`", "pointer, length, capacity", "the text, on the heap"],
  ["`&str`", "pointer and length", "the text, owned by someone else"],
]
```

## stack_and_heap.rs

```rust
// The number lives on the stack. The text of a String lives on the heap.
fn main() {
    let level: u32 = 7;
    let mut name = String::from("lia");
    name.push_str("-the-owl");
    println!("{level} {name}");
    println!("{} {}", name.len(), name.capacity() >= name.len());
    let copy = level;
    println!("{level} {copy}");
}
```

```output
7 lia-the-owl
11 true
7 7
```

```notes
4 = "`String::from` allocates the text on the heap, and `name` owns it."
5 = "The text grows, so the heap block may grow: only a `String` can do that."
7 = "The capacity is how many bytes fit before the next growth."
```

## text_kinds.rs

```rust
fn shout(text: &str) -> String {
    text.to_uppercase()
}

fn main() {
    let owned = String::from("lia");
    let literal = "mia";
    println!("{}", shout(&owned));
    println!("{}", shout(literal));
    println!("{}", shout(&owned[1..]));
    println!("{owned}");
}
```

```output
LIA
MIA
IA
lia
```

```notes
8 = "`&owned` lends the `String` for the call, and `owned` is still the owner."
```

# Moves

- `let b = a;` with a `String` moves the value: `b` is the owner, and `a` is gone.
- Passing a `String` to a function moves it too, and the function drops it at its end.
- Using a name after its value moved is a compile error.

## ideia.md

```md
# Moves
- Assigning a `String` to another variable does not copy the text. The ownership moves, and the old variable can no longer be used.
- If two names owned the text, both would free it: moves keep one owner per value.
- Passing a value to a function moves it into the parameter, and the text is dropped when the function ends.
- A function can give ownership back by returning the value: `let name = shout(name);`.
- Using a moved name is error E0382. The message shows where the value moved and where you used it.
- Two fixes: let the function borrow (the next master), or `clone` the value on purpose when you need two.
- See Rust Book ch. 4.
```

```notes
5 = "Read the whole message: it names the variable, the move and the later use."
```

## move_into_call.rs

```rust
fn consume(text: String) -> usize {
    println!("consume got {text}");
    text.len()
}

fn main() {
    let first = String::from("lia");
    let second = first;
    println!("second is {second}");
    let size = consume(second);
    println!("size {size}");
}
```

```output
second is lia
consume got lia
size 3
```

```notes
8 = "The move: `first` cannot be used from here on."
10 = "The value moves into the parameter."
```

## after_move.rs

```rust
fn consume(text: String) -> usize {
    text.len()
}

fn main() {
    let name = String::from("lia");
    let size = consume(name);
    println!("{name} has {size} letters");
}
```

```output
error[E0382]: borrow of moved value: `name`
 --> after_move.rs:8:16
  |
6 |     let name = String::from("lia");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     let size = consume(name);
  |                        ---- value moved here
8 |     println!("{name} has {size} letters");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `consume` to borrow instead if owning the value isn't necessary
 --> after_move.rs:1:18
  |
1 | fn consume(text: String) -> usize {
  |    -------       ^^^^^^ this parameter takes ownership of the value
  |    |
  |    in this function
help: consider cloning the value if the performance cost is acceptable
  |
7 |     let size = consume(name.clone());
  |                            ++++++++

For more information about this error, try `rustc --explain E0382`.
error: could not compile `after_move` (bin "after_move") due to 1 previous error
```

```notes
8 = "`name` holds nothing here, so the compiler refuses the line."
```

## incidente-uso-apos-mover.log

{{quiz:c2-incident-1}}

# Copy and Clone

- Plain data, such as numbers and small structs of numbers, is `Copy`: assignment duplicates the bytes and both names stay valid.
- A `String` is not `Copy`. `.clone()` makes a real second copy, on purpose.
- A clone allocates and copies every byte, so its cost grows with the data.

## ideia.md

```md
# Copy and Clone
- A `Copy` type is duplicated with a byte copy on every assignment or call, and the old name stays valid. Numbers, `bool` and `char` are `Copy`.
- A type is `Copy` only if all its parts are, so a type with heap data, such as a `String`, never is.
- `#[derive(Clone, Copy)]` asks the compiler to write both for a struct of plain fields.
- `Clone` is the explicit copy: `.clone()` builds an independent value with its own heap data.
- A clone costs the size of the data: cloning 1,000 bytes five times copies 5,000 bytes and allocates five times.
- Clone to keep two owners on purpose. If the code only reads, pass a reference and clone nothing. Inside a loop, a clone repeats on every pass.
- See Rust Book ch. 4.
```

```notes
3 = "Without `Copy`, the struct would move on assignment, like a `String`."
5 = "The cost is in the clone, and you can see it in the code."
```

## copy_and_clone.rs

```rust
#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{} {} {} {}", a.x, a.y, b.x, b.y);
    let name = String::from("lia");
    let mut twin = name.clone();
    twin.push('!');
    println!("{name} {twin}");
}
```

```output
1 2 1 2
lia lia!
```

```notes
9 = "The assignment copies two numbers, and `a` stays valid."
12 = "`clone` made an independent `String`: the twin changes, `name` does not."
```

## clone_cost.rs

```rust
fn main() {
    let buffer = "x".repeat(1000);
    let mut copied = 0;
    for _ in 0..5 {
        let own = buffer.clone();
        copied += own.len();
    }
    println!("bytes copied: {copied}");
    println!("bytes in the buffer: {}", buffer.len());
}
```

```output
bytes copied: 5000
bytes in the buffer: 1000
```

```notes
8 = "Five passes copied 5,000 bytes, and the original never changed."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-memoria.log

{{quiz:c3-incident-1}}

# Drop and RAII

- When an owner goes out of scope, Rust calls `drop` on the value and frees what it owns.
- Values drop in the reverse order of creation, and a moved value is dropped only by its new owner.
- RAII: a file, a lock or a connection is released by a `Drop` at the end of its scope.

## ideia.md

```md
# Drop and RAII
- The compiler inserts the drop at the closing brace of the owner's scope. You never call a destructor by hand.
- You can run code at that moment by implementing `Drop` with a `drop(&mut self)` method.
- With several locals in one scope, the last one created is the first one dropped.
- A moved value is dropped once, by its new owner: after a call, that is the end of the callee.
- `drop(value)` ends a value early: it moves the value into `drop`, which ends right there.
- RAII: the owner of a file, a lock or a connection gives it back in its `Drop`, so a closed door is never forgotten.
- A guard held to the end of a long function keeps its resource busy: end it early with `drop`, or put it in an inner block.
- See Rust Book ch. 4.
```

```notes
3 = "Like a stack of plates: the last one placed is the first one taken."
```

## drop_order.rs

```rust
struct Tag {
    name: String,
}

impl Drop for Tag {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn main() {
    let _a = Tag { name: String::from("a") };
    let _b = Tag { name: String::from("b") };
    {
        let _inner = Tag { name: String::from("inner") };
        println!("inside the block");
    }
    let early = Tag { name: String::from("early") };
    drop(early);
    println!("end of main");
}
```

```output
inside the block
drop inner
drop early
end of main
drop b
drop a
```

```notes
17 = "`_inner` is dropped at the closing brace of the block."
21 = "`_b` and `_a` are dropped now, in this order."
```

## raii_scope.rs

```rust
struct Connection {
    id: u32,
}

impl Drop for Connection {
    fn drop(&mut self) {
        println!("close connection {}", self.id);
    }
}

fn run_query(conn: Connection) {
    println!("query on {}", conn.id);
}

fn main() {
    let conn = Connection { id: 1 };
    run_query(conn);
    println!("back in main");
    let _kept = Connection { id: 2 };
    println!("main ends");
}
```

```output
query on 1
close connection 1
back in main
main ends
close connection 2
```

```notes
13 = "The end of `run_query` closes connection 1, before `main` goes on."
```

## incidente-conexao.log

{{quiz:c4-incident-1}}

# Extra: ownership through functions, structs and Vec

- A struct owns its fields, and a `Vec` owns its elements: dropping the struct drops all of them.
- Pushing a `String` into a `Vec` moves it in. A `for` over a `Vec` moves the elements out and consumes the `Vec`.
- A function can take a struct by value and return it, to hand the ownership back.

## ideia.md

```md
# Ownership through functions, structs and Vec
- A struct owns its fields, and a `Vec<String>` owns its strings. When the owner is dropped, everything inside is dropped with it.
- `items.push(item)` moves `item` into the `Vec`: from then on the `Vec` owns it.
- `for item in items` calls `into_iter()`, which moves each element out and consumes the `Vec`. After the loop, `items` is gone.
- A function that takes `mut player: Player` and returns `player` borrows nothing: it receives ownership and gives it back, so the caller writes `let player = add_item(player, item);`.
- You can move one field out of a struct, such as `let name = player.name;`. The other fields stay usable, but the struct as a whole does not, unless the type has a `Drop` impl, which forbids this.
- When a loop only needs to read the elements, pass a reference to the `Vec`: that is the next master.
- See it in Lambdaria: `ContentTree` in `crates/content/src/lesson.rs` owns its `root` path and its tracks, so dropping the tree frees them all.
- See Rust Book ch. 4.
```

```notes
2 = "Ownership moves into the `Vec`, so the pushed variable cannot be used after the push."
3 = "The error says that `into_iter` took the `Vec` by value: the help text points to it."
5 = "A partial move: only that field is gone."
```

## owned_parts.rs

```rust
struct Player {
    name: String,
    items: Vec<String>,
}

fn add_item(mut player: Player, item: String) -> Player {
    player.items.push(item);
    player
}

fn main() {
    let player = Player { name: String::from("lia"), items: Vec::new() };
    let player = add_item(player, String::from("lamp"));
    let player = add_item(player, String::from("key"));
    let name = player.name;
    println!("{name} carries {}", player.items.len());
    for item in player.items {
        println!("- {item}");
    }
}
```

```output
lia carries 2
- lamp
- key
```

```notes
6 = "The player moves in, grows, and moves out again."
13 = "The returned value is the new owner. The shadowed `player` is the same player."
15 = "A partial move: `name` is out of the struct."
16 = "`player.items` is still usable."
17 = "The loop moves each item out of the `Vec`."
```

## moved_by_loop.rs

```rust
fn main() {
    let items = vec![String::from("lamp"), String::from("key")];
    for item in items {
        println!("{item}");
    }
    println!("{}", items.len());
}
```

```output
error[E0382]: borrow of moved value: `items`
 --> moved_by_loop.rs:6:20
  |
2 |     let items = vec![String::from("lamp"), String::from("key")];
  |         ----- move occurs because `items` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     for item in items {
  |                 ----- `items` moved due to this implicit call to `.into_iter()`
...
6 |     println!("{}", items.len());
  |                    ^^^^^ value borrowed here after move
  |
note: the `for` loop is desugared into a call to `std::iter::IntoIterator::into_iter`, which takes ownership of the receiver `self`, which moves `items`
 --> /rustc/20ddd01716a87c0fcf06ae4752d85a4abc15bcdf/library/core/src/iter/traits/collect.rs:312:17
help: consider iterating over a slice of the `Vec<String>`'s content to avoid moving into the `for` loop
  |
3 |     for item in &items {
  |                 +

For more information about this error, try `rustc --explain E0382`.
error: could not compile `moved_by_loop` (bin "moved_by_loop") due to 1 previous error
```

```notes
3 = "The `for` consumes `items`."
6 = "`items` was moved by the loop: it is gone."
```
