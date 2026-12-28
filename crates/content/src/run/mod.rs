//! The real outputs check (`lambdaria-content run-examples`, ADR 017 and
//! ADR 034): runs every example that has an `output` block and compares what
//! it prints with the recorded output, as the Atlas `tools/conferir-java.js`
//! does.
//!
//! Each language has its own runner behind the `Runner` trait:
//!
//! - `java.rs`: `java --source 21` on JDK 25, with Maven `deps`;
//! - `rust.rs`: one generated Cargo workspace per run, on the pinned
//!   toolchain and the pinned crates of `data/rust-examples/`;
//! - `kotlin.rs`: one batch compile per run with the pinned compiler and the
//!   pinned libraries of `data/kotlin-examples/`, then one `java` per
//!   example;
//! - `python.rs`: the pinned CPython through uv, with one hash-checked
//!   environment per set of pins of `data/python-examples/`;
//! - `js_ts.rs`: the pinned Node.js, with one `npm ci` of the pinned
//!   packages of `data/js-ts-examples/` per run and one batch `tsc` over the
//!   TypeScript examples;
//! - `go.rs`: the pinned Go toolchain (`GOTOOLCHAIN=local`), with one
//!   `go mod download` of the pinned modules of `data/go-examples/` per run,
//!   then offline, and one batch `gofmt` and `go vet` over the examples;
//! - `csharp.rs`: the pinned .NET SDK (`global.json`), with one locked
//!   restore of the pinned packages of `data/csharp-examples/` per run, one
//!   `dotnet format whitespace` check and one parallel `dotnet build` per
//!   example, then `dotnet run --no-build`;
//! - `php.rs`: the pinned PHP release with the committed `php.ini`, one
//!   `composer install` of `data/php-examples/` per run, a batch `php -l`,
//!   one PHPStan per example, and a cleared environment;
//! - `c_cpp.rs`: C and C++ with the pinned LLVM release and libc++, one
//!   build per example (cached between runs) under the sanitizers, `-O2`,
//!   ThreadSanitizer or Valgrind, or a compile or `clang-tidy` report, with
//!   the single-header pins of `data/c-cpp-examples/`; `c_cpp_report.rs`
//!   normalizes its output;
//! - `shell.rs`: `bash <file>` on the pinned bash 5.2, in a throwaway folder,
//!   as an unprivileged user and, in CI, with no network.
//!
//! A runner takes the examples of one `RunnerKind`: a language track, or
//! the shell, whose `bash` blocks belong to no track (ADR 034, "Shell").
//! An example file marked `transcript = true` is never run: `transcripts`
//! lists those, so the summary can count them.
//!
//! This module holds what they share: the examples, the verdicts, the
//! comparison, the timeout and the loop that hands each example to the
//! runner of its track, and the database of an example that needs one. The
//! pure helpers are unit-tested next to them; the runs themselves are covered
//! by `tests/it/run.rs`, which needs a JDK 25, the pinned Rust toolchain, for
//! Kotlin Maven, for Python the pinned uv, for JavaScript/TypeScript the
//! pinned Node.js, and for Go the pinned Go toolchain.
//!
//! `workshop.rs` is not a runner of examples: it checks the Python workshop
//! exercises, their solution and their start, on the same pinned CPython.
//!
//! An example listed in `run-examples-varies.toml` (see `varies.rs`) is run
//! the same way, but only has to finish cleanly: its output is not compared.

pub mod c_cpp;
mod c_cpp_report;
mod cache;
mod child;
pub mod csharp;
pub mod go;
mod groups;
pub mod java;
pub mod js_ts;
pub mod kotlin;
pub mod php;
pub mod python;
pub mod ruby;
pub mod rust;
pub mod shell;
pub mod workshop;

use std::fmt;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::{Lang, Track};
use rustix::io::Errno;
use rustix::process::{Pid, Signal, kill_process_group};

use crate::error::RunError;
use crate::lesson::{ContentTree, FileMeta, FileRole, IdeFile, Lesson, track_for_lang};
use crate::view::shown_command;

// The Java names the command line uses, re-exported so `run::JAVA_SOURCE`
// keeps working.
pub use c_cpp::CCppRunner;
pub use csharp::CSharpRunner;
pub use go::GoRunner;
pub use groups::stop_on_signal;
pub use java::{JAVA_SOURCE, JavaRunner, java_program};
pub use js_ts::JsTsRunner;
pub use kotlin::KotlinRunner;
pub use php::PhpRunner;
pub use python::PythonRunner;
pub use ruby::RubyRunner;
pub use rust::RustRunner;
pub use shell::ShellRunner;

/// How long one example may run before it is stopped and reported. A Rust
/// example's build, a Kotlin example's compile, the Python environments
/// the JS/TS `npm ci` and batch `tsc`, and the Go download and batch
/// `gofmt`/`go vet` do not count: they have their own limits
/// (`rust::BUILD_LIMIT`, `kotlin::COMPILE_LIMIT`,
/// `python::ENVIRONMENTS_LIMIT`, `js_ts::PREPARE_LIMIT`,
/// `go::PREPARE_LIMIT`, `csharp::PREPARE_LIMIT`, `php::PREPARE_LIMIT`,
/// `c_cpp::PREPARE_LIMIT`, `ruby::PREPARE_LIMIT`).
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// How often the wait loop checks whether the program has finished.
pub(crate) const POLL: Duration = Duration::from_millis(10);

