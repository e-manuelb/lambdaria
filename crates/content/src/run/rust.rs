//! The Rust runner (ADR 034): every Rust example of a run becomes one member
//! of a generated Cargo workspace, built on the pinned toolchain with the
//! pinned crates of `crates/content/data/rust-examples/`.
//!
//! - **The toolchain** is the exact release in `rust-toolchain.toml` there,
//!   with clippy. Every `cargo` call goes through `rustup run <release>`, so
//!   the repository's own toolchain (`stable`, for Lambdaria) is never used.
//! - **The crates** are the pin table, `[workspace.dependencies]` of the
//!   `Cargo.toml` there, with the committed `Cargo.lock`. An example's
//!   `files.deps` names crates only; each member depends on its own deps
//!   alone, so an undeclared `use` does not compile.
//! - **The build** happens once, in `prepare`, into one shared target folder
//!   (`target_dir`), with `--locked`. Only the program's run counts against
//!   the example's timeout; the builds of the whole set share `BUILD_LIMIT`.
//! - **The command** (`files.command`) decides the mode: `cargo run`,
//!   `cargo build` (a program that must not compile), `cargo test` or
//!   `cargo clippy`, each `--bin <stem>`, optionally `--release`.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;
use regex::Regex;
use serde::Deserialize;

use crate::error::RunError;

use super::{Example, Outcome, Reading, Runner, Verdict, judge, normalize, run_with_timeout};

/// The pinned toolchain file, copied into each generated workspace.
const TOOLCHAIN_FILE: &str = include_str!("../../data/rust-examples/rust-toolchain.toml");

/// The pin table: `[workspace.dependencies]` with exact versions.
const PIN_TABLE: &str = include_str!("../../data/rust-examples/Cargo.toml");

/// The member that depends on every pinned crate, so the lock keeps them all.
const PIN_MEMBER_TOML: &str = include_str!("../../data/rust-examples/pin-table/Cargo.toml");

/// The committed lock of the pin table.
const LOCK: &str = include_str!("../../data/rust-examples/Cargo.lock");

/// The pin table's own member, which every generated workspace keeps.
const PIN_MEMBER: &str = "pin-table";

/// The edition of every example.
pub const EDITION: &str = "2024";

/// How long the builds of the whole set may take.
pub const BUILD_LIMIT: Duration = Duration::from_secs(15 * 60);

/// The environment variable that names the shared target folder; see
/// `target_dir`.
pub const TARGET_DIR_VAR: &str = "LAMBDARIA_EXAMPLES_TARGET_DIR";

/// The shared target folder of the examples' builds:
/// `$LAMBDARIA_EXAMPLES_TARGET_DIR` when set (the `content` workflow sets
/// it to the folder it caches), otherwise a folder in the system's temporary
/// folder. It is kept after a run, so the next run reuses the compiled
/// crates. Two runs at once must not share it: the member names
/// (`ex-0000`, ...) only differ inside one run.
pub fn target_dir() -> PathBuf {
    match env::var_os(TARGET_DIR_VAR) {
        Some(dir) => PathBuf::from(dir),
        None => env::temp_dir().join("lambdaria-rust-examples-target"),
    }
}

/// The shape of `rust-toolchain.toml`, as far as the runner reads it.
#[derive(Deserialize)]
struct ToolchainFile {
    toolchain: ToolchainTable,
}

#[derive(Deserialize)]
struct ToolchainTable {
    channel: String,
    #[serde(default)]
    components: Vec<String>,
}

/// The pinned release, `channel` of the bundled `rust-toolchain.toml`,
/// which must also list clippy (the `cargo clippy` mode needs it).
pub fn channel() -> Result<String, RunError> {
    let file: ToolchainFile =
        toml::from_str(TOOLCHAIN_FILE).map_err(|err| RunError::PinFile(err.to_string()))?;
    if !file
        .toolchain
        .components
        .iter()
        .any(|component| component == "clippy")
    {
        return Err(RunError::PinFile(
            "rust-toolchain.toml must list the clippy component".to_string(),
        ));
    }
    Ok(file.toolchain.channel)
}

/// The crate names of the pin table, the keys of `[workspace.dependencies]`.
pub fn pinned_crates() -> Result<BTreeSet<String>, RunError> {
    let table: toml::Table =
        toml::from_str(PIN_TABLE).map_err(|err| RunError::PinFile(err.to_string()))?;
    let deps = table
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(|deps| deps.as_table())
        .ok_or_else(|| RunError::PinFile("no [workspace.dependencies] table".to_string()))?;
    Ok(deps.keys().cloned().collect())
}

/// What a Rust example's command does, and so what is compared.
// Book ch. 6 (enums): the four modes are the only values a command can
// have, and every `match` on `Mode` must handle each of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `cargo run`: stdout, plus stderr when a panic is recorded.
    Run,
    /// `cargo build`: the compiler's stderr; the build must fail.
    Build,
    /// `cargo test`: the test harness's stdout.
    Test,
    /// `cargo clippy`: clippy's stderr; the build must succeed.
    Clippy,
}

/// Which limit a step counts against: the example's run timeout or the
/// builds' shared limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Build,
    Run,
}

impl Mode {
    /// The step that runs at judging time. `cargo run` and `cargo test` were
    /// built in `prepare`, so what is left is the program's run; `cargo
    /// build` and `cargo clippy` are a build.
    pub fn step(self) -> Step {
        match self {
            Mode::Run | Mode::Test => Step::Run,
            Mode::Build | Mode::Clippy => Step::Build,
        }
    }

    /// The `cargo` subcommand.
    pub fn subcommand(self) -> &'static str {
        match self {
            Mode::Run => "run",
            Mode::Build => "build",
            Mode::Test => "test",
            Mode::Clippy => "clippy",
        }
    }
}

