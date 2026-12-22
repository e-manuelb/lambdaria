+++
title = "Cargo: dependencies, workspaces and profiles"
npc = "Master Rosália Tranca"
hello = [
  "Welcome to the Cargo Shed. Every crate that comes in is tallied on a manifest, the manifest is locked, and the shed ships tomorrow exactly the load it shipped today.",
  "Today you learn to say which versions you accept and to keep the ones you got, to share one shed among many crates, to switch options on without taking anything away, and to choose how each build is packed.",
]
after = "Manifest locked. Every crate was tallied, every option only added to the load, and the build came out the same on every machine."

[techniques.commit-the-lockfile]
name = "Commit the lockfile and build with `--locked`"
desc = "An application commits `Cargo.lock`, so every machine builds the same versions, and CI builds with `--locked`, so a stale lock stops the build instead of being rewritten."

[techniques.inherit-from-the-workspace]
name = "Inherit from the workspace"
desc = "State a dependency once in `[workspace.dependencies]` and let each member say `workspace = true`. One version, one lock and one `target/` for every crate."

[techniques.features-only-add]
name = "A feature only adds"
desc = "Features are additive: the build takes the union of what every crate asked for. A feature must only add code, and be named for what it adds."

[techniques.profile-per-purpose]
name = "One profile per purpose"
desc = "Keep `dev` for fast builds and `release` for speed, and give a different purpose, such as small size, a profile of its own with `inherits`, set once in the workspace root."
+++

# Dependencies, version requirements and `Cargo.lock`

- A dependency is a name and a version requirement: a range, not one version.
- `^1.4.2` takes newer releases that keep the left-most non-zero number.
- `Cargo.lock` records the exact versions picked, and an application commits it.

## ideia.md

```md
# Dependencies, version requirements and `Cargo.lock`
- Under `[dependencies]`, a crate is a name and a version requirement, not one fixed version. `rand = "0.8.2"` is shorthand for `^0.8.2`, the caret: any version from 0.8.2 up that keeps the left-most non-zero number unchanged.
- So `^1.4.2` takes 1.9.0 but not 2.0.0, `^0.3.1` takes 0.3.8 but not 0.4.0, and `^0.0.5` takes only itself. `=1.4.2` pins one version, and `>=1.4, <1.8` states a range. The first example writes the caret rule by hand; it is a model of the rule, not Cargo.
- A requirement is a range, so two builds a month apart could pick different versions. `Cargo.lock` closes the gap: the first build writes the exact version of every crate in the tree, and the next builds reuse it as long as it still fits the requirement. The second example imitates that choice.
- Commit `Cargo.lock` for an application or a server, so every machine and every CI run build the same tree. A library may leave it out, because whoever depends on the library has a lock of their own.
- `cargo update` rewrites the lock with the newest versions the requirements allow, and `cargo update -p serde` moves just one crate. The change appears in a diff you can review.
- See it in Lambdaria: the `Cargo.lock` at the repository root is committed, so the game's server is built from the versions the team tested.
- See Rust Book ch. 14.
```

## caret_range.rs

```rust
fn parse(text: &str) -> (u64, u64, u64) {
    let mut parts = text.split('.').map(|n| n.parse::<u64>().unwrap());
    (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap())
}

fn caret(requirement: &str, version: &str) -> bool {
    let (req, ver) = (parse(requirement), parse(version));
    if ver < req {
        return false;
    }
    match req {
        (0, 0, _) => ver == req,
        (0, minor, _) => ver.0 == 0 && ver.1 == minor,
        (major, _, _) => ver.0 == major,
    }
}

fn main() {
    let cases = [
        ("1.4.2", "1.9.0"),
        ("1.4.2", "2.0.0"),
        ("1.4.2", "1.4.1"),
        ("0.3.1", "0.3.8"),
        ("0.3.1", "0.4.0"),
        ("0.0.5", "0.0.6"),
    ];
    for (requirement, version) in cases {
        println!("^{requirement} takes {version}: {}", caret(requirement, version));
    }
}
```

