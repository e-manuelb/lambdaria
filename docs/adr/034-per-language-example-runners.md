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
  (`LAMBDARIA_KOTLIN_WRITE_LOCK=1 cargo test -p lambdaria-content --test run -- --ignored kotlin_lock`),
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
- A compile cache (`$LAMBDARIA_KOTLIN_EXAMPLES_CACHE`, default a folder
  in the system's temporary folder) keeps each example's classes,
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
  `$LAMBDARIA_PYTHON_EXAMPLES_CACHE` (default: a folder in the system's
  temporary folder), each keyed on a SHA-256 of a format tag, the uv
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
- **The cleaned environment.** Every inherited `PYTHON*` variable
  (`PYTHONPATH`, `PYTHONSTARTUP`, `PYTHONWARNINGS`, `PYTHONHASHSEED`, ...),
  the tools' own (`PYTEST_*`, `MYPY*`, `RUFF_*`), anything that forces
  colors (`FORCE_COLOR`, `PY_COLORS`, `CLICOLOR_FORCE`), `VIRTUAL_ENV`,
  `CONDA_PREFIX`, `COLUMNS`, `LINES`, `XDG_CONFIG_HOME` and `DATABASE_URL`
  are removed. The runner sets `PYTHONDONTWRITEBYTECODE=1`,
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
