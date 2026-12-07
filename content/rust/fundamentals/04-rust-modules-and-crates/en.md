+++
title = "Modules and crates"
npc = "Master Lia Estante"
hello = [
  "Welcome to the stacks. A project is a shelf, and every shelf has a label and a door.",
  "Today you learn where code lives, who may walk in, and what you hand out to the people outside.",
]
after = "Good. Show only what others need, and the rest of the shelf is yours to rearrange."

[techniques.private-fields-with-a-constructor]
name = "Private fields with a constructor"
desc = "Keep the fields of a struct private and build the value through a function that checks the rules. Outside code cannot break what only the struct's own functions can change."

[techniques.narrowest-visibility]
name = "The narrowest visibility"
desc = "Start private and widen only as far as needed: `pub(super)` for the parent, `pub(crate)` for the crate, `pub` only for what other crates must call. A widened item is a promise."

[techniques.reexport-with-pub-use]
name = "Re-export with `pub use`"
desc = "Keep the internal layout private and expose the useful items at a short path with `pub use`. The files can move later and the callers' paths stay the same."
+++

# Packages and crates

- A package is what `cargo new` makes: a `Cargo.toml` and the code it describes.
- A crate is what the compiler builds, either a binary or a library.
- `src/main.rs` is the root of the binary crate, and `src/lib.rs` is the root of the library crate.

## ideia.md

```md
# Packages and crates
- A package is a `Cargo.toml` plus the code it describes. A crate is one unit the compiler builds.
- A binary crate has a `fn main`. A library crate has none: other crates call it.
- `src/main.rs` is the root of the package's binary. `src/lib.rs` is the root of its library.
- A package has at most one library and as many binaries as you want: one per file in `src/bin/`.
- The crate name is the package name with each `-` turned into `_`.
- A binary can use the library of its own package by that name, like any other dependency.
- See it in Lambdaria: `crates/server` has a `lib.rs` and a `main.rs`, and `main.rs` imports `lambdaria_server`. The root `Cargo.toml` joins three game packages in a workspace (ADR 001), and `crates/shared/src/lib.rs` is the library both sides depend on.
- See Rust Book ch. 7 and 14.
```

```notes
3 = "The file name decides the role. No `[[bin]]` entry is needed for these defaults."
5 = "In `Cargo.toml` the package is `lambdaria-shared`. In code, the crate is `lambdaria_shared`."
6 = "Splitting a package into a thin `main.rs` and a library makes the logic testable and reusable."
```

```panel
kind = "table"
title = "Where each crate starts"
header = ["File", "Crate it makes"]
rows = [
  ["`src/main.rs`", "the package's binary"],
  ["`src/lib.rs`", "the package's library"],
  ["`src/bin/tool.rs`", "one more binary, named `tool`"],
]
```

## crate_roles.rs

```rust
// src/bin/crate_roles.rs: a file with a main is the root of a binary crate
fn main() {
    println!("crate: {}", module_path!());
    println!("binary: {}", env!("CARGO_BIN_NAME"));
}
```

```output
crate: crate_roles
binary: crate_roles
```

```notes
3 = "`module_path!()` gives the path of the current module. At the root, that is the crate name."
4 = "Cargo sets `CARGO_BIN_NAME` while it builds a binary, and `env!` reads it at compile time."
```

# Modules, files and paths

- `mod name { ... }` makes a module inside the file. `mod name;` loads it from another file.
- A path names an item: `crate::` starts at the root, `super::` goes to the parent.
- A module is a name, so a file that nobody declares with `mod` is never compiled.

## ideia.md