```output
^1.4.2 takes 1.9.0: true
^1.4.2 takes 2.0.0: false
^1.4.2 takes 1.4.1: false
^0.3.1 takes 0.3.8: true
^0.3.1 takes 0.4.0: false
^0.0.5 takes 0.0.6: false
```

```notes
6 = "The rule, written by hand: a version below the requirement never fits."
12 = "`^0.0.x` fits only itself."
13 = "`^0.x.y` stays in the same minor."
14 = "From 1.0 on, the major must not change."
```

## lock_choice.rs

```rust
fn parse(text: &str) -> (u64, u64, u64) {
    let mut parts = text.split('.').map(|n| n.parse::<u64>().unwrap());
    (parts.next().unwrap(), parts.next().unwrap(), parts.next().unwrap())
}

fn resolve<'a>(requirement: &str, registry: &[&'a str], locked: Option<&'a str>) -> &'a str {
    let floor = parse(requirement);
    let fits = |text: &str| {
        let version = parse(text);
        version >= floor && version.0 == floor.0
    };
    if let Some(kept) = locked.filter(|text| fits(text)) {
        return kept;
    }
    registry.iter().copied().filter(|text| fits(text)).max_by_key(|text| parse(text)).unwrap()
}

fn main() {
    let mut registry = vec!["1.2.0", "1.2.5", "1.3.0"];
    let first = resolve("1.2.0", &registry, None);
    println!("first build: {first}");
    registry.push("1.4.0");
    registry.push("2.0.0");
    println!("later, no lockfile: {}", resolve("1.2.0", &registry, None));
    println!("later, with lockfile: {}", resolve("1.2.0", &registry, Some(first)));
}
```

```output
first build: 1.3.0
later, no lockfile: 1.4.0
later, with lockfile: 1.3.0
```

```notes
12 = "A locked version that still fits is kept."
15 = "With no lock, the newest version that fits wins."
22 = "New releases appear after the first build."
25 = "The lock keeps the first choice, even with 1.4.0 out."
```

# Workspaces, members and shared dependencies

- A workspace groups member crates under one root `Cargo.toml`.
- The members share one `Cargo.lock` and one `target/` folder.
- `[workspace.dependencies]` states a version once, and a member opts in with `workspace = true`.

## ideia.md

````md
# Workspaces, members and shared dependencies
- A workspace is a set of crates, the members, under one root `Cargo.toml`. The root lists them in `[workspace]`, and may have no `[package]` of its own. Run `cargo build --workspace` to build all of them and `cargo test -p server` to pick one.
- The members share one `Cargo.lock` and one `target/` folder, so a dependency is resolved once and compiled once. The second example is a single crate, so it shows only the folder: every member's executable lands under `target/debug`.
- If each member writes its own version of a crate, the build may carry two copies. State the version once in the root and let each member opt in. The first example models this: one member asks for its own `tokio`, and the build ends with two.
- A member may add features on top: `serde = { workspace = true, features = ["derive"] }`. The same trick works for package data: `[workspace.package]` holds `version` and `edition`, and a member says `edition.workspace = true`.

```toml
# root Cargo.toml
[workspace]
members = ["crates/api", "crates/store"]
resolver = "3"

[workspace.dependencies]
tokio = { version = "1.40", features = ["rt"] }

# crates/api/Cargo.toml
[dependencies]
tokio = { workspace = true }
```

- See it in Lambdaria: the root `Cargo.toml` lists four members, and `crates/server/Cargo.toml` uses `version.workspace = true` and `edition.workspace = true`.
- See Rust Book ch. 14.
````

## inherit.rs