/// Which runner takes an example: the runner of a language track, or the
/// shell runner, whose `bash` blocks are neutral (they belong to no track).
// Book ch. 6 (enums): a variant can carry data. `Track(Track)` holds which
// language, `Shell` needs nothing more, and a `match` on a `RunnerKind` must
// handle both, so a new kind cannot be forgotten anywhere it matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RunnerKind {
    Track(Track),
    Shell,
}

impl RunnerKind {
    /// The name `--track` takes and the run's folder uses: the track's id,
    /// or `shell`.
    pub fn id(self) -> &'static str {
        match self {
            RunnerKind::Track(track) => track.id(),
            RunnerKind::Shell => "shell",
        }
    }
}

impl fmt::Display for RunnerKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// Runs the examples of one kind: one language track, or the shell.
// Book ch. 18 (trait objects): each language is a type of its own
// (`JavaRunner`, `RustRunner`, `KotlinRunner`, `PythonRunner`,
// `JsTsRunner`, `GoRunner`, `CSharpRunner`, `PhpRunner`, `CCppRunner`,
// `RubyRunner`, `ShellRunner`) and the loop in `run` only knows this trait.
// `Box<dyn Runner>` keeps runners of different types in one `Vec`; each call
// goes through the trait object to the right type's method at run time.
pub trait Runner {
    /// The kind of examples this runner takes.
    fn kind(&self) -> RunnerKind;

    /// Checks that the language's tools are installed. Called only when the
    /// run has examples of this track, so a missing toolchain is an error,
    /// never a silent skip.
    fn check_toolchain(&self) -> Result<(), RunError>;

    /// Gets ready for `examples` (each with its index in the whole run)
    /// before the first one runs: fetch the dependencies, build once. `work`
    /// is a fresh folder of this runner's own.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError>;

    /// Runs one prepared example, with its outputs written in `dir` (a fresh
    /// folder), and judges it. `timeout` limits the program's run.
    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError>;
}

/// Every runner `run-examples` has: one per track (Java, Rust, Kotlin,
/// Python, JavaScript/TypeScript, Go, C#, PHP, C/C++ and Ruby), then the
/// shell.
pub fn runners() -> Vec<Box<dyn Runner>> {
    vec![
        Box::new(JavaRunner::default()),
        Box::new(RustRunner::new(rust::target_dir())),
        Box::new(KotlinRunner::new(java_program(), kotlin::cache_dir())),
        Box::new(PythonRunner::new(PathBuf::from("uv"), python::cache_dir())),
        Box::new(JsTsRunner::new(PathBuf::from("node"), PathBuf::from("npm"))),
        Box::new(GoRunner::new(PathBuf::from("go"), go::cache_dir())),
        // Book ch. 18 (trait objects): the C# runner is one more
        // `Box<dyn Runner>` in the same list.
        Box::new(CSharpRunner::new(
            PathBuf::from("dotnet"),
            csharp::cache_dir(),
        )),
        // Book ch. 18 (trait objects): the PHP runner is one more
        // `Box<dyn Runner>` too.
        Box::new(PhpRunner::new(PathBuf::from("php"), php::cache_dir())),
        // Book ch. 18 (trait objects): one `Box<dyn Runner>` for two
        // languages, C and C++; the block's info string picks between them.
        Box::new(CCppRunner::new(PathBuf::from("clang"), c_cpp::cache_dir())),
        // Book ch. 18 (trait objects): the Ruby runner is one more too.
        Box::new(RubyRunner::new(PathBuf::from("ruby"), ruby::cache_dir())),
        // Book ch. 18 (trait objects): the shell runner is one more
        // `Box<dyn Runner>`; nothing in the loop of `run` changes for it.
        Box::new(ShellRunner::default()),
    ]
}

/// Whether `run-examples` has a runner for examples of `kind`.
pub fn has_runner(kind: RunnerKind) -> bool {
    runners().iter().any(|runner| runner.kind() == kind)
}

/// The info strings of a shell block: its examples go to the shell runner.
pub fn is_shell_lang(lang: &str) -> bool {
    matches!(lang, "bash" | "sh")
}

/// One code block of a lesson with its recorded output.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    /// Which runner takes the example: the block's track, or the shell.
    pub kind: RunnerKind,
    /// The block's info string (`typescript`, `js`): a track may hold more
    /// than one language, and the JS/TS runner checks that it fits the
    /// file's extension.
    pub lang: String,
    /// The lesson file (`pt.md` or `en.md`).
    pub path: PathBuf,
    /// The master, `<track>/<island>/<NN>-<master-id>`.
    pub master: String,
    /// The line of the code block's opening fence.
    pub line: usize,
    /// The example's file name, as the lesson's `##` heading shows it. For
    /// Java, `Main.java` when the heading is not a `.java` file (the source
    /// launcher needs one).
    pub file_name: String,
    pub code: String,
    /// The `output` block as written in the lesson.
    pub expected: String,
    /// `files.deps` of `meta.toml`: Maven coordinates for Java, crate names
    /// for Rust.
    pub deps: Vec<String>,
    /// `files.command` of `meta.toml` as this language shows it: the file
    /// name (and, for Rust, its stem) replaced by the heading's.
    pub command: Option<String>,
    /// Why the output varies by machine, when the example is listed in
    /// `run-examples-varies.toml`; `None` compares the output.
    pub varies: Option<String>,
}

