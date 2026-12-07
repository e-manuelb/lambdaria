+++
title = "Lifetimes"
npc = "Master Teodoro Prazo"
hello = [
  "Sit down, and keep an eye on the clock on the wall. Every borrowed thing here has a due date, and the compiler reads it before you do.",
  "Today you learn why a reference may never outlive what it points at, how to say which input a result comes from, and when it is simpler to own.",
]
after = "On time, every one of them. You can now read a lifetime error as a schedule, not as a curse."

[techniques.owner-outlives-reference]
name = "The owner outlives the reference"
desc = "A reference may only be used while its owner is alive. Find where the owner is dropped and where the reference is last used: the second must come first, or the program does not compile."

[techniques.name-the-relation]
name = "Name the relation"
desc = "A lifetime name like `'a` says which inputs the result borrows from, not for how long. Tie the result only to the inputs it really comes from, and let the elision rules do the rest."

[techniques.own-instead-of-borrow]
name = "Own it when borrowing fights"
desc = "When lifetimes pile up, return an owned value, give the struct `String` and `Vec` fields, or move owned data into the thread. The copy costs little, and the signature gets simple."
+++

# A reference cannot outlive its owner

- A value is freed when its owner goes out of scope, and no reference to it may be used after that.
- Such a dangling reference would point at freed memory, so Rust refuses to compile it.
- The compiler compares where the owner is alive with where the reference is used.

## ideia.md

```md
# A reference cannot outlive its owner
- A value is freed when its owner goes out of scope. A reference used after that moment would point at freed memory: a dangling reference.
- C and C++ let you write that and fail at run time. Rust refuses to compile it.
- The lifetime of a reference is the stretch of code where it can still be used. It must fit inside the stretch where the owner is alive.
- Error E0597, "does not live long enough", names where the owner is dropped and the later use of the reference. Read it from the bottom up.
- Ways out: declare the owner in a wider scope, use the reference before the owner ends, or keep an owned copy.
- Lifetimes are checked at compile time and cost nothing at run time.
- See Rust Book ch. 10.3.
```

## owner_outlives.rs

```rust
fn main() {
    let note = String::from("meet at the well");
    let peek = &note;
    println!("{peek}");
    {
        let scratch = String::from("temporary");
        let short = &scratch;
        println!("{short} {}", short.len());
    }
    println!("{}", peek.len());
}
```

```output
meet at the well
temporary 9
16
```

```notes
3 = "`peek` borrows `note`, which lives until the end of `main`."
7 = "`short` borrows `scratch`, which is dropped on line 9."
10 = "`peek` is still valid: its owner is alive."
```

## dangling.rs

```rust
fn main() {
    let outer;
    {
        let inner = String::from("short life");
        outer = &inner;
    }
    println!("{outer}");
}
```

```output
error[E0597]: `inner` does not live long enough
 --> dangling.rs:5:17
  |
4 |         let inner = String::from("short life");
  |             ----- binding `inner` declared here
5 |         outer = &inner;
  |                 ^^^^^^ borrowed value does not live long enough
6 |     }
  |     - `inner` dropped here while still borrowed
7 |     println!("{outer}");
  |                ----- borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `dangling` (bin "dangling") due to 1 previous error
```

```notes
5 = "`outer` borrows `inner`, which lives only inside the braces."
6 = "`inner` is dropped here, and `outer` would point at freed memory."
7 = "This later use of `outer` is what the compiler refuses."
```

## incidente-nao-vive-o-bastante.log

{{quiz:c1-incident-1}}

# `'a` in signatures: a relation, not a duration

- `fn pick<'a>(x: &'a str, y: &'a str) -> &'a str` says: the result borrows from `x` and `y`.
- `'a` is a label that links references. It never makes anything live longer.
- The caller gets the shortest of the linked lifetimes.

## ideia.md

```md
# `'a` in signatures: a relation, not a duration
- When a function returns a reference, the compiler must know which input it comes from, so it can check the caller's use of the result.
- `<'a>` declares a lifetime name, and `&'a str` puts it on a reference. Two references with the same name are linked.
- `fn pick<'a>(primary: &'a str, backup: &'a str) -> &'a str` says: the result borrows from both inputs, and it is valid only while both are alive.
- So `'a` is a relation between lifetimes, not a number of seconds. Writing it never extends the life of any value.
- At the call, `'a` becomes the shorter of the two real lifetimes. Using the result after the shorter owner is gone is the error.
- The body decides what is true: a function that returns `primary` or `backup` borrows from both, and the signature must admit it.
- Never return a reference to a local variable. The local is dropped when the function ends, and no `'a` can save it. Return the owned value instead.
- See Rust Book ch. 10.3.
```

```notes
3 = "A name on its own does nothing. It links the references that carry it."
```

## escolhe_porta.rs

```rust
fn pick<'a>(primary: &'a str, backup: &'a str) -> &'a str {
    if primary.is_empty() { backup } else { primary }
}

