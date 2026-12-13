+++
title = "WebAssembly and binary size"
npc = "Master Anselmo Enxuto"
hello = [
  "Welcome to the Trimming Room. What goes to the browser travels a narrow road, and every byte we leave in is a byte the player waits for.",
  "Today you learn to name the machine you build for, to keep the browser at arm's length, to give the build a profile made for size, and to measure what is left before cutting anything.",
]
after = "Load trimmed. The target was named, the browser stayed behind one thin layer, and every cut was measured before it was kept."

[techniques.build-for-the-wasm-target]
name = "Name the target and gate by it"
desc = "Build the browser code with `--target wasm32-unknown-unknown`, and keep code that needs an operating system off that build with `#[cfg(target_arch = \"wasm32\")]`."

[techniques.thin-browser-layer]
name = "Keep the browser behind a thin layer"
desc = "Put calls to `web-sys` in a few small modules behind a trait, so the shared rules never depend on the browser and run in plain `cargo test`."

[techniques.size-profile-for-wasm]
name = "Give the wasm build a size profile"
desc = "A profile of its own that inherits `release` and sets `opt-level = \"z\"`, `lto` and `codegen-units = 1`, with no debug info, so the download is as small as the build can make it."

[techniques.measure-the-gzip-size]
name = "Measure the gzip size, then find what is big"
desc = "Compare the `gzip -9` size, which is what the player downloads, and group the biggest items by crate before cutting anything."
+++

# Targets and `wasm32-unknown-unknown`

- A target triple names the CPU, the vendor and the system a build is for.
- `wasm32-unknown-unknown` is a 32-bit machine with no operating system: the browser's.
- `cfg(target_arch = "wasm32")` keeps code in or out of a build, by target.

## ideia.md

````md
# Targets and `wasm32-unknown-unknown`
- `cargo build` makes code for the machine you sit at, the host. `--target <triple>` asks for another. A triple reads cpu-vendor-system, as in `x86_64-unknown-linux-gnu`, and a fourth part sometimes names the ABI. The first example splits three.
- `wasm32-unknown-unknown` is WebAssembly: pointers of 32 bits, so a module addresses at most 4 GiB, and no system at all. `std` still compiles, but whatever needs an operating system (files, threads, sockets, the clock) is a stub that fails or panics. The browser's own functions come in through wasm-bindgen, next chapter.
- Install the target once, then pass it to the cargo command. The output goes under `target/wasm32-unknown-unknown/`. These commands are not run here:

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
cargo clippy --target wasm32-unknown-unknown
```

- One source can serve two machines: `#[cfg(target_arch = "wasm32")]` keeps an item in or out of the build. `target_arch` is the CPU family. `target_os` is the system, which is `unknown` for this target, so it never reads `wasm32`. `feature = "name"` tests a cargo feature, a switch somebody turns on. The second example has one name with two bodies, and the native run takes the second.
- See it in Lambdaria: `rust-toolchain.toml` lists the wasm target, CI lints the client with `cargo clippy -p lambdaria-client --target wasm32-unknown-unknown`, and `window_width` in `crates/client/src/ui/dock/map.rs` has one body for the browser and another that returns `None` for the host tests.
- See Rust Book ch. 14.
````

## triple_parts.rs

```rust
fn describe(triple: &str) {
    let parts: Vec<&str> = triple.split('-').collect();
    let bits = if parts[0] == "wasm32" { 32 } else { 64 };
    let system = if parts[2] == "unknown" { "none" } else { parts[2] };
    println!("{triple}: cpu {}, pointers {bits} bits, system {system}", parts[0]);
}

fn main() {
    describe("x86_64-unknown-linux-gnu");
    describe("aarch64-apple-darwin");
    describe("wasm32-unknown-unknown");
}
```

```output
x86_64-unknown-linux-gnu: cpu x86_64, pointers 64 bits, system linux
aarch64-apple-darwin: cpu aarch64, pointers 64 bits, system darwin
wasm32-unknown-unknown: cpu wasm32, pointers 32 bits, system none
```

```notes
2 = "The triple splits on dashes: cpu, vendor, system."
3 = "The one 32-bit machine of the three."
4 = "`unknown` in the system place means there is none."
```

## target_gate.rs

```rust
#[cfg(target_arch = "wasm32")]
fn host() -> &'static str {
    "the browser"
}

#[cfg(not(target_arch = "wasm32"))]
fn host() -> &'static str {
    "a native process"
}

fn main() {
    println!("running in {}", host());
    println!("pointer width here: {} bits", usize::BITS);
    println!("a 32-bit address space: {} GiB", (1u64 << 32) >> 30);
}
```