/// The limit of one step: the run timeout for a run, what is left of the
/// builds' limit for a build.
pub fn limit(step: Step, run_timeout: Duration, build_left: Duration) -> Duration {
    match step {
        Step::Run => run_timeout,
        Step::Build => build_left,
    }
}

/// A Rust example's command, `cargo <mode> --bin <stem> [--release]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CargoCommand {
    pub mode: Mode,
    pub stem: String,
    pub release: bool,
}

impl CargoCommand {
    /// Reads `command`. Anything but `cargo run|build|test|clippy --bin
    /// <stem>`, with `--release` anywhere after the subcommand, is an error:
    /// the run would not be the one the player sees.
    pub fn parse(command: &str) -> Result<CargoCommand, RunError> {
        let bad = |reason: &str| RunError::BadRustCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let mut words = command.split_whitespace();
        if words.next() != Some("cargo") {
            return Err(bad("it does not start with `cargo`"));
        }
        // Book ch. 6 (`match`): each accepted word maps to one mode; the
        // `_` arm catches the rest.
        let mode = match words.next() {
            Some("run") => Mode::Run,
            Some("build") => Mode::Build,
            Some("test") => Mode::Test,
            Some("clippy") => Mode::Clippy,
            _ => return Err(bad("the subcommand is not run, build, test or clippy")),
        };
        let (mut stem, mut release) = (None, false);
        // Book ch. 19 (patterns): `while let` loops as long as the pattern
        // matches, and the guards (`if !release`) reject a flag given twice.
        while let Some(word) = words.next() {
            match word {
                "--release" if !release => release = true,
                "--bin" if stem.is_none() => stem = words.next().map(str::to_string),
                _ => return Err(bad(&format!("`{word}` is not accepted here"))),
            }
        }
        let stem = stem.ok_or_else(|| bad("it needs `--bin <stem>`"))?;
        Ok(CargoCommand {
            mode,
            stem,
            release,
        })
    }

    /// The Cargo profile folder the binary lands in.
    pub fn profile(&self) -> &'static str {
        if self.release { "release" } else { "debug" }
    }
}

