+++
title = "Clippy, rustfmt and docs"
npc = "Master Vitória Régua"
hello = [
  "Welcome to the Gauge Shed. Nothing leaves here before it has been measured, lined up and inspected, and the same ruler measures every piece, whoever made it.",
  "Today you learn who owns the layout of the code, what the inspector flags and how to answer it, how to write documentation that proves itself, and in what order the gates of a pipeline close.",
]
after = "Well measured. The layout belongs to the tool, every silence has a reason, and the pipeline fails early and cheap."

[techniques.format-and-check]
name = "Format, and check in CI"
desc = "Let `rustfmt` own the layout: run `cargo fmt` before a commit and `cargo fmt --check` in CI, which writes nothing and fails when a file would change."

[techniques.narrow-allow-with-reason]
name = "Allow narrow, with a reason"
desc = "Run Clippy with `-D warnings` in CI and fix what it finds. When one spot really needs a silence, put `expect` or `allow` with a `reason` on the smallest item, never on the whole crate."

[techniques.document-the-contract]
name = "Document the contract"
desc = "Write `///` for what a caller needs and `//!` for the module, with `# Examples`, `# Panics` and `# Errors` where they apply. A doc example is code that the tooling can run."

[techniques.cheap-gates-first]
name = "Cheapest gates first"
desc = "Run the same commands in CI as on your machine, in the order fmt, clippy, test, build, so that a trivial mistake fails in seconds and later gates are skipped."

[techniques.must-use-the-result]
name = "Mark what must not be dropped"
desc = "Put `#[must_use]` with a message on a function or type whose result matters, and ignore a result on purpose only with `let _ =`."
+++

# rustfmt and `--check`

- `rustfmt` decides the layout of the code, so the team does not.
- `cargo fmt` rewrites files, and `cargo fmt --check` only reports and fails.
- Formatting never changes what a program does.

## ideia.md

```md
# rustfmt and `--check`
- An argument about code style costs the team time and teaches nobody anything. `rustfmt` ends it: one tool decides the line breaks, the indentation and the spacing around operators, and the whole project reads the same.
- `cargo fmt` rewrites the files of the package. `cargo fmt --check` writes nothing: it prints the differences it would make and exits with a non-zero code when there are any. That second form is the one CI runs, so a badly formatted commit stops there, and nobody's editor settings matter.
- Formatting never changes what the program means. The first example has one function twice: crammed into a single line, and in the layout `rustfmt` writes. Both give the same number, and only the reader pays for the first one.
- Options go in a `rustfmt.toml` at the root of the project, but the defaults are the common ground between Rust projects. Every option you change is one more difference a newcomer has to learn.
- To protect a layout that carries meaning, such as a table lined up by hand, put `#[rustfmt::skip]` on that one item, as in the second example. Use it rarely: inside the item, the tool is off.
- When you adopt `rustfmt` in an old project, run it once and commit the result alone, so the diff of real changes stays readable.
- See it in Lambdaria: the `Format` step of `.github/workflows/ci.yml` runs `cargo fmt --check` before anything is compiled.
- See Rust Book, appendix D.
```

## same_meaning.rs

```rust
fn total_cramped(prices:&[u32],tax:u32)->u32{let mut sum=0;for price in prices{sum+=price+price*tax/100;}sum}

fn total_tidy(prices: &[u32], tax: u32) -> u32 {
    let mut sum = 0;
    for price in prices {
        sum += price + price * tax / 100;
    }
    sum
}

fn main() {
    let prices = [200, 450, 90];
    println!("cramped: {}", total_cramped(&prices, 10));
    println!("tidy: {}", total_tidy(&prices, 10));
}
```

```output
cramped: 814
tidy: 814
```

```notes
1 = "All in one line, with no spaces: it compiles and runs the same."
3 = "The same function in the layout `rustfmt` writes."
13 = "Both layouts give the same total."
```

## skip_table.rs

```rust
// Lined up by hand on purpose, so `rustfmt` must leave it alone.
#[rustfmt::skip]
const GRID: [[i32; 3]; 3] = [
    [ 1,  0,  0],
    [ 0, -1,  0],
    [ 0,  0, 10],
];