```output
running in a native process
pointer width here: 64 bits
a 32-bit address space: 4 GiB
```

```notes
1 = "Built only when the target is wasm."
6 = "The native build keeps this body instead."
13 = "64 here; built for wasm32 the same line would print 32."
14 = "32-bit pointers reach 2^32 bytes, no more."
```

# wasm-bindgen, web-sys and Leptos

- WebAssembly passes only numbers; wasm-bindgen writes the glue for text, closures and JS objects.
- `web-sys` is the Rust face of the browser's APIs, one cargo feature for each API.
- Browser calls stay in a thin layer behind a trait, so the rules above it run in `cargo test`.

## ideia.md

````md
# wasm-bindgen, web-sys and Leptos
- A WebAssembly function takes and returns numbers. wasm-bindgen generates glue on both sides, so Rust can call JavaScript and JavaScript can call Rust with text, closures and objects. That glue is code in your download.
- Crossing has a price. A number goes as itself. A `&str` is copied into or out of the module's memory, and converted between Rust's UTF-8 and JavaScript's UTF-16. The first example counts both sides.
- `web-sys` holds generated bindings to the Web APIs: `Window`, `Storage`, `WebSocket`. Each API sits behind its own cargo feature, off by default, so you pay only for the ones you list:

```toml
web-sys = { version = "0.3", features = ["Storage", "Window"] }
```

- Leptos works above all this. You write `view!` and signals, and it reaches the page through the same `web-sys`.
- Keep browser calls in a few small modules behind a trait. The rules above them then run on a map in memory in `cargo test`, and only one small type needs a browser. The second example is that seam.
- See it in Lambdaria: ADR 008 asks for a thin layer. `crates/client/src/storage.rs` has a `Store` trait, with `Browser` over `web_sys::Storage` in the game and a map in the tests. The "Shared crate purity" step of `.github/workflows/ci.yml` fails if `lambdaria-shared` depends on `web-sys`.
- See Rust Book ch. 14.
````

## string_crossing.rs

```rust
fn main() {
    let level: u32 = 7;
    println!("a u32 crosses as one number of {} bytes", size_of_val(&level));

    let word = "ação";
    println!("text: {word}");
    println!("in the module (UTF-8): {} bytes", word.len());
    println!("in the JS string (UTF-16): {} units", word.encode_utf16().count());
    println!("a copy is made on the way, in both directions");
}
```

```output
a u32 crosses as one number of 4 bytes
text: ação
in the module (UTF-8): 6 bytes
in the JS string (UTF-16): 4 units
a copy is made on the way, in both directions
```

```notes
3 = "A number crosses as itself."
7 = "Rust text is UTF-8."
8 = "JavaScript text counts UTF-16 units."
```

## store_seam.rs

```rust
use std::collections::BTreeMap;

trait Store {
    fn get(&self, key: &str) -> Option<String>;
    fn set(&mut self, key: &str, value: &str);
}

struct Memory(BTreeMap<String, String>);

impl Store for Memory {
    fn get(&self, key: &str) -> Option<String> {
        self.0.get(key).cloned()
    }

    fn set(&mut self, key: &str, value: &str) {
        self.0.insert(key.to_string(), value.to_string());
    }
}

fn count_visit(store: &mut impl Store) -> u32 {
    let seen = store.get("visits").and_then(|text| text.parse().ok()).unwrap_or(0);
    store.set("visits", &(seen + 1).to_string());
    seen + 1
}

fn main() {
    let mut store = Memory(BTreeMap::new());
    for _ in 0..3 {
        println!("visit {}", count_visit(&mut store));
    }
    println!("stored: {:?}", store.get("visits"));
}
```

```output
visit 1
visit 2
visit 3
stored: Some("3")
```

```notes
3 = "The seam: all the rules ask of the browser."
8 = "A map in memory. In the browser, a type over `web_sys::Storage` takes its place."
20 = "The rule works with any `Store`, so it runs in `cargo test`."
```

# Size profiles

- The browser pays for every byte it downloads, so the wasm build gets a size profile of its own.
- `opt-level = "z"`, `lto`, `codegen-units = 1`, `panic = "abort"` and `strip` each trade build time or speed for size.
- Debug info stays out of what ships, and each setting is measured before it is kept.

## ideia.md