/// What came out of running one example.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Match,
    /// The normalized output differs from the recorded one, or the run did
    /// not end as the recorded output says (a Rust panic without exit code
    /// 101, a `cargo build` example that compiled).
    Mismatch {
        /// The exit code; `None` if the program was killed by a signal.
        code: Option<i32>,
        expected_exit: Exit,
        expected: String,
        actual: String,
        /// The program's stderr, to explain a compile error or a crash.
        stderr: String,
    },
    /// The code does not compile with `--source 21`, but run at the
    /// level of the JDK in use it prints the recorded output: a warning,
    /// as in `conferir-java.js` (the example needs a newer Java).
    NeedsNewerJava,
    /// The program ran longer than `TIMEOUT` (or a Rust build went past the
    /// build limit) and was stopped.
    TimedOut,
    /// Stopped for writing more than `OUTPUT_LIMIT`.
    TooMuchOutput,
    /// A listed example (`varies`) did not finish cleanly. Its output is
    /// not compared, so this is not a `Mismatch`.
    DidNotFinish {
        /// The exit code; `None` if the program was killed by a signal.
        code: Option<i32>,
        actual: String,
        stderr: String,
    },
    /// A listed example whose output varies by machine finished cleanly;
    /// its output was not compared. A warning.
    Varies {
        reason: String,
    },
}

impl Verdict {
    /// Whether this verdict fails the check. `NeedsNewerJava` and `Varies`
    /// are only warnings.
    pub fn fails(&self) -> bool {
        matches!(
            self,
            Verdict::Mismatch { .. }
                | Verdict::DidNotFinish { .. }
                | Verdict::TimedOut
                | Verdict::TooMuchOutput
        )
    }
}

/// How a program run with `run_with_timeout` ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    TimedOut,
    /// Stopped because stdout or stderr passed `OUTPUT_LIMIT`.
    TooMuchOutput,
}

/// The most a run may write to stdout, or to stderr. A recorded output is a
/// few kilobytes; the room is for the logs of `cargo`, `npm` and `dotnet`.
pub const OUTPUT_LIMIT: u64 = 16 * 1024 * 1024;

/// The exit code a recorded output asks for.
// Book ch. 6 (enums with data): "this code", "any failure" and "not part of
// the rule" are three different things, which one `i32` could not say.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Exit {
    Any,
    Code(i32),
    Failure,
}

impl Exit {
    /// Whether a program that ended with `code` followed the rule.
    pub fn allows(self, code: Option<i32>) -> bool {
        match self {
            Exit::Any => true,
            Exit::Code(expected) => code == Some(expected),
            // Book ch. 6 (`Option`): `is_some_and` is false for `None`.
            Exit::Failure => code.is_some_and(|code| code != 0),
        }
    }

    /// The sentence of a mismatch: what was expected and what came.
    pub fn against(self, code: Option<i32>) -> String {
        let actual = exit_text(code);
        match self {
            Exit::Any => format!("the output differs ({actual})"),
            _ if self.allows(code) => format!("the output differs ({actual}, as expected)"),
            Exit::Code(expected) => format!("expected exit code {expected}, got {actual}"),
            Exit::Failure => format!("expected a non-zero exit code, got {actual}"),
        }
    }
}

/// How an exit status reads in a report.
pub fn exit_text(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("exit code {code}"),
        None => "no exit code (killed by a signal)".to_string(),
    }
}

/// What a runner reads from a finished run, for `judge`.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The normalized text to compare with the recorded output.
    pub actual: String,
    /// Whether the run ended as the recorded output says (for example, exit
    /// code 101 for a Rust panic). A match needs it.
    pub ends_as_recorded: bool,
    /// The exit code that rule asks for, for the mismatch report.
    pub expected_exit: Exit,
    /// Whether the run finished cleanly, for a listed (`varies`) example.
    pub clean: bool,
}

/// Drops carriage returns, trailing whitespace on each line and trailing
/// newlines: the comparison of `conferir-java.js`.
pub fn normalize(text: &str) -> String {
    let text = text.replace('\r', "");
    let lines: Vec<&str> = text.split('\n').map(str::trim_end).collect();
    lines.join("\n").trim_end_matches('\n').to_string()
}

/// The examples with an output of `lang`, in tree order, of every kind that
/// has a runner. `only` keeps one island, named by its key (`java/jvm`) or
/// its id (`jvm`). Files marked `transcript = true` are left out: see
/// `transcripts`.
pub fn collect(tree: &ContentTree, lang: Lang, only: Option<&str>) -> Vec<Example> {
    walk(tree, lang, only, false)
}

/// The blocks of `transcript = true` example files that would otherwise run
/// (a kind with a runner, an output), in tree order: shown, never run. The
/// summary counts them as skipped.
pub fn transcripts(tree: &ContentTree, lang: Lang, only: Option<&str>) -> Vec<Example> {
    walk(tree, lang, only, true)
}