```md
# Modules, files and paths
- `mod shop { ... }` declares a module in the same file. `mod shop;` loads it from `shop.rs` or `shop/mod.rs`.
- The module tree starts at the crate root, and each `mod` is a branch. A file nobody declares is not part of the tree.
- An absolute path starts with `crate::`. A relative path starts from the current module.
- `super::` goes one module up, like `..` in a folder path, and `self::` is the current module.
- Without a path or a `use`, a name in another module is not in scope.
- See it in Lambdaria: `crates/shared/src/lib.rs` lists one `pub mod` per file in `src/`, such as `chat` and `lang`. See Rust Book ch. 7.
```

```notes
2 = "Forgetting the `mod` line is a classic: the file is there, but the compiler never reads it."
3 = "Absolute paths survive moving the caller to another module. Relative ones survive moving both."
```

```panel
kind = "table"
title = "Where `mod` looks for the code"
header = ["Declaration", "File"]
rows = [
  ["`mod shop;` in `src/lib.rs`", "`src/shop.rs` or `src/shop/mod.rs`"],
  ["`mod cart;` in `src/shop.rs`", "`src/shop/cart.rs`"],
]
```

## paths.rs

```rust
// A real crate would put each mod in its own file; one file keeps this runnable.
mod shop {
    pub fn price(units: u32) -> u32 {
        units * unit_price()
    }

    fn unit_price() -> u32 {
        8
    }

    pub mod cart {
        pub fn total(units: u32) -> u32 {
            super::price(units) + crate::fee()
        }
    }
}

fn fee() -> u32 {
    3
}

fn main() {
    println!("{}", shop::price(4));
    println!("{}", shop::cart::total(4));
    println!("{}", crate::shop::cart::total(1));
}
```

```output
32
35
11
```

```notes
5 = "A call by short name: `unit_price` lives in the same module."
12 = "`super::price` climbs from `cart` to `shop`. `crate::fee` starts at the root."
23 = "Relative path, from the root where `main` is."
25 = "The same function with an absolute path."
```

## no_path.rs

```rust
mod shop {
    pub fn price(units: u32) -> u32 {
        units * 8
    }
}

fn main() {
    println!("{}", price(4));
}
```

```output
error[E0425]: cannot find function `price` in this scope
 --> no_path.rs:8:20
  |
8 |     println!("{}", price(4));
  |                    ^^^^^ not found in this scope
  |
help: consider importing this function
  |
1 + use crate::shop::price;
  |

For more information about this error, try `rustc --explain E0425`.
error: could not compile `no_path` (bin "no_path") due to 1 previous error
```

```notes
8 = "`price` lives in `shop`, and `main` is not there. The compiler even suggests the `use` line."
```

## incidente-mod-faltando.log

{{quiz:c2-incident-1}}

# Privacy

- Everything is private by default: visible in its own module and in the modules inside it.
- `pub` opens an item, and `pub(crate)` opens it to the crate only.
- Fields have their own privacy, apart from the struct's.

## ideia.md

```md
# Privacy
- An item with no keyword is private: its module and the modules inside it can use it, and nobody else.
- `pub` makes it visible to whoever can reach its path. `pub(crate)` stops at the crate, and `pub(super)` at the parent module.
- A `pub struct` does not make its fields public: each field has its own `pub`.
- A struct with a private field can only be built by functions of its own module, such as `new`.
- That is how a rule stays true: a `balance` that only `withdraw` touches follows what `withdraw` allows.
- A `pub` field promises that any value of its type is fine, in every later version. Narrowing it breaks users, so start private.
- See Rust Book ch. 7.
```

```notes
4 = "Outside the module, a struct literal fails: it would name the private field."
5 = "The rule lives in one place."
```

## private_fields.rs

```rust
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    impl Account {
        pub fn new(owner: &str, opening: u32) -> Account {
            Account { owner: owner.to_string(), balance: opening }
        }

        pub fn withdraw(&mut self, amount: u32) -> bool {
            if amount > self.balance {
                return false;
            }
            self.balance -= amount;
            true
        }

        pub fn balance(&self) -> u32 {
            self.balance
        }
    }
}

fn main() {
    let mut account = bank::Account::new("Lia", 50);
    println!("{} {}", account.withdraw(30), account.withdraw(30));
    println!("{} has {}", account.owner, account.balance());
}
```

