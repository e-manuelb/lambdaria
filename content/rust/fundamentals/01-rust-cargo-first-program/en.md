+++
title = "From cargo new to a running program"
npc = "Master Cora Ferrugem"
hello = [
  "Welcome to the workshop. Everything here starts with one command and one file.",
  "Let's make a program and learn to read what the compiler tells you.",
]
after = "Good. When the compiler complains, read it slowly. It is usually right."

[techniques.read-the-first-error]
name = "Read the first error first"
desc = "Fix the first message the compiler prints and build again: the next ones are often fallout from the same cause."

[techniques.shadow-instead-of-mut]
name = "Shadow instead of mut"
desc = "When a value only changes shape in steps, a new `let` with the same name keeps it immutable. Use `mut` for a value that really changes in place."

[techniques.cargo-check-first]
name = "cargo check before cargo run"
desc = "`cargo check` runs the compiler's checks without making a binary, so it answers sooner. Run the program when it passes."
+++

# A project with Cargo

- `cargo new` writes a folder with a `Cargo.toml` and a `src/main.rs`.
- The program starts at `fn main`, and `println!` prints a line.
- `cargo run` builds the project and runs it.

## ideia.md

```md
# A project with Cargo
- `cargo new lambda_app` creates the folder, a `Cargo.toml` and `src/main.rs`.
- `Cargo.toml` names the package, its edition and its dependencies.
- A binary starts at `fn main`. The `!` in `println!` marks a macro.
- `cargo run` compiles the project and runs the result.
- The first build adds `Cargo.lock` and a `target/` folder.
- See it in Lambdaria: the root `Cargo.toml` lists the crates, and `crates/server/src/main.rs` holds the server's `main`. See Rust Book ch. 1.
```

```notes
2 = "Cargo also starts a Git repository, unless you are already inside one."
4 = "A macro expands into code while compiling, which is how it checks its format string."
6 = "`target/` is build output. Keep it out of Git; `cargo new` already does."
```

```panel
kind = "table"
title = "What the project holds"
header = ["Path", "Role"]
rows = [
  ["`Cargo.toml`", "package name, edition, dependencies"],
  ["`src/main.rs`", "the entry point, with `fn main`"],
  ["`Cargo.lock`", "the exact versions, after the first build"],
  ["`target/`", "build output"],
]
```

## first_program.rs

```rust
// src/main.rs, the file cargo new writes
fn main() {
    println!("Hello, Lambdaria!");
    println!("2 + 3 = {}", 2 + 3);
}
```

```output
Hello, Lambdaria!
2 + 3 = 5
```

```notes
2 = "Every binary starts in `main`. It takes nothing and returns nothing here."
4 = "Each `{}` takes the next argument and prints it for people to read."
```

# Bindings

- `let` binds a name to a value, and a binding is immutable unless it says `mut`.
- Shadowing is a new `let` with the same name. It may change the type.
- `const` needs a type and a value known at build time.

## ideia.md

```md
# Bindings
- `let` binds a name to a value. It is immutable unless you write `let mut`.
- Changing an immutable binding is a build error, not a surprise at run time.
- Shadowing: a new `let` reuses the name and may change the type.
- A shadow ends with its block, and the outer binding comes back.
- A `const` needs a type, a value known at build time and an UPPER_CASE name.
- See Rust Book ch. 3.
```

```notes
3 = "`mut` changes the value in place. It never changes the type."
4 = "To transform a value in steps, shadow it: each step stays immutable."
6 = "A `const` lives for the whole program and may sit outside any function."
```

```panel
kind = "table"
title = "mut or shadowing"
header = ["Question", "`mut`", "Shadowing"]
rows = [
  ["Same binding?", "yes", "no, a new one"],
  ["Can the type change?", "no", "yes"],
  ["Immutable afterwards?", "no", "yes"],
]
```

## bindings.rs

