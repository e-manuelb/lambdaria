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

## Kotlin (C2 Task 1, 2026-12-13)

The third runner, `crates/content/src/run/kotlin.rs`, behind the same
trait (unchanged). Its data is in `crates/content/data/kotlin-examples/`.

### The compiler and the JDK

- `kotlin-version.toml` pins the compiler to an exact stable release
  (2.5.0) as `org.jetbrains.kotlin:kotlin-compiler-embeddable`, with the
  jar's SHA-256. It comes from Maven Central like the libraries, into the
  same `~/.m2`, and runs as `K2JVMCompiler`, which prints what `kotlinc`
  prints. Nothing is downloaded outside Maven Central.
- The version policy is Rust's: the pin changes only in a dedicated
  `chore(content):` PR by the Dev, at most once per content milestone,
  which reruns every Kotlin example and updates any diagnostic that
  changed. Content PRs never change the pin, the table or the lock.
- The JDK is the Java runner's (`JAVA_HOME`, Temurin 25 in CI); the
  runner refuses an older one. The compiler runs on 25.
- The compiler gets only paths and plugins: `-no-stdlib -no-reflect`
  (the stdlib comes from the pins, not from a Kotlin home), `-cp`, `-d`
  and one `-Xplugin` per plugin jar of the example's pins. A flag that
  changes meaning (`-jvm-target`, `-Werror`, `-opt-in`) must be in
  `files.command`, and is then passed as written. The driver JVM gets
  `--enable-native-access=ALL-UNNAMED --sun-misc-unsafe-memory-access=allow`,
  which only silence JDK 25's notices about the compiler's internals.

### The pin table and the lock

- `files.deps` lists pin names of `pins.toml` only
  (`deps = ["coroutines", "ktor-test"]`); an unknown name stops the run.
  Each pin is one or more exact coordinates; a compiler plugin
  (`plugin = true`, the serialization plugin) goes to `-Xplugin`, not to
  the classpath.
- Resolution is transitive (unlike the Java runner): `prepare` writes one
  Maven module per distinct set of pins in the run, plus one for the
  compiler and one for the plugins (only the listed jars), and resolves
  them in one `mvn dependency:list` with the pinned plugin
  (`DEPENDENCY_PLUGIN`).