/// The examples of the example files whose `transcript` flag is
/// `transcript`, for `collect` and `transcripts`.
fn walk(tree: &ContentTree, lang: Lang, only: Option<&str>, transcript: bool) -> Vec<Example> {
    let mut examples = Vec::new();
    let islands = tree.tracks.iter().flat_map(|track| &track.islands);
    for island in islands.filter(|island| match only {
        Some(only) => island.key() == only || island.meta.id == only,
        None => true,
    }) {
        for master in &island.masters {
            let Some(lesson) = master.lessons.get(&lang) else {
                continue;
            };
            let master_key = format!("{}/{}", island.key(), master.folder());
            // `check` makes sure the lesson's chapters and files match
            // `meta.toml` one to one, so zipping them pairs each file with
            // its neutral data. A language-bound chapter's variants are
            // paired with their own entries the same way.
            for (chapter_meta, chapter) in master.meta.chapters.iter().zip(&lesson.chapters) {
                let mut sections = vec![(&chapter_meta.files, chapter)];
                for variant in &chapter.variants {
                    if let Some(variant_meta) = chapter_meta
                        .variants
                        .iter()
                        .find(|v| v.track == variant.track)
                    {
                        sections.push((&variant_meta.files, &variant.chapter));
                    }
                }
                for (files_meta, chapter) in sections {
                    for (file_meta, file) in files_meta.iter().zip(&chapter.files) {
                        if file.role == FileRole::Example && file_meta.transcript == transcript {
                            collect_file(file_meta, file, lesson, &master_key, &mut examples);
                        }
                    }
                }
            }
        }
    }
    examples
}

/// Keeps only the examples of the masters named in `masters` (keys as in
/// `Example::master`, `<track>/<island>/<NN>-<master-id>`), and returns
/// the keys that name no master of `tree`, in the order given. An unknown
/// key is skipped rather than an error, so a pull request that deletes a
/// master can still name it; the caller warns about it. A master that
/// exists but has no examples in this language is known, and simply
/// leaves nothing to run.
pub fn retain_masters(
    examples: &mut Vec<Example>,
    tree: &ContentTree,
    masters: &[String],
) -> Vec<String> {
    // Book ch. 13 (iterators): `flat_map` walks every master of every
    // island of every track as one flat sequence.
    let known: Vec<String> = tree
        .tracks
        .iter()
        .flat_map(|track| &track.islands)
        .flat_map(|island| {
            island
                .masters
                .iter()
                .map(move |master| format!("{}/{}", island.key(), master.folder()))
        })
        .collect();
    examples.retain(|example| masters.contains(&example.master));
    masters
        .iter()
        .filter(|key| !known.contains(key))
        .cloned()
        .collect()
}

/// The examples of one example file: its own code, and each track
/// variant's, with that variant's own file name, command and deps (ADR 035).
fn collect_file(
    file_meta: &FileMeta,
    file: &IdeFile,
    lesson: &Lesson,
    master: &str,
    examples: &mut Vec<Example>,
) {
    let own_track = track_for_lang(&file_meta.lang);
    for block in &file.body {
        let kind = match block.track {
            Some(track) => RunnerKind::Track(track),
            None if is_shell_lang(&block.lang) => RunnerKind::Shell,
            None => continue,
        };
        if !has_runner(kind) {
            continue;
        }
        let Some(expected) = &block.output else {
            continue;
        };
        // Book ch. 6 (`match` on a tuple): the file's own code runs with
        // `files.name`, `files.command` and `files.deps`; a variant's block,
        // with its `name=` and its `[[chapters.files.variants]]` entry. A
        // block of another track without either gets no command or deps.
        // The shell's block is always the file's own (it has no variants).
        let variant = match kind {
            RunnerKind::Track(track) => file_meta.variant(track),
            RunnerKind::Shell => None,
        };
        let own = match kind {
            RunnerKind::Track(track) => own_track == Some(track),
            RunnerKind::Shell => is_shell_lang(&file_meta.lang),
        };
        let (meta_name, name, command, deps) = match (&block.name, variant) {
            (Some(name), Some(variant)) => (&variant.name, name, &variant.command, &variant.deps),
            _ if own => (
                &file_meta.name,
                &file.name,
                &file_meta.command,
                &file_meta.deps,
            ),
            _ => (&file_meta.name, &file.name, &None, &Vec::new()),
        };
        let file_name = match kind {
            RunnerKind::Track(Track::Java) => java::file_name(name),
            _ => name.clone(),
        };
        examples.push(Example {
            kind,
            lang: block.lang.clone(),
            path: lesson.path.clone(),
            master: master.to_string(),
            line: block.line,
            file_name,
            code: block.code.clone(),
            expected: expected.clone(),
            deps: deps.clone(),
            command: command
                .as_deref()
                .map(|command| shown_command(command, meta_name, name)),
            varies: None,
        });
    }
}

/// Runs `command` with its stdout and stderr going to the files `stdout`
/// and `stderr`, stopping it after `timeout` or past `OUTPUT_LIMIT`. Nothing
/// it started outlives it.
///
/// Writing to files instead of pipes means nobody has to read while the
/// program runs (a full pipe would block it), so a simple wait loop on this
/// one thread is enough.
pub fn run_with_timeout(
    command: Command,
    stdout: &Path,
    stderr: &Path,
    timeout: Duration,
) -> Result<Outcome, RunError> {
    run_reporting_signal(command, stdout, stderr, timeout).map(|(outcome, _)| outcome)
}

/// `run_with_timeout`, plus the number of the signal that killed the
/// program, for a runner that shows what the shell would say about it.
// Book ch. 6 (`Option`): `None` for a program that ended by itself.
pub fn run_reporting_signal(
    command: Command,
    stdout: &Path,
    stderr: &Path,
    timeout: Duration,
) -> Result<(Outcome, Option<i32>), RunError> {
    let create = |path: &Path| File::create(path).map_err(|err| RunError::io(path, &err));
    let ended = wait_contained(
        command,
        [create(stdout)?, create(stderr)?],
        [stdout, stderr],
        timeout,
    )?;
    let (code, signal) = match ended {
        Ended::Exited(status) => (status.code(), status.signal()),
        Ended::TimedOut => return Ok((Outcome::TimedOut, None)),
        Ended::TooMuchOutput => return Ok((Outcome::TooMuchOutput, None)),
    };
    match (read_limited(stdout)?, read_limited(stderr)?) {
        (Some(stdout), Some(stderr)) => Ok((
            Outcome::Finished {
                code,
                stdout,
                stderr,
            },
            signal,
        )),
        _ => Ok((Outcome::TooMuchOutput, None)),
    }
}