```rust
const MAX_LIVES: u32 = 3;

fn main() {
    let score = 10;
    let mut lives = MAX_LIVES;
    lives -= 1;

    let score = score * 2;
    {
        let score = "inner";
        println!("block: {score}");
    }
    let label = "level";
    let label = label.len();
    println!("score: {score}, lives: {lives}, label: {label}");
}
```

```output
block: inner
score: 20, lives: 2, label: 5
```

```notes
1 = "The type is required, and the name is UPPER_CASE."
6 = "Allowed only because `lives` was declared with `mut`."
8 = "A new binding named `score`. The old one is hidden, not changed."
10 = "Inside the block, `score` is text. It ends with the block."
14 = "The type changes from text to a number, which `mut` could not do."
```

## armadilha.rs

{{quiz:c2-trap-1}}

# Reading the compiler

- An error has a code, a message, a span and often a `help`.
- Read the first error first, fix it and build again.
- `cargo check` runs the checks and stops before making a binary.

## ideia.md

```md
# Reading the compiler
- An error has a code (`E0384`), a message, a span (`file:line:column`) and often a `help`.
- Read the first error first. Fix it, then build again: the next ones are often fallout from the same cause.
- `rustc --explain E0384` prints a long explanation of that code.
- `cargo check` runs the compiler's checks and stops before making a binary.
- A warning does not stop the build. Treat it as an error that has not happened yet.
- See Rust Book ch. 1.
```

```notes
3 = "Many errors share one root: one wrong declaration can break every line that uses it."
4 = "No binary is written, so it finishes sooner than `cargo build`. Run `cargo run` once it passes."
```

## no_mut.rs

```rust
fn main() {
    let lives = 3;
    lives = lives - 1;
    println!("lives: {lives}");
}
```

```output
error[E0384]: cannot assign twice to immutable variable `lives`
 --> no_mut.rs:3:5
  |
2 |     let lives = 3;
  |         ----- first assignment to `lives`
3 |     lives = lives - 1;
  |     ^^^^^^^^^^^^^^^^^ cannot assign twice to immutable variable
  |
help: consider making this binding mutable
  |
2 |     let mut lives = 3;
  |         +++

For more information about this error, try `rustc --explain E0384`.
error: could not compile `no_mut` (bin "no_mut") due to 1 previous error
```

```notes
3 = "The span points here, and the `help` shows the fix: add `mut`."
```

## two_errors.rs

```rust
fn main() {
    let hpp = 10;
    let bonus = 2;
    println!("{hp}");
    let total = hp + bonus;
    println!("{}", total * 2);
}
```

```output
error[E0425]: cannot find value `hp` in this scope
 --> two_errors.rs:4:16
  |
4 |     println!("{hp}");
  |                ^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
4 |     println!("{hpp}");
  |                  +

error[E0425]: cannot find value `hp` in this scope
 --> two_errors.rs:5:17
  |
5 |     let total = hp + bonus;
  |                 ^^ not found in this scope
  |
help: a local variable with a similar name exists
  |
5 |     let total = hpp + bonus;
  |                   +

For more information about this error, try `rustc --explain E0425`.
error: could not compile `two_errors` (bin "two_errors") due to 2 previous errors
```

```notes
2 = "The root cause: the name was misspelled once, here."
4 = "The first error. Its `help` suggests the name `hpp`."
5 = "The second error has the same cause. Fix the declaration and both go away."
```

## incidente-erros.log

{{quiz:c3-incident-1}}

# Printing

- `{}` prints for people and `{:?}` prints for debugging.
- Width, alignment and precision go after the colon.
- `eprintln!` writes to stderr, not stdout.

## ideia.md

