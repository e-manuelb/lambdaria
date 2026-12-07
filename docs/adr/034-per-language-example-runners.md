# 034. Per-language example runners

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

Every shown output must be real (spec 7.1, ADR 017). `run-examples` only
ran Java, and the Rust track (C1) is next, with the other tracks after it.
A Rust example cannot run like a Java one: it needs a Cargo project, a
compile step that can take longer than the run itself, crates instead of
Maven jars, and some lessons show a program that does not compile on
purpose (the borrow checker's real message). Its output also depends on
the compiler release (panic messages, compiler and clippy messages), so the
release has to be fixed the way JDK 25 is for Java.

## Decision

### One runner per language, behind a trait

- `crates/content/src/run/` is split in three: `mod.rs` (the `Runner` trait,
  collecting, judging and normalizing), `java.rs` (the Java runner, moved
  as it was) and `rust.rs`.
- The trait, as implemented:

  ```rust
  pub trait Runner {
      fn track(&self) -> Track;
      fn check_toolchain(&self) -> Result<(), RunError>;
      fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError>;
      fn run(&self, index: usize, example: &Example, dir: &Path, timeout: Duration)
          -> Result<Verdict, RunError>;
  }
  ```

  Compared with the plan's suggested shape: `check_toolchain` is a method
  of its own, so the loop can tell a missing toolchain from a failed
  build; `prepare` takes `&mut self`, because it stores what the runs need
  (the jars folder, the generated workspace); and both `prepare` and `run`
  get each example's index in the whole run, which names the Rust member
  and its database.
- `run::runners() -> Vec<Box<dyn Runner>>` returns `JavaRunner` and
  `RustRunner`. `collect` takes every example block whose track has a
  runner. `Example` has `track`, `deps` and `command` (`files.command` as
  the language shows it); the Java-only JVM options are read inside
  `JavaRunner`.
- `judge` is shared: each runner passes its own rule (a `Reading`: the text
  to compare, whether the run ended as recorded, whether it finished
  cleanly), and `judge` decides `Match`, `Mismatch` or `Varies`.
- A file's `deps` and `command` belong to its own language (`files.lang`).
  A block of another track in the same file gets neither until track
  variants carry their own (ADR 035).
- **Java does not change:** `--source 21` on JDK 25, Maven deps, the
  `NeedsNewerJava` warning and the 30 s timeout. The run over `content/`
  reports the same counts as before.

### The Rust toolchain and its version policy

- Pinned in `crates/content/data/rust-examples/rust-toolchain.toml` to the
  exact release `1.100.1`, the newest stable on the day this started, with
  the `clippy` component. It is independent of the repository's own
  `rust-toolchain.toml`, which stays `stable` for building Lambdaria.
- Every `cargo` call is `rustup run <release> cargo ...`, so a
  `RUSTUP_TOOLCHAIN` set by an outer `cargo` cannot override it.
- **Version policy.** The pin changes only in a dedicated `chore(content):`
  PR by the Dev, at most once per content milestone. That PR reruns every
  Rust example and updates any compiler message that changed. Content PRs
  never change the pin.

### The pin table and the committed lock

- `data/rust-examples/Cargo.toml` is the pin table:
  `[workspace.dependencies]` with an exact version (`=x.y.z`) and the
  features of each crate. A `pin-table` member depends on all of them, so
  the committed `Cargo.lock` holds every one.
- The initial table: `tokio` (`full`), `axum`, `tower` (`util`, for
  `ServiceExt::oneshot`, so axum examples run in-process with no port),
  `serde` (`derive`), `serde_json`, `sqlx` (`postgres`, `runtime-tokio`,
  `macros`, `migrate`, no default features), `thiserror`, `anyhow`,
  `tracing` and `tracing-subscriber`. All are MIT or MIT/Apache-2.0, and so
  is everything in the lock (plus BSD-3-Clause, Zlib, Unicode-3.0 and
  similar permissive licenses). No benchmark framework.
- An example's `files.deps` lists crate names only (`deps = ["tokio",
  "serde"]`). A name outside the table stops the run. Each member depends
  only on its own deps (`name.workspace = true`), so an undeclared `use`
  does not compile.
- The run never resolves a newer version: it copies the lock, runs
  `cargo update --workspace` (which writes only the members' entries), and
  fails, naming the crates, if any other entry changed. Then it builds with
  `--locked`. Adding or bumping a crate is a Dev PR that updates the table
  and the lock together.
- These crates are not dependencies of Lambdaria; they exist only for the
  lesson examples.

### One generated workspace per run

- In the run's work folder: the pin table with one member per example,
  `ex-<index>`, whose code is `src/bin/<stem>.rs` (`<stem>` is the heading's
  file name without `.rs`, so PT and EN differ), `edition = "2024"`.
- The member and its binary have the generated name, unique in the run, so
  the binaries never overwrite each other in the shared target folder;
  normalization (below) shows them under the stem.
- **One shared target folder,** `$LAMBDARIA_EXAMPLES_TARGET_DIR` (default: a
  folder in the system's temporary folder), kept between runs and cached by
  the `content` workflow. Two runs at once must not share it.
- **Build once, in `prepare`:** `cargo build --workspace --locked`, leaving
  out the `pin-table` member and the members of other groups; the
  `--release` members in a second build, the `cargo test` members with
  `cargo test --no-run`. If a group fails, its members are built one by one
  and the ones that do not compile get a mismatch with the compiler's
  messages. `cargo build` and `cargo clippy` members are built one by one
  when they are judged.

### The four command modes

`files.command` must be one of these, optionally with `--release`, and its
`--bin` must be the heading's stem. Anything else stops the run. Without a
command, the example is `cargo run --bin <stem>`.

| `files.command` | What is compared with the `output` block |
|---|---|
| `cargo run --bin <stem>` | stdout. Stderr too when the recorded output shows a panic (`thread 'main' panicked at`), and then the exit code must be 101. |
| `cargo build --bin <stem>` | The compiler's stderr. The build must fail. |
| `cargo test --bin <stem>` | stdout, run with `-- --test-threads=1`. Exit code 0, or 101 when the recorded output shows `test result: FAILED`. |
| `cargo clippy --bin <stem>` | Clippy's stderr. The build must succeed. |

The shown command is `files.command` with the stem of `files.name` replaced
by the heading's stem (the C0 rule, applied to stems); `view.rs` does the
same for the client.

`cargo run` runs the binary built in `prepare` directly, and `cargo test`
finds its test binary already built, so their 30 s `TIMEOUT` counts only
the program's run. `cargo build` and `cargo clippy` are builds: they count
against the builds' limit, 15 minutes for the whole set.

### Normalization

On top of the shared one (carriage returns, trailing whitespace, trailing
newlines), for Rust:

- the code's path (absolute, from the workspace or from the member) becomes
  the heading's file name, so a message reads `--> borrow_rules.rs:4:5`;
  any other path into the workspace becomes relative to it;
- the generated package and crate name becomes the stem, the name a
  project of one's own would give the binary
  (``could not compile `borrow_rules` (bin "borrow_rules")``,
  `borrow_rules::Wallet`). The plan
  said "the heading file name"; the stem reads as real cargo output;
- cargo's status lines (`Compiling`, `Checking`, `Finished`, `Running`,
  `Blocking`, ...) are dropped from cargo's stderr;
- blank lines at the start are dropped (`cargo test` prints one before
  `running N tests`);
- `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE` are unset, so a panic prints
  the short form;
- **the panic thread id.** Since Rust 1.100 the panic line carries the
  thread's id (`thread 'main' (37832362) panicked at`), which changes on
  every run. It is dropped (`thread 'main' panicked at`), so a panic
  example is compared like any other and needs no `varies` entry;
- a test run's duration (`finished in 0.37s`) becomes `finished in 0.00s`.

### The database per example

When an example's deps include `sqlx` and it runs (`cargo run`,
`cargo test`), the runner creates a fresh database `ex_<index>` with `psql`
on the server of `DATABASE_URL`, passes its URL to the program as
`DATABASE_URL`, and drops it afterwards. Without `DATABASE_URL`, the run
stops before the first build and names the example. The builds never see
`DATABASE_URL`, so the compile-time checked `sqlx::query!` macros are not
available: examples use `sqlx::query`. Using `psql` keeps
`lambdaria-content` free of an async runtime and a database driver.

### The varies list

An entry may add `track = "rust"`, so a core file with Java and Rust
variants can list only one of them. Without `track`, the entry means
`java`, so the existing entries keep working.

The list is written for the repo's `content/` tree, so only a run on that
tree fails on a stale entry (one that names no example) or a duplicate. On
any other tree, such as `crates/content/tests/fixtures/rust-content`, the
list still marks the examples it names, but its entries are not checked:
there every Java entry would look stale.

### The command line and the workflow

- `run-examples <content-dir> [--lang pt|en] [--only <island>] [--track
  java|rust]`. Without `--track`, every track that has examples runs; a
  missing toolchain for a track with examples is an error, never a silent
  skip. With `--track`, a track with no examples yet reports 0 and passes.
- `content.yml` has two jobs in parallel: `java-examples` (the former job,
  with `--track java`) and `rust-examples` (the pinned toolchain from its
  file, the same pinned `postgres` service image as `ci`, a cache of the
  registry and the examples' target folder keyed on the toolchain file,
  `Cargo.lock` and `Cargo.toml`, the Rust integration tests, then PT and
  EN, 45 minutes). The path filters include `crates/content/data/**`.

### Alternatives rejected

- **A shell runner per language** (a script that builds and runs): lost to
  untested string glue; the Rust runner's rules are unit-tested.
- **One container image per language:** slower, and one more thing to
  maintain and pin.
- **Free dependency versions** (`deps = ["tokio@1"]`, resolved on each
  run): outputs drift when a crate releases.
- **An enum of languages instead of a trait** (this ADR's first draft):
  fine for two languages, but every operation became a `match` in
  `mod.rs`; the trait keeps each language's rules in its own file.

## Consequences

- A Rust example's output is the pinned release's. A pin bump is a
  dedicated PR that reruns every Rust example.
- The first run downloads and builds the crates it needs (minutes); later
  runs reuse the shared target folder and take seconds per example.
- A content PR can only use crates of the table; a new crate waits for a
  Dev PR.
- The next tracks add a file under `run/` and one line in `runners()`.

## Links

- Spec, section 7.1.
- [ADR 017](017-content-checks.md): the real outputs check and the varies
  list.
- [Content format](../content-format.md#language-files-ptmd-and-enmd):
  how a Rust example, its deps and its command are written.
- `crates/content/data/rust-examples/`: the toolchain, the pin table and
  the lock.