fn main() {
    for (row, line) in GRID.iter().enumerate() {
        let sum: i32 = line.iter().sum();
        println!("row {row}: {line:?} sum {sum}");
    }
}
```

```output
row 0: [1, 0, 0] sum 1
row 1: [0, -1, 0] sum -1
row 2: [0, 0, 10] sum 10
```

```notes
2 = "`#[rustfmt::skip]` turns the tool off for this item only."
4 = "The columns are aligned by hand, which shows the shape of the grid."
```

# Clippy: lints, levels and `allow` with a reason

- Clippy flags code that compiles but is likely wrong or slow.
- Each lint has a level: `allow`, `warn`, `deny` or `forbid`.
- CI uses `-D warnings`, and a silence is narrow, with a reason.

## ideia.md

```md
# Clippy: lints, levels and `allow` with a reason
- Clippy is a linter: checks for code that compiles but is probably wrong, slow or unidiomatic. `cargo clippy` checks the package like `cargo check` and prints its findings next to the compiler's warnings. The first example has three in a few lines.
- Each lint has a level. `allow` stays silent, `warn` prints and the build goes on, `deny` is an error, and `forbid` is a `deny` that no inner `allow` can lift. `correctness` lints are `deny` by default, `style`, `complexity`, `perf` and `suspicious` warn, and `pedantic` and `restriction` are off until you ask.
- In CI, `cargo clippy --all-targets -- -D warnings` turns every warning into an error, so none piles up.
- The usual answer to a lint is to change the code. When one spot truly needs a silence, write `#[expect(clippy::name, reason = "...")]` on the smallest item. Unlike `#[allow]`, an `expect` warns when the lint no longer fires. In the second example, one `expect` works, one is stale (`unfulfilled_lint_expectations`), and the last function has none, so its lint still warns.
- A blanket `#![allow(clippy::all)]` at the top of the crate silences everything, including the lint that would catch your next bug. Silence one lint, on one item, and write why.
- See it in Lambdaria: the `Clippy` steps of `.github/workflows/ci.yml` use `-D warnings`, on three targets.
- See Rust Book, appendix D.
```

## first_warnings.rs

```rust
fn first_free(slots: &[u32]) -> Option<usize> {
    for i in 0..slots.len() {
        if slots[i] == 0 {
            return Some(i);
        }
    }
    None
}

fn main() {
    let shelf: Vec<u32> = vec![4, 0, 7];
    if shelf.len() == 0 {
        println!("empty shelf");
    }
    println!("{:?}", first_free(&shelf));
}
```

```output
warning: the loop variable `i` is used to index `slots`
 --> first_warnings.rs:2:14
  |