fn main() {
    let main_gate = String::from("main gate");
    let side_door = String::from("side door");
    let chosen = pick(&main_gate, &side_door);
    println!("{chosen}");
    println!("{}", pick("", &side_door));
    println!("{main_gate} {side_door}");
}
```

```output
main gate
side door
main gate side door
```

```notes
1 = "`'a` says: the result borrows from both inputs and lasts no longer than either."
2 = "Either input may be returned, so the result is tied to both."
8 = "Both owners are alive, so `chosen` is usable."
10 = "A string literal lives for the whole program, so it fits any `'a`."
```

## duas_vidas.rs

```rust
fn pick<'a>(primary: &'a str, backup: &'a str) -> &'a str {
    if primary.is_empty() { backup } else { primary }
}

fn main() {
    let primary = String::from("main gate");
    let chosen;
    {
        let backup = String::from("side door");
        chosen = pick(&primary, &backup);
    }
    println!("{chosen}");
}
```

```output
error[E0597]: `backup` does not live long enough
  --> duas_vidas.rs:10:33
   |
 9 |         let backup = String::from("side door");
   |             ------ binding `backup` declared here
10 |         chosen = pick(&primary, &backup);
   |                                 ^^^^^^^ borrowed value does not live long enough
11 |     }
   |     - `backup` dropped here while still borrowed
12 |     println!("{chosen}");
   |                ------ borrow later used here

For more information about this error, try `rustc --explain E0597`.
error: could not compile `duas_vidas` (bin "duas_vidas") due to 1 previous error
```

```notes
1 = "One `'a` for both inputs and for the result."
10 = "`chosen` may live only as long as the shorter of `primary` and `backup`."
11 = "`backup` ends here, so `chosen` would dangle."
12 = "The later use that fails."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# The elision rules

- Most signatures need no `'a`: the compiler fills it in by three fixed rules.
- One reference input: the output borrows from it. A `&self` method: from `self`.
- Anything else, such as two inputs and no `&self`: write the lifetime.

## ideia.md

```md
# The elision rules
- You rarely write `'a` because the compiler fills it in by three rules, applied in this order.
- Rule 1: each reference parameter gets its own lifetime.
- Rule 2: if there is exactly one input lifetime, the output gets it. `fn first_part(text: &str) -> &str` is `fn first_part<'a>(text: &'a str) -> &'a str`.
- Rule 3: in a method with `&self` or `&mut self`, the output gets the lifetime of `self`, even if other references come in.
- If the output is still unknown after the rules, the compiler stops with E0106, "missing lifetime specifier", and suggests where to name one.
- The rules only write what you would have written. Where they guess wrong, write the lifetime yourself.
- A function with no reference input has nothing to lend: return an owned value, or `&'static str` for a literal.
- See Rust Book ch. 10.3.
```

## elisao.rs

```rust
fn first_part(text: &str) -> &str {
    text.split('-').next().unwrap_or(text)
}

struct Gate {
    name: String,
}

impl Gate {
    fn label(&self, _prefix: &str) -> &str {
        &self.name
    }
}

fn main() {
    let code = String::from("north-gate-7");
    println!("{}", first_part(&code));
    let gate = Gate { name: String::from("north") };
    println!("{}", gate.label("gate:"));
}
```

```output
north
north
```

```notes
1 = "One reference in, one out: rule 2 links them, and no `'a` is written."
10 = "A `&self` method: rule 3 ties the output to `self`, not to `_prefix`."
```

## duas_entradas.rs

```rust
fn pick(primary: &str, backup: &str) -> &str {
    if primary.is_empty() { backup } else { primary }
}

fn main() {
    println!("{}", pick("", "side door"));
}
```

```output
error[E0106]: missing lifetime specifier
 --> duas_entradas.rs:1:41
  |
1 | fn pick(primary: &str, backup: &str) -> &str {
  |                  ----          ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `primary` or `backup`
help: consider introducing a named lifetime parameter
  |
1 | fn pick<'a>(primary: &'a str, backup: &'a str) -> &'a str {
  |        ++++           ++               ++          ++

For more information about this error, try `rustc --explain E0106`.
error: could not compile `duas_entradas` (bin "duas_entradas") due to 1 previous error
```

```notes
1 = "Two reference inputs and no `&self`: no rule can say which one the result borrows from."
```

## incidente-vida-ambigua.log

{{quiz:c3-incident-1}}

# Structs that hold references

- A struct with a `&str` field needs a lifetime parameter: `struct Clue<'a>`.
- The struct cannot outlive the text its field points into.
- When that gets in the way, make the field a `String`.

## ideia.md

```md
# Structs that hold references
- A reference field needs a name for its lifetime: `struct Clue<'a> { place: &'a str }`. It says a `Clue` cannot outlive the text it points into.
- In the `impl`, write `impl Clue<'_>` when you do not need to name it again, or `impl<'a> Clue<'a>` when a method does.
- Borrowing is cheap: no copy and no allocation. It suits short-lived views, like a parser that returns pieces of its input.
- The price is that the struct is tied to the owner of the text: it cannot be returned from the function that made the text, nor stored for later.
- An owned struct, with `String` and `Vec` fields, has no lifetime parameter and can go anywhere. One `to_string()` usually costs less than the code you write to avoid it.
- If lifetime errors grow after each fix, stop adding `'a` and ask whether the data should be owned.
- See Rust Book ch. 10.3.
```

```notes
7 = "More `'a` after every fix is the sign to own the data."
```

## pista_emprestada.rs

```rust
struct Clue<'a> {
    place: &'a str,
    hint: &'a str,
}