```md
# Printing
- `{}` uses the `Display` format, for people. `{:?}` uses `Debug`, for programmers.
- Arrays have `Debug` only, so `{}` on an array does not compile.
- `{name}` reads a variable. `{who}` with `who = value` names an argument.
- After the colon: `{:>6}` aligns right in 6 columns, `{:<6}` left, `{:^6}` centered, `{:.2}` gives two decimals.
- `println!` writes to stdout. `eprintln!` writes to stderr, the channel for errors and logs.
- Redirecting stdout to a file does not capture stderr.
- See Rust Book ch. 2.
```

```notes
2 = "A type opts in to `Display` by implementing it. The compiler cannot guess how to show an array."
7 = "A pipe or a redirect takes stdout. stderr still reaches the terminal."
```

## formatting.rs

```rust
fn main() {
    let name = "Ada";
    let hp = 7.5;
    let items = ["map", "key"];
    println!("{} has {hp} hp", name);
    println!("{items:?}");
    println!("[{:>6}] [{:<6}] [{:^6}]", name, name, name);
    println!("{:.2} {:08.3}", hp, hp);
    println!("{who} holds {n}", who = name, n = items.len());
    eprintln!("warning: low light");
}
```

```output
Ada has 7.5 hp
["map", "key"]
[   Ada] [Ada   ] [ Ada  ]
7.50 0007.500
Ada holds 2
```

```notes
5 = "`{}` takes the next argument, and `{hp}` reads the variable of that name."
6 = "`:?` asks for the `Debug` format."
7 = "Width 6: aligned right, left and centered."
8 = "Two decimals; then width 8, zero filled, three decimals."
9 = "Named arguments."
10 = "This goes to stderr, so it is not in the output above."
```

## armadilha-display.rs

{{quiz:c4-trap-1}}

## incidente-stdout.log

{{quiz:c4-incident-1}}

# Extra: debug and release

- `cargo build` and `cargo run` make a debug build. `--release` makes an optimized one.
- The binary lands in `target/debug/` or `target/release/`.
- `debug_assert!` runs only in a debug build.

## ideia.md

```md
# Debug and release
- `cargo build` and `cargo run` use the debug profile: fast to compile, slow to run, full of checks.
- `--release` uses the release profile: slower to compile, optimized to run.
- The binary lands in `target/debug/` or in `target/release/`, named after the package.
- `debug_assert!` and the integer overflow checks run only in a debug build. `assert!` runs in both.
- `cfg!(debug_assertions)` tells the code which one it is in.
- Ship the release binary. Measure speed on it, never on a debug one.
- A profile is a set of compiler settings, and a project may define its own.
- See it in Lambdaria: `[profile.wasm-release]` in the root `Cargo.toml` is a profile for the browser client. See Rust Book ch. 1.
```

```notes
4 = "Overflow is the subject of a later master. Here it is enough to know debug checks and release may not."
6 = "A debug binary can be many times slower and much larger than the release one."
8 = "It starts from `release` and changes only what it lists."
```

```panel
kind = "table"
title = "Where each command ends"
header = ["Command", "Profile", "Binary"]
rows = [
  ["`cargo run`", "debug", "`target/debug/`"],
  ["`cargo run --release`", "release", "`target/release/`"],
  ["`cargo check`", "none", "no binary"],
]
```

## profile.rs

```rust
fn main() {
    let lives = 0;
    println!("debug build: {}", cfg!(debug_assertions));
    debug_assert!(lives > 0, "no lives left");
    println!("still running");
}
```

```output
debug build: true

thread 'main' panicked at profile.rs:4:5:
no lives left
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
```

```notes
3 = "`cfg!` is decided at compile time."
4 = "Checked in a debug build, and removed from a release one."
```

## profile_release.rs

```rust
fn main() {
    let lives = 0;
    println!("debug build: {}", cfg!(debug_assertions));
    debug_assert!(lives > 0, "no lives left");
    println!("still running");
}
```

```output
debug build: false
still running
```

```notes
4 = "The same line does nothing here: the check is not in the binary."
```

## incidente-binario.log

{{quiz:c5-incident-1}}