/// The stem of a Rust example's file name (`borrow_rules.rs` →
/// `borrow_rules`): letters, digits and `_`, not starting with a digit.
pub fn stem(file_name: &str) -> Result<&str, RunError> {
    file_name
        .strip_suffix(".rs")
        .filter(|stem| {
            stem.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
        .ok_or_else(|| RunError::BadRustFileName(file_name.to_string()))
}

/// The package (and binary) name of the example at `index` in a run.
/// Unique inside the run, so the binaries in the shared target folder never
/// overwrite each other; the same in every run, so the folder does not
/// grow.
pub fn member_name(index: usize) -> String {
    format!("ex-{index:04}")
}

/// The database of the example at `index`, on the server of `DATABASE_URL`.
pub fn database_name(index: usize) -> String {
    format!("ex_{index}")
}

/// `admin` (a `postgres://` URL) with its database replaced by `name`.
pub fn database_url(admin: &str, name: &str) -> Option<String> {
    let (scheme, rest) = admin.split_once("://")?;
    let (path, query) = match rest.split_once('?') {
        Some((path, query)) => (path, Some(query)),
        None => (rest, None),
    };
    let authority = path.split('/').next().filter(|host| !host.is_empty())?;
    let mut url = format!("{scheme}://{authority}/{name}");
    if let Some(query) = query {
        url.push('?');
        url.push_str(query);
    }
    Some(url)
}

/// The generated workspace's `Cargo.toml`: the pin-table member and the
/// examples as members, and the pin table copied as it is.
// Book ch. 8 (strings): `format!` builds a new `String` from pieces;
// `push_str` appends to one in place. Slicing `PIN_TABLE[at..]` borrows the
// end of the bundled text without copying it.
pub fn workspace_toml(members: &[String]) -> Result<String, RunError> {
    let at = PIN_TABLE
        .find("\n[workspace.dependencies]\n")
        .map(|at| at + 1)
        .ok_or_else(|| RunError::PinFile("no [workspace.dependencies] table".to_string()))?;
    let mut list = format!("    \"{PIN_MEMBER}\",\n");
    for member in members {
        list.push_str(&format!("    \"{member}\",\n"));
    }
    Ok(format!(
        "# Generated by `lambdaria-content run-examples`; do not edit.
[workspace]
resolver = \"3\"
members = [
{list}]

{}",
        &PIN_TABLE[at..]
    ))
}

/// The `Cargo.toml` of one example's member: its code is
/// `src/bin/<stem>.rs`, and it depends on its own `deps` only, each taken
/// from the pin table (`name.workspace = true`).
pub fn member_toml(member: &str, stem: &str, deps: &[String]) -> String {
    let mut lines = String::new();
    for dep in deps {
        lines.push_str(&format!("{dep}.workspace = true\n"));
    }
    format!(
        "# Generated by `lambdaria-content run-examples`; do not edit.
[package]
name = \"{member}\"
version = \"0.0.0\"
edition = \"{EDITION}\"
publish = false
autobins = false

[[bin]]
name = \"{member}\"
path = \"src/bin/{stem}.rs\"

[dependencies]
{lines}"
    )
}

/// Checks that every crate of `deps` is in the pin table.
pub fn check_deps(
    deps: &[String],
    pinned: &BTreeSet<String>,
    example: &str,
) -> Result<(), RunError> {
    match deps.iter().find(|dep| !pinned.contains(*dep)) {
        Some(name) => Err(RunError::UnknownCrate {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The names one example's messages are rewritten with.
#[derive(Debug, Clone)]
pub struct Names<'a> {
    /// The generated member, `ex-0007`.
    pub member: &'a str,
    /// The heading file's stem, `borrow_rules`.
    pub stem: &'a str,
    /// The heading file name, `borrow_rules.rs`.
    pub file_name: &'a str,
    /// The generated workspace's absolute folder.
    pub root: &'a Path,
}

/// Rewrites what is particular to this run, so the text reads as the
/// lesson shows it:
///
/// - the code's path (absolute, from the workspace or from the member) →
///   the heading file name, so a message reads `--> borrow_rules.rs:4:5`;
/// - any other path into the workspace → relative to it;
/// - the generated package and crate name → the stem, the name `cargo run
///   --bin <stem>` gives the binary in a project of one's own;
/// - since Rust 1.100 a panic line shows the thread's id
///   (`thread 'main' (37832362) panicked at`), which changes on every run:
///   it is dropped;
/// - a test run's duration (`finished in 0.12s`) → `finished in 0.00s`.
pub fn normalize_names(text: &str, names: &Names) -> String {
    let code = format!("src/bin/{}.rs", names.stem);
    let mut roots = vec![names.root.display().to_string()];
    // macOS reaches the temporary folder through a symbolic link
    // (`/var` → `/private/var`); rustc may print either form.
    if let Ok(real) = names.root.canonicalize() {
        roots.push(real.display().to_string());
    }
    let mut text = text.to_string();
    for root in &roots {
        text = text.replace(&format!("{root}/{}/{code}", names.member), names.file_name);
        text = text.replace(&format!("{root}/"), "");
    }
    text = text
        .replace(&format!("{}/{code}", names.member), names.file_name)
        .replace(&code, names.file_name)
        .replace(names.member, names.stem)
        .replace(&names.member.replace('-', "_"), names.stem);
    // These patterns are fixed, so `new` cannot fail on them.
    let thread = Regex::new(r"thread '([^']*)' \(\d+\) panicked at").expect("a valid pattern");
    let text = thread.replace_all(&text, "thread '$1' panicked at");
    let duration = Regex::new(r"finished in \d+\.\d+s").expect("a valid pattern");
    duration
        .replace_all(&text, "finished in 0.00s")
        .into_owned()
}

/// Cargo's own status words, printed right-aligned at the start of a line.
const STATUS_WORDS: [&str; 12] = [
    "Adding",
    "Blocking",
    "Checking",
    "Compiling",
    "Downloaded",
    "Downloading",
    "Finished",
    "Fresh",
    "Locking",
    "Running",
    "Updating",
    "Waiting",
];

/// `text` (cargo's stderr) without cargo's status lines (`Compiling ...`,
/// `Finished ...`, `Running ...`): what is left is the compiler's and
/// clippy's messages.
pub fn drop_status_lines(text: &str) -> String {
    text.lines()
        .filter(|line| {
            let status = line.starts_with(' ')
                && line
                    .split_whitespace()
                    .next()
                    .is_some_and(|word| STATUS_WORDS.contains(&word));
            !status
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Whether the recorded output shows a panic, in which case stderr is part
/// of the output and the exit code must be 101.
pub fn shows_panic(recorded: &str) -> bool {
    recorded.contains("panicked at")
}

/// Whether the recorded output of a `cargo test` example shows failed tests,
/// in which case the exit code must be 101.
pub fn shows_failed_tests(recorded: &str) -> bool {
    recorded.contains("test result: FAILED")
}

/// `normalize`, plus the blank lines at the start dropped: `cargo test`
/// prints one before `running N tests`, and a panic one before its
/// `thread 'main' panicked at` line, which a lesson does not need to show
/// when nothing comes before it.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the Rust rules read from a finished run, by mode: the table of
/// ADR 034. `stdout` and `stderr` are already normalized (names, and for a
/// `cargo` command its status lines).
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    match mode {
        Mode::Run if shows_panic(recorded) => {
            let ends = code == Some(101) && shows_panic(stderr);
            Reading {
                actual: compared(&format!("{stdout}{stderr}")),
                ends_as_recorded: ends,
                clean: ends,
            }
        }
        Mode::Run => Reading {
            actual: compared(stdout),
            ends_as_recorded: true,
            clean: code == Some(0) && !shows_panic(stderr),
        },
        Mode::Build => {
            let failed = code.is_some_and(|code| code != 0);
            Reading {
                actual: compared(stderr),
                ends_as_recorded: failed,
                clean: failed,
            }
        }
        Mode::Test => {
            let expected = if shows_failed_tests(recorded) { 101 } else { 0 };
            Reading {
                actual: compared(stdout),
                ends_as_recorded: code == Some(expected),
                clean: code == Some(expected),
            }
        }
        Mode::Clippy => Reading {
            actual: compared(stderr),
            ends_as_recorded: code == Some(0),
            clean: code == Some(0),
        },
    }
}

/// Checks that the release `channel` and its clippy are installed. `rustup
/// run` must not install a missing one, so a missing toolchain is one clear
/// error instead of a failed build per example.
pub fn check_toolchain(channel: &str) -> Result<(), RunError> {
    let output = Command::new("rustup")
        .args(["run", channel, "cargo", "clippy", "--version"])
        .env("RUSTUP_AUTO_INSTALL", "0")
        .env_remove("RUSTUP_TOOLCHAIN")
        .stdin(Stdio::null())
        .output()
        .map_err(|err| RunError::Spawn {
            program: "rustup".to_string(),
            message: err.to_string(),
        })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(RunError::Toolchain {
            track: Track::Rust,
            message: format!(
                "{} (install it with `rustup toolchain install {channel} --profile minimal --component clippy`)",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        })
    }
}

/// One entry of a `Cargo.lock`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct LockedPackage {
    pub name: String,
    pub version: String,
    /// Where it comes from; `None` for a workspace member.
    pub source: Option<String>,
    pub checksum: Option<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
}

#[derive(Deserialize)]
struct LockFile {
    #[serde(default)]
    package: Vec<LockedPackage>,
}

/// The crates whose entry differs between two locks, leaving out the
/// workspace members (the only entries a run may rewrite).
pub fn changed_crates(committed: &str, generated: &str) -> Result<Vec<String>, RunError> {
    let entries = |text: &str| -> Result<BTreeSet<LockedPackage>, RunError> {
        let lock: LockFile =
            toml::from_str(text).map_err(|err| RunError::Cargo(format!("Cargo.lock: {err}")))?;
        Ok(lock
            .package
            .into_iter()
            .filter(|package| package.source.is_some())
            .collect())
    };
    let (before, after) = (entries(committed)?, entries(generated)?);
    let changed: BTreeSet<String> = before
        .symmetric_difference(&after)
        .map(|package| package.name.clone())
        .collect();
    Ok(changed.into_iter().collect())
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Member {
    name: String,
    stem: String,
    command: CargoCommand,
    sqlx: bool,
}

/// The Rust runner: the shared target folder, and after `prepare` the
/// generated workspace and what its build found.
pub struct RustRunner {
    target: PathBuf,
    root: PathBuf,
    channel: String,
    members: BTreeMap<usize, Member>,
    /// The members that did not compile, with the compiler's stderr.
    broken: BTreeMap<String, String>,
    /// When the builds' limit ends.
    deadline: Instant,
    /// `DATABASE_URL`, for the examples that use sqlx.
    database: Option<String>,
}

impl RustRunner {
    /// A runner whose builds go into `target`.
    pub fn new(target: PathBuf) -> RustRunner {
        RustRunner {
            target,
            root: PathBuf::new(),
            channel: String::new(),
            members: BTreeMap::new(),
            broken: BTreeMap::new(),
            deadline: Instant::now(),
            database: None,
        }
    }

    /// What is left of the builds' limit; an error once it is spent.
    fn build_left(&self) -> Result<Duration, RunError> {
        match self.deadline.checked_duration_since(Instant::now()) {
            Some(left) if !left.is_zero() => Ok(left),
            _ => Err(RunError::BuildTimedOut),
        }
    }

    /// `rustup run <release> cargo <args>` in the workspace, into the shared
    /// target folder.
    fn cargo(&self, args: &[String]) -> Command {
        // Book ch. 12 (an I/O project): `Command` is a builder; each call
        // adds an argument or an environment variable, and nothing runs
        // until it is spawned.
        let mut command = Command::new("rustup");
        command
            .args(["run", &self.channel, "cargo"])
            .args(args)
            .current_dir(&self.root)
            .env("CARGO_TARGET_DIR", &self.target)
            .env("CARGO_TERM_COLOR", "never")
            .env("RUSTUP_AUTO_INSTALL", "0")
            // An outer `cargo` (as in `cargo test`) sets these; they would
            // override the pinned release or change how the code compiles.
            .env_remove("RUSTUP_TOOLCHAIN")
            .env_remove("RUSTFLAGS")
            .env_remove("CARGO_ENCODED_RUSTFLAGS")
            // The sqlx macros would check queries against this database at
            // build time; examples use the runtime `sqlx::query` instead.
            .env_remove("DATABASE_URL");
        command
    }

    /// Runs a `cargo` step of the preparation within the builds' limit.
    /// Returns its exit code and stderr.
    fn prepare_step(&self, args: &[String], log: &str) -> Result<(Option<i32>, String), RunError> {
        let outcome = run_with_timeout(
            self.cargo(args),
            &self.root.join(format!("{log}.out")),
            &self.root.join(format!("{log}.err")),
            self.build_left()?,
        )?;
        match outcome {
            Outcome::Finished { code, stderr, .. } => Ok((code, stderr)),
            Outcome::TimedOut => Err(RunError::BuildTimedOut),
        }
    }

    /// Builds `group` (with `cargo <subcommand>`) at once; if that fails,
    /// builds each member alone to find the ones that do not compile, whose
    /// compiler messages are kept for their verdict.
    fn build_group(
        &mut self,
        subcommand: &[&str],
        release: bool,
        group: &[String],
    ) -> Result<(), RunError> {
        if group.is_empty() {
            return Ok(());
        }
        let mut base: Vec<String> = subcommand.iter().map(|word| word.to_string()).collect();
        base.push("--locked".to_string());
        if release {
            base.push("--release".to_string());
        }
        // Once with every member of the group: `--workspace`, leaving out
        // the pin table's own member and the members of other groups.
        let mut args = base.clone();
        args.extend([
            "--workspace".to_string(),
            "--exclude".to_string(),
            PIN_MEMBER.to_string(),
        ]);
        for member in self.members.values() {
            if !group.contains(&member.name) {
                args.extend(["--exclude".to_string(), member.name.clone()]);
            }
        }
        let log = format!(
            "{}-{}",
            subcommand[0],
            if release { "release" } else { "debug" }
        );
        let (code, stderr) = self.prepare_step(&args, &log)?;
        if code == Some(0) {
            return Ok(());
        }
        let mut found = false;
        for member in group {
            let mut args = base.clone();
            args.extend(["-p".to_string(), member.clone()]);
            let (code, member_stderr) = self.prepare_step(&args, &format!("{log}-{member}"))?;
            if code != Some(0) {
                found = true;
                self.broken.insert(member.clone(), member_stderr);
            }
        }
        if found {
            Ok(())
        } else {
            Err(RunError::Cargo(stderr))
        }
    }

    /// Writes the generated workspace into `self.root`.
    fn write_workspace(&self, examples: &[(usize, &Example)]) -> Result<(), RunError> {
        let names: Vec<String> = self
            .members
            .values()
            .map(|member| member.name.clone())
            .collect();
        let pin_src = self.root.join(PIN_MEMBER).join("src");
        let mut files = vec![
            (self.root.join("Cargo.toml"), workspace_toml(&names)?),
            (self.root.join("Cargo.lock"), LOCK.to_string()),
            (
                self.root.join("rust-toolchain.toml"),
                TOOLCHAIN_FILE.to_string(),
            ),
            (
                self.root.join(PIN_MEMBER).join("Cargo.toml"),
                PIN_MEMBER_TOML.to_string(),
            ),
            (pin_src.join("lib.rs"), String::new()),
        ];
        for (index, example) in examples {
            let member = &self.members[index];
            let dir = self.root.join(&member.name);
            files.push((
                dir.join("Cargo.toml"),
                member_toml(&member.name, &member.stem, &example.deps),
            ));
            files.push((
                dir.join("src/bin").join(format!("{}.rs", member.stem)),
                example.code.clone(),
            ));
        }
        for (path, text) in files {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).map_err(|err| RunError::io(parent, &err))?;
            }
            fs::write(&path, text).map_err(|err| RunError::io(&path, &err))?;
        }
        Ok(())
    }

    /// Runs `psql` on the server of `DATABASE_URL` with each SQL command.
    fn psql(&self, commands: &[String]) -> Result<(), RunError> {
        let admin = self.database.as_deref().unwrap_or_default();
        let mut command = Command::new("psql");
        command.args(["-X", "-q", "-v", "ON_ERROR_STOP=1", "-d", admin]);
        for sql in commands {
            command.args(["-c", sql]);
        }
        let output = command
            .stdin(Stdio::null())
            .output()
            .map_err(|err| RunError::Spawn {
                program: "psql".to_string(),
                message: err.to_string(),
            })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(RunError::Database(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ))
        }
    }
}

impl Runner for RustRunner {
    fn track(&self) -> Track {
        Track::Rust
    }

    fn check_toolchain(&self) -> Result<(), RunError> {
        check_toolchain(&channel()?)
    }

    /// Checks every example (file name, command, deps, database), writes the
    /// workspace, adds the members to the lock without changing any other
    /// entry, and builds what runs.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        self.channel = channel()?;
        self.deadline = Instant::now() + BUILD_LIMIT;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        // The builds run in the workspace's folder, so relative folders are
        // made absolute first.
        self.target =
            std::path::absolute(&self.target).map_err(|err| RunError::io(&self.target, &err))?;
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        fs::create_dir_all(&self.target).map_err(|err| RunError::io(&self.target, &err))?;
        let pinned = pinned_crates()?;
        for (index, example) in examples {
            let place = format!("{}:{}", example.path.display(), example.line);
            let stem = stem(&example.file_name)?.to_string();
            let shown = example
                .command
                .clone()
                .unwrap_or_else(|| format!("cargo run --bin {stem}"));
            let command = CargoCommand::parse(&shown)?;
            if command.stem != stem {
                return Err(RunError::BadRustCommand {
                    command: shown,
                    reason: format!("`--bin {}` is not the file's stem `{stem}`", command.stem),
                });
            }
            check_deps(&example.deps, &pinned, &place)?;
            let sqlx = example.deps.iter().any(|dep| dep == "sqlx");
            if sqlx && self.database.is_none() {
                return Err(RunError::NoDatabase { example: place });
            }
            self.members.insert(
                *index,
                Member {
                    name: member_name(*index),
                    stem,
                    command,
                    sqlx,
                },
            );
        }
        self.write_workspace(examples)?;

        // Adds the members' entries to the lock. `--workspace` updates only
        // the members; the other entries stay as committed unless the pin
        // table no longer matches the lock, which the comparison catches.
        let (code, stderr) =
            self.prepare_step(&["update".to_string(), "--workspace".to_string()], "update")?;
        if code != Some(0) {
            return Err(RunError::Cargo(stderr));
        }
        let lock_path = self.root.join("Cargo.lock");
        let generated =
            fs::read_to_string(&lock_path).map_err(|err| RunError::io(&lock_path, &err))?;
        let changed = changed_crates(LOCK, &generated)?;
        if !changed.is_empty() {
            return Err(RunError::LockChanged(changed));
        }

        // Book ch. 13 (iterators): `filter` and `map` pick the names of the
        // members of each group; `collect` gathers them into a `Vec`.
        let group = |mode: Mode, release: bool| -> Vec<String> {
            self.members
                .values()
                .filter(|member| member.command.mode == mode && member.command.release == release)
                .map(|member| member.name.clone())
                .collect()
        };
        let groups = [
            (Mode::Run, false, group(Mode::Run, false)),
            (Mode::Run, true, group(Mode::Run, true)),
            (Mode::Test, false, group(Mode::Test, false)),
            (Mode::Test, true, group(Mode::Test, true)),
        ];
        for (mode, release, members) in groups {
            let subcommand: &[&str] = match mode {
                Mode::Test => &["test", "--no-run"],
                _ => &["build"],
            };
            self.build_group(subcommand, release, &members)?;
        }
        Ok(())
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let Some(member) = self.members.get(&index) else {
            return Err(RunError::NoRunner(Track::Rust));
        };
        let names = Names {
            member: &member.name,
            stem: &member.stem,
            file_name: &example.file_name,
            root: &self.root,
        };
        // A member that does not compile, although its mode needs a binary.
        if let Some(stderr) = self.broken.get(&member.name) {
            return Ok(Verdict::Mismatch {
                code: None,
                expected: normalize(&example.expected),
                actual: String::new(),
                stderr: normalize_names(&drop_status_lines(stderr), &names),
            });
        }
        let command = &member.command;
        let database = match (member.sqlx, command.mode.step()) {
            (true, Step::Run) => {
                let name = database_name(index);
                self.psql(&[
                    format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"),
                    format!("CREATE DATABASE {name}"),
                ])?;
                Some(name)
            }
            _ => None,
        };
        let mut process = match command.mode {
            // Built in `prepare`: run the binary itself, so the timeout
            // counts only the program.
            Mode::Run => {
                let binary = self.target.join(command.profile()).join(format!(
                    "{}{}",
                    member.name,
                    env::consts::EXE_SUFFIX
                ));
                let mut process = Command::new(binary);
                process.current_dir(self.root.join(&member.name));
                process
            }
            Mode::Build | Mode::Test | Mode::Clippy => {
                let mut args = vec![
                    command.mode.subcommand().to_string(),
                    "--locked".to_string(),
                    "-p".to_string(),
                    member.name.clone(),
                    "--bin".to_string(),
                    member.name.clone(),
                ];
                if command.release {
                    args.push("--release".to_string());
                }
                if command.mode == Mode::Test {
                    args.extend(["--".to_string(), "--test-threads=1".to_string()]);
                }
                self.cargo(&args)
            }
        };
        // A backtrace setting from the caller's shell would change what a
        // panic prints.
        process
            .env_remove("RUST_BACKTRACE")
            .env_remove("RUST_LIB_BACKTRACE");
        match (&database, &self.database) {
            (Some(name), Some(admin)) => {
                let url = database_url(admin, name).ok_or_else(|| {
                    RunError::Database(format!(
                        "cannot read DATABASE_URL as a postgres URL: {name}"
                    ))
                })?;
                process.env("DATABASE_URL", url);
            }
            _ => {
                process.env_remove("DATABASE_URL");
            }
        }
        let build_left = match command.mode.step() {
            Step::Build => self.build_left()?,
            Step::Run => Duration::ZERO,
        };
        let outcome = run_with_timeout(
            process,
            &dir.join("stdout.txt"),
            &dir.join("stderr.txt"),
            limit(command.mode.step(), timeout, build_left),
        )?;
        if let Some(name) = &database {
            self.psql(&[format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")])?;
        }
        let from_cargo = command.mode != Mode::Run;
        Ok(judge(
            outcome,
            &example.expected,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                let stderr = if from_cargo {
                    drop_status_lines(stderr)
                } else {
                    stderr.to_string()
                };
                read(
                    command.mode,
                    code,
                    &normalize_names(stdout, &names),
                    &normalize_names(&stderr, &names),
                    &example.expected,
                )
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(root: &Path) -> Names<'_> {
        Names {
            member: "ex-0007",
            stem: "borrow_rules",
            file_name: "borrow_rules.rs",
            root,
        }
    }

    #[test]
    fn rust_workspace_uses_edition_2024_and_pinned_toolchain() {
        // The pin is an exact stable release, at least 1.85 (edition 2024),
        // with clippy.
        let file: ToolchainFile = toml::from_str(TOOLCHAIN_FILE).unwrap();
        let parts: Vec<u32> = file
            .toolchain
            .channel
            .split('.')
            .map(|part| part.parse().expect("a number"))
            .collect();
        assert_eq!(parts.len(), 3, "{}", file.toolchain.channel);
        assert!(parts[0] == 1 && parts[1] >= 85, "{parts:?}");
        assert!(file.toolchain.components.contains(&"clippy".to_string()));
        assert_eq!(channel().unwrap(), file.toolchain.channel);

        let member = member_toml("ex-0007", "borrow_rules", &[]);
        let parsed: toml::Table = toml::from_str(&member).unwrap();
        assert_eq!(parsed["package"]["edition"].as_str(), Some("2024"));
        assert_eq!(parsed["package"]["name"].as_str(), Some("ex-0007"));
        let bin = &parsed["bin"].as_array().unwrap()[0];
        assert_eq!(bin["path"].as_str(), Some("src/bin/borrow_rules.rs"));

        let workspace = workspace_toml(&["ex-0000".to_string(), "ex-0001".to_string()]).unwrap();
        let parsed: toml::Table = toml::from_str(&workspace).unwrap();
        let members: Vec<&str> = parsed["workspace"]["members"]
            .as_array()
            .unwrap()
            .iter()
            .map(|member| member.as_str().unwrap())
            .collect();
        assert_eq!(members, ["pin-table", "ex-0000", "ex-0001"]);
        // The pin table is copied with its exact versions.
        let tokio = &parsed["workspace"]["dependencies"]["tokio"]["version"];
        assert!(tokio.as_str().unwrap().starts_with('='), "{tokio:?}");
    }

    #[test]
    fn pin_table_versions_are_exact_and_locked() {
        let table: toml::Table = toml::from_str(PIN_TABLE).unwrap();
        let deps = table["workspace"]["dependencies"].as_table().unwrap();
        let lock: LockFile = toml::from_str(LOCK).unwrap();
        for (name, spec) in deps {
            let version = match spec {
                toml::Value::String(version) => version.as_str(),
                other => other["version"].as_str().unwrap(),
            };
            let exact = version.strip_prefix('=').expect("an exact version");
            assert!(
                lock.package
                    .iter()
                    .any(|package| &package.name == name && package.version == exact),
                "{name} {exact} is not in Cargo.lock"
            );
        }
        // The pin-table member lists every crate of the table.
        let member: toml::Table = toml::from_str(PIN_MEMBER_TOML).unwrap();
        let listed: BTreeSet<String> = member["dependencies"]
            .as_table()
            .unwrap()
            .keys()
            .cloned()
            .collect();
        assert_eq!(listed, pinned_crates().unwrap());
    }

    #[test]
    fn rust_deps_must_be_in_pin_table() {
        let pinned = pinned_crates().unwrap();
        for name in [
            "tokio",
            "axum",
            "tower",
            "serde",
            "serde_json",
            "sqlx",
            "thiserror",
            "anyhow",
            "tracing",
            "tracing-subscriber",
        ] {
            assert!(pinned.contains(name), "{name}");
        }
        assert_eq!(
            check_deps(
                &["tokio".to_string(), "serde".to_string()],
                &pinned,
                "pt.md:3"
            ),
            Ok(())
        );
        assert_eq!(
            check_deps(
                &["tokio".to_string(), "rand".to_string()],
                &pinned,
                "pt.md:3"
            ),
            Err(RunError::UnknownCrate {
                name: "rand".to_string(),
                example: "pt.md:3".to_string()
            })
        );
        // A version is not part of the name: the pin table holds it.
        assert!(check_deps(&["tokio@=1.0.0".to_string()], &pinned, "pt.md:3").is_err());
    }

    #[test]
    fn member_gets_only_its_declared_deps() {
        let member = member_toml(
            "ex-0003",
            "server",
            &["axum".to_string(), "tokio".to_string()],
        );
        let parsed: toml::Table = toml::from_str(&member).unwrap();
        let deps = parsed["dependencies"].as_table().unwrap();
        let listed: Vec<&String> = deps.keys().collect();
        assert_eq!(listed, ["axum", "tokio"]);
        assert_eq!(deps["axum"]["workspace"].as_bool(), Some(true));
        let none: toml::Table = toml::from_str(&member_toml("ex-0004", "plain", &[])).unwrap();
        assert!(none["dependencies"].as_table().unwrap().is_empty());
    }

    #[test]
    fn rust_command_modes_are_parsed() {
        let parse = |command| CargoCommand::parse(command).unwrap();
        assert_eq!(
            parse("cargo run --bin borrow_rules"),
            CargoCommand {
                mode: Mode::Run,
                stem: "borrow_rules".to_string(),
                release: false
            }
        );
        assert_eq!(parse("cargo build --bin a").mode, Mode::Build);
        assert_eq!(parse("cargo test --bin a").mode, Mode::Test);
        assert_eq!(parse("cargo clippy --bin a").mode, Mode::Clippy);
        let release = parse("cargo run --release --bin a");
        assert!(release.release);
        assert_eq!(release.profile(), "release");
        assert_eq!(
            parse("cargo test --bin a --release"),
            CargoCommand {
                mode: Mode::Test,
                stem: "a".to_string(),
                release: true
            }
        );
        assert_eq!(parse("cargo run --bin a").profile(), "debug");
    }

    #[test]
    fn unknown_rust_command_is_an_error() {
        for bad in [
            "",
            "cargo",
            "cargo run",
            "cargo doc --bin a",
            "cargo run --bin",
            "cargo run --bin a --bin b",
            "cargo run --bin a --release --release",
            "cargo run --bin a -- 7",
            "cargo run -q --bin a",
            "rustc a.rs",
            "java Main.java",
        ] {
            assert!(
                matches!(
                    CargoCommand::parse(bad),
                    Err(RunError::BadRustCommand { .. })
                ),
                "{bad:?} should be rejected"
            );
        }
        assert_eq!(stem("borrow_rules.rs"), Ok("borrow_rules"));
        for bad in ["main.java", "regras-de-posse.rs", "1st.rs", ".rs", "a b.rs"] {
            assert_eq!(stem(bad), Err(RunError::BadRustFileName(bad.to_string())));
        }
    }

    fn reading(mode: Mode, code: i32, stdout: &str, stderr: &str, recorded: &str) -> Verdict {
        judge(
            Outcome::Finished {
                code: Some(code),
                stdout: stdout.to_string(),
                stderr: stderr.to_string(),
            },
            recorded,
            None,
            |code, stdout, stderr| read(mode, code, stdout, stderr, recorded),
        )
    }

    #[test]
    fn panic_output_includes_stderr_and_exit_101() {
        let panic = "thread 'main' panicked at index.rs:5:24:\nindex out of bounds\n";
        let recorded = "reading 7\nthread 'main' panicked at index.rs:5:24:\nindex out of bounds";
        assert_eq!(
            reading(Mode::Run, 101, "reading 7\n", panic, recorded),
            Verdict::Match
        );
        // The same text with another exit code is not the recorded end.
        assert!(reading(Mode::Run, 1, "reading 7\n", panic, recorded).fails());
        // Without a recorded panic, stderr is not compared.
        assert_eq!(
            reading(Mode::Run, 0, "out\n", "log line\n", "out"),
            Verdict::Match
        );
        // A listed example must panic when its recorded output does.
        let listed = |code, stderr: &str| {
            judge(
                Outcome::Finished {
                    code: Some(code),
                    stdout: String::new(),
                    stderr: stderr.to_string(),
                },
                recorded,
                Some("timing"),
                |code, stdout, stderr| read(Mode::Run, code, stdout, stderr, recorded),
            )
        };
        assert!(!listed(101, panic).fails());
        assert!(listed(0, "").fails());
    }

    #[test]
    fn build_mode_requires_a_failed_build() {
        let error = "error[E0382]: borrow of moved value: `s`\n --> borrow_rules.rs:4:20\n";
        let recorded = "error[E0382]: borrow of moved value: `s`\n --> borrow_rules.rs:4:20";
        assert_eq!(
            reading(Mode::Build, 101, "", error, recorded),
            Verdict::Match
        );
        // A build that succeeds is a mismatch, even with the same text.
        assert!(reading(Mode::Build, 0, "", error, recorded).fails());
        // Clippy is the other way round: the build must succeed.
        let lint = "warning: this `if` has identical blocks";
        assert_eq!(reading(Mode::Clippy, 0, "", lint, lint), Verdict::Match);
        assert!(reading(Mode::Clippy, 101, "", lint, lint).fails());
    }

    #[test]
    fn compiler_paths_are_normalized_to_heading_name() {
        let root = Path::new("/tmp/lambdaria-run/rust");
        let text = "error[E0382]: borrow of moved value: `s`
 --> ex-0007/src/bin/borrow_rules.rs:4:20
  --> /tmp/lambdaria-run/rust/ex-0007/src/bin/borrow_rules.rs:9:1
thread 'main' (37832362) panicked at src/bin/borrow_rules.rs:5:24:
error: could not compile `ex-0007` (bin \"ex-0007\") due to 1 previous error
type: ex_0007::Wallet
";
        assert_eq!(
            normalize_names(text, &names(root)),
            "error[E0382]: borrow of moved value: `s`
 --> borrow_rules.rs:4:20
  --> borrow_rules.rs:9:1
thread 'main' panicked at borrow_rules.rs:5:24:
error: could not compile `borrow_rules` (bin \"borrow_rules\") due to 1 previous error
type: borrow_rules::Wallet
"
        );
        // A thread of another name keeps its name.
        assert_eq!(
            normalize_names("thread 'worker' (5) panicked at x", &names(root)),
            "thread 'worker' panicked at x"
        );
    }

    #[test]
    fn test_mode_normalizes_durations() {
        let root = Path::new("/tmp/w");
        let out = "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.37s\n";
        let recorded = "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
        let normalized = normalize_names(out, &names(root));
        assert_eq!(normalize(&normalized), recorded);
        assert_eq!(
            reading(Mode::Test, 0, &normalized, "", recorded),
            Verdict::Match
        );
        // Failed tests are recorded with exit code 101.
        let failed = "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s";
        assert_eq!(reading(Mode::Test, 101, failed, "", failed), Verdict::Match);
        assert!(reading(Mode::Test, 0, failed, "", failed).fails());
        assert!(reading(Mode::Test, 101, recorded, "", recorded).fails());
    }

    #[test]
    fn cargo_status_lines_are_dropped() {
        let stderr = "   Compiling ex-0007 v0.0.0 (/tmp/w/ex-0007)
    Checking serde v1.0.229
error[E0382]: borrow of moved value: `s`
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.31s
     Running `target/debug/ex-0007`
  Running is a word the compiler never starts a line with
";
        assert_eq!(
            drop_status_lines(stderr),
            "error[E0382]: borrow of moved value: `s`\n"
        );
        // Only right-aligned status words: a message line is kept.
        assert_eq!(drop_status_lines("Finished: yes\n"), "Finished: yes\n");
    }

    #[test]
    fn timeout_applies_to_run_not_build() {
        let run = Duration::from_secs(30);
        let left = Duration::from_secs(600);
        assert_eq!(Mode::Run.step(), Step::Run);
        assert_eq!(Mode::Test.step(), Step::Run);
        assert_eq!(Mode::Build.step(), Step::Build);
        assert_eq!(Mode::Clippy.step(), Step::Build);
        assert_eq!(limit(Step::Run, run, left), run);
        assert_eq!(limit(Step::Build, run, left), left);
        assert_eq!(BUILD_LIMIT, Duration::from_secs(900));
        assert_eq!(super::super::TIMEOUT, run);
    }

    #[test]
    fn lock_changes_name_the_crate() {
        let committed = "version = 4\n\n[[package]]\nname = \"pin-table\"\nversion = \"0.0.0\"\ndependencies = [\"itoa\"]\n\n[[package]]\nname = \"itoa\"\nversion = \"1.0.15\"\nsource = \"registry+https://github.com/rust-lang/crates.io-index\"\nchecksum = \"abc\"\n";
        // A new member entry is fine.
        let with_member =
            format!("{committed}\n[[package]]\nname = \"ex-0000\"\nversion = \"0.0.0\"\n");
        assert_eq!(changed_crates(committed, &with_member), Ok(vec![]));
        // A bumped crate is named.
        let bumped = committed.replace("1.0.15", "1.0.16");
        assert_eq!(
            changed_crates(committed, &bumped),
            Ok(vec!["itoa".to_string()])
        );
        // The committed lock parses.
        assert!(changed_crates(LOCK, LOCK).unwrap().is_empty());
    }

    #[test]
    fn database_url_names_the_example_database() {
        assert_eq!(
            database_url("postgres://u:p@127.0.0.1:5432/lambdaria", "ex_7").as_deref(),
            Some("postgres://u:p@127.0.0.1:5432/ex_7")
        );
        assert_eq!(
            database_url("postgres://u@h/db?sslmode=disable", "ex_0").as_deref(),
            Some("postgres://u@h/ex_0?sslmode=disable")
        );
        assert_eq!(
            database_url("postgres://h:5432", "ex_1").as_deref(),
            Some("postgres://h:5432/ex_1")
        );
        assert_eq!(database_url("not a url", "ex_1"), None);
        assert_eq!(database_name(7), "ex_7");
        assert_eq!(member_name(7), "ex-0007");
    }
}
