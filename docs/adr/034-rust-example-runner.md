# 034. The Rust example runner

- **Status:** Accepted
- **Date:** 2026-12-07

## Context

Every shown output must be real (spec 7.1, ADR 017). `run-examples` only
ran Java, and the Rust track (C1) is next. A Rust example cannot run like
a Java one: it needs a Cargo project, a compile step that can take longer
than the run itself, and crates from crates.io instead of Maven jars. Its
output also depends on the compiler release (panic messages, `Debug`
formats), so the release has to be fixed the way JDK 25 is for Java.

## Decision

- **One runner per language, chosen by an enum.** `run/mod.rs` holds what
  every language shares (examples, verdicts, `normalize`, the timeout, the
  `varies` judging); `run/java.rs` and `run/rust.rs` hold the rest. A
  `Language` enum (`Java`, `Rust`) picks the runner with a `match`, taken
  from the code block's info string. A `Runner` trait with trait objects
  was the alternative; it only pays off when code outside the crate adds
  runners, and here the set is closed and small, so the enum is simpler
  to read and the compiler points at every `match` when a language is
  added. The Java runner moved as it was: same commands, same verdicts.
- **Pinned toolchain.** Rust examples build with `rustup run 1.100.1`
  (`run::rust::TOOLCHAIN`), an exact release, never `stable`. Each
  generated project also carries a `rust-toolchain.toml` with that
  release, so `cargo run` in its folder by hand gives the same output.
  The repository's own `rust-toolchain.toml` (the game's `stable`) is not
  touched: the game can move to a new release without re-recording the
  outputs. `rustup run` names the toolchain explicitly, so a
  `RUSTUP_TOOLCHAIN` set by an outer `cargo` cannot override it, and it
  does not install a missing toolchain: the runner checks once and stops
  with the install command. Moving to a new release is a content change:
  change the constant and `RUST_EXAMPLES_TOOLCHAIN` in `content.yml` (a
  test keeps them equal) and re-run every Rust example.
- **The project.** Each example becomes a project with `edition = "2024"`
  and its code as `src/main.rs`, whatever the IDE file name (so a panic
  location reads `src/main.rs:5:24`). The shown command must be
  `cargo run`, optionally with `-q`, `--release` and `-- <args>`; the run
  uses that profile and those arguments, and any other command stops the
  run, because the output would not be the one the player sees.
- **Exact crate deps.** A Rust `deps` entry in `meta.toml` is
  `name@=x.y.z`, optionally followed by `features=a,b`
  (`"tokio@=1.43.0 features=rt,macros"`). Anything but an exact `=`
  version is rejected with the reason, before the first build. The `@`
  tells a crate from Maven coordinates (`group:artifact:version` never has
  one), so a core file with a Java and a Rust variant can list both kinds;
  each runner takes its own.
- **Transitive versions drift, and that is accepted.** The pins are
  exact for the crates an example names, not for their own dependencies:
  each project resolves a fresh `Cargo.lock`. A committed lockfile per
  example (built with `--locked`) would pin everything but adds a
  generated file per example to review. The examples are meant to use few,
  small crates whose own dependencies do not change what they print; if a
  transitive release ever changes an output, the run catches it and the
  example's deps are pinned further (the dependency itself listed with
  `=`).
- **Build, then run.** The runner builds with
  `cargo build --quiet [--release]`, with its own limit `BUILD_TIMEOUT`
  (300 s), then runs the binary with the usual 30 s `TIMEOUT`. A slow first
  build of a dependency tree does not eat the example's run time, and
  cargo's own messages never mix with the program's output. A build that
  fails is a `Mismatch` with the compiler's messages as stderr; a build
  over its limit is a `TimedOut`.
- **Shared target folder.** Every project builds with the same
  `CARGO_TARGET_DIR`, so the crates the examples share compile once and
  stay compiled between runs: `$LAMBDARIA_EXAMPLES_TARGET_DIR`, or a
  folder in the system's temporary folder. Each project gets the package
  name `example-<index>`, unique in the run, so the binaries do not
  overwrite each other, and the same in every run, so the folder does not
  grow with each run. Two runs at once must use different folders.
- **Same verdicts, same comparison.** The output goes through the same
  `normalize`. stderr is part of the output when the recorded output shows
  a panic (`panicked at`), as Java's does for an exception. A `varies`
  entry works the same: the run must exit with 0 and no panic, unless the
  recorded output shows a panic, which the run must then show too. Since
  Rust 1.100 a panic line holds the thread's id
  (`thread 'main' (37832362) panicked at ...`), which changes on every
  run, so an example whose output shows a panic goes in the varies list.
- **CI.** The `content` workflow installs the pinned toolchain
  (`--profile minimal`) next to the game's, and caches the crates.io
  registry, `~/.cargo/git` and the shared target folder, keyed on the
  toolchain and the `deps` of `content/**/meta.toml`. It still runs only
  when `content/`, `crates/content/` or the workflow change. The Rust
  integration tests are `#[ignore]`d like the Java ones and run in its
  `--ignored` step.

## Consequences

- **Rule:** a Rust example's deps are exact (`=x.y.z`); its command is a
  plain `cargo run`.
- **Rule:** a new toolchain release is a reviewed content change, never a
  side effect of a new `stable`.
- Recorded outputs of examples that fail to compile (a borrow-checker
  error shown on purpose) are not compared yet: the build stops before the
  run. Such an example has no `output` block for now.
- The code is in `crates/content/src/run/` (`mod.rs`, `java.rs`,
  `rust.rs`); the fixtures in `crates/content/tests/fixtures/rust-content/`.

## Links

- Spec, section 7.1.
- [ADR 017](017-content-checks.md): the real outputs check and the varies
  list.
- [Content format](../content-format.md#language-files-ptmd-and-enmd):
  how a Rust example and its deps are written.