```rust
use std::collections::BTreeMap;

enum Need {
    Inherit,
    Own(&'static str),
}

fn main() {
    let shared = BTreeMap::from([("serde", "1.0"), ("tokio", "1.40")]);
    let members = [
        ("server", vec![("serde", Need::Inherit), ("tokio", Need::Inherit)]),
        ("client", vec![("serde", Need::Inherit), ("tokio", Need::Own("0.2"))]),
    ];
    let mut wanted: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (member, needs) in &members {
        for (name, need) in needs {
            let version = match need {
                Need::Inherit => shared[name].to_string(),
                Need::Own(own) => own.to_string(),
            };
            println!("{member}: {name} {version}");
            let list = wanted.entry(name).or_default();
            if !list.contains(&version) {
                list.push(version);
            }
        }
    }
    for (name, versions) in &wanted {
        println!("{name}: {} in the build", versions.len());
    }
}
```

```output
server: serde 1.0
server: tokio 1.40
client: serde 1.0
client: tokio 0.2
serde: 1 in the build
tokio: 2 in the build
```

```notes
9 = "The root table: one version for each crate."
12 = "This member wrote its own version of `tokio`."
18 = "A member that inherits takes the root version."
29 = "Two versions of `tokio` end up in the build."
```

## shared_target.rs

```rust
fn main() {
    let exe = std::env::current_exe().unwrap();
    let folder = exe.parent().unwrap().file_name().unwrap();
    println!("package: {}", env!("CARGO_PKG_NAME"));
    println!("built under: {}", folder.to_string_lossy());
}
```

```output
package: shared_target
built under: debug
```

```notes
4 = "Cargo sets this variable while it compiles the crate."
3 = "The executable sits in `debug`, inside the shared `target/`."
```

## incident-invoices.log

{{quiz:c2-incident-1}}

# Features: additive, defaults and optional dependencies

- A feature is a named switch in `[features]`.
- Features are additive: the build takes the union of every request.
- `default` lists the features on by default, and `dep:` turns on an optional dependency.

## ideia.md

```md
# Features: additive, defaults and optional dependencies
- A feature is a named switch in `[features]`. `json = []` adds no dependency, and `tls = ["dep:rustls"]` turns on the optional dependency `rustls`, declared with `optional = true`. Code tests it with `#[cfg(feature = "tls")]` or `cfg!(feature = "tls")`.
- `default = ["json"]` lists the features on unless the user asks otherwise. A dependent crate chooses with `features = ["tls"]`, and `default-features = false` drops the defaults.
- Features are additive. Cargo compiles a crate once per build and gives it the union of every feature that anyone in the build asked for. The first example models it: `tool` asked for nothing, yet sees `tls`.
- So a feature must only add code: if turning one on removes code, any crate in the tree can remove it for all the others. Name it for what it adds (`tls`), not for what it takes away (`no-tls`).
- The second example tests `cfg!(feature = "colors")`. Nobody turned it on, so it prints the off branch.
- See it in Lambdaria: the root `Cargo.toml` shares `serde = { version = "1", features = ["derive"] }` with the members.
- See Rust Book ch. 14.
```

## feature_union.rs

```rust
use std::collections::BTreeSet;

