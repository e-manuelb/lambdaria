+++
title = "Borrowing and slices"
npc = "Master Lúcia Vista"
hello = [
  "Welcome. Do not take the lantern, borrow it: you may look at it as long as you like, and I keep it.",
  "Today you learn who may read, who may write and for how long, and how to lend a piece of something instead of the whole.",
]
after = "Well lent. You have your eyes and your hands in the right order now."

[techniques.many-readers-or-one-writer]
name = "Many readers or one writer"
desc = "A value may have any number of shared references, or exactly one `&mut`, never both at once. Decide who reads and who writes before you hand out references."

[techniques.slices-not-indexes]
name = "Slices, not indexes"
desc = "Keep a `&str` or a `&[T]` of the part you need, not the numbers that locate it. A slice is a borrow, so the compiler stops the data from changing under it."

[techniques.shorten-the-borrow]
name = "Shorten the borrow"
desc = "A borrow lasts until its last use. Use the reference early, copy the small value out, or take the reference again after the change, and the owner is free sooner."
+++

# Shared references

- `&value` lends a value for reading. The owner keeps it and the loan ends after the last use.
- Any number of shared references to one value can exist at the same time.
- `*r` reaches the value behind a reference, and method calls do it for you.

## ideia.md

```md
# Shared references
- `&value` creates a shared reference: a pointer to a value that someone else owns. Making one is called borrowing.
- A function with a `&T` parameter can read the value but not change it, and it never frees it: the owner does.
- Passing `&value` leaves the owner intact, so it fixes the use after move of the last master without a clone.
- Many shared references to one value can live at the same time, because nobody is changing it.
- A reference is only an address, so handing it around copies the address and never the data.
- `*r` follows the reference to the value. Method calls and `println!` follow it for you.
- The compiler guarantees that a reference never outlives its owner, so a reference is never left dangling.
- See it in Lambdaria: `find_path` and `is_valid_step` in `crates/shared/src/path.rs` take `map: &Map`, so many walks read one map without copying it.
- See Rust Book ch. 4.2.
```

```notes
3 = "A shared reference is a read-only door: look, but do not touch."
```

## shared_refs.rs

```rust
fn total_len(names: &Vec<String>) -> usize {
    names.iter().map(|name| name.len()).sum()
}

fn main() {
    let names = vec![String::from("lia"), String::from("mia")];
    let first = &names;
    let second = &names;
    println!("{} {}", total_len(first), total_len(second));
    println!("{}", names.len());
    println!("{}", first.len() == second.len());
}
```

```output
6 6
2
true
```

```notes
1 = "`&Vec<String>` is a loan: the function reads the list and owns nothing."
7 = "`&names` lends the `Vec`, and `names` stays the owner."
8 = "Any number of shared references can live at the same time."
10 = "The owner is fully usable while it is only lent for reading."
```

## ref_to_number.rs

```rust
fn double(value: &i32) -> i32 {
    *value * 2
}

fn main() {
    let level = 21;
    let r = &level;
    println!("{} {}", double(r), *r);
    println!("{}", *r == level);
    let text = String::from("lia");
    let text_ref = &text;
    println!("{} {}", text_ref.len(), text_ref.to_uppercase());
}
```

```output
42 21
true
3 LIA
```

```notes
2 = "`*value` follows the reference to the number behind it."
12 = "Method calls follow the reference by themselves: no `*` needed."
```

# `&mut`: many readers or one writer

- `&mut value` lends a value for changing, and the owner must be `mut`.
- At any moment a value has many shared references or exactly one `&mut`, never both.
- The compiler checks the rule before the program runs.

## ideia.md

```md
# `&mut`: many readers or one writer
- `&mut value` lends a value for changing. The owner must be declared `mut`, and the parameter has the type `&mut T`.
- While a `&mut` is alive, nothing else may touch the value: no other `&mut` and no `&` either.
- While any `&` is alive, nobody may change the value, not even the owner.
- In one line: many readers or one writer. The compiler checks it before the program runs.
- Why: a reader that sees the value change under its feet reads broken data, and two writers can undo each other.
- A method that takes `&mut self` is a writer for the whole call: calling it while you hold a reference into the same value is an error (E0502 or E0499).
- The error shows both borrows: the first one, and the second that clashes with it.
- See Rust Book ch. 4.2.
```

```panel
kind = "table"
title = "What is allowed at the same time"
header = ["While this is alive", "Other readers", "A writer"]
rows = [
  ["a `&` reference", "yes, any number", "no"],
  ["a `&mut` reference", "no", "no, it is the only one"],
]
```

## one_writer.rs