````md
# Size profiles
- The browser downloads the module before the first screen, so size counts more than the last bit of speed. Give the client a profile of its own and choose each line:
- `opt-level = "z"` optimizes for size. `"s"` also does, and keeps more speed.
- `lto = true` optimizes across all crates at once and drops code nothing reaches. `codegen-units = 1` lets the optimizer see the crate whole, with a slower build as the price.
- `panic = "abort"` drops the code that unwinds the stack. On `wasm32-unknown-unknown` a panic already aborts, so the line adds nothing there.
- `strip` removes symbols and debug sections from the file. `debug` adds debug info, which the browser never reads: keep it off in a profile that ships.
- The first example builds the profile as `inherits` does: copy `release`, change two lines. In the second, a `package."*"` table reaches dependencies, not workspace members. A member nobody names, such as `lambdaria-shared`, keeps the profile's own value (checked by building a small workspace).
- See it in Lambdaria: `[profile.wasm-release]` in the root `Cargo.toml` inherits `release` and sets `lto` and `codegen-units = 1`, with `"z"` for the client crate and, through `"*"`, for the dependencies. `crates/client/index.html` hands the profile to Trunk.
- See Rust Book ch. 14.
````

## profile_merge.rs

```rust
#[derive(Clone, Copy)]
struct Profile {
    opt_level: &'static str,
    lto: bool,
    codegen_units: u32,
    debug: bool,
}

fn show(name: &str, p: Profile) {
    println!("{name}: opt-level {}, lto {}, codegen-units {}, debug {}", p.opt_level, p.lto, p.codegen_units, p.debug);
}

fn main() {
    let release = Profile { opt_level: "3", lto: false, codegen_units: 16, debug: false };
    let wasm_release = Profile { lto: true, codegen_units: 1, ..release };
    let smallest = Profile { opt_level: "z", ..wasm_release };
    show("release", release);
    show("wasm-release", wasm_release);
    show("wasm-release, client crate", smallest);
}
```

```output
release: opt-level 3, lto false, codegen-units 16, debug false
wasm-release: opt-level 3, lto true, codegen-units 1, debug false
wasm-release, client crate: opt-level z, lto true, codegen-units 1, debug false
```

```notes
15 = "`inherits = \"release\"` plus the two lines that differ."
16 = "A `package` table changes one more line."
```

## override_pick.rs

```rust
struct Krate {
    name: &'static str,
    member: bool,
}