fn main() {
    let requests = [
        ("server", vec!["json"]),
        ("client", vec!["json", "tls"]),
        ("tool", vec![]),
    ];
    let mut on: BTreeSet<&str> = BTreeSet::new();
    for (member, features) in &requests {
        println!("{member} asks for {features:?}");
        on.extend(features.iter().copied());
    }
    println!("one build of the crate has: {on:?}");
    for (member, _) in &requests {
        println!("{member} sees tls: {}", on.contains("tls"));
    }
}
```

```output
server asks for ["json"]
client asks for ["json", "tls"]
tool asks for []
one build of the crate has: {"json", "tls"}
server sees tls: true
client sees tls: true
tool sees tls: true
```

```notes
4 = "Three crates of one build, each with its own request."
12 = "Every request joins the same set."
16 = "All of them see `tls`, even `tool`."
```

## feature_gate.rs

```rust
fn main() {
    if cfg!(feature = "colors") {
        println!("colors: on");
    } else {
        println!("colors: off");
    }
}
```

```output
colors: off
```

```notes
2 = "An expression that is true only when the feature is on."
5 = "Nobody turned the feature on, so this branch runs."
```

## armadilha.rs

{{quiz:c3-trap-1}}

# Profiles

- A profile is a set of compiler settings: `dev` for `cargo build`, `release` for `--release`.
- `dev` keeps the checks and `release` optimizes, with the overflow check off.
- A profile of your own starts with `inherits` and lives in the workspace root.

## ideia.md

````md
# Profiles
- A profile is a set of compiler settings. `cargo build` uses `dev`, and `--release` uses `release`. They differ in what they trade: `dev` compiles fast and keeps checks, and `release` compiles slowly and optimizes.
- Settings you will meet: `opt-level` (0 to 3, or `"s"` and `"z"` for size), `debug-assertions`, `overflow-checks`, `lto` and `codegen-units`. In `dev`, `debug-assertions` and `overflow-checks` are on and `opt-level` is 0; in `release` they are off and `opt-level` is 3.
- Both examples run the same code, once with `cargo run` and once with `--release`. Adding 10 to 250 in a `u8` is stopped by the overflow check in `dev`, and wraps around to 4 in `release`. `black_box` hides the values, so the compiler does not refuse the line.
- A profile of your own starts from another with `inherits`, and is picked with `--profile`. A table named for a package changes just that crate, and `"*"` matches every dependency:

```toml
[profile.small]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1

[profile.small.package."*"]
opt-level = "z"
```

- Profiles are read from the workspace root only: a `[profile]` in a member is ignored. Measure before keeping a setting, because a smaller binary may build more slowly.
- See it in Lambdaria: `[profile.wasm-release]` in the root `Cargo.toml` inherits `release` and adds `lto` and `codegen-units = 1` for the browser client.
- See Rust Book ch. 14.
````

## dev_probe.rs

```rust
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let exe = std::env::current_exe().unwrap();
    println!("folder: {}", exe.parent().unwrap().file_name().unwrap().to_string_lossy());
    println!("debug assertions: {}", cfg!(debug_assertions));
    match catch_unwind(|| black_box(250u8) + black_box(10u8)) {
        Ok(sum) => println!("250 + 10 = {sum} (wrapped around)"),
        Err(_) => println!("250 + 10 stopped by the overflow check"),
    }
}
```

```output
folder: debug
debug assertions: true
250 + 10 stopped by the overflow check
```

```notes
5 = "The path of the running executable tells which profile built it."
7 = "True in `dev`, false in `release`."
8 = "`black_box` keeps the compiler from computing the sum ahead of time."
10 = "In `dev` the overflow check panics, and `catch_unwind` catches it."
```

## release_probe.rs

```rust
use std::hint::black_box;
use std::panic::catch_unwind;