```rust
fn add_bonus(scores: &mut Vec<u32>, bonus: u32) {
    for score in scores.iter_mut() {
        *score += bonus;
    }
}

fn main() {
    let mut scores = vec![10, 20];
    let a = &scores;
    let b = &scores;
    println!("{} {}", a.len(), b[0]);
    add_bonus(&mut scores, 5);
    println!("{scores:?}");
}
```

```output
2 10
[15, 25]
```

```notes
3 = "`*score` is the number behind the `&mut`: the write goes through it."
9 = "Two readers at once is fine."
12 = "The readers are not used again, so the writer may go in."
```

## two_writers.rs

```rust
fn main() {
    let mut scores = vec![10, 20];
    let first = &mut scores;
    let second = &mut scores;
    first.push(30);
    second.push(40);
    println!("{scores:?}");
}
```

```output
error[E0499]: cannot borrow `scores` as mutable more than once at a time
 --> two_writers.rs:4:18
  |
3 |     let first = &mut scores;
  |                 ----------- first mutable borrow occurs here
4 |     let second = &mut scores;
  |                  ^^^^^^^^^^^ second mutable borrow occurs here
5 |     first.push(30);
  |     ----- first borrow later used here

For more information about this error, try `rustc --explain E0499`.
error: could not compile `two_writers` (bin "two_writers") due to 1 previous error
```

```notes
3 = "The first writer."
4 = "A second writer while the first is still in use: refused."
```

## incidente-leitor-e-escritor.log

{{quiz:c2-incident-1}}

# Where a borrow ends

- A borrow lasts from its creation to its last use, not to the closing brace.
- After that last use the owner is free again.
- A reference used later keeps the loan alive and blocks the change.

## ideia.md

```md
# Where a borrow ends
- A borrow ends after its last use, not at the end of the scope. The compiler follows each use through the code (non-lexical lifetimes).
- So `let biggest = &stock[2];`, one `println!`, then `stock.push(13)` compiles: `biggest` is never used again.
- Read the error from the bottom up: it names the later use that keeps the loan alive.
- To shorten a borrow, use the reference earlier, copy the small value out (`let n = *r;`), or take the reference again after the change.
- A push may move a collection's data, so a reference into it must not live across a push.
- See Rust Book ch. 4.2.
```

```notes
2 = "The borrow ends at the `println!`, so the `push` after it is allowed."
```

## borrow_ends.rs

```rust
fn main() {
    let mut stock = vec![3, 5, 8];
    let total: i32 = stock.iter().sum();
    let biggest = &stock[2];
    println!("biggest {biggest} of {total}");
    stock.push(13);
    println!("{stock:?}");
}
```

```output
biggest 8 of 16
[3, 5, 8, 13]
```

```notes
4 = "A shared borrow of one element starts here."
5 = "Its last use: the loan ends after this line."
6 = "The writer is welcome: no reader is left."
```

## borrow_still_used.rs

```rust
fn main() {
    let mut title = String::from("lia");
    let view = &title;
    title.push_str("-owl");
    println!("{view} {title}");
}
```

```output
error[E0502]: cannot borrow `title` as mutable because it is also borrowed as immutable
 --> borrow_still_used.rs:4:5
  |
3 |     let view = &title;
  |                ------ immutable borrow occurs here
4 |     title.push_str("-owl");
  |     ^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
5 |     println!("{view} {title}");
  |                ---- immutable borrow later used here

For more information about this error, try `rustc --explain E0502`.
error: could not compile `borrow_still_used` (bin "borrow_still_used") due to 1 previous error
```

```notes
4 = "The change comes while `view` is still alive."
5 = "This later use of `view` is what keeps the loan open."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-atribuicao.log

{{quiz:c3-incident-1}}

# Slices

- `&str` and `&[T]` borrow a part of a `String`, an array or a `Vec`: a pointer and a length.
- A slice is a normal borrow, so the owner cannot change while it lives.
- Prefer `&str` and `&[T]` in parameters.

## ideia.md

```md
# Slices
- `&text[0..4]` is a `&str`, and `&values[1..3]` is a `&[T]`: a view of part of the data, made of a pointer and a length.
- A slice is a borrow, so everything from the last chapters applies: the owner cannot change while the slice lives.
- An index kept in a variable has no such protection. If the data changes, the number stays and silently becomes wrong. A slice cannot go stale, because the compiler stops the change.
- In parameters, write `&str` instead of `&String`, and `&[T]` instead of `&Vec<T>`. A `&String`, a literal or an array all fit.
- `[a..b]` panics when the range is out of bounds. `get(a..b)` returns `None` instead.
- See it in Lambdaria: `walk_ms`, `steps_walked` and `tile_after` in `crates/shared/src/path.rs` take `path: &[TilePos]`, so a `Vec`, an array or part of a path all work.
- See Rust Book ch. 4.3.
```

```notes
3 = "A kept index is just a number: nothing tells it the text changed."
```

## first_word.rs

```rust
fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(end) => &text[..end],
        None => text,
    }
}