/// How `wait_contained` saw a program end.
enum Ended {
    Exited(ExitStatus),
    TimedOut,
    TooMuchOutput,
}

/// The text of an output file, or `None` when it is over `OUTPUT_LIMIT`.
/// Never holds more than the limit (and one byte) in memory.
fn read_limited(path: &Path) -> Result<Option<String>, RunError> {
    let failed = |err: std::io::Error| RunError::io(path, &err);
    let mut bytes = Vec::new();
    // Book ch. 10 (traits): `take` comes from the `Read` trait and wraps the
    // file in a reader that ends after that many bytes.
    File::open(path)
        .map_err(failed)?
        .take(OUTPUT_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(failed)?;
    let fits = bytes.len() as u64 <= OUTPUT_LIMIT;
    Ok(fits.then(|| String::from_utf8_lossy(&bytes).into_owned()))
}

/// Kills every process of the group `group` with `SIGKILL`. A group with
/// nobody left is fine. It is a system call, so no `kill` program is needed.
// Book ch. 9 (error handling): a kill that fails is returned, not ignored,
// because the processes it was meant to stop may still be running.
fn kill_group(group: u32) -> Result<(), RunError> {
    let failed = |message: String| RunError::KillGroup { group, message };
    let pid = i32::try_from(group)
        .ok()
        .and_then(Pid::from_raw)
        .ok_or_else(|| failed("not a process id".to_string()))?;
    match kill_process_group(pid, Signal::KILL) {
        Ok(()) | Err(Errno::SRCH) => Ok(()),
        // macOS answers `EPERM` for a group where only dead, not yet
        // collected processes are left.
        Err(Errno::PERM) if cfg!(target_os = "macos") => Ok(()),
        Err(err) => Err(failed(err.to_string())),
    }
}

/// Starts `command` in a process group of its own, with `outputs` as its
/// stdout and stderr, and waits while watching the clock and the size of
/// `files`. The whole group is killed at the end, however it ends (a signal
/// to the tool included, see `groups.rs`), so a background job or a build
/// server cannot stay behind.
fn wait_contained(
    mut command: Command,
    outputs: [File; 2],
    files: [&Path; 2],
    timeout: Duration,
) -> Result<Ended, RunError> {
    let program = command.get_program().to_string_lossy().into_owned();
    let spawn_error = |err: std::io::Error| RunError::Spawn {
        program: program.clone(),
        message: err.to_string(),
    };
    // Book ch. 8 (arrays): a `[File; 2]` can be taken apart into two
    // bindings, which each `Stdio` then owns.
    let [out, err] = outputs;
    // Book ch. 10 (traits): `process_group` comes from the `CommandExt`
    // trait, so the method exists only where the trait is imported. With 0
    // the program leads a new group, and what it starts joins it.
    command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err);
    // The program starts walled off from other processes' environments.
    let mut child = child::walled(|| groups::spawn(&mut command)).map_err(spawn_error)?;
    let too_big = || {
        files
            .iter()
            .any(|path| fs::metadata(path).is_ok_and(|file| file.len() > OUTPUT_LIMIT))
    };
    let started = Instant::now();
    let ended = loop {
        // `try_wait` returns at once: `Some(status)` if the program has
        // ended, `None` if it is still running.
        if let Some(status) = child.try_wait().map_err(spawn_error)? {
            break Ended::Exited(status);
        }
        if too_big() {
            break Ended::TooMuchOutput;
        }
        if started.elapsed() >= timeout {
            break Ended::TimedOut;
        }
        // Book ch. 16 (threads): `thread::sleep` pauses only the current
        // thread. The timeout is this thread's own clock: a second
        // "watchdog" thread would need to share the `child` with this one
        // (an `Arc<Mutex<Child>>`), and the program itself runs in its own
        // process anyway, so polling every few milliseconds is simpler.
        thread::sleep(POLL);
    };
    let killed = kill_group(child.id());
    if !matches!(ended, Ended::Exited(_)) {
        // Also kill the program itself, so `wait` cannot block when the
        // group kill failed. Ignoring these results is deliberate: it may
        // have ended already, which is fine.
        let _ = child.kill();
        let _ = child.wait();
    }
    groups::forget(child.id());
    killed?;
    Ok(ended)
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

/// Runs `psql` on the server of `admin` (the `DATABASE_URL`) with each SQL
/// command, stopping at the first error.
pub fn psql(admin: &str, commands: &[String]) -> Result<(), RunError> {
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

/// Compares the outcome of a run with the recorded output. `read` is the
/// runner's own rule for what to compare and how the run must end (see
/// `Reading`). With a `varies` reason the output is not compared: the run
/// only has to finish cleanly.
// Book ch. 13 (closures): `read` is any closure the caller passes, so each
// language keeps its own rules while the decision below is shared.
pub fn judge(
    outcome: Outcome,
    recorded: &str,
    varies: Option<&str>,
    read: impl FnOnce(Option<i32>, &str, &str) -> Reading,
) -> Verdict {
    match outcome {
        Outcome::TimedOut => Verdict::TimedOut,
        Outcome::TooMuchOutput => Verdict::TooMuchOutput,
        Outcome::Finished {
            code,
            stdout,
            stderr,
        } => {
            let expected = normalize(recorded);
            let reading = read(code, &stdout, &stderr);
            // Book ch. 19 (patterns): a `match` guard (`if ...`) adds a
            // condition to an arm, and `Some(reason)` also binds the reason.
            // A listed example that did not finish cleanly falls through to
            // the next `Some` arm and fails, even if its output happens to
            // match.
            match varies {
                Some(reason) if reading.clean => Verdict::Varies {
                    reason: reason.to_string(),
                },
                Some(_) => Verdict::DidNotFinish {
                    code,
                    actual: reading.actual,
                    stderr,
                },
                None if reading.ends_as_recorded && reading.actual == expected => Verdict::Match,
                _ => Verdict::Mismatch {
                    code,
                    expected_exit: reading.expected_exit,
                    expected,
                    actual: reading.actual,
                    stderr,
                },
            }
        }
    }
}

/// Removes a folder when dropped.
// Book ch. 15 (`Drop`): this is RAII. The value's scope owns the folder, so
// it is removed on every way out, an early `?` return or a panic included.
struct RemoveOnDrop<'a>(&'a Path);

impl Drop for RemoveOnDrop<'_> {
    fn drop(&mut self) {
        // `drop` cannot return an error; the success path of `run` removes
        // the folder itself first and reports a failure there.
        let _ = fs::remove_dir_all(self.0);
    }
}