impl Clue<'_> {
    fn describe(&self) -> String {
        format!("{}: {}", self.place, self.hint)
    }
}

fn main() {
    let log = String::from("cellar|a lamp hangs low");
    let (place, hint) = log.split_once('|').unwrap();
    let clue = Clue { place, hint };
    println!("{}", clue.describe());
    println!("{}", log.len());
}
```

```output
cellar: a lamp hangs low
23
```

```notes
1 = "`'a` is a parameter of the struct: a `Clue` cannot outlive its text."
14 = "`place` and `hint` are slices of `log`, not copies."
17 = "`log` is only read here, so the loan is fine. Changing it would not be."
```

## pista_dona.rs

```rust
struct Clue {
    place: String,
    hint: String,
}

fn load(log: &str) -> Clue {
    let (place, hint) = log.split_once('|').unwrap();
    Clue { place: place.to_string(), hint: hint.to_string() }
}

fn main() {
    let clue = {
        let log = String::from("cellar|a lamp hangs low");
        load(&log)
    };
    println!("{}: {}", clue.place, clue.hint);
}
```

```output
cellar: a lamp hangs low
```

```notes
2 = "`String` owns its text, so the struct needs no lifetime parameter."
8 = "`to_string` copies the text out of the borrowed input."
15 = "`log` is dropped here, and `clue` is fine: it owns what it holds."
```

## incidente-refatoracao.log

{{quiz:c4-incident-1}}

# Extra: `'static` and `spawn`

- `&'static` means the reference may live for the whole program. String literals are `&'static str`.
- `T: 'static` means the type holds no borrowed data of a shorter life. An owned `String` qualifies.
- `thread::spawn` and `tokio::spawn` need `'static` because the new work may outlive the function that started it.

## ideia.md

```md
# `'static` and `spawn`
- `&'static str` is a reference that is valid for the whole run of the program. A string literal is one: the text is stored inside the program itself.
- A bound `T: 'static` is different: it does not say the value lives forever, it says the type contains no references that could expire. A `String`, a `Vec<u32>` or a struct of owned fields all pass.
- `thread::spawn` and `tokio::spawn` ask for `'static` closures or futures: the new work may keep running after the function that spawned it has returned, so it cannot hold references to that function's locals.
- Error E0373 ("closure may outlive the current function") or E0521 ("borrowed data escapes") is the compiler enforcing that. The help text suggests `move`.
- `move` hands the captured variables to the closure. To keep using the data, `clone()` it first, or share it with an `Arc` clone.
- `thread::scope` is the other way: threads inside the scope are joined before it ends, so they may borrow.
- Do not fix a `'static` error by leaking memory or making a global. Move owned data in.
- See it in Lambdaria: in `crates/server/src/rooms.rs`, `leave` makes `Arc::clone(self)` before `tokio::spawn(async move { ... })`, so the delayed task owns its handle and borrows nothing.
- See Rust Book ch. 10.3 and 16.1.
```

```notes
3 = "`'static` here is about what the type holds, not how long the value lives."
```

## estatico_e_dono.rs

```rust
use std::thread;

fn banner() -> &'static str {
    "Lambdaria"
}

fn main() {
    let title = banner();
    let names = vec![String::from("lia"), String::from("mia")];
    let worker = thread::spawn(move || format!("{title}: {}", names.join("+")));
    println!("{}", worker.join().unwrap());
}
```

```output
Lambdaria: lia+mia
```

```notes
3 = "A literal is stored in the program, so `&'static str` is safe to return."
10 = "`move` gives `names` to the thread. `title` is `'static` and `names` is owned, so `spawn` accepts it."
```

## spawn_empresta.rs

```rust
use std::thread;

fn main() {
    let names = vec![String::from("lia"), String::from("mia")];
    let worker = thread::spawn(|| println!("{}", names.len()));
    worker.join().unwrap();
}
```

```output
error[E0373]: closure may outlive the current function, but it borrows `names`, which is owned by the current function
 --> spawn_empresta.rs:5:32
  |
5 |     let worker = thread::spawn(|| println!("{}", names.len()));
  |                                ^^                ----- `names` is borrowed here
  |                                |
  |                                may outlive borrowed value `names`
  |
note: function requires argument type to outlive `'static`
 --> spawn_empresta.rs:5:18
  |
5 |     let worker = thread::spawn(|| println!("{}", names.len()));
  |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
help: to force the closure to take ownership of `names` (and any other referenced variables), use the `move` keyword
  |
5 |     let worker = thread::spawn(move || println!("{}", names.len()));
  |                                ++++

For more information about this error, try `rustc --explain E0373`.
error: could not compile `spawn_empresta` (bin "spawn_empresta") due to 1 previous error
```

```notes
5 = "The closure only borrows `names`, but the thread may outlive `main`'s variables."
```

## incidente-fio.log

{{quiz:c5-incident-1}}