fn main() {
    let line = String::from("open the gate");
    let word = first_word(&line);
    println!("{word}");
    let middle = &line[5..8];
    println!("{middle} {}", middle.len());
    println!("{}", first_word("lamp"));
}
```

```output
open
the 3
lamp
```

```notes
1 = "The result is a slice of the input: it borrows from `text`."
10 = "`first_word` borrows `line`, and its `&str` result keeps the loan open."
12 = "`[5..8]` counts bytes, and these are all single-byte letters."
14 = "A literal is already a `&str`, so it fits."
```

## vec_slice.rs

```rust
fn sum(values: &[i32]) -> i32 {
    values.iter().sum()
}

fn main() {
    let scores = vec![4, 8, 15, 16, 23, 42];
    println!("{} {}", sum(&scores), sum(&scores[1..3]));
    println!("{:?}", scores.get(4..9));
    println!("{:?}", scores.get(4..6));
    let fixed = [1, 2, 3];
    println!("{}", sum(&fixed));
}
```

```output
108 23
None
Some([23, 42])
6
```

```notes
1 = "`&[i32]` accepts a `Vec`, an array or a part of either."
7 = "`&scores` is the whole `Vec` as a slice, and `&scores[1..3]` is two elements."
8 = "`get` checks the range and returns `None` instead of panicking."
```

## incidente-indices.log

{{quiz:c4-incident-1}}

# Extra: iterator invalidation and split_at_mut

- Looping over a collection borrows it, so changing it inside the loop does not compile.
- Two `&mut` into one slice at once need `split_at_mut`, which hands out two halves that cannot overlap.

## ideia.md

```md
# Iterator invalidation and split_at_mut
- `for item in &queue` holds a shared borrow of `queue` for the whole loop. Pushing inside the loop needs `&mut`, so it does not compile.
- In Java the same idea fails at run time with `ConcurrentModificationException`, and in C++ it can read freed memory. Rust stops it before the program exists.
- Ways out: collect what to add in a second `Vec` and `extend` after the loop, loop over the indexes, or use `retain` to remove while keeping.
- `&mut values[0]` and `&mut values[3]` at once do not compile: the compiler cannot know that the two indexes differ.
- `split_at_mut(mid)` cuts one slice into two `&mut` halves that cannot overlap, and the check is done once, inside the function.
- Many tools of the standard library follow this pattern: a safe signature that makes the borrow rule true, even where the body cannot be proved by the compiler.
- See Rust Book ch. 4.2.
```

```notes
2 = "The loop and the push both want the same `Vec`: one is a reader, the other a writer."
```

## split_halves.rs

```rust
fn main() {
    let mut slots = [1, 2, 3, 4, 5, 6];
    let (left, right) = slots.split_at_mut(3);
    left[0] = right[0] * 10;
    right[2] += left[1];
    println!("{left:?} {right:?}");
    println!("{slots:?}");
}
```

```output
[40, 2, 3] [4, 5, 8]
[40, 2, 3, 4, 5, 8]
```

```notes
3 = "Two `&mut` slices that cannot overlap: the split is checked once."
4 = "Writing to one half while reading the other is allowed."
7 = "After the last use of the halves, `slots` is whole again."
```

## push_in_loop.rs

```rust
fn main() {
    let mut queue = vec![1, 2, 3];
    for item in &queue {
        if *item == 2 {
            queue.push(*item * 10);
        }
    }
    println!("{queue:?}");
}
```

```output
error[E0502]: cannot borrow `queue` as mutable because it is also borrowed as immutable
 --> push_in_loop.rs:5:13
  |
3 |       for item in &queue {
  |       -           ------
  |       |           |
  |       |           immutable borrow occurs here
  |  _____|           immutable borrow later used here
  | |
4 | |         if *item == 2 {
5 | |             queue.push(*item * 10);
  | |             ^^^^^^^^^^^^^^^^^^^^^^ mutable borrow occurs here
6 | |         }
7 | |     }
  | |_____- this for loop borrows `queue` immutably, preventing mutation within its body
  |
  = help: consider using an index-based loop instead, or collecting modifications into a separate collection

For more information about this error, try `rustc --explain E0502`.
error: could not compile `push_in_loop` (bin "push_in_loop") due to 1 previous error
```

```notes
3 = "The loop borrows `queue` for its whole run."
5 = "The push needs `&mut queue` in the middle of that loop."
```