- Every resolved jar, the compiler's included, must be in `lock.txt` with
  the same SHA-256, or the run stops and names it. The lock holds what the
  compiler, each pin alone and all pins together resolve to; it is
  generated, never edited by hand
  (`LAMBDARIA_KOTLIN_WRITE_LOCK=1 cargo test -p lambdaria-content --test it -- --ignored run::kotlin_lock`),
  and the `kotlin_lock_matches_the_pin_table` test fails when it is stale.
  A combination of pins can in principle resolve a version that no pin
  alone and not all pins together give (Maven's nearest-wins rule); the
  run then stops, and the Dev adds that set to `lock_modules`.
- Each example's classpath is the stdlib plus its own pins' closure, so an
  undeclared import does not compile.

### Compiling: one batch, and a cache

- Each example is written as `ex-<index>/src/<heading file name>`, so
  `preco.kt` gives the class `PrecoKt` and stack traces say `preco.kt`.
- All examples of a run compile in `prepare`, in one JVM: a small driver
  (`CompileDriver.java`, run by the JDK's source launcher) calls the
  compiler once per example and writes each one's diagnostics and exit
  code apart. A fresh JVM per example costs about 1.2 s of startup and
  warm-up; in the batch, the first compile takes about 1.2 s and each next
  one 30 to 130 ms. Compile-only examples compile in the same batch
  (the plan suggested compiling them one by one when judged; the batch is
  faster and gives the same diagnostics). The whole compile has its own
  limit, 15 minutes (`COMPILE_LIMIT`); past it, the run stops.
- A compile cache (`$LAMBDARIA_KOTLIN_EXAMPLES_CACHE`, default
  `kotlin-examples` in the user's cache folder) keeps each example's classes,
  diagnostics and exit code under a key of the compiler version, the pin
  table and lock, the file name, the code, the pins and the command. An
  unchanged example is not compiled again. The `content` workflow caches
  the folder. Entries are never pruned; the workflow's cache is replaced
  when the pins change. Two runs at once must not share it.
- Measured on a laptop (Apple silicon, JDK 25): the fixture's 10 examples
  (Ktor and PostgreSQL included) take 7 s cold and 4 s warm; 60 small
  examples take 12 s cold and 5 s warm, about 0.12 s per compile and
  0.05 s per run. About 380 examples project to under 2 minutes cold.
- CI: a `kotlin-examples` job in `content.yml`, scoped like the Java and
  Rust jobs by `.github/scripts/content-scope.sh` (`kotlin` and `kt`
  fences): a pull request runs it for `content/kotlin/` or a core master
  with Kotlin code, and only for the masters it changed (`--masters`).

### The five command shapes

`<file>` is the heading's file name, `<name>` its stem and `<Class>` the
file's class (`PrecoKt`) or a class named like the file
(`CalculadoraTest`); the runner checks both against the heading.

| `files.command` | Mode | Compared |
|---|---|---|
| `kotlinc <file> -include-runtime -d <name>.jar && java -jar <name>.jar` (the default without `files.command`) | run | stdout; stdout and stderr when the recorded output shows `Exception in thread "main"`, and then the exit code must be 1 |
| `kotlinc -cp "libs/*" <file> -d out && java -cp "out:libs/*" <Class>` (`java -cp out <Class>` without `-cp "libs/*"`) | run | the same |
| `kotlinc <file>`, optionally `-cp "libs/*"` | compile-only | the compiler's diagnostics; the compile must fail |
| `kotlinc -cp "libs/*" <file> -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp "out:libs/*" --select-class <Class>` | test | the console launcher's stdout; exit code 0, or 1 when the recorded output shows failed tests |
| `kotlinc <file> -d out && javap -c -p -cp out <Class>`, optionally `-cp "libs/*"` on `kotlinc` | bytecode | `javap`'s stdout |

- The run mode runs the compiled class with the example's classpath
  instead of building the jar: the output is the same, and the classes
  can be cached.
- The test mode adds `--disable-banner --disable-ansi-colors --details=tree`
  and needs the `junit-console` pin. The launcher bundles the JUnit
  Platform and its engines, so the runner leaves the `org.junit` jars of
  the pins off its `-cp`, or Jupiter would be found twice.
- The shown command is `files.command` with the file name, the jar and
  the class renamed to the heading's (`view.rs`, `shown_command`).

### Normalization

On top of the shared one: the source's paths become the heading's file
name (`preco.kt:4:9: error: ...`) and other paths into the work folder
become relative; `info:` lines, `warning:` notices about `JAVA_HOME` or a
daemon, and the JVM's `WARNING:` and `Picked up ...` lines are dropped
(warnings about the example's code stay); in test mode
`Test run finished after N ms` becomes `0 ms`; in a run with an exception,
a coroutine's identity hash (`BlockingCoroutine{Cancelling}@6d06d69c`)
becomes `@0`. The recorded output gets the same two rewrites, so a lesson
may show the real values. `JAVA_TOOL_OPTIONS`, `_JAVA_OPTIONS` and
`JDK_JAVA_OPTIONS` are unset; the program runs with
`-Dkotlinx.coroutines.debug=off` and UTF-8 stdout and stderr. The 30 s
timeout applies to the run only, never to the compile.

### Database and varies list

An example with the `postgresql` pin gets a fresh database `ex_<index>`
on the server of `DATABASE_URL` (the Rust runner's `psql` helpers, now in
`run/mod.rs`), as `JDBC_DATABASE_URL`
(`jdbc:postgresql://host:port/ex_<index>?user=...&password=...`), dropped
afterwards. Without `DATABASE_URL` the run stops before the compile and
names the example. A varies entry may say `track = "kotlin"`.

### Alternatives rejected

- **Gradle per example:** minutes per run, the network at build time, and
  a build tool's output in every lesson.
- **`kotlinc` per example in a fresh JVM:** about 1.2 s of startup per
  example, against 30 to 130 ms in the batch.
- **The `kotlin-compiler-<v>.zip` release:** a second download source and
  cache; the embeddable jar from Maven Central is checked by the same lock.
- **Free Maven coordinates in `files.deps`**, as the Java track: the
  transitive jars would drift and the lock could not catch it.
- **Kotlin scripts (`.kts`) for examples:** not how Kotlin programs are
  written, and the trap and file conventions use `.kt`.

## Python (C3 Task 1, 2026-12-13)

The fourth runner, `crates/content/src/run/python.rs`, behind the same
trait (unchanged). Its data is in `crates/content/data/python-examples/`.

### The interpreter, uv and the version policy

- **uv** (MIT OR Apache-2.0, one static binary) is pinned to the exact
  release `0.13.7` by `[tool.uv] required-version = "==0.13.7"` in
  `pyproject.toml`. `check_toolchain` runs `uv --version` and fails, naming
  the expected release, when it is missing or another release. In CI,
  `astral-sh/setup-uv` (pinned by SHA) reads the same field.
- **CPython** is pinned by `.python-version` to `3.15.2`, the newest 3.15
  patch on the day this started, within `requires-python = "==3.15.*"`.
  uv installs it (`uv python install`, python-build-standalone builds) and
  the runner only ever calls the `python3` of an environment uv created
  with `--managed-python`, never one from `PATH`. Every pin with native
  code (NumPy, pydantic-core, SQLAlchemy, mypy and its helpers) ships
  `cp315` manylinux x86_64 wheels, and SQLAlchemy 2.1 no longer needs
  greenlet, so the 3.14 fallback of the plan was not needed.
- The policy is Rust's and Kotlin's: the interpreter, uv and the lock
  change only in a dedicated `chore(content):` PR by the Dev, at most once
  per content milestone, which reruns every Python example and updates any
  traceback or message that changed. Content PRs never change the pins,
  the table or the lock.
- The runner passes no interpreter flag. A flag that changes meaning
  (`-W error`, `-X dev`) is in `files.command`.

### The pin table, the lock and one environment per pin set

- `files.deps` lists pin names only (`deps = ["fastapi", "pytest"]`); an
  unknown name stops the run. Each pin is one PEP 735 dependency group of
  `pyproject.toml`, with exact `==` versions (the runner refuses a loose
  one): `fastapi` (with `httpx`, for `TestClient`), `pydantic`,
  `sqlalchemy` (with the pure-Python `pg8000` driver), `pytest`, `mypy`,
  `ruff` and `numpy`.
- Resolution is transitive, and the committed `uv.lock` holds every
  package of every group with the SHA-256 of each file (35 packages). The
  `content` workflow runs `uv lock --check`, which fails when the lock is
  not what the table resolves to.
- For each distinct set of pins in a run, `prepare` builds one
  environment: `uv venv --no-project --no-config --relocatable
  --managed-python --python 3.15.2 <env>`, then, if there are pins,
  `uv export --locked --no-default-groups --no-emit-project --format
  requirements.txt --group <pin>...` (every package of those groups, with
  hashes) and `uv pip install --no-config --require-hashes --no-deps
  --python <env>/bin/python3 -r <that file>`. A hash that does not match
  stops the run, as uv reports it. Examples without pins share one bare
  environment. An undeclared `import fastapi` fails with
  `ModuleNotFoundError`, as the reader's would.
- **The cache.** Environments are kept under
  `$LAMBDARIA_PYTHON_EXAMPLES_CACHE` (default: `python-examples` in the
  user's cache folder), each keyed on a SHA-256 of a format tag, the uv
  release, the CPython release, the lock and the pin set. An environment is
  built in a folder of its own (`<key>.partial-<pid>-<n>`), marked `ready`
  and renamed; only a `ready` one is used, and read-only, so two runs at
  once never use half an environment. Building all of a run's
  environments has its own limit, 10 minutes (`ENVIRONMENTS_LIMIT`); the
  30 s timeout applies to each example's run only. The workflow caches
  the folder, keyed on the three pin files, and setup-uv caches uv's own
  wheels.

### Running an example

- Each example runs in its own folder `ex-<index>/` (the same name as a
  Rust member), its file written under the heading's name, with the
  environment's `bin/` first on `PATH` and `VIRTUAL_ENV` set to it.
- **The environment** is built from a list (see "Hardening" below), so no
  `PYTHON*`, `PYTEST_*`, `MYPY*`, `RUFF_*` or color variable of the machine
  reaches an example. The runner sets `PYTHONDONTWRITEBYTECODE=1`,
  `PYTHON_COLORS=0`, `NO_COLOR=1`, `COLUMNS=80` (pytest's `====` lines),
  `MYPY_CACHE_DIR` inside the example's folder, `HOME` and
  `XDG_CONFIG_HOME` inside it too (so no user Ruff or mypy config is
  read), and in test mode `PYTEST_ADDOPTS=-p no:cacheprovider`.
- **Why `PYTHONHASHSEED` is not fixed.** A fixed seed would make the
  order of a `set` of strings look stable in a lesson while the reader's
  own run prints another order. Leaving hashing random keeps lessons
  honest: an example whose output depends on it fails here as it would
  for the reader, and is rewritten (`sorted(...)`) instead.

### The six command shapes

`<file>` is the heading's file name: `<module>.py`, the module an ASCII
identifier (`preco.py`, `test_preco.py`), checked against the command.
Without `files.command` the shape is `python3 <file>`. Anything else is an
error; `test`, `type-check` and `lint` need their tool's pin in `deps`.

| `files.command` | Mode | Compared |
|---|---|---|
| `python3 <file>`, optionally `-W error` and/or `-X dev` before `<file>` | run | stdout; stdout and stderr when the recorded output shows `Traceback (most recent call last):` or a `SyntaxError` (or `IndentationError`, `TabError`), and then the exit code must be 1, else 0 |
| `python3 -m pytest -q <file>` or `python3 -m pytest -v <file>` | test | pytest's stdout; exit code 1 when the recorded output shows failed tests, else 0 |
| `python3 -m mypy --strict <file>` | type-check | mypy's stdout; exit code 0 when the recorded output ends in `Success: no issues found`, else 1 |
| `ruff check <file>` or `ruff format --diff <file>` | lint | Ruff's stdout then stderr (the diff goes to stdout, `1 file would be reformatted` to stderr); exit code 1 when the recorded output shows findings (`Found N errors`) or a diff, else 0 |
| `python3 -m dis <file>` | bytecode | `dis`'s stdout |
| `python3 -m cProfile -s ncalls <file>` | profile | stdout, timings normalized |

The program is the environment's `bin/python3` or `bin/ruff`, with the
command's words as arguments: no shell. The shown command is
`files.command` with the file name replaced by the heading's.

**Profile mode is kept.** The fixture's profile example (a recursive
`fib(10)`: 177 calls of `fib`, then the built-ins) gave the same
normalized output on 20 runs in a row (`python_profile_mode_is_stable`,
run in the `python-examples` job). Rows with equal call counts keep the
order `pstats` gives them, which follows the program, not the clock.

### Normalization

On top of the shared one (carriage returns, trailing whitespace, trailing
blank lines), and leading blank lines dropped:

- the example's absolute path (and its real path, through macOS's
  `/var` → `/private/var` link) becomes the heading's file name
  (`File "preco.py", line 4`, `preco.py:4: error: ...`), and other paths
  into its folder become relative;
- paths into a `site-packages` folder become `.../site-packages/`, and
  into the standard library `.../lib/python3.15/`;
- `at 0x<hex>` becomes `at 0x0` in the stderr of a run with a traceback
  and in bytecode mode only (`<code object f at 0x0, ...>`); stdout of a
  plain run is compared as printed;
- test mode: the duration becomes `in 0.00s`, and the `====` padding of
  the summary line, whose width follows the duration, becomes one `=` on
  each side; with `-v`, `platform <os> -- ... -- <interpreter path>`
  becomes `platform linux -- ...` (the path dropped), `rootdir:` becomes
  `rootdir: work`, and a `cachedir:` line is dropped;
- profile mode: the header's `in N seconds` and the four time columns
  become `0.000`, laid out as `pstats` does; the call counts stay.

The recorded output gets the same rewrites, so a lesson may show the real
duration, platform, paths and timings of the run it was recorded with.

### Database and varies list

An example with the `sqlalchemy` pin gets a fresh database `ex_<index>`
on the server of `DATABASE_URL` (the shared `psql` helpers of
`run/mod.rs`), as its own `DATABASE_URL` in SQLAlchemy's form
(`postgresql+pg8000://user:password@host:port/ex_<index>`, the admin URL's
query dropped, since pg8000 does not take `sslmode`), dropped afterwards.
Without `DATABASE_URL` the run stops before the first environment is
built and names the example. A varies entry may say `track = "python"`;
entries without `track` still mean `java`.

### Time

Measured on a laptop (Apple silicon), the fixture's 15 examples (7 pin
sets, FastAPI and PostgreSQL included): 9.6 s cold (empty environment
cache and an empty `UV_CACHE_DIR`, CPython already installed) and 2.8 s
warm. Per example, warm: a plain run, `dis` and `cProfile` about 0.02 to
0.03 s, Ruff 0.01 s, NumPy 0.12 s, mypy `--strict` 0.27 s (its cache is
per example, so always cold), pytest 0.30 s, a FastAPI `TestClient` 0.46 s.
About 380 examples per language, mostly plain runs, project to about
1.5 minutes per language warm and 2 minutes cold.

CI: a `python-examples` job in `content.yml`, scoped like the others by
`.github/scripts/content-scope.sh` (`python` and `py` fences): a pull
request runs it for `content/python/` or a core master with Python code,
and only for the masters it changed (`--masters`).

### Alternatives rejected

- **pip-tools with `pip install --require-hashes`:** one lock file per pin
  set or one shared environment, a separate Python installer, and slower
  installs. uv's `export` still writes a hashed `requirements.txt` that
  plain pip can install, so a reader without uv loses nothing.
- **One shared environment with every pin:** an undeclared import would
  run, and the lesson's `deps` would lie.
- **`actions/setup-python` for the interpreter:** a second pin source; uv
  installs the same CPython release locally and in CI from one file.
- **pyright for type checks:** needs Node.js, and its PyPI wrapper
  downloads Node at run time, outside the lock.
- **A container per example:** slower, and one more image to pin, as for
  Rust.

## JavaScript/TypeScript (C4 Task 1, 2026-12-13)

The fifth runner, `crates/content/src/run/js_ts.rs` (`JsTsRunner`; `_`
because a Rust module name cannot hold `-`), behind the same trait
(unchanged). Its data is in `crates/content/data/js-ts-examples/`. The
track id is `js-ts`; `javascript`, `js`, `typescript` and `ts` blocks
belong to it.

### Node.js, npm, TypeScript and the version policy

- **Node.js** is pinned by `node-version.toml` (and `.node-version`, the
  same release, for version managers and `actions/setup-node`) to
  `26.15.0`, the newest 26.x LTS release on the day this started, with the
  SHA-256 nodejs.org publishes for the Linux x64 archive in its
  `SHASUMS256.txt`. **npm** is the one bundled with it, `11.21.3`, also in
  `node-version.toml` and in `package.json`'s `packageManager`.
  `check_toolchain` runs `node --version` and `npm --version` and fails,
  naming the expected release, when either is missing or another release;
  the `js-ts-examples` job checks both against the file too.
- **TypeScript** `6.0.3` (the newest 6.0.x) and `@types/node` `26.6.12`
  (the newest 26.x, so `tsc` knows the pinned Node's APIs) are in
  `package.json` and always installed.
- The policy is the other runners': Node, npm, TypeScript and the lock
  change only in a dedicated `chore(content):` PR by the Dev, at most once
  per content milestone, which reruns every JS/TS example and updates any
  stack trace or diagnostic that changed. Content PRs never change the
  pins, the table or the lock.

### Type stripping, the shared `tsconfig.json` and one batch `tsc`

- A `.ts` file runs with plain `node <file>.ts`: Node 26's type stripping
  is stable, on by default and prints no warning
  (`type_stripping_needs_no_flag_or_warning`, and
  `js_ts_typescript_example_runs_and_matches` checks the pinned Node's
  stderr is empty). Node ignores `tsconfig.json` when running; non-erasable
  syntax (`enum`, runtime `namespace`, parameter properties) cannot run,
  since `--experimental-transform-types` is gone in Node 26, and the
  runner refuses that flag.
- `tsconfig.json`: `strict`, `noEmit`, `target`/`module`/`moduleResolution`
  `esnext`/`nodenext`/`nodenext`, `erasableSyntaxOnly` (so `tsc` reports
  what Node could not strip, as `TS1294`), `verbatimModuleSyntax`,
  `allowImportingTsExtensions`, `types: ["node"]`, `skipLibCheck` and
  `noErrorTruncation`. Stricter options are added per example on the
  command line, never to the shared file; the runner accepts eight
  (`--noUncheckedIndexedAccess`, `--exactOptionalPropertyTypes`,
  `--noImplicitReturns`, `--noImplicitOverride`,
  `--noFallthroughCasesInSwitch`, `--noPropertyAccessFromIndexSignature`,
  `--noUnusedLocals`, `--noUnusedParameters`), each at most once.
- **Every TypeScript example is type-checked**, whatever its mode.
  `prepare` writes `tsconfig.batch.json` (extends the shared file, lists
  every TS example that is not in type-check mode as `ex-<index>/<file>`)
  and runs `tsc -p tsconfig.batch.json --pretty false` once. Each
  diagnostic starts with its example's folder and is mapped back to it
  (continuation lines stay with the diagnostic above them); a line that
  names no example (a broken config) stops the run. A run or test example
  with diagnostics fails without running: a mismatch with `tsc`'s exit
  code and the diagnostics, and the note that only a `npx tsc --noEmit`
  example may show them. A type-check example runs its own `tsc` in its
  folder, whose `tsconfig.json` extends the shared one and lists only its
  file.

### The pin table, the lock and the import check

- `files.deps` lists pin names only (`deps = ["fastify", "pg"]`); an
  unknown name stops the run. The table is `"lambdariaPins"` in
  `package.json`, each name with the packages it allows: `fastify`
  (`fastify`), `fastify-rate-limit` (`fastify`, `@fastify/rate-limit`),
  `pg` (`pg`, `@types/pg`), `ws` (`ws`, `@types/ws`), `zod` (`zod`),
  `eslint` (`eslint`, `@eslint/js`, `typescript-eslint`) and `prettier`
  (`prettier`). `typescript` and `@types/node` need no name. Every
  dependency has an exact version (the runner refuses a range), and every
  package a pin allows must be a dependency. No Vitest, benchmark library,
  ORM or bundler.
- The committed `package-lock.json` (lockfile v3, 171 packages) holds each
  package's `integrity` hash. `prepare` copies the data files into the
  runner's work folder and runs `npm ci --ignore-scripts --no-audit
  --no-fund` there once, with the cleaned environment below: an integrity
  mismatch, a package missing from the lock, or a lock that disagrees with
  `package.json` stops the run with npm's message. No install script runs.
  Every license in the lock is permissive (MIT, ISC, Apache-2.0, BSD,
  BlueOak-1.0.0); none is copyleft.
- **One install, checked imports.** npm hoists transitive packages, so
  isolation is a check instead of separate installs. Before anything is
  installed, the runner reads each example's `import ... from '<x>'`,
  bare `import '<x>'`, `export ... from '<x>'`, `import('<x>')` and
  `require('<x>')` specifiers (a plain text scan: an `import(` inside a
  comment or a string counts too, so lessons avoid it) and accepts `node:`
  built-ins, relative paths (`./`, `../`) and the packages its pins allow
  (a subpath such as `fastify/types/...` is its package). Anything else
  stops the run, naming the example and the specifier: a hoisted `pino`
  is not allowed by the `fastify` pin. A non-literal `import()` or
  `require()` stops it too.
- **Where the examples find the packages.** Each example folder is
  `<work>/ex-<index>/`, directly under the install. Node's resolution,
  `tsc` and ESLint walk up from the file and find `<work>/node_modules`, so
  no link per folder is needed (one less thing that differs between
  macOS, Linux and a reader's checkout).

### Running an example

- The folder holds the file under the heading's name, a `package.json`
  with `"type": "module"`, and for TypeScript the `tsconfig.json` above.
  The working directory is that folder. `node` is the absolute path of the
  pinned release (`process.execPath`), and its folder is put first on
  `PATH`. Tools run from `<work>/node_modules/.bin/<tool>`, with the
  command's words as arguments: `npx` is never called, so nothing can be
  downloaded, and there is no shell.
- **The environment** is built from a list (see "Hardening" below), so no
  `NODE_*` or `ESLINT_*` variable, color switch or `CI` of the machine
  reaches an example. The runner sets `NO_COLOR=1`,
  `NODE_DISABLE_COLORS=1`, `TZ=UTC` and `LANG=C.UTF-8`. Official Node builds
  carry full ICU, so `Intl` output with an explicit locale is the same
  everywhere; an example that formats with the default locale prints what
  `C.UTF-8` gives.
- The timeout is the shared 30 s per example run. `prepare` (`npm ci`
  and the batch `tsc`) has its own limit, 10 minutes for the whole set
  (`PREPARE_LIMIT`).
- Examples may listen on `127.0.0.1` port `0`; the runner does not sandbox
  the network, and QA rejects an example that reaches beyond loopback or
  the database.

### The five command shapes

`<file>` is the heading's file name: an ASCII name with `.js`, `.mjs`,
`.ts` or `.mts` (no `.cjs`, `.jsx` or `.tsx`), whose extension must match
the block (`javascript`/`js` or `typescript`/`ts`). The command names the
file of `files.name`, which must be the heading's. Without
`files.command` the shape is `node <file>`. Anything else stops the run;
`lint` needs its tool's pin in `deps`.

| `files.command` | Mode | Compared |
|---|---|---|
| `node <file>`, optionally `--allow-natives-syntax`, `--expose-gc` and/or `--stack-trace-limit=<n>` before `<file>`, each at most once | run | stdout; stdout then stderr when the recorded output shows an uncaught error (its last line starts with `Node.js v`) or a `SyntaxError: ` line, and then the exit code must be 1, else 0 |
| `node --test --test-reporter=spec <file>` | test | the spec reporter's stdout; exit code 1 when the recorded output shows failed tests (`ℹ fail <n>` with n > 0, or `failing tests:`), else 0 |
| `npx tsc --noEmit`, optionally with the stricter options above (heading must be TypeScript) | type-check | `tsc`'s stdout, run with `--pretty false` added; a non-zero exit code when the recorded output shows `error TS<n>:` lines, else 0 |
| `npx eslint <file>` or `npx prettier --check <file>` | lint | the tool's stdout then stderr; exit code 1 when the recorded output shows findings (`✖ <n> problem(s)` or `[warn]` lines), else 0 |
| `node --print-bytecode --print-bytecode-filter=<name> <file>` | bytecode | stdout, addresses normalized |

ESLint uses the bundled `eslint.config.js`: `@eslint/js` recommended for
JavaScript, with Node's globals, and typescript-eslint's
`recommendedTypeChecked` for TypeScript, typed through its project
service (so a floating promise is found). Prettier uses the default
options (`.prettierrc.json` is `{}`). The shown command is
`files.command` with the file name replaced by the heading's; the
`--print-bytecode-filter` name is a function name, so it must be the
same in PT and EN.

**Bytecode mode is kept.** The fixture's bytecode example (a two-argument
`total`) gave the same normalized listing on 20 runs
(`js_ts_bytecode_mode_is_stable`, run in the `js-ts-examples` job), and
by hand on 20 separate processes.

### Normalization

On top of the shared one (carriage returns, trailing whitespace, trailing
blank lines):

- the example's folder (as given and as its real path, through macOS's
  `/var` → `/private/var` link), bare or as a `file://` URL, followed by
  the file becomes the heading's file name, and other paths into the
  folder become relative: the error header reads `preco.ts:4`, a frame
  `at total (preco.ts:4:9)`, ESLint's header `preco.ts`;
- any path up to a `node_modules/` folder (`file://` or not) becomes
  `node_modules/`, so a frame inside Fastify reads the same on every
  machine; `node:internal/...` frames stay as Node prints them;
- `tsc` names files relative to the folder it runs in, so a diagnostic
  reads `preco.ts(4,9): error TS2322: ...`;
- test mode: every `(<n>ms)` becomes `(0ms)` and `ℹ duration_ms <n>`
  becomes `ℹ duration_ms 0`;
- bytecode mode only: `0x<hex>` becomes `0x0`;
- the trailing `Node.js v26.15.0` line of an uncaught error stays: it is
  real, and changes only with a pin bump.

The recorded output gets the same rewrites.

### Database and varies list

An example with the `pg` pin gets a fresh database `ex_<index>` on the
server of `DATABASE_URL` (the shared `psql` helpers), passed to the
program as its own `DATABASE_URL`
(`postgres://user:password@host:port/ex_<index>`), and dropped
afterwards. Without `DATABASE_URL` the run stops before `npm ci` and names
the example. A varies entry may say `track = "js-ts"`; entries without
`track` still mean `java`.

### Time

Measured on a laptop (Apple silicon), the fixture's 14 examples (all five
modes, Fastify, `node:http` and PostgreSQL): 4.0 s cold (an empty npm
cache) and 3.4 s warm for the whole `run-examples`. `npm ci` 0.9 s cold,
0.6 s warm (89 MB installed, 15 MB of npm cache); the batch `tsc` about
0.3 s. Per example: a plain run or bytecode 0.02 to 0.05 s, `node --test`
0.08 s, Prettier 0.11 s, a type-check `tsc` 0.3 s, typed ESLint 0.65 s
(the slowest). About 380 examples per language, mostly plain runs with a
few dozen lint and type-check ones, project to under 1 minute per
language warm.

CI: a `js-ts-examples` job in `content.yml` (`actions/setup-node`, pinned
by SHA, with `.node-version` and its npm cache keyed on the lock), scoped
like the others by `.github/scripts/content-scope.sh` (`javascript`,
`js`, `typescript` and `ts` fences): a pull request runs it for
`content/js-ts/` or a core master with JS/TS code, and only for the
masters it changed. The other jobs skip the `js_ts_` tests.

### Alternatives rejected

- **A transpile step (`tsc` emit, esbuild, `tsx`, SWC):** a second tool
  between the code and Node, stack traces that point at generated code,
  and one more pin. Node's own stripping runs the file the reader sees.
- **TypeScript 7 (the native compiler), for now:** typescript-eslint does
  not support it yet.
- **One `npm install` per pin set:** one lock per set or an unchecked
  resolution, and minutes per run; the import check gives the same
  guarantee for the code a lesson shows.
- **Deno or Bun as the runtime:** Node is the runtime most readers will
  deploy, and the backend libraries target it first.
- **pnpm or Yarn:** one more tool to pin; npm ships with Node.
- **A `node_modules` link in each example folder:** Node finds the parent
  folder's install anyway, and links behave differently across systems.
- **A container per example:** slower, and one more image to pin, as for
  Rust.

## Go (C5 Task 1, 2026-12-14)

The sixth runner, `crates/content/src/run/go.rs` (`GoRunner`), behind the
same trait (unchanged). Its data is in `crates/content/data/go-examples/`.
The track id is `go`; `go` and `golang` blocks belong to it. Its
integration tests use the prefix `golang_`, because `go_` is part of other
test names and Cargo's filters match substrings.

### The toolchain and the version policy

- **Go** is pinned by the `toolchain go1.27.5` line of `go.mod` (the newest
  1.27 patch on the day this started); `go 1.27.0` sets the language
  version. `check_toolchain` runs `go env GOVERSION` and fails, naming the
  expected release, when `go` is missing or another release. Every `go`
  command runs with `GOTOOLCHAIN=local`, so nothing downloads another
  toolchain in the middle of a run: an older `go` on `PATH` is an error,
  not a silent download. The `go-examples` job installs the release with
  `actions/setup-go` (pinned by SHA, given the version of the
  `toolchain` line; `go-version-file` would read the `go` line) and checks
  `go env GOVERSION` against the `toolchain` line.
- The policy is the other runners': the toolchain, the pinned modules and
  `go.sum` change only in a dedicated `chore(content):` PR by the Dev, at
  most once per content milestone, which reruns every Go example and
  updates any message or stack trace that changed. Content PRs never
  change the pins.

### The pin table, `pins.go` and `go.sum`

- **One module for every example**, `lambdaria.example/goexamples` (a
  path under the reserved `.example` domain, so it can never be fetched,
  and it never shows in an output). `go.mod` requires each pinned module
  at an exact version: `github.com/jackc/pgx/v5` v5.13.0,
  `github.com/coder/websocket` v1.8.16 and `golang.org/x/sync` v0.25.0,
  plus their indirect modules. `go.sum` holds the hash of every module in
  the build list, checked against the checksum database when it was
  written.
- `pins.toml` maps each pin name to the import paths it allows: `pgx`
  (`github.com/jackc/pgx/v5`), `websocket` (`github.com/coder/websocket`)
  and `x-sync` (`golang.org/x/sync`). `pins.go`, behind `//go:build pins`,
  has one blank import per pin, so `go mod tidy` keeps every pin while no
  example uses it. The runner checks the four files agree before anything
  runs: an exact toolchain of the `go` line's release, every required
  module at an exact version with its hash in `go.sum`, every allowed path
  under a directly required module, and one blank import per pin. The job
  runs `go mod verify` and `go mod tidy -diff` too.
- **One download per run, then offline.** `prepare` writes the four files
  into the runner's folder and runs `go mod download` once; every other
  command runs with `GOPROXY=off` and `GOFLAGS=-mod=readonly`, so a
  missing or changed module stops the run instead of being fetched.
- **One module, checked imports.** Every example shares the build list, so
  isolation is a check: the runner reads each file's `import "path"`
  lines and `import ( ... )` blocks and accepts the standard library (a
  first path element without a dot, as the `go` command decides) and the
  paths under the prefixes its pins allow. Anything else stops the run,
  naming the example and the import: `github.com/jackc/pgx/v5` needs the
  `pgx` pin, and `github.com/jackc/puddle/v2` (a module `pgx` pulls in)
  is never allowed.
- Every module in `go.sum` has a permissive license (MIT, ISC, BSD-3,
  BSD-2, Apache-2.0); none is copyleft.

### Running an example

- Each example gets the folder `ex-<index>/` inside the module, with its
  file under the heading's name. The file name is ASCII letters, digits
  and `_`, ends in `.go`, and has no `_<GOOS>` or `_<GOARCH>` suffix (the
  `go` command would build it only on that system); a `_test.go` file
  needs a `go test` shape, and only a test file may have one. The working
  directory is the example's folder; `go` is the pinned release's
  absolute path, started without a shell.
- **The environment** is built from a list (see "Hardening" below), so no
  `GO*` or `CGO_*` variable of the machine reaches an example. The runner
  sets
  `GOTOOLCHAIN=local`, `GOENV=off`, `GOWORK=off`, `GOFLAGS=-mod=readonly`,
  `GOCACHE` and `GOMODCACHE` (below), `CGO_ENABLED=0` (`1` for a race
  example: the race detector needs cgo), `TZ=UTC` and `LANG=C.UTF-8`. A
  command may set one variable before `go`, from `GODEBUG`, `GOGC`,
  `GOMEMLIMIT`, `GOMAXPROCS` and `GOTRACEBACK`, with a plain value
  (`GOTRACEBACK=all go run dump.go`).
- **The build cache** is `$LAMBDARIA_GO_EXAMPLES_CACHE` when set (the job
  sets it and caches it), otherwise `go-examples` in the user's cache
  folder, kept between runs: `GOCACHE` is its `build/` and `GOMODCACHE`
  its `mod/`. `go run` builds into it, so a second run rebuilds only what
  changed. `prepare` runs `go clean -testcache`, so a test example always
  runs instead of printing `(cached)`.
- The timeout is the shared 30 s per example run. `prepare` (the
  download, `gofmt` and `go vet`) has its own limit, 10 minutes for the
  whole set (`PREPARE_LIMIT`).
- Examples may listen on `127.0.0.1` port `0` (`httptest` does); the
  runner does not sandbox the network, and QA rejects an example that
  reaches beyond loopback or the database.

### `gofmt` and `go vet`

- **Every Go file must be `gofmt`-formatted**, except a compile-error
  example whose recorded output is a syntax error (`gofmt` cannot parse
  it). One `gofmt -l` over every file runs in `prepare`.
- **Every example outside `go/go-fundamentals` must pass `go vet`**,
  except the vet and compile-error ones. One `go vet ./ex-0001 ./ex-0002
  ...` runs in `prepare`; its lines start with the example's folder and
  are mapped back to it (a line that names no example stops the run).
- An example with a finding fails without running: a mismatch whose
  actual output is the tool's lines and the note that every Go example is
  `gofmt`-formatted and, outside `go/go-fundamentals`, passes `go vet`.

### The seven command shapes

`<file>` is the heading's file name; the command must name it. Without
`files.command` the shape is `go run <file>`. Anything else stops the run.

| `files.command` | Mode | Compared |
|---|---|---|
| `go run <file>` | run | stdout; stdout then stderr when the recorded output shows a failure (a `panic:` or `fatal error:` line, or a last line `exit status N`), and then the exit code must be 1, else 0 |
| `go build <file>` | compile error | the compiler's stderr, which must start with `# command-line-arguments`; exit code 1 |
| `go vet <file>` | vet | vet's stderr; exit code 1 when findings are recorded, else 0 |
| `go build -gcflags=-m <file>` | escape analysis | the compiler's escape-analysis lines (stderr); exit code 0 |
| `go test <file>` or `go test -v <file>`, each optionally with `-run <regexp>` before `<file>` (test file) | test | stdout; exit code 1 when the recorded output shows `--- FAIL` or a `FAIL` line, else 0 |
| `go run -race <file>` or `go test -race <file>` | race | stdout then stderr, which must show `WARNING: DATA RACE`; exit code 1 |
| `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem <file>` (test file) | benchmark | stdout; exit code 0 |

The shown command is `files.command` with the file name replaced by the
heading's, so a `-run` or `-bench` pattern must match in both languages
(`-run Fuzz`, `-bench .`).

**Race and benchmark modes are kept.** The fixture's race example (two
goroutines writing one counter, ordered by `WaitGroup.Go` and a sleep)
and its benchmark (`-benchtime 1000x -benchmem`) each gave the same
normalized output on 20 runs (`golang_race_mode_is_stable`,
`golang_bench_mode_is_stable`, run in the `go-examples` job).

### Normalization

On top of the shared one (carriage returns, trailing whitespace, trailing
blank lines):

- the example's folder (as given and as its real path, through macOS's
  `/var` → `/private/var` link) is removed, so a message reads
  `./preco.go:4:2: ...` or `preco.go:4:2: ...` as Go prints it relative
  to the folder, and a frame `.../preco.go:12 +0x0`; paths into this
  toolchain become `$GOROOT/...` and paths into the module cache
  `$GOMODCACHE/...`; any other Go install's source folder
  (`/usr/local/go/src/`, a CI tool cache) becomes `$GOROOT/src/` and any
  other module cache `$GOMODCACHE/`, so a recorded output pasted from
  another machine compares the same;
- from the runtime's own report on (`panic: `, `fatal error: `, the race
  report's `==================`, `goroutine N [`): every `0x<hex>` becomes
  `0x0`, a stack frame's argument list becomes `(...)`, and every
  goroutine id becomes `N`; what the program printed before stays;
- test and race modes: each `(0.12s)` becomes `(0.00s)` and the
  `ok`/`FAIL` package line ends in `0.000s`;
- benchmark mode: the `goos`, `goarch`, `pkg` and `cpu` header lines get
  fixed values, and each `Benchmark...` line loses its `-<GOMAXPROCS>`
  suffix, its `ns/op` value and its `B/op` value (an average that the
  runtime's background allocations move by a few bytes); the iteration
  count and `allocs/op` stay, since they are what a lesson teaches.

The recorded output gets the same rewrites.

### Database and varies list

An example with the `pgx` pin gets a fresh database `ex_<index>` on the
server of `DATABASE_URL` (the shared `psql` helpers), passed to the
program as its own `DATABASE_URL`, and dropped afterwards. Without
`DATABASE_URL` the run stops before `go mod download` and names the
example. A varies entry may say `track = "go"`; entries without `track`
still mean `java`.

### Time

Measured on a laptop (Apple silicon), the fixture's 17 examples per
language (all seven modes, `httptest`, `coder/websocket`, `x/sync` and
PostgreSQL): 13 s cold (empty build and module caches, including the
download) and 6.2 to 6.4 s warm for the whole `run-examples`. Per example,
cold / warm: a plain run 0.24-1.68 s / 0.08-0.20 s, `go build` with an
error 0.08 / 0.04 s, escape analysis 0.09 / 0.04 s, `go vet` 0.71 / 0.05
s, a test 0.33-1.18 / 0.18-0.22 s, a benchmark 0.39 / 0.26 s, a race run
3.78 / 1.21 s (the slowest: the race runtime builds with cgo). About 380
examples per language, mostly plain runs and tests with a few race
examples, project to 1.5 to 3 minutes per language warm.

CI: a `go-examples` job in `content.yml`, scoped like the others by
`.github/scripts/content-scope.sh` (`go` and `golang` fences): a pull
request runs it for `content/go/` or a core master with Go code, and only
for the masters it changed. The other jobs skip the `golang_` tests.

### Alternatives rejected

- **A `go.mod` per example, or per pin set:** one build list and one
  `go.sum` each, and a separate build cache entry for each; the import
  check gives the same guarantee for the code a lesson shows.
- **A committed `vendor/` folder:** megabytes of third-party code in the
  repository; `go.sum` and the module cache pin the same bytes.
- **Building a binary, then running it, instead of `go run`:** the
  player's terminal shows `go run`, and its `exit status N` line is part
  of what a failing run prints.
- **`gotestsum` or `go test -json`:** one more tool, and an output the
  player does not see.
- **A container per example:** slower, and one more image to pin, as for
  Rust.

## Default cache folders (2026-12-22)

The Python, Kotlin, Go and C# caches default to `<lang>-examples` under
`lambdaria/` in the user's cache folder: `~/Library/Caches` on macOS,
elsewhere `$XDG_CACHE_HOME` or `~/.cache`; without a usable home folder,
the temporary folder. The temporary folder was the default before, but macOS
deletes old files there one by one, which left environments half installed.
The `LAMBDARIA_*_EXAMPLES_CACHE` variables still win, so CI is unchanged. A
variable that is set and empty counts as unset.

## Hardening (2026-12-22)

These rules hold for every runner.

- **Environment from a list.** Every process that runs tools or example code,
  preparation included (install, restore, build, static analysis), starts
  from an empty environment (`run/child.rs`). It gets `PATH`, `HOME`,
  `TMPDIR`, `LANG`, `TZ`, `SSL_CERT_FILE` and `SSL_CERT_DIR`, the few names
  its toolchain needs, and what the runner sets itself. A token, a database
  password or a `DATABASE_URL` of the job is not inherited; an example with a
  database gets only its own. A test fails when a runner builds a command
  outside that module (`psql`, the runner's own tool, is the exception).
  Proxy variables are not inherited either.
- **Other processes' `/proc` (Linux).** An empty environment is not enough:
  `/proc/<pid>/environ` of the tool, of cargo, of the shell of the job and of
  any other process of the same user would still be readable. So every
  example run, and every preparation step with a time limit, starts inside a
  Landlock domain (`run/child.rs`, `walled`, with the `landlock` crate, MIT OR
  Apache-2.0, so no `unsafe`). A process in a domain cannot read the
  environment or the memory of a process outside it. **Limit:** a process
  running as root with `CAP_PERFMON` or `CAP_SYS_ADMIN` can still read the
  environment of a process outside its domain; the runner does not drop
  capabilities, so do not give either to the job that runs the examples. The
  ruleset takes no file access away. It also sets `no_new_privs`, so `sudo`
  does not work in an example. The tool is also marked non-dumpable: the
  walled thread is part of the tool and shares its environment, so this
  covers the moment between the program's start and the end of that thread.
  It needs Linux 5.19 or newer with Landlock; without it the run fails
  instead of running open. **This is not a sandbox:** the example still runs
  as the same user, can read that user's files (a token a CI step wrote to
  disk included), the command lines in `/proc/<pid>/cmdline` and use the
  network. It can also ask a local process outside the domain (the Docker
  daemon, `systemd-run`, the database server) to act or read for it. Other
  systems have no such wall.
- **Output limit.** A program may write up to 16 MiB to each of stdout and
  stderr. They go to files whose size is watched while it runs; past the
  limit its process group is killed and the verdict says so. The runner never
  reads more than the limit of those two streams into memory, and a file never
  blocks a writer the way a full pipe does. The limit does not cover other
  files: the answer file of a workshop exercise, written by its harness, is
  read whole.
- **Process group.** Every example run, and every preparation step with a time
  limit, leads its own group, which is killed when it ends for any reason, so
  background processes do not outlive it.
- **Signals.** A group of its own gets no Ctrl-C from the terminal, so
  `run-examples` catches `SIGINT`, `SIGTERM` and `SIGHUP`, kills every running
  group and exits with 128 plus the signal number (`run/groups.rs`, with the
  `signal-hook` crate, MIT OR Apache-2.0, so no `unsafe`). Limits: `SIGKILL`
  cannot be caught; a program that leaves its group (`setsid`) is not reached;
  the short helpers that stay in the tool's group (Maven's dependency copy,
  `psql`, version queries) get a terminal's Ctrl-C but not a signal sent to the
  tool alone; and `SIGHUP` stops a run even under `nohup`.
- **Exit codes.** A mismatch reports the expected exit code (or "non-zero")
  next to the actual one. A `varies` example that does not finish cleanly is
  reported as such, with its exit code: its output is never compared.
- **C#:** MSBuild node reuse, the MSBuild server and shared compilation are
  off, so no build server stays running. The examples' root has its own
  `Directory.Build.props`, `Directory.Build.targets`,
  `Directory.Packages.props` and an empty `Directory.Build.rsp`, so MSBuild
  stops there and never reads those files from the folders above the cache.
- **Kotlin:** the compiled classes are copied to the run's work folder before
  running, because `codeSource.location.path` is URL-encoded and a cache path
  with a space or an accent would break a lesson that reads it.

## C# (C6 Task 1, 2026-12-14)

The `csharp` track runs its examples with `CSharpRunner`
(`crates/content/src/run/csharp.rs`), on the Go runner's model: a pin table,
a lock, a cleaned environment and a shared normalization.

### Toolchain and pins

- **One SDK, exact.** `crates/content/data/csharp-examples/global.json` pins
  11.0.101 with `rollForward: disable`; `check_toolchain` also needs the
  11.0 NETCore and AspNetCore runtimes. CI installs it with `setup-dotnet`
  from the same file, on Ubuntu 24.04 (ICU 74).
- **Pin table.** `pins.toml` maps a pin name (`npgsql`, `dapper`, `efcore`,
  `testhost`, `xunit`, `fake-time`, `resilience`) to packages; `Directory.Packages.props` holds the versions
  (central package management) and `packages.lock.json` hashes all 50
  packages. `pins.csproj` is a plain `Microsoft.NET.Sdk` project (not Web:
  the lock then keeps `Microsoft.Extensions.Caching.Memory` and `Logging`
  that EF Core needs offline). `Directory.Build.props` sets
  `PublishAot=false`: otherwise the ILCompiler packs break the offline
  restore. Every package is permissive (MIT, Apache-2.0, BSD-3-Clause,
  PostgreSQL license).
- **Offline.** One locked restore of `pins.csproj` from nuget.org fills
  `<cache>/packages`; the examples' root gets a `nuget.config` whose only
  source is that folder, so the examples restore offline. Only the restore is
  offline: the runner does not sandbox the program, which can reach the
  network at run time.
- **Directives.** `#:package` is allowed only for a pin the example lists
  and without a version; `#:sdk` accepts only `Microsoft.NET.Sdk.Web`;
  `#:project` and `#:include`/`#:ref` are errors; `#:property` only from a
  short list. Only the leading region of the file is read: everything before
  the first line of code, where comments and other `#` lines do not end it,
  as the SDK also reads `#:` lines after them.

### Commands

`dotnet run [-c Release] [-e NAME=VALUE]... <File>.cs` and `dotnet build
<File>.cs`; the file must match the `##` heading and be a valid assembly
name. `-e` becomes a process environment variable. Test files (`*Tests.cs`,
dep `xunit`) run with `dotnet run` as well (xUnit v3 in a file-based app).
A test class named like the file stem clashes with xUnit's generated type
(CS0101); the plan check reports it. An example that exits non-zero on
purpose is unsupported; an unhandled exception is the supported failure.

### Spike results

- xUnit v3 report: ANSI colors even when redirected, a path-dependent
  `(ID = '...')`, a locale decimal separator (`0,074s`) and a
  `v4.0.4+<hash> (64-bit .NET 11.0.1)` header. All are normalized; reflection
  frames in failure traces are dropped.
- Unhandled exception: stdout, then stderr, exit code 134 on macOS (Linux
  expected the same; CI confirms).
- Build diagnostics read `/abs/File.cs(1,13): error CS0103: ...`; a
  warning-only build exits 0.
- ICU works: `N2` prints `1.234,56` for pt-BR. The default culture ignores
  `LC_ALL`, so lessons name their culture.

### Build design

Per-example `dotnet build <file> --artifacts-path <dir>`, in parallel (one
worker per CPU, `thread::scope`), then `dotnet run --no-build`. Measured on
a 14-CPU Mac: a build takes 0.6-0.8 s, 28 parallel builds 2.5-2.8 s, a run
with `--no-build` 0.2 s; the 9-example fixture takes about 5 s with restore
and format. About 380 examples project well under 12 minutes, so a batch
Roslyn driver is not needed. Build-mode examples are built in `run()` inside
the timeout. There is no compile cache; CI caches only the NuGet packages.

### Checks and normalization

- One `dotnet format whitespace --verify-no-changes` over all the examples
  (each folder is passed with a trailing slash: without it the filter
  matches no file).
- Outside `csharp-fundamentals`, warnings fail the example.
- Normalized: ANSI codes, the work folder and `/tmp` spellings, the
  `[project.csproj]` suffix, the SDK welcome and build chatter, xUnit
  durations, IDs and version header. The environment is built from a list
  (see "Hardening" below) and forces English SDK messages.

### Database, varies and tests

A database pin gives the example a fresh `ex_<index>` database in
`ConnectionStrings__Default`, dropped afterwards. The varies key is
`csharp`. Tests are prefixed `csharp_` and the other jobs skip them.

### Alternatives rejected

- **A `.csproj` per example:** a second file the player would not see.
- **`dotnet-script`:** one more tool, unmaintained next to file-based apps.
- **Versions in `#:package`:** the lock could not guarantee them.
- **Invariant globalization:** would hide the pt-BR formatting lessons teach.
- **A container per example:** slower, and one more image to pin.

## Shell (core Linux Task 1, 2026-12-14)

The seventh runner, `crates/content/src/run/shell.rs` (`ShellRunner`), for
the `bash` examples of the core island Linux & the Terminal. Its
integration tests use the prefix `shell_`; the `shell-examples` job of the
`content` workflow runs them and the examples.

### Runner kind instead of a track

`Runner::track() -> Track` became `Runner::kind() -> RunnerKind`, with
`RunnerKind::{Track(Track), Shell}`, and `Example` carries its kind
instead of a bare `Track`. `bash` is neutral: it is no track, every track
plays the Linux island, and its questions are tagged `neutral`. Adding a
fake `Track::Shell` would have put a "shell track" into the shared crate,
the map and every `match` on tracks. The next neutral runner, if any, adds
a variant to `RunnerKind`, not a track. A block is collected as `Shell`
when its file's `lang` is `bash` or `sh`, it has an output, and it is not a
transcript; the other runners collect exactly as before.

### Command

An example runs as `bash <file>` and nothing else: its `files.command`, if
present, must be exactly `bash <file>`. Flags, `sh`, or another file name
are refused, so the terminal shows what really ran.

### The sandbox

A shell example can do anything its user can, so where it runs matters:

- **CI** (`shell-examples` job, `ubuntu-24.04`): the job creates an
  unprivileged user `dev` (its own group, no sudo) and starts the tool as
  root with `LAMBDARIA_SHELL_USER=dev`, the explicit opt-in. Root is used
  only to set up each run: a fresh `mktemp -d` folder owned by `dev`, then
  `unshare --net -- setpriv --reuid dev --regid dev --init-groups -- bash
  --noprofile --norc ...`. In the new network namespace only a loopback
  exists, and it is down: nothing can be reached. `setpriv` drops to `dev`
  before bash starts, so the example cannot write outside its folder and
  `/tmp`, and cannot become root again.
- **The environment** is emptied (`env -i`) and only `HOME` (the folder),
  `USER` and `LOGNAME`, `LC_ALL=C.UTF-8`, `TZ=UTC` and
  `PATH=/usr/local/bin:/usr/bin:/bin` are set; `umask 022`; bash reads no
  profile or rc file. The folder is the working folder.
- **Process group.** The example leads a process group of its own
  (`CommandExt::process_group(0)`), and after it ends, or at the 30 s
  timeout, the whole group gets `SIGKILL` (the `kill_process_group` system
  call, through the `rustix` crate), so a background job (`sleep 300 &`)
  does not outlive the run. Then the folder is removed. No `unsafe`: the
  standard library, `rustix` and the system's `unshare`, `setpriv`, `id` and
  `mktemp`.
- **Locally:** the tool refuses to run shell examples as root without the
  opt-in (so `sudo run-examples ... --track shell` refuses before anything
  runs), and refuses the opt-in when not root (only root can switch user).
  As a normal user it uses `unshare --net --map-current-user` when the
  system allows it, and otherwise prints a warning that the examples are
  not sandboxed (they still run as you, in a throwaway folder, with the
  same environment).

Stdout and stderr go to the same file, in the order written, as a terminal
shows them. The text is what is compared; the exit code is not (a script
that ends in a failing command prints the same text). `check_toolchain`
requires bash 5.2 (Ubuntu 24.04's) on the examples' `PATH`; the job prints
the bash, coreutils, OpenSSH and systemd versions and fails on another bash
release.

### Normalization

Only what differs between machines, before the usual trailing-whitespace
normalization:

- the example's folder (its path as created and its canonical path) →
  `/home/dev/lab`;
- the user and group names → `dev`;
- the numeric uid and gid → `1000`;
- the host name → `server`.

Names and ids are replaced as whole words only (`10010` keeps its digits
when the uid is `1001`). Nothing else is rewritten: an output with a time,
a PID or an inode number is a transcript or rewritten to not print it.

### Transcripts

`transcript = true` is a new optional key of an example file in
`meta.toml`, legal in any track. A transcript is shown with its output but
never run: `run-examples` counts it as "transcripts skipped (not run)" in
its summary (only when there are some, so the other summaries are
unchanged). `check` requires its first code line to be a comment starting
with `# Transcript` in `en.md` or `# Transcrição` in `pt.md` (usually
`# Transcript: <why it is not run>`), and an output. It is how lessons show
`systemctl`, `journalctl`, `ssh`, `sudo` and anything that cannot run
safely or deterministically in CI. The four existing bash examples of the
delivery island (`historico.sh`, `resgate.sh`, `bisect.sh`, `cgroup.sh`:
Git history and Docker) became transcripts; their note keys moved down one
line with the new first line.

### check-quiz

A core question with a `bash` code block tagged `neutral` was already
accepted: `bash` maps to no track, so the code-tag rule does not apply. The
test `neutral_bash_question_in_core_is_accepted` keeps it that way.

### Alternatives rejected

- **A container per example:** the runner image would need Docker inside
  the job and one more image to pin; a network namespace and an
  unprivileged user give the isolation the examples need.
- **`sudo -u dev` instead of `setpriv`:** `sudo` reads its own policy and
  environment rules; `setpriv` only changes the ids, which is all that is
  needed.
- **Running the examples as the CI runner user:** that user has
  passwordless sudo on GitHub's runners, so an example could become root.
- **Comparing stdout and stderr separately:** a terminal interleaves them,
  and the redirection lessons are about that order.

## PHP (C7 Task 1, 2026-12-21)

The runner of `php` blocks, `crates/content/src/run/php.rs` (`PhpRunner`).
Its data is in `crates/content/data/php-examples/`; its integration tests use
the prefix `php_`, run by the `php-examples` job of the `content` workflow.
The `Runner` trait did not change.

### The release and the version policy

`php-version.toml` pins PHP **8.5.14**, the official image
`php:8.5.14-cli-trixie` by digest, the exact list of modules `php -m` must
print, the four extensions built on top of the image with
`docker-php-ext-install` (`pdo_pgsql`, `pcntl`, `bcmath`, `intl`) and
Composer **2.11.4** with the SHA-256 of its `composer.phar`. A missing or an
extra module is an error. PHP always runs as `php -n -c php.ini`, with the
committed `php.ini`: every error on stderr, `memory_limit = 128M`, UTC,
`precision = 14`, `serialize_precision = -1`, no OPcache on the CLI, and the
`extension=` lines.

The release, the extensions, Composer, the lock, `php.ini` and
`phpstan.neon` change only in a dedicated `chore(content):` pull request that
reruns every PHP example, at most once per content milestone, except a
security patch of the same minor release. Content pull requests never change
them.

### Pins, lock and the name check

`composer.json` holds every package at an exact version and, in
`extra.lambdaria-pins`, the namespaces each pin name allows; `composer.lock`
holds each package's `dist` reference. `prepare` installs the lock once per
run, after checking the hash of `composer.phar`, without scripts or plugins;
only Composer's download cache survives between runs. An example's folder
`ex-<index>/` has a `vendor` symlink to that install when the example has
`deps`.

The autoloader can load every installed class, so isolation is a check:
`scan.php` reads each file with PHP's `PhpToken` and reports the qualified
names, `require` targets and `new $class` sites. A name is followed through
the file's imports (`use Illuminate as I;`, `use Illuminate;`) and the
`namespace\` prefix. PHP's own names, the file's namespaces and the prefixes
of its pins pass; anything else stops the run. In an example with `deps`,
declaring a namespace that holds installed classes needs the pin of that
namespace, so `namespace Illuminate\Container;` is no way around the check.
Namespaced functions, constants and classes that a package's autoload `files`
entries declare are checked like installed classes: `scan.php` loads the
autoloader to list them. Global ones (no `\`, such as `collect()`) are not
checked and pass without the pin.
A `new` with a name built at run time needs the comment `# dynamic-class` in
`files.command`. The check reads names, not strings, so it keeps authors
honest but is no sandbox.

### Commands

`php [-d name=value]{0,3} <file>`, `php -l <file>`,
`vendor/bin/phpunit <file>Test.php [--filter name | --testdox]` and
`vendor/bin/phpstan analyse --level <0-10|max> <file>`, with the `-d` names
of [the content format](../content-format.md). The runner adds
`--no-configuration --do-not-record-test-run-history` to PHPUnit and
`--configuration`, `--no-progress` and `--memory-limit=512M` to PHPStan.
PHPUnit exits with 1 for failures and 2 for errors.

### Checks in `prepare`

One `php -l` over every file (except lint examples and recorded parse
errors). PHPStan at level 8 (`treatPhpDocTypesAsCertain: false`, no
baseline) over run and test examples outside `php/php-fundamentals`: **one
process per example**, in parallel, each with its own result cache. A single
batch does not work, because examples declare the same class names. A finding
fails that example, without running it.

### Processes

Each example leads a process group of its own, which gets `SIGKILL` when the
example ends, fails or times out, so a `pcntl_fork` child does not outlive it.
The kill is a system call (`rustix`): the PHP image has no `kill` program.

### Environment, database and normalization

The environment of PHP and Composer is built from a list (`env_clear`, then
`PATH`, `HOME`, `LANG=C.UTF-8`, `TZ=UTC`, `NO_COLOR=1`; Composer adds its
own `COMPOSER_*`), so no other variable reaches them; on Linux the
environment of other processes is closed too (see Hardening above, which also
says what an example can still see). An example with the `pdo-pgsql` pin gets a fresh database
`ex_<index>`, dropped afterwards, as `DATABASE_URL`
(`pgsql:host=...;port=...;dbname=ex_<index>`), `DB_USER` and `DB_PASSWORD`.

Applied to the actual and the recorded output: absolute paths of the
heading's file and of `vendor/` are removed; `object(Name)#3` becomes `#N`;
`resource(5)` and `Resource id #5` become `N`; PHPUnit's closing line becomes
`Time: 00:00, Memory: N MB`; the tried size of an exhausted memory limit
becomes `N`. Blank lines at the start are dropped (PHP writes one before a
message). PHP prints `Warning:` and `Fatal error:` without the `PHP ` prefix
with these settings; the runner accepts both.

The varies list takes `track = "php"`.

### Job time

On the `php-examples` job with the fixtures: 3 min 51 s with every cache
empty, 1 min 53 s warm. The built extensions, the Cargo dependencies and
Composer's downloads are cached; the job runs the tool from the debug build
the tests already made.

Per example, measured on 30 copies of one fixture per mode in the pinned
image on 4 CPUs, warm: `php -l` 0.06 s, a run 0.27 s, PHPUnit 0.33 s, a
database example 0.37 s, `phpstan analyse` 0.78 s (cold adds about 3 s per
run, the Composer download). A full track of about 190 examples in the
slowest mode alone projects to 2.5 minutes per language.

### Alternatives rejected

- **`shivammathur/setup-php` on the runner host:** it installs the newest
  patch of a minor line, so the exact release cannot be pinned, and its
  extension set follows its own builds.
- **One `composer install` per pin set:** many installs per run for no gain;
  the name check gives the same honesty with one.
- **A container per example:** slower, and the job already runs inside the
  pinned image.
- **A framework skeleton (`laravel/laravel`) as a pin:** a whole app per
  example and `artisan` in every output; the standalone components teach the
  same ideas in one file.
- **PHPBench for benchmark outputs:** a timing is not a fact; lessons print
  counts instead.

## C and C++ (C8 Task 1, 2026-12-22)

The runner of `c`, `cpp` and `c++` blocks,
`crates/content/src/run/c_cpp.rs` (`CCppRunner`), with its normalization in
`c_cpp_report.rs`. Its data is in `crates/content/data/c-cpp-examples/`; its
integration tests use the prefix `ccpp_` (not `c_`, which is inside many test
names), run by the `c-cpp-examples` job of the `content` workflow. The
`Runner` trait did not change.

**One runner, two languages.** The track is one (`c-cpp`), and the info
string picks the language: `c` is C23 (`clang -std=c23`), `cpp` or `c++` is
C++23 with libc++ (`clang++ -std=c++23 -stdlib=libc++`). The file name ends in
`.c` or `.cpp` to match.

### Toolchain and version policy

`toolchain.toml` pins the official **LLVM 23.1.8** archive
`LLVM-23.1.8-Linux-X64.tar.xz` by SHA-256: `clang`, `clang++`,
`clang-format`, `clang-tidy`, `llvm-symbolizer`, the sanitizer runtimes and
libc++, so compiler and standard library move together. glibc comes from the
`ubuntu-24.04` runner image; **Valgrind 3.22** and **libpq 16** are Ubuntu's
packages for that release. The image also carries the PostgreSQL project's
apt repository, whose `libpq` moves to each new major version, so the job
prefers Ubuntu's `libpq5`, `libpq-dev` and client. A different version of any
of them, or a machine that is not x86-64 Linux, is an error.
The archive has every component, so the fallback (the `apt.llvm.org`
packages for `noble` at the same release, with the exact `clang --version`
compared) is not used.

The job verifies the whole archive and extracts only the tools, the runtime
libraries and the headers, to keep the Actions cache small.

`toolchain.toml`, `pins.toml` and `.clang-format` change only in a dedicated
`chore(content):` pull request by the Dev that reruns every C and C++
example, at most once per content milestone, except a security patch of the
same minor release. Content pull requests never change them.

### Pins

`files.deps` names only entries of `pins.toml`: `doctest` 2.5.3, `json`
(nlohmann) 3.12.0 and `httplib` (cpp-httplib, without OpenSSL) 0.72.0, all
MIT single headers, and `libpq`, the system library. A header is downloaded
once into the cache folder, checked against its SHA-256 on every use and
copied into the `include/` folder of the example that declares it, so an
undeclared include fails with the compiler's own message. After `prepare`
nothing reaches the network but the local PostgreSQL.

### Commands

`<cc>` is the compiler with its standard, as above.

| Command | Mode |
|---|---|
| `<cc> -Wall -Wextra -g -fsanitize=address,undefined [flags] -o app <file> && ./app` | sanitized run (the default) |
| `<cc> -Wall -Wextra [flags] -o app <file>` | compile (diagnostics) |
| `<cc> -Wall -Wextra -O2 [flags] -o app <file> && ./app` | optimized run |
| `<cc> -Wall -Wextra -g -fsanitize=thread [flags] -o app <file> && ./app` | race |
| `<cc> -Wall -Wextra -g -O0 [flags] -o app <file> && valgrind --leak-check=full --error-exitcode=1 ./app` | Valgrind |
| `clang-tidy --checks=<list> <file> -- <cc>` | tidy |
| `<cc> -Wall -Wextra -g -fsanitize=address,undefined [flags] -o tests <file> && ./tests` | test (needs `doctest`) |

The flags come from a list: `-Werror`, `-Wconversion`, `-Wsign-conversion`,
`-Wshadow`, `-Wformat=2`, `-pedantic`, `-pthread`, `-fno-exceptions`,
`-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_<NONE|FAST|EXTENSIVE|DEBUG>`,
`-D_FORTIFY_SOURCE=3` and `-I include`. `$(pkg-config --cflags --libs libpq)`
goes after `<file>` and needs the `libpq` dep. A running command may set one
of `ASAN_OPTIONS`, `UBSAN_OPTIONS`, `TSAN_OPTIONS` or `MALLOC_PERTURB_`, with
a plain value, before the program: `<build> && VAR=x ./app` (Valgrind:
`<build> && VAR=x valgrind ... ./app`). A shell gives the variable to the
command it precedes, so this is the only form where the reader gets what the
runner checks; a variable before the compiler is an error that shows the
form. Compile and tidy commands take none. An example with `deps` needs a
command.

The runner builds and runs the program itself, not through a shell. A tidy
run gets `--config={}`, so no `.clang-tidy` file of the machine is read.

**One addition to the build:** every program that runs is linked with
`linebuf.c`, which makes stdout line buffered. A terminal shows lines as they
are printed; through the runner's file they would stay in a buffer and be
lost when a sanitizer or a signal ends the program.

### What is compared

A sanitized or optimized run compares stdout, plus stderr when the recorded
output shows a sanitizer report, a `runtime error:` line or `Aborted`; the
exit code must then be non-zero. A death by signal adds the line bash prints
(`Segmentation fault`, `Aborted`) and expects 128 + the signal. A last line
`exit status N` expects that code. A race compares the report and expects 66;
Valgrind compares stdout and stderr in the order written; compile compares
the compiler's and linker's messages, which must not be empty; tidy expects
exit code 0; a doctest run exits 1 when the output shows `Status: FAILURE!`.

### Checks in `prepare`

Each file must pass `clang-format --dry-run --Werror` with the committed
`.clang-format` (except a compile example whose output shows
`error: expected `, which cannot be formatted), and outside
`c-cpp/c-fundamentals` a running example must build without warnings. A
failed check or build fails that example, without running it.

### Builds and the cache

Examples are checked and built in `prepare`, one thread per CPU, with a limit
of 15 minutes for all; the 30 s of an example count only its run (and, in
compile mode, the build, which is the run). Built programs and headers live
in `$LAMBDARIA_C_CPP_EXAMPLES_CACHE` (default: under the user's cache
folder), keyed by the SHA-256 of the toolchain file, the compiler arguments,
the shim, the file and its pins; the saved warnings are judged again on a
warm run.

### Environment, processes and database

Every process (compiler, program, Valgrind, clang-tidy, clang-format, curl,
pkg-config) starts from `env_clear` and gets only `PATH` (the LLVM `bin`
first), `HOME` and `TMPDIR` in the work folder, `LC_ALL=C.UTF-8`, `TZ=UTC`
and `LD_LIBRARY_PATH` with the folder of libc++. Running programs also get
`ASAN_OPTIONS=color=never:detect_leaks=1:abort_on_error=0`,
`UBSAN_OPTIONS=color=never:print_stacktrace=0:halt_on_error=1` and
`TSAN_OPTIONS=color=never:halt_on_error=0`; the command's variable is added
after them. The program (or Valgrind) starts through `prlimit --core=0`, so a
crash writes no core file and the limit of the tool itself does not change.
Process groups, timeouts and signals
are the shared ones ("Hardening"). An example with the `libpq` pin gets a
fresh database `ex_<index>`, dropped afterwards, as `DATABASE_URL`.

### Normalization

Applied to the actual and the recorded output, and only to the lines a tool
wrote: what a program prints stays as it is. In a running mode a tool's lines
are those of a report, recognised by its real header: from
`==N==ERROR: <name>Sanitizer` or `WARNING: ThreadSanitizer: ... (pid=N)` to
its `SUMMARY:` line; a `file:line:column: runtime error:` line with its notes
and stack frames; a sanitizer's `SUMMARY:` or `==N==WARNING:` line; a libc++
hardening assertion line; and, when the output has Valgrind's banner
or summaries, the lines starting with `==N==` or `--N--`. In compile and tidy
modes, and in a failed build or check, every line is the tool's, except the
source lines a diagnostic quotes.

In those lines the LLVM folder becomes `$LLVM`; the runner's work and cache
folders are removed as written, so spaces or brackets in their names do not
matter; the absolute folder of the example's file, of the pinned headers
(`include/...`) and of `app` or `tests` is removed; the linker's temporary
object names lose their random part. In reports (and linker section lines)
`==123==` becomes `==N==`, `pid=` and `tid=` become `=N`, build ids are
removed and every `0x...` becomes `0x0`. The Valgrind banner is dropped. A
sanitizer stack keeps the frames in the example's file and the frame before
the first of them, the others become one `    ...` line, and the shadow bytes
after an AddressSanitizer `SUMMARY:` line are dropped.

The varies list takes `track = "c-cpp"`.

### Stability and job time

The stability gates ran each mode's fixture 20 times in one job. The
optimized mode printed the same every time and is kept.

The race mode is kept with an authoring rule. The first fixture had two
threads writing with no order between them, and 1 report in 20 differed:
which thread did the "previous write", which one is named first and whether
it is `running` or `finished` follow the scheduler. **A race example orders
its accesses in time**: the main thread sleeps (`thrd_sleep`, at least 20
times what the other thread needs) before its own access. ThreadSanitizer
does not count a sleep as synchronization, so it still reports the race, and
the report was the same in every run. The sleep only orders the report: it is
neither synchronization nor a fix for the race, and the lesson says so to the
student. Keeping the mode with this rule is the Tech Lead's decision.

Job time on the four-CPU `ubuntu-24.04` runner:

- warm (all caches restored): 1 min 19 s, under the 2 min budget;
- cold (no LLVM, Cargo or example cache): 3 min 33 s and 4 min 20 s in two
  runs, under the 6 min budget, of which the LLVM download and extraction
  take 2 min and 2 min 36 s.

Two choices keep the warm job short: the timeout test gives its run a limit
of 2 s instead of the runner's 30 s, and the example steps run the dev build
of the tool, which the tests have already compiled.

Per example, measured on the fixtures: a C build takes 0.05 to 0.3 s, a C++
build 1.6 to 2.2 s, and 5 to 11 s with `doctest.h`, `json.hpp` or
`httplib.h`. A run takes 0.01 to 0.15 s (sanitized, optimized, race, test),
0.02 to 0.03 s (compile), 0.23 s (tidy) or 0.42 s (Valgrind). For a full
track of about 190 examples per language, runs add under 1 min for both
languages and the warm job stays under 3 min, inside the 10 min budget.
Precompiled headers are not needed.

### Alternatives rejected

- **GCC:** no official prebuilt binaries, so an exact pin means a container
  image or a third-party archive; one LLVM archive pins compiler, standard
  library, sanitizers, clang-tidy and clang-format together.
- **Two runners, for C and for C++:** one track, one toolchain, one job; the
  language is a property of the block.
- **libstdc++ from the image:** the standard library would move with the
  image, not with the compiler.
- **A container per example or a job container:** slower, one more image to
  pin, and LeakSanitizer and ThreadSanitizer need extra privileges there.
- **CMake per example:** slower, and its output is noise.
- **vcpkg or Conan:** a package manager and a registry for three headers; a
  SHA-256 per file pins the same bytes.

## Ruby (C9 Task 1, 2026-12-24)

The runner is `crates/content/src/run/ruby.rs`; what it pins is in
`crates/content/data/ruby-examples/`. The trait did not change.

### Release

- `.ruby-version` holds the exact release, 4.0.10. `check_toolchain` asks
  `ruby` for `RUBY_VERSION` and stops on any other one. CI installs it with
  `ruby/setup-ruby` (pinned by SHA), prebuilt; a reader uses any version
  manager (`rbenv install 4.0.10`, `mise use ruby@4.0.10`, `ruby-install`).
- The release and the pins change only in a dedicated `chore(content):` pull
  request, at most once per content milestone, except a security patch of the
  same minor release. That pull request reruns every Ruby example and updates
  the messages that changed. Content pull requests never change
  `.ruby-version`, `Gemfile`, `Gemfile.lock`, `pins.toml`, `.rubocop.yml` or
  `.rspec`.
- Ruby ships a minor release every 25 December (4.1 is due on 2026-12-25).
  Moving to it is one such pull request, after the track's open island pull
  request has merged and not before its first patch release.

### Pins

- One `Gemfile`, one Bundler group per pin, every gem at an exact version;
  `pins.toml` names each pin's group and the features it lets an example
  `require`. `Gemfile.lock` has a `CHECKSUMS` section and the x86-64 and
  ARM64 platforms of Linux and macOS. The install is frozen
  (`BUNDLE_FROZEN=true`), into a cache folder keyed on the release and the
  lock (`LAMBDARIA_RUBY_EXAMPLES_CACHE`), once, under a file lock.
- `files.deps` takes pin names; an unknown one stops the run.
- Undeclared gems are refused **at run time**: every example runs with
  `RUBYOPT=-rbundler/setup` and `BUNDLE_WITHOUT` naming every group it did
  not declare, so `require` raises `LoadError`. This was checked on the
  pinned release, so the plan's static fallback was not needed. Two limits:
  Ruby's default gems that are not pinned stay loadable (a bundled gem such
  as `csv` is not one: `require` raises `LoadError`), and a pin brings its own
  dependencies (`rails` also makes `minitest`, `rack`, `rack-test` and
  `concurrent-ruby` loadable).
- `prism` 1.8.2 is pinned outside the groups. Without it `bundler/setup`
  resolves another Prism, and `error_highlight` stops underlining the failing
  call.
- The runner starts `rspec` and `rubocop` by the path of their locked gem.

### Commands and comparison

Each command may start with one `NAME=value` from `RUBY_YJIT_ENABLE`,
`RUBY_GC_HEAP_GROWTH_FACTOR`, `RUBY_GC_MALLOC_LIMIT`, `RACK_ENV`,
`RAILS_ENV` and `SEED`. `<file>` must be the heading's.

| `files.command` | Mode | Compared | Exit code |
|---|---|---|---|
| `ruby <file>`, with any of `-w`, `-W:deprecated`, `--yjit`, `--disable-frozen-string-literal` | run | stdout; then stderr when the recorded output shows a warning, an exception or `exit status N` | 0; 1 for an exception that reached the top; N for `exit status N`, a last line the runner adds |
| `ruby -c <file>` | syntax check | stderr, then stdout | 0 for `Syntax OK`, else 1 |
| `ruby <file>_test.rb` | Minitest | stdout; then stderr for a recorded warning | 1 when the report counts failures or errors |
| `rspec [--format documentation] <file>_spec.rb` | RSpec | stdout; then stderr for a recorded warning | 1 when the report counts failures |
| `rubocop [--only Department/Cop] <file>` | lint | stdout | 0 for `no offenses detected`, else 1 |

- Stderr is appended after stdout, not interleaved with it.
- An exception in a thread that reports on stderr may end with 0 or 1,
  depending on whether the program joins it.
- Minitest runs with `SEED=0` unless the command sets `SEED=`. RSpec reads
  the committed `.rspec` (`--order defined`).
- Before comparing, both texts lose carriage returns, trailing spaces and
  blank lines at both ends. The folders of the run (the example's, the
  installed gems' and Ruby's library) are replaced in the actual output. Then,
  on both: in the place of a stack or warning line, paths into installed gems
  become `$GEMS/<gem>-<version>/...` and into Ruby's library `$RUBY_LIB/...`;
  a 16-digit address inside `#<Name:0x...>` becomes zeros (a hexadecimal
  number printed by the program itself is compared); and, in the Minitest and
  RSpec modes only, their durations and rates are replaced by zeros. No other
  path is rewritten, so a lesson records the example's file by its name alone,
  as `ruby <file>` shows it.

### Checks

Every file passes `ruby -c`, except a run example whose point is the
`SyntaxError`: it records Ruby's report, `ruby -c` rejects the file and the
run ends with 1.
Run, Minitest and RSpec examples outside `ruby/ruby-fundamentals` also pass
RuboCop with `.rubocop.yml`, run once over all of them. No file may switch
off every cop or a whole department (`disable`, `todo`, their `-next` forms,
`push -` and `next -`): a comment names the cops it turns off. An example that
fails a check fails without running.

### Environment

Every Ruby process starts from an empty environment plus the allow-list of
`child::command` and `HOME`, `LANG=C.UTF-8`, `TZ=UTC`, `NO_COLOR=1` and
Bundler's own variables, so nothing of the caller's `RUBY*`, `GEM_*`,
`BUNDLE_*`, `DATABASE_URL` or tokens is inherited. This is not a sandbox: an
example runs as the same user and can read files and use the network.

Examples with the `pg` or `rails` pin get a fresh database `ex_<index>`, its
URL in `DATABASE_URL`, dropped afterwards. The limit of a run is the shared
30 s; the install, the syntax checks and RuboCop have 10 minutes together.

A varies-list entry may say `track = "ruby"`.

### Stability

Outputs of threads, Ractors and fibers are kept only when they are the same
every time; the fixtures for them run 20 times in CI. Lessons must follow:
print after joining (or taking the value of) every thread, Ractor or task,
in a fixed order; for GC counters, print differences after `GC.start`, never
totals. Ractor's experimental warning is on stderr, so it is part of an
output that records it.

### CI

The `ruby-examples` job runs the runner's tests (their names start with
`ruby_`; the other jobs skip them), checks the lock and runs the PT and EN
examples. `setup-ruby`'s `bundler-cache` is off because it saves from pull
requests too; the gems are cached with `actions/cache/restore` and `save`,
saved on `main` only. The lock check is `bundle check` in frozen mode:
Bundler 4 has no `bundle lock --check`, and no `--frozen` flag.

### Alternatives rejected

- **A generated `Gemfile` per example:** one resolve and install per pin set,
  and locks that drift apart.
- **A vendored `vendor/bundle`:** thousands of third-party files, some
  binary, in the repository; the checksums already pin every byte.
- **The `rails` umbrella gem:** brings Action Mailer, Action Cable, Active
  Storage and Action Text, which no lesson teaches.
- **Sidekiq for job lessons:** LGPL-3.0 and needs Redis; Active Job's test
  adapter and a PostgreSQL table teach the same ideas.
- **A container per example:** slower, and one more image to pin.

## Links

- Spec, section 7.1.
- [ADR 017](017-content-checks.md): the real outputs check and the varies
  list.
- [Content format](../content-format.md#language-files-ptmd-and-enmd):
  how a Rust example, its deps and its command are written.
- `crates/content/data/rust-examples/`: the toolchain, the pin table and
  the lock.
- `crates/content/data/kotlin-examples/`: the Kotlin compiler pin, the pin
  table, the lock and the batch compile driver.
- `crates/content/data/python-examples/`: the uv and CPython pins, the pin
  table (dependency groups) and the lock.
- `crates/content/data/php-examples/`: the PHP, image and Composer pins,
  `php.ini`, the pin table, the lock and the name check.
- `crates/content/data/js-ts-examples/`: the Node.js and npm pins, the
  pin table (`lambdariaPins` in `package.json`), the lock and the shared
  `tsconfig.json`, ESLint and Prettier configs.
- `crates/content/src/run/shell.rs` and the `shell-examples` job of
  `.github/workflows/content.yml`: the shell runner and its sandbox.
- `crates/content/data/go-examples/`: the Go toolchain pin (`go.mod`),
  the pinned modules and their checksums (`go.sum`), the pin table
  (`pins.toml`) and `pins.go`.
- `crates/content/data/c-cpp-examples/`: the LLVM release, the pin table,
  `.clang-format` and the line buffering shim.
- `crates/content/data/ruby-examples/`: the Ruby release, the pin table, the
  lock and the RuboCop and RSpec settings.