```output
true false
Lia has 20
```

```notes
4 = "No `pub`: outside `bank`, nobody reads or writes the field."
13 = "`withdraw` is the one place where the balance goes down, and it checks first."
22 = "A getter lets others read the value, not set it."
28 = "30 leaves 20, and a second 30 is refused."
```

## outside_field.rs

```rust
mod bank {
    pub struct Account {
        pub owner: String,
        balance: u32,
    }

    impl Account {
        pub fn new(owner: &str) -> Account {
            Account { owner: owner.to_string(), balance: 0 }
        }
    }
}

fn main() {
    let mut account = bank::Account::new("Lia");
    account.balance = 1000;
    println!("{}", account.owner);
}
```

```output
error[E0616]: field `balance` of struct `Account` is private
  --> outside_field.rs:16:13
   |
16 |     account.balance = 1000;
   |             ^^^^^^^ private field

For more information about this error, try `rustc --explain E0616`.
error: could not compile `outside_field` (bin "outside_field") due to 1 previous error
```

```notes
16 = "The write would skip `withdraw` and its rule, so the compiler refuses it."
```

## armadilha.rs

{{quiz:c3-trap-1}}

## incidente-privado.log

{{quiz:c3-incident-1}}

# use, as and pub use

- `use` brings a path into scope, so you can write the short name.
- `as` gives the imported name another name, to avoid a clash.
- `pub use` re-exports: it makes the item reachable at the path of the `use`.

## ideia.md

```md
# use, as and pub use
- `use crate::shop::cart::total;` lets you write `total(2)` instead of the long path.
- Import the module for functions (`use crate::shop;`, then `shop::price()`), and the item itself for types.
- `use std::{fmt, io};` imports two names at once. `use std::fmt::{self, Display};` takes the module and an item.
- `as` renames: `use std::io::Result as IoResult;` stops two `Result` types from clashing.
- `use` is private by default. `pub use` also makes the item reachable at that new path.
- A `pub use` lets you keep the layout private and expose the short path: files move, callers stay.
- See it in Lambdaria: `pub use lang::Lang;` in `crates/shared/src/lib.rs` makes `lambdaria_shared::Lang` a short path to the same type as `lambdaria_shared::lang::Lang`.
- See Rust Book ch. 7.
```

```notes
2 = "Functions are called through their module, so the reader sees where each one comes from."
4 = "The new name exists only in this file."
6 = "The paths of a library are part of its interface, and the files behind them are not."
```

## reexport.rs

```rust
mod engine {
    mod rules {
        pub struct Score(pub u32);

        pub fn bonus(score: &Score) -> u32 {
            score.0 / 10
        }
    }

    pub use self::rules::{Score, bonus};
}

use engine::{Score, bonus};

fn main() {
    let score = Score(85);
    println!("{}", bonus(&score));
    println!("{}", engine::bonus(&engine::Score(40)));
}
```

```output
8
4
```

```notes
2 = "`rules` is private: the layout inside `engine` is not part of its interface."
11 = "The re-export: `engine::Score` and `engine::bonus` exist, and `engine::rules` stays hidden."
14 = "`use` brings the short names into `main`."
19 = "A path with no `use` works too."
```

## aliases.rs

```rust
use std::fmt::Result as FmtResult;
use std::fmt::{self, Display};
use std::io::Result as IoResult;

struct Level(u32);

impl Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter) -> FmtResult {
        write!(f, "level {}", self.0)
    }
}

fn parse(text: &str) -> IoResult<Level> {
    match text.trim().parse::<u32>() {
        Ok(n) => Ok(Level(n)),
        Err(_) => Err(std::io::Error::other("not a number")),
    }
}

fn main() {
    println!("{}", parse(" 7 ").unwrap());
    println!("{}", parse("x").is_err());
}
```