2 |     for i in 0..slots.len() {
  |              ^^^^^^^^^^^^^^
  |
note: for this index operation
 --> first_warnings.rs:3:12
  |
3 |         if slots[i] == 0 {
  |            ^^^^^^^^
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_range_loop
  = note: `#[warn(clippy::needless_range_loop)]` on by default
help: consider using an iterator and `.enumerate()`
  |
2 -     for i in 0..slots.len() {
2 +     for (i, <item>) in slots.iter().enumerate() {
  |

warning: manual implementation of `Iterator::find`
 --> first_warnings.rs:2:5
  |
2 | /     for i in 0..slots.len() {
3 | |         if slots[i] == 0 {
4 | |             return Some(i);
... |
7 | |     None
  | |________^ help: replace with an iterator: `(0..slots.len()).find(|&i| slots[i] == 0)`
  |
  = note: you may need to dereference some variables
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#manual_find
  = note: `#[warn(clippy::manual_find)]` on by default

warning: length comparison to zero
  --> first_warnings.rs:12:8
   |
12 |     if shelf.len() == 0 {
   |        ^^^^^^^^^^^^^^^^ help: using `is_empty` is clearer and more explicit: `shelf.is_empty()`
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#len_zero
   = note: `#[warn(clippy::len_zero)]` on by default

warning: `first_warnings` (bin "first_warnings") generated 3 warnings (run `cargo clippy --fix --bin "first_warnings" -p first_warnings -- ` to apply 1 suggestion)
```

```notes
2 = "`needless_range_loop` and `manual_find`: a hand-written search."
12 = "`len_zero`: use `is_empty()`."
```

## expect_with_reason.rs

```rust
#[expect(clippy::len_zero, reason = "the wire format says length 0, not empty")]
fn is_blank(packet: &[u8]) -> bool {
    packet.len() == 0
}

#[expect(clippy::needless_range_loop, reason = "a two-slice loop comes next")]
fn first_zero(slots: &[u32]) -> Option<usize> {
    slots.iter().position(|&slot| slot == 0)
}

fn last_zero(slots: &[u32]) -> Option<usize> {
    return slots.iter().rposition(|&slot| slot == 0);
}

fn main() {
    println!("{}", is_blank(&[]));
    println!("{:?}", first_zero(&[3, 0]));
    println!("{:?}", last_zero(&[0, 5, 0]));
}
```

```output
warning: unneeded `return` statement
  --> expect_with_reason.rs:12:5
   |
12 |     return slots.iter().rposition(|&slot| slot == 0);
   |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#needless_return
   = note: `#[warn(clippy::needless_return)]` on by default
help: remove `return`
   |
12 -     return slots.iter().rposition(|&slot| slot == 0);
12 +     slots.iter().rposition(|&slot| slot == 0)
   |

warning: this lint expectation is unfulfilled
 --> expect_with_reason.rs:6:10
  |
6 | #[expect(clippy::needless_range_loop, reason = "a two-slice loop comes next")]
  |          ^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  = note: a two-slice loop comes next
  = note: `#[warn(unfulfilled_lint_expectations)]` on by default

warning: `expect_with_reason` (bin "expect_with_reason") generated 2 warnings (run `cargo clippy --fix --bin "expect_with_reason" -p expect_with_reason -- ` to apply 1 suggestion)
```

```notes
1 = "One lint, with a reason."
3 = "`len_zero` fires here, and `expect` swallows it."
6 = "No loop any more: the expectation is stale."
12 = "No `expect`: `needless_return` warns."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# rustdoc: `///`, `//!` and examples

- `///` documents the item below, and `//!` the item that holds it.
- A fenced block in a doc comment is an example the tooling can run.
- `# Examples`, `# Panics` and `# Errors` tell a caller what to expect.

## ideia.md

```md
# rustdoc: `///`, `//!` and examples
- Documentation lives next to the code, so it changes with it. `///` documents the item right below it. `//!` documents the item that contains it, usually the module or crate, at the top of the file. Both are Markdown.
- By convention, sections have fixed headings: `# Examples`, `# Panics`, `# Errors` and `# Safety`, each only when it applies. The first example documents that a zero `per_crate` panics.
- Start with a one-sentence summary, then say what a caller needs: what the function takes, returns, and when it fails.
- A fenced code block in a doc comment is a doc example. In a library crate, `cargo test` compiles and runs it, so stale docs break the build. A line that starts with `# ` is compiled but hidden in the page. A binary crate has no doc tests, so the first example repeats the assertion in `main` by hand.
- `cargo doc --open` builds the HTML pages, and a link such as [`split_crates`] points to another item, which rustdoc checks.
- Names of code go in backticks. The `pedantic` lint `clippy::doc_markdown` flags names without them, and the second example turns it on.
- See Rust Book ch. 14.
```

## documented.rs

```rust
//! Shelf arithmetic for the stockroom.
//!
//! Every function here works on whole units.

/// Splits `units` into full crates of `per_crate` and the loose rest.
///
/// # Examples
///
/// ```
/// assert_eq!(split_crates(25, 10), (2, 5));
/// ```
///
/// # Panics
///
/// Panics when `per_crate` is zero.
fn split_crates(units: u32, per_crate: u32) -> (u32, u32) {
    (units / per_crate, units % per_crate)
}

fn main() {
    // The doc example, run by hand: a library would run it with `cargo test`.
    assert_eq!(split_crates(25, 10), (2, 5));
    let (crates, loose) = split_crates(40, 12);
    println!("{crates} crates and {loose} loose");
}
```

```output
3 crates and 4 loose
```

```notes
1 = "`//!` documents the file's own module, here the whole crate."
5 = "A one-sentence summary, with the names in backticks."
9 = "A fenced block is an example the tooling can run."
13 = "The section that says when the function panics."
22 = "The doc example, repeated by hand because a binary has no doc tests."
```

## doc_backticks.rs

```rust
#![warn(clippy::doc_markdown)]

/// Reads the next_slot from the StockRoom and returns it.
fn next_slot(room: &[u32]) -> Option<u32> {
    room.first().copied()
}

fn main() {
    println!("{:?}", next_slot(&[4]));
}
```

```output
warning: item in documentation is missing backticks
 --> doc_backticks.rs:3:15
  |
3 | /// Reads the next_slot from the StockRoom and returns it.
  |               ^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#doc_markdown
note: the lint level is defined here
 --> doc_backticks.rs:1:9
  |
1 | #![warn(clippy::doc_markdown)]
  |         ^^^^^^^^^^^^^^^^^^^^
help: try
  |
3 - /// Reads the next_slot from the StockRoom and returns it.
3 + /// Reads the `next_slot` from the StockRoom and returns it.
  |

warning: item in documentation is missing backticks
 --> doc_backticks.rs:3:34
  |
3 | /// Reads the next_slot from the StockRoom and returns it.
  |                                  ^^^^^^^^^
  |
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#doc_markdown
help: try
  |
3 - /// Reads the next_slot from the StockRoom and returns it.
3 + /// Reads the next_slot from the `StockRoom` and returns it.
  |

warning: `doc_backticks` (bin "doc_backticks") generated 2 warnings (run `cargo clippy --fix --bin "doc_backticks" -p doc_backticks -- ` to apply 2 suggestions)
```

```notes
1 = "Turns on a `pedantic` lint, which is off by default."
3 = "Two names without backticks: one with an underscore, one in CamelCase."
```

## incident-docs.log

{{quiz:c3-incident-1}}

# A CI pipeline: fmt, clippy, test, build

- A pipeline runs your commands in a fixed order on a clean machine.
- Cheap gates go first, and a red gate skips the rest.
- A floating toolchain can turn CI red with no new commit.

## ideia.md

```md
# A CI pipeline: fmt, clippy, test, build
- A pipeline is the commands you would run by hand, in a fixed order, on a clean machine. Four gates: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` and a release build. The first example plays the order with a list, since the runner cannot run real CI.
- Order by cost. The format check needs no compilation, Clippy compiles but makes no code, tests build and run, and the release build is slowest. Cheapest first, and a red gate stops the rest.
- A strict gate is strict in its command: a `cargo clippy` line without `-D warnings` does not fail on warnings, only on deny-level lints and compile errors. The second example finds that line in a pipeline description.
- The toolchain is part of the pipeline. `channel = "stable"` in `rust-toolchain.toml` takes each new release, and new lints with it, so a green branch can turn red with no new commit. An exact version stays put until a pull request changes it.
- See it in Lambdaria: `.github/workflows/ci.yml` runs fmt, Clippy with `-D warnings`, tests, then the release build. Its `rust-toolchain.toml` says `stable`.
- See Rust Book, appendix D.
```

## gate_order.rs

```rust
fn main() {
    let gates = [
        ("fmt --check", true),
        ("clippy -D warnings", false),
        ("test", true),
        ("build --release", true),
    ];
    let mut failed = false;
    for (name, passes) in gates {
        if failed {
            println!("skip  {name}");
        } else if passes {
            println!("pass  {name}");
        } else {
            println!("FAIL  {name}");
            failed = true;
        }
    }
    println!("pipeline: {}", if failed { "red" } else { "green" });
}
```

```output
pass  fmt --check
FAIL  clippy -D warnings
skip  test
skip  build --release
pipeline: red
```

```notes
4 = "Here, clippy is the gate that fails."
10 = "After a failure, the next gates do not run."
```

## read_pipeline.rs

```rust
const PIPELINE: &str = "\
fmt: cargo fmt --check
clippy: cargo clippy --all-targets
test: cargo test --workspace
build: cargo build --release";

fn main() {
    let order = ["fmt", "clippy", "test", "build"];
    let steps: Vec<(&str, &str)> = PIPELINE
        .lines()
        .filter_map(|line| line.split_once(": "))
        .collect();
    for (position, (name, command)) in steps.iter().enumerate() {
        let in_order = order.get(position) == Some(name);
        let strict = *name != "clippy" || command.contains("-D warnings");
        println!("{name}: order {in_order}, strict {strict}");
    }
}
```

```output
fmt: order true, strict true
clippy: order true, strict false
test: order true, strict true
build: order true, strict true
```

```notes
3 = "No `-D warnings`: warnings cannot fail this line."
15 = "Only the clippy step must carry it."
```

## incident-new-lint.log

{{quiz:c4-incident-1}}

# Extra: `#[must_use]` and lint attributes in code

- `#[must_use]` makes the compiler warn when a result is dropped.
- A lint attribute applies to the item below it, and `#![...]` to the whole file.
- An attribute in the source beats the `-D warnings` of CI.

## ideia.md

```md
# Extra: `#[must_use]` and lint attributes in code
- Some results must not be dropped: an error nobody read, a value that was computed and thrown away. `#[must_use]` on a function or a type makes the compiler warn (`unused_must_use`) when a call's result is ignored. `Result` already carries it, which is why ignoring one warns. A message, as in `#[must_use = "..."]`, appears in the warning and says why. The first example has both warnings.
- To ignore a result on purpose, write `let _ = call();`. The reader sees that you decided, and the compiler stays quiet. Do it only when the failure truly does not matter.
- Mark your own functions when dropping the result is almost surely a mistake: a function that returns a new value instead of changing its argument, or a guard that does its job only while alive.
- Lint attributes go on the item they affect: `#[warn(...)]`, `#[allow(...)]`, `#[deny(...)]`, `#[forbid(...)]` and `#[expect(...)]`. With `#!` instead of `#`, as in `#![warn(...)]` at the top of the file, they apply to the whole module or crate. The innermost attribute wins, except against `forbid`, which cannot be lifted.
- An attribute in the source beats a command-line flag. A `#[allow]` on an item stays silent even under `-D warnings`, so a review should read every `allow`. The lint `clippy::allow_attributes_without_reason` flags the ones with no `reason`. The second example turns it on, together with `clippy::unwrap_used`, which warns on each `unwrap`.
- To set levels for a whole project, use the `[lints]` table in `Cargo.toml` (`[lints.clippy]`), or `[workspace.lints]` with `lints.workspace = true` in each member. Then the attributes in the code are left for the rare exception, and each one explains itself.
- See it in Lambdaria: the CI `-D warnings` of `.github/workflows/ci.yml` is what makes each of these warnings fail a build.
```

## must_use_result.rs

```rust
#[must_use = "the stock is gone if you drop it"]
fn take_stock(shelf: &mut Vec<u32>) -> Vec<u32> {
    std::mem::take(shelf)
}

fn parse_count(text: &str) -> Result<u32, std::num::ParseIntError> {
    text.parse()
}

fn main() {
    let mut shelf = vec![4, 7];
    take_stock(&mut shelf);
    parse_count("5");
    let _ = parse_count("x");
    println!("{shelf:?}");
}
```

```output
warning: unused return value of `take_stock` that must be used
  --> must_use_result.rs:12:5
   |
12 |     take_stock(&mut shelf);
   |     ^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: the stock is gone if you drop it
   = note: `#[warn(unused_must_use)]` (part of `#[warn(unused)]`) on by default
help: use `let _ = ...` to ignore the resulting value
   |
12 |     let _ = take_stock(&mut shelf);
   |     +++++++

warning: unused `std::result::Result` that must be used
  --> must_use_result.rs:13:5
   |
13 |     parse_count("5");
   |     ^^^^^^^^^^^^^^^^
   |
   = note: this `Result` may be an `Err` variant, which should be handled
help: use `let _ = ...` to ignore the resulting value
   |
13 |     let _ = parse_count("5");
   |     +++++++

warning: `must_use_result` (bin "must_use_result") generated 2 warnings
```

```notes
1 = "The message appears in the warning and says why the result matters."
12 = "The result of `take_stock` is dropped, so the compiler warns."
13 = "A `Result` is `must_use` already, and `parse_count` returns one."
14 = "`let _ =` ignores the result on purpose, and nothing warns."
```

## lint_scopes.rs

```rust
#![warn(clippy::allow_attributes_without_reason)]
#![warn(clippy::unwrap_used)]

#[allow(dead_code)]
fn old_helper() {}

#[allow(dead_code, reason = "kept for the next release")]
fn spare_helper() {}

fn read_count(text: &str) -> u32 {
    text.parse().unwrap()
}

fn main() {
    println!("{}", read_count("7"));
}
```

```output
warning: `allow` attribute without specifying a reason
 --> lint_scopes.rs:4:1
  |
4 | #[allow(dead_code)]
  | ^^^^^^^^^^^^^^^^^^^
  |
  = help: try adding a reason at the end with `, reason = ".."`
  = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#allow_attributes_without_reason
note: the lint level is defined here
 --> lint_scopes.rs:1:9
  |
1 | #![warn(clippy::allow_attributes_without_reason)]
  |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

warning: used `unwrap()` on a `Result` value
  --> lint_scopes.rs:11:5
   |
11 |     text.parse().unwrap()
   |     ^^^^^^^^^^^^^^^^^^^^^
   |
   = note: if this value is an `Err`, it will panic
   = help: consider using `expect()` to provide a better panic message
   = help: for further information visit https://rust-lang.github.io/rust-clippy/rust-1.100.0/index.html#unwrap_used
note: the lint level is defined here
  --> lint_scopes.rs:2:9
   |
 2 | #![warn(clippy::unwrap_used)]
   |         ^^^^^^^^^^^^^^^^^^^

warning: `lint_scopes` (bin "lint_scopes") generated 2 warnings
```

```notes
1 = "Turns on a lint that flags an `allow` with no `reason`."
2 = "Turns on a lint that flags every `unwrap`."
4 = "This `allow` says nothing about why."
7 = "This `allow` says why, so the lint stays quiet."
11 = "The `unwrap` is flagged."
```

## incident-playlist.log

{{quiz:c5-incident-1}}