fn opt_level(k: &Krate, named: &[(&str, &'static str)], star: &'static str, base: &'static str) -> &'static str {
    if let Some((_, level)) = named.iter().find(|(name, _)| *name == k.name) {
        return level;
    }
    if !k.member { star } else { base }
}

fn main() {
    let crates = [
        Krate { name: "lambdaria-client", member: true },
        Krate { name: "lambdaria-shared", member: true },
        Krate { name: "leptos", member: false },
        Krate { name: "serde", member: false },
    ];
    let named = [("lambdaria-client", "z")];
    for k in &crates {
        println!("{}: opt-level {}", k.name, opt_level(k, &named, "z", "3"));
    }
}
```

```output
lambdaria-client: opt-level z
lambdaria-shared: opt-level 3
leptos: opt-level z
serde: opt-level z
```

```notes
7 = "A table named for the crate wins first."
10 = "`\"*\"` reaches dependencies, not members."
```

## armadilha.toml

{{quiz:c3-trap-1}}

# Measuring the gzip size and finding what is big

- Servers send `.wasm` compressed, so the player downloads the gzip size, which CI prints on every run.
- To shrink the number, find who owns the bytes first: group them by crate.

## ideia.md

````md
# Measuring the gzip size and finding what is big
- A raw size can mislead. Repeated text shrinks to a sliver under gzip, and dense bytes shrink little. The first example gzips two buffers of the same length.
- The CI step reads exactly this. By hand (not run here):

```bash
trunk build --release
gzip -9c dist/*.wasm | wc -c
```

- A number alone does not say where to cut. A size tool such as `twiggy top` lists the biggest items of a `.wasm`, and `twiggy monos` lists generic code copied many times. Group the items by crate and a big function often becomes a whole dependency, as in the second example.
- A budget is a limit the team picks and CI compares with.
- See it in Lambdaria: the "Report .wasm size" step of `.github/workflows/ci.yml`.
- See Rust Book ch. 14.
````

## gzip_gap.rs

```rust
use std::process::Command;

fn gzip_size(data: &[u8]) -> usize {
    let path = std::env::temp_dir().join("gzip_gap.bin");
    std::fs::write(&path, data).unwrap();
    Command::new("gzip").arg("-9c").arg(&path).output().unwrap().stdout.len()
}

fn main() {
    let names = "core::fmt::write\n".repeat(600).into_bytes();
    let noise: Vec<u8> = (0..9600u32).map(|n| (n.wrapping_mul(2654435761) >> 24) as u8).collect();
    for (label, data) in [("names", &names), ("noise", &noise)] {
        println!("{label}: {} bytes raw, gzip -9 under a tenth: {}", data.len(), gzip_size(data) * 10 < data.len());
    }
}
```

```output
names: 10200 bytes raw, gzip -9 under a tenth: true
noise: 9600 bytes raw, gzip -9 under a tenth: false
```

```notes
9 = "Repeated names, like a symbol table."
10 = "Bytes with no pattern."
```

## top_by_crate.rs

```rust
use std::collections::BTreeMap;

const SYMBOLS: [(&str, u32); 4] = [
    ("lambdaria_client::scene::draw", 52_400),
    ("leptos::view::mount", 41_200),
    ("serde_json::de::parse", 33_800),
    ("leptos::reactive::run", 30_100),
];

fn main() {
    let mut by_crate: BTreeMap<&str, u32> = BTreeMap::new();
    for (symbol, bytes) in SYMBOLS {
        *by_crate.entry(symbol.split("::").next().unwrap()).or_default() += bytes;
    }
    for (name, bytes) in by_crate {
        println!("{name:<16} {bytes:>7} bytes");
    }
}
```

```output
lambdaria_client   52400 bytes
leptos             71300 bytes
serde_json         33800 bytes
```

```notes
13 = "The crate is the text before the first `::`."
```

## incidente-ci.log

{{quiz:c4-incident-1}}

# Extra: compile times

- Every size setting has a price in build time: LTO and one codegen unit make the build slower.
- Cargo rebuilds a crate when it or a crate below it changes, so the crate graph sets the cost.
- Ask with the cheapest command that answers, and build the size profile only for the size question.

## ideia.md

````md
# Extra: compile times
- `lto` and `codegen-units = 1` are why `wasm-release` builds slowly: one unit means the optimizer works on all the code with no parallelism. The first example is a model. Functions are dealt into units, and a call across a unit border cannot be inlined without LTO. More units means more such calls, and they compile in parallel.
- Cargo rebuilds a crate when its source, or a crate it depends on, changes. The second example walks Lambdaria's crates: editing `lambdaria-shared` rebuilds all four, and editing the client rebuilds only itself. A crate many others use should stay small and steady.
- Ask the cheapest question. `cargo check` stops before code generation and finds type errors. `cargo test` runs the host tests. Only a size question needs the size profile, so it runs in CI and not at every save. `cargo build --timings` writes a report of which crates take the time.
- See it in Lambdaria: the `members` list of the root `Cargo.toml` and the `lambdaria-` paths in each `crates/*/Cargo.toml` give the graph of the second example.
- See Rust Book ch. 14.
````

## unit_split.rs

```rust
fn main() {
    // Seven calls between six functions, numbered 0 to 5: (from, to).
    let calls = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (4, 5), (2, 5)];
    for units in [1, 2, 3] {
        let across = calls.iter().filter(|(from, to)| from % units != to % units).count();
        println!("{units} unit(s): {across} of {} calls cross a unit border", calls.len());
    }
}
```

```output
1 unit(s): 0 of 7 calls cross a unit border
2 unit(s): 5 of 7 calls cross a unit border
3 unit(s): 6 of 7 calls cross a unit border
```

```notes
3 = "Seven calls between six functions: (from, to)."
5 = "A call between two units cannot be inlined without LTO."
```

## rebuild_set.rs

```rust
const USES: [(&str, &str); 4] = [
    ("client", "shared"),
    ("content", "shared"),
    ("server", "shared"),
    ("server", "content"),
];

fn rebuilt(changed: &'static str) -> Vec<&'static str> {
    let mut set = vec![changed];
    loop {
        let before = set.len();
        for (user, used) in USES {
            if set.contains(&used) && !set.contains(&user) {
                set.push(user);
            }
        }
        if set.len() == before {
            break;
        }
    }
    set.sort();
    set
}

fn main() {
    for changed in ["shared", "content", "client", "server"] {
        println!("edit {changed}: rebuild {}", rebuilt(changed).join(", "));
    }
}
```

```output
edit shared: rebuild client, content, server, shared
edit content: rebuild content, server
edit client: rebuild client
edit server: rebuild server
```

```notes
1 = "Who uses whom, among Lambdaria's crates."
13 = "A user of a rebuilt crate is rebuilt too."
21 = "Sorted, so the output is the same every run."
```