```output
level 7
true
```

```notes
1 = "Two different `Result` types live in `fmt` and in `io`. `as` gives each a name."
9 = "Same type as `fmt::Result`, under the new name."
14 = "`IoResult<Level>` is the `Result` of `io`, with `io::Error` as its error."
```

# Extra: dependencies, semver and docs.rs

- A dependency is a line in `Cargo.toml`: `serde_json = "1"`. `cargo add` writes it for you.
- The version is a requirement, and Cargo picks a release that satisfies it.
- Read the crate's API on docs.rs, and your own with `cargo doc --open`.

## ideia.md

```md
# Dependencies, semver and docs.rs
- A line `serde_json = "1"` under `[dependencies]` pulls the crate from crates.io. `cargo add serde_json` writes it.
- A version has three numbers, major.minor.patch. A major bump may break callers, and the other two must not.
- `"1.2.3"` is a caret requirement: any release from 1.2.3 up to, but not including, 2.0.0.
- Before 1.0, the minor number plays the major's role: `"0.3.1"` accepts 0.3.x and stops before 0.4.0.
- `"~1.2.3"` stays inside 1.2.x. `"=1.2.3"` allows that release only.
- `Cargo.lock` records the exact version Cargo chose. Commit it in an application, so every build uses the same versions.
- docs.rs publishes the API docs of every release. `cargo doc --open` builds yours.
- See it in Lambdaria: `[workspace.dependencies]` in the root `Cargo.toml` keeps one requirement per crate for all three. See Rust Book ch. 14.
```

```notes
4 = "Below 1.0, the author may break anything in a minor release, so the requirement is tighter."
6 = "Without the lock file, a new build could pick a newer release than yesterday's."
```

```panel
kind = "table"
title = "What a requirement accepts"
header = ["Requirement", "Accepts"]
rows = [
  ["`\"1.2.3\"`", "1.2.3 up to below 2.0.0"],
  ["`\"0.3.1\"`", "0.3.1 up to below 0.4.0"],
  ["`\"~1.2.3\"`", "1.2.3 up to below 1.3.0"],
  ["`\"=1.2.3\"`", "1.2.3 only"],
]
```

## dependency.rs

```rust
// Cargo.toml: serde_json = "1"
use serde_json::{Value, json};

fn main() {
    let player = json!({ "name": "Lia", "level": 3, "tags": ["rust", "cargo"] });
    println!("{player}");
    let level = player["level"].as_u64().unwrap_or(0);
    println!("{}", level + 1);
    let missing: &Value = &player["guild"];
    println!("{}", missing.is_null());
}
```

```output
{"level":3,"name":"Lia","tags":["rust","cargo"]}
4
true
```

```notes
1 = "The line that brings the crate in. The example runs with the exact version pinned for the lessons."
6 = "The `json!` macro builds a value from JSON-like text."
8 = "`as_u64` gives an `Option`, because the field may not be a number."
10 = "Indexing a missing key gives `null`, not a panic."
```

## caret_rule.rs

```rust
// A simplified caret rule for versions 1.0.0 and up: same major, and not older.
fn accepts(required: (u32, u32, u32), found: (u32, u32, u32)) -> bool {
    found.0 == required.0 && found >= required
}

fn main() {
    let required = (1, 2, 3);
    println!("{}", accepts(required, (1, 2, 3)));
    println!("{}", accepts(required, (1, 9, 0)));
    println!("{}", accepts(required, (1, 2, 0)));
    println!("{}", accepts(required, (2, 0, 0)));
}
```

```output
true
true
false
false
```

```notes
3 = "Tuples compare from the left, so `found >= required` is the order of versions."
9 = "1.2.0 is older than 1.2.3, so it is refused."
10 = "A new major is refused: it may break the caller."
```

## incidente-versao.log

{{quiz:c5-incident-1}}