/// Runs every example with the runner of its track, each in a folder of its
/// own under `work`, and calls `on_result` after each one. Before the first
/// example, each runner that has examples checks its toolchain and gets
/// ready once. `work` is removed at the end, also when the run stops with an
/// error.
// Book ch. 13 (closures): `on_result` is any closure the caller passes, so
// the command line can print progress while the run goes on and a test can
// just collect the verdicts.
pub fn run(
    runners: &mut [Box<dyn Runner>],
    examples: &[Example],
    work: &Path,
    mut on_result: impl FnMut(&Example, &Verdict),
) -> Result<(), RunError> {
    if work.exists() {
        fs::remove_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    }
    fs::create_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    let _cleanup = RemoveOnDrop(work);
    if let Some(example) = examples
        .iter()
        .find(|example| !runners.iter().any(|runner| runner.kind() == example.kind))
    {
        return Err(RunError::NoRunner(example.kind));
    }
    // Book ch. 9 (error handling): each `?` returns the first error to the
    // caller, so a missing toolchain or a failed build stops the run before
    // any example is judged.
    for runner in runners.iter_mut() {
        let kind = runner.kind();
        let mine: Vec<(usize, &Example)> = examples
            .iter()
            .enumerate()
            .filter(|(_, example)| example.kind == kind)
            .collect();
        if mine.is_empty() {
            continue;
        }
        runner.check_toolchain()?;
        let dir = work.join(kind.id());
        fs::create_dir_all(&dir).map_err(|err| RunError::io(&dir, &err))?;
        runner.prepare(&mine, &dir)?;
    }
    for (index, example) in examples.iter().enumerate() {
        let dir = work.join(format!("{index:04}"));
        fs::create_dir_all(&dir).map_err(|err| RunError::io(&dir, &err))?;
        // The check above found a runner for every example's kind.
        let Some(runner) = runners.iter().find(|runner| runner.kind() == example.kind) else {
            return Err(RunError::NoRunner(example.kind));
        };
        let verdict = runner.run(index, example, &dir, TIMEOUT)?;
        on_result(example, &verdict);
    }
    fs::remove_dir_all(work).map_err(|err| RunError::io(work, &err))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn normalizes_trailing_whitespace() {
        assert_eq!(normalize("a  \r\nb\t\n\n\n"), "a\nb");
        assert_eq!(normalize("  keep leading\n"), "  keep leading");
        assert_eq!(normalize("a\n\n b"), "a\n\n b");
        assert_eq!(normalize(""), "");
    }

    #[test]
    fn runner_is_chosen_by_block_track() {
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert_eq!(
            kinds,
            [
                RunnerKind::Track(Track::Java),
                RunnerKind::Track(Track::Rust),
                RunnerKind::Track(Track::Kotlin),
                RunnerKind::Track(Track::Python),
                RunnerKind::Track(Track::JsTs),
                RunnerKind::Track(Track::Go),
                RunnerKind::Track(Track::CSharp),
                RunnerKind::Track(Track::Php),
                RunnerKind::Track(Track::CCpp),
                RunnerKind::Track(Track::Ruby),
                RunnerKind::Shell,
            ]
        );
        for track in [
            Track::Java,
            Track::Rust,
            Track::Kotlin,
            Track::Python,
            Track::JsTs,
            Track::Go,
            Track::CSharp,
            Track::Php,
            Track::CCpp,
            Track::Ruby,
        ] {
            assert!(has_runner(RunnerKind::Track(track)));
        }
        assert!(has_runner(RunnerKind::Shell));
        assert!(!has_runner(RunnerKind::Track(Track::Core)));
        assert_eq!(RunnerKind::Shell.id(), "shell");
        assert_eq!(RunnerKind::Track(Track::JsTs).to_string(), "js-ts");
    }

    /// A runner that records what it is asked to do, for the loop in `run`.
    struct FakeRunner {
        kind: RunnerKind,
        toolchain: bool,
        prepared: Vec<usize>,
    }

    // Book ch. 10 (traits): a test double implements the same trait as the
    // real runners, so `run` cannot tell them apart.
    impl Runner for FakeRunner {
        fn kind(&self) -> RunnerKind {
            self.kind
        }
        fn check_toolchain(&self) -> Result<(), RunError> {
            let RunnerKind::Track(track) = self.kind else {
                return Ok(());
            };
            if self.toolchain {
                Ok(())
            } else {
                Err(RunError::Toolchain {
                    track,
                    message: "not installed".to_string(),
                })
            }
        }
        fn prepare(&mut self, examples: &[(usize, &Example)], _: &Path) -> Result<(), RunError> {
            self.prepared = examples.iter().map(|(index, _)| *index).collect();
            Ok(())
        }
        fn run(&self, _: usize, _: &Example, _: &Path, _: Duration) -> Result<Verdict, RunError> {
            Ok(Verdict::Match)
        }
    }

    fn example(track: Track) -> Example {
        Example {
            kind: RunnerKind::Track(track),
            lang: String::new(),
            path: PathBuf::from("pt.md"),
            master: "core/a/01-b".to_string(),
            line: 1,
            file_name: "A".to_string(),
            code: String::new(),
            expected: String::new(),
            deps: vec![],
            command: None,
            varies: None,
        }
    }

    fn fake(track: Track, toolchain: bool) -> Box<dyn Runner> {
        Box::new(FakeRunner {
            kind: RunnerKind::Track(track),
            toolchain,
            prepared: vec![],
        })
    }

    #[test]
    fn missing_toolchain_is_an_error() {
        let work = env::temp_dir().join(format!("lambdaria-run-loop-test-{}", std::process::id()));
        let examples = [example(Track::Java), example(Track::Rust)];
        // The Rust toolchain is missing and there are Rust examples: error.
        let mut runners = vec![fake(Track::Java, true), fake(Track::Rust, false)];
        assert_eq!(
            run(&mut runners, &examples, &work, |_, _| {}),
            Err(RunError::Toolchain {
                track: Track::Rust,
                message: "not installed".to_string()
            })
        );
        assert!(!work.exists(), "a run that stops removes its folder");
        // No Rust example: the missing toolchain does not matter.
        let mut verdicts = 0;
        run(&mut runners, &examples[..1], &work, |_, _| verdicts += 1).unwrap();
        assert_eq!(verdicts, 1);
        // An example whose track has no runner is an error too.
        let mut java_only = vec![fake(Track::Java, true)];
        assert_eq!(
            run(&mut java_only, &examples, &work, |_, _| {}),
            Err(RunError::NoRunner(RunnerKind::Track(Track::Rust)))
        );
        // The real Rust runner's check, with a release nobody installs.
        assert!(matches!(
            rust::check_toolchain("0.0.1"),
            Err(RunError::Toolchain {
                track: Track::Rust,
                ..
            }) | Err(RunError::Spawn { .. })
        ));
    }

    // `sleep` is a Unix program; CI runs on Linux.
    #[cfg(unix)]
    #[test]
    fn timeout_is_reported() {
        let dir = env::temp_dir().join(format!("lambdaria-timeout-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut command = Command::new("sleep");
        command.arg("10");
        let started = Instant::now();
        let outcome = run_with_timeout(
            command,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_millis(200),
        );
        assert_eq!(outcome, Ok(Outcome::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(5));

        let mut command = Command::new("echo");
        command.arg("done");
        let outcome = run_with_timeout(
            command,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_secs(10),
        );
        assert_eq!(
            outcome,
            Ok(Outcome::Finished {
                code: Some(0),
                stdout: "done\n".to_string(),
                stderr: String::new(),
            })
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    /// A scratch folder with a command's two output files.
    #[cfg(unix)]
    fn run_shell(name: &str, script: &str) -> Outcome {
        let dir = env::temp_dir().join(format!("lambdaria-{name}-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut command = Command::new("sh");
        command.args(["-c", script]);
        let outcome = run_with_timeout(
            command,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_secs(20),
        );
        fs::remove_dir_all(&dir).unwrap();
        outcome.unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn output_over_the_limit_stops_the_program() {
        // `yes` writes for ever, on either stream.
        for script in ["yes", "yes >&2"] {
            let started = Instant::now();
            let outcome = run_shell("flood", script);
            assert!(matches!(outcome, Outcome::TooMuchOutput), "{script}");
            assert!(started.elapsed() < Duration::from_secs(15), "{script}");
        }
        // A program that ends by itself after writing too much.
        let script = format!("head -c {} /dev/zero", OUTPUT_LIMIT + 1);
        assert!(matches!(
            run_shell("flood-end", &script),
            Outcome::TooMuchOutput
        ));
        let verdict = judge(Outcome::TooMuchOutput, "", None, |_, _, _| unreachable!());
        assert_eq!(verdict, Verdict::TooMuchOutput);
        assert!(verdict.fails());
    }

    #[cfg(unix)]
    #[test]
    fn a_background_process_does_not_outlive_the_program() {
        let Outcome::Finished { stdout, .. } = run_shell("orphan", "sleep 30 & echo $!") else {
            panic!("the script ends at once");
        };
        let pid: i32 = stdout.trim().parse().unwrap();
        let alive = || {
            // A killed process may wait a moment to be collected (`Z`).
            let output = Command::new("ps")
                .args(["-o", "stat=", "-p", &pid.to_string()])
                .output()
                .unwrap();
            let state = String::from_utf8_lossy(&output.stdout).trim().to_string();
            !state.is_empty() && !state.starts_with('Z')
        };
        let started = Instant::now();
        while alive() && started.elapsed() < Duration::from_secs(5) {
            thread::sleep(POLL);
        }
        assert!(!alive(), "process {pid} is still running");
    }

    #[test]
    fn a_wrong_exit_code_names_the_expected_and_the_actual_one() {
        let finished = Outcome::Finished {
            code: Some(3),
            stdout: "hi\n".to_string(),
            stderr: String::new(),
        };
        let verdict = judge(finished, "hi", None, |code, stdout, stderr| {
            python::read(python::Mode::Run, code, stdout, stderr, "hi")
        });
        let Verdict::Mismatch {
            code,
            expected_exit,
            ..
        } = verdict
        else {
            panic!("exit code 3 must not match");
        };
        assert_eq!(
            expected_exit.against(code),
            "expected exit code 0, got exit code 3"
        );
        assert_eq!(
            Exit::Failure.against(Some(0)),
            "expected a non-zero exit code, got exit code 0"
        );
        assert_eq!(
            Exit::Code(1).against(None),
            "expected exit code 1, got no exit code (killed by a signal)"
        );
        // Only the text differs: the code is not the complaint.
        assert_eq!(
            Exit::Code(0).against(Some(0)),
            "the output differs (exit code 0, as expected)"
        );
        assert_eq!(
            Exit::Any.against(Some(2)),
            "the output differs (exit code 2)"
        );
    }

    #[test]
    fn a_varies_example_that_fails_is_not_reported_as_an_output_difference() {
        let finished = Outcome::Finished {
            code: Some(1),
            stdout: "hi\n".to_string(),
            stderr: "boom\n".to_string(),
        };
        let verdict = judge(finished, "hi", Some("timing"), |_, stdout, _| Reading {
            actual: normalize(stdout),
            ends_as_recorded: true,
            expected_exit: Exit::Any,
            clean: false,
        });
        assert!(verdict.fails());
        assert_eq!(
            verdict,
            Verdict::DidNotFinish {
                code: Some(1),
                actual: "hi".to_string(),
                stderr: "boom\n".to_string(),
            }
        );
    }

    /// The examples of a fixture tree under `tests/fixtures`, in `lang`, as
    /// `(kind, file name, command)`.
    fn collected(
        fixture: &str,
        lang: Lang,
        transcript: bool,
    ) -> Vec<(RunnerKind, String, Option<String>)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(fixture);
        let tree = crate::lesson::load_tree(&root).expect("the fixture loads");
        let examples = if transcript {
            transcripts(&tree, lang, None)
        } else {
            collect(&tree, lang, None)
        };
        examples
            .into_iter()
            .map(|example| (example.kind, example.file_name, example.command))
            .collect()
    }

    fn seen(
        kind: RunnerKind,
        file: &str,
        command: Option<&str>,
    ) -> (RunnerKind, String, Option<String>) {
        (kind, file.to_string(), command.map(str::to_string))
    }

    #[test]
    fn bash_example_is_collected_as_shell() {
        let shell: Vec<_> = collected("shell-content", Lang::Pt, false)
            .into_iter()
            .filter(|(kind, ..)| *kind == RunnerKind::Shell)
            .collect();
        assert_eq!(
            shell,
            [
                seen(RunnerKind::Shell, "contagem.sh", Some("bash contagem.sh")),
                seen(RunnerKind::Shell, "saida.sh", None),
                seen(RunnerKind::Shell, "erros.sh", Some("bash erros.sh")),
                seen(
                    RunnerKind::Shell,
                    "permissoes.sh",
                    Some("bash permissoes.sh")
                ),
                seen(RunnerKind::Shell, "sinal.sh", None),
                seen(RunnerKind::Shell, "rede.sh", None),
                seen(RunnerKind::Shell, "fora.sh", None),
            ]
        );
    }

    #[test]
    fn transcript_example_is_not_collected() {
        for lang in [Lang::Pt, Lang::En] {
            let run = collected("shell-content", lang, false);
            assert!(
                run.iter().all(|(_, file, _)| file != "servico.sh"),
                "{run:?}"
            );
            assert_eq!(
                collected("shell-content", lang, true),
                [seen(RunnerKind::Shell, "servico.sh", None)]
            );
        }
    }

    #[test]
    fn java_and_rust_collection_unchanged() {
        // The Java block and its Rust variant next to the shell examples
        // come out as they did before the shell runner.
        let tracks: Vec<_> = collected("shell-content", Lang::Pt, false)
            .into_iter()
            .filter(|(kind, ..)| *kind != RunnerKind::Shell)
            .collect();
        assert_eq!(
            tracks,
            [
                seen(
                    RunnerKind::Track(Track::Java),
                    "Total.java",
                    Some("java Total.java")
                ),
                seen(RunnerKind::Track(Track::Rust), "total.rs", None),
            ]
        );
        // The Java and Rust fixtures have no shell example and no
        // transcript, and every example keeps its language's kind.
        for (fixture, track) in [("content", Track::Java), ("rust-content", Track::Rust)] {
            let examples = collected(fixture, Lang::Pt, false);
            assert!(!examples.is_empty(), "{fixture}");
            assert!(
                examples
                    .iter()
                    .all(|(kind, ..)| *kind == RunnerKind::Track(track)),
                "{fixture}: {examples:?}"
            );
            assert!(collected(fixture, Lang::Pt, true).is_empty(), "{fixture}");
        }
    }
}