fn main() {
    let exe = std::env::current_exe().unwrap();
    println!("folder: {}", exe.parent().unwrap().file_name().unwrap().to_string_lossy());
    println!("debug assertions: {}", cfg!(debug_assertions));
    match catch_unwind(|| black_box(250u8) + black_box(10u8)) {
        Ok(sum) => println!("250 + 10 = {sum} (wrapped around)"),
        Err(_) => println!("250 + 10 stopped by the overflow check"),
    }
}
```

```output
folder: release
debug assertions: false
250 + 10 = 4 (wrapped around)
```

```notes
5 = "The same code, run with `--release`: another folder."
7 = "Now false."
9 = "No check: the sum wraps around to 4."
```

# Extra: `--locked` in CI, `cargo tree`, MSRV and `rust-toolchain.toml`

- `--locked` fails the build when `Cargo.lock` needs a change.
- `cargo tree` shows who depends on what, and `--duplicates` shows crates in two versions.
- `rust-version` is the MSRV, and `rust-toolchain.toml` pins the compiler.

## ideia.md

```md
# Extra: `--locked` in CI, `cargo tree`, MSRV and `rust-toolchain.toml`
- A build without `--locked` may rewrite `Cargo.lock` on its own when the file is missing or stale, and then the CI tests a tree nobody reviewed. With `cargo build --locked` the build stops instead, saying the lock needs an update. Use it in every CI command (`cargo test --locked` too). `--frozen` is `--locked` plus no network.
- `cargo tree` prints the dependency tree. `cargo tree -i itoa` runs it upside down: who depends on `itoa`. `cargo tree --duplicates` lists the crates that appear in two versions, which is what the second example finds in a small model of a tree.
- `rust-version = "1.80"` in `[package]` is the MSRV, the oldest compiler the crate supports. Cargo refuses to build with an older one. With `resolver = "3"`, the resolver prefers versions that fit your `rust-version`, as the first example models: the newest release asks for a compiler we do not have, so the pick is the one before.
- `rust-toolchain.toml` is a file read by `rustup`: `channel` says which compiler (`"stable"`, or an exact `"1.88.0"`), and `components` and `targets` add parts. Everyone who enters the folder gets the same toolchain. `stable` moves with each release, so an exact channel makes the CI repeatable.
- See it in Lambdaria: `rust-toolchain.toml` at the root picks `stable` with the `wasm32-unknown-unknown` target, `rustfmt` and `clippy` (ADR 001).
- See Rust Book ch. 14.
```

## msrv_pick.rs

```rust
fn main() {
    let ours = (1, 80);
    let releases = [("2.3.0", (1, 85)), ("2.2.1", (1, 78)), ("2.1.0", (1, 70))];
    for (version, needs) in releases {
        let ok = needs <= ours;
        println!("{version} needs {}.{}: {}", needs.0, needs.1, if ok { "fits" } else { "too new" });
    }
    let chosen = releases.iter().find(|(_, needs)| *needs <= ours).unwrap();
    println!("with rust-version {}.{} the pick is {}", ours.0, ours.1, chosen.0);
}
```

```output
2.3.0 needs 1.85: too new
2.2.1 needs 1.78: fits
2.1.0 needs 1.70: fits
with rust-version 1.80 the pick is 2.2.1
```

```notes
2 = "The compiler this project builds with."
3 = "Each release says the oldest compiler it supports."
8 = "The newest release that fits is chosen."
```

## tree_dupes.rs

```rust
use std::collections::BTreeMap;

fn walk(name: &str, graph: &BTreeMap<&str, Vec<&str>>, depth: usize, seen: &mut Vec<String>) {
    println!("{}{name}", "  ".repeat(depth));
    seen.push(name.to_string());
    for child in &graph[name] {
        walk(child, graph, depth + 1, seen);
    }
}

fn main() {
    let graph = BTreeMap::from([
        ("app", vec!["web", "store"]),
        ("web", vec!["itoa 1.0"]),
        ("store", vec!["itoa 0.4"]),
        ("itoa 1.0", vec![]),
        ("itoa 0.4", vec![]),
    ]);
    let mut seen = Vec::new();
    walk("app", &graph, 0, &mut seen);
    let mut crates: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for entry in &seen {
        if let Some((crate_name, version)) = entry.split_once(' ') {
            crates.entry(crate_name).or_default().push(version);
        }
    }
    for (crate_name, versions) in crates.iter().filter(|(_, v)| v.len() > 1) {
        println!("duplicate: {crate_name} {}", versions.join(" and "));
    }
}
```

```output
app
  web
    itoa 1.0
  store
    itoa 0.4
duplicate: itoa 1.0 and 0.4
```

```notes
3 = "Prints each crate indented under whoever depends on it."
23 = "Groups the entries by crate name."
27 = "Two versions of one crate: a duplicate."
```

## incidente-ci.log

{{quiz:c5-incident-1}}

## incident-package.log

{{quiz:c5-incident-2}}
