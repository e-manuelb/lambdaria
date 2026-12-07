//! The real outputs check (`lambdaria-content run-examples`, ADR 017 and
//! ADR 034): runs every example that has an `output` block and compares what
//! it prints with the recorded output, as the Atlas `tools/conferir-java.js`
//! does.
//!
//! Each language has its own runner:
//!
//! - `java.rs`: `java --source 21`, with Maven `deps` on the classpath;
//! - `rust.rs`: a generated Cargo project on a pinned toolchain, with
//!   crates.io `deps`.
//!
//! This module holds what they share: the examples, the verdicts, the
//! comparison, the timeout and the loop that hands each example to its
//! runner. The pure helpers are unit-tested next to them; the runs
//! themselves are covered by `tests/run.rs`, which needs a JDK 25 and the
//! pinned Rust toolchain.
//!
//! An example listed in `run-examples-varies.toml` (see `varies.rs`) is run
//! the same way, but only has to finish cleanly: its output is not compared.

pub mod java;
pub mod rust;

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::{Lang, Track};

use crate::error::RunError;
use crate::lesson::{ContentTree, FileRole};

// The Java names the command line and older callers use, re-exported so
// `run::JAVA_SOURCE` keeps working.
pub use java::{JAVA_SOURCE, java_program};

/// How long one example may run before it is stopped and reported.
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// How often the wait loop checks whether the program has finished.
const POLL: Duration = Duration::from_millis(10);

/// The languages `run-examples` can run: one runner each.
// Book ch. 6 (enums): the set of runners is closed and known here, so an
// enum with a `match` per operation is enough. A trait with one
// implementation per language (Book ch. 18, trait objects) would let other
// crates add runners, which nothing needs (ADR 034).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Java,
    Rust,
}

impl Language {
    /// The runner for a code block of `track`, if `run-examples` has one.
    pub fn for_track(track: Track) -> Option<Language> {
        match track {
            Track::Java => Some(Language::Java),
            Track::Rust => Some(Language::Rust),
            _ => None,
        }
    }

    /// Whether a `deps` entry of `meta.toml` is this language's. A crate is
    /// written `name@=x.y.z` and Maven coordinates never hold an `@`, so the
    /// `@` tells them apart: a core file with a Java and a Rust variant can
    /// list the dependencies of both.
    pub fn owns_dep(self, dep: &str) -> bool {
        match self {
            Language::Java => !dep.contains('@'),
            Language::Rust => dep.contains('@'),
        }
    }

    /// Whether the recorded output shows a crash (a Java exception, a Rust
    /// panic), in which case stderr is part of the output.
    pub fn shows_crash(self, expected: &str) -> bool {
        match self {
            Language::Java => java::shows_exception(expected),
            Language::Rust => rust::shows_panic(expected),
        }
    }

    /// Whether a finished run ended cleanly, for a listed (`varies`)
    /// example: see `java::finished_cleanly` and `rust::finished_cleanly`.
    pub fn finished_cleanly(self, code: Option<i32>, stderr: &str, recorded: &str) -> bool {
        match self {
            Language::Java => java::finished_cleanly(code, stderr, recorded),
            Language::Rust => rust::finished_cleanly(code, stderr, recorded),
        }
    }
}

/// One code block of a lesson with its recorded output.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    /// Which runner runs it.
    pub language: Language,
    /// The lesson file (`pt.md` or `en.md`).
    pub path: PathBuf,
    /// The master, `<track>/<island>/<NN>-<master-id>`.
    pub master: String,
    /// The line of the code block's opening fence.
    pub line: usize,
    /// The example's file name: for Java the file the code is written to,
    /// such as `Rtt.java`; for Rust the IDE file name (the code always goes
    /// to `src/main.rs`).
    pub file_name: String,
    pub code: String,
    /// The `output` block as written in the lesson.
    pub expected: String,
    /// The `deps` of `meta.toml` that are this language's (see
    /// `Language::owns_dep`).
    pub deps: Vec<String>,
    /// The shown command, `files.command` of `meta.toml`.
    pub command: Option<String>,
    /// Why the output varies by machine, when the example is listed in
    /// `run-examples-varies.toml`; `None` compares the output.
    pub varies: Option<String>,
}

/// What came out of running one example.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Match,
    /// The normalized output differs from the recorded one.
    Mismatch {
        /// The exit code; `None` if the program was killed by a signal.
        code: Option<i32>,
        expected: String,
        actual: String,
        /// The program's stderr, to explain a compile error or a crash.
        stderr: String,
    },
    /// The code does not compile with `--source 21`, but run at the
    /// level of the JDK in use it prints the recorded output: a warning,
    /// as in `conferir-java.js` (the example needs a newer Java).
    NeedsNewerJava,
    /// The program (or a Rust example's build) ran longer than its limit and
    /// was stopped.
    TimedOut,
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
        matches!(self, Verdict::Mismatch { .. } | Verdict::TimedOut)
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
}

/// Drops carriage returns, trailing whitespace on each line and trailing
/// newlines: the comparison of `conferir-java.js`.
pub fn normalize(text: &str) -> String {
    let text = text.replace('\r', "");
    let lines: Vec<&str> = text.split('\n').map(str::trim_end).collect();
    lines.join("\n").trim_end_matches('\n').to_string()
}

/// The normalized output of a run: stdout, plus stderr when the recorded
/// output shows a crash.
pub fn actual_output(language: Language, stdout: &str, stderr: &str, expected: &str) -> String {
    if language.shows_crash(expected) {
        normalize(&format!("{stdout}{stderr}"))
    } else {
        normalize(stdout)
    }
}

/// The examples with an output of `lang`, in tree order, in every language
/// that has a runner. `only` keeps one island, named by its key (`java/jvm`)
/// or its id (`jvm`).
pub fn collect(tree: &ContentTree, lang: Lang, only: Option<&str>) -> Vec<Example> {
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
            // `check` makes sure the lesson's chapters and files match
            // `meta.toml` one to one, so zipping them pairs each file with
            // its neutral data.
            for (chapter_meta, chapter) in master.meta.chapters.iter().zip(&lesson.chapters) {
                for (file_meta, file) in chapter_meta.files.iter().zip(&chapter.files) {
                    if file.role != FileRole::Example {
                        continue;
                    }
                    for block in &file.body {
                        let Some(language) = block.track.and_then(Language::for_track) else {
                            continue;
                        };
                        let Some(expected) = &block.output else {
                            continue;
                        };
                        let file_name = match language {
                            Language::Java => java::file_name(&file.name),
                            Language::Rust => file.name.clone(),
                        };
                        examples.push(Example {
                            language,
                            path: lesson.path.clone(),
                            master: format!("{}/{}", island.key(), master.folder()),
                            line: block.line,
                            file_name,
                            code: block.code.clone(),
                            expected: expected.clone(),
                            deps: file_meta
                                .deps
                                .iter()
                                .filter(|dep| language.owns_dep(dep))
                                .cloned()
                                .collect(),
                            command: file_meta.command.clone(),
                            varies: None,
                        });
                    }
                }
            }
        }
    }
    examples
}

/// Runs `command` with its stdout and stderr going to the files `stdout`
/// and `stderr`, and stops it after `timeout`.
///
/// Writing to files instead of pipes means nobody has to read while the
/// program runs (a full pipe would block it), so a simple wait loop on this
/// one thread is enough: no extra thread is needed for the timeout.
pub fn run_with_timeout(
    mut command: Command,
    stdout: &Path,
    stderr: &Path,
    timeout: Duration,
) -> Result<Outcome, RunError> {
    let out_file = File::create(stdout).map_err(|err| RunError::io(stdout, &err))?;
    let err_file = File::create(stderr).map_err(|err| RunError::io(stderr, &err))?;
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(out_file)
        .stderr(err_file)
        .spawn()
        .map_err(|err| RunError::Spawn {
            program: program.clone(),
            message: err.to_string(),
        })?;
    let started = Instant::now();
    let status = loop {
        // `try_wait` returns at once: `Some(status)` if the program has
        // ended, `None` if it is still running.
        let finished = child.try_wait().map_err(|err| RunError::Spawn {
            program: program.clone(),
            message: err.to_string(),
        })?;
        if let Some(status) = finished {
            break status;
        }
        if started.elapsed() >= timeout {
            // Ignoring these results is deliberate: the program may have
            // ended between the check and the kill, which is fine.
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Outcome::TimedOut);
        }
        thread::sleep(POLL);
    };
    let read = |path: &Path| {
        fs::read(path)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|err| RunError::io(path, &err))
    };
    Ok(Outcome::Finished {
        code: status.code(),
        stdout: read(stdout)?,
        stderr: read(stderr)?,
    })
}

/// Compares the outcome of a run with the recorded output. With a `varies`
/// reason the output is not compared: the run only has to finish cleanly.
pub fn judge(
    language: Language,
    outcome: Outcome,
    recorded: &str,
    varies: Option<&str>,
) -> Verdict {
    match outcome {
        Outcome::TimedOut => Verdict::TimedOut,
        Outcome::Finished {
            code,
            stdout,
            stderr,
        } => {
            let expected = normalize(recorded);
            let actual = actual_output(language, &stdout, &stderr, recorded);
            // Book ch. 19 (patterns): a `match` guard (`if ...`) adds a
            // condition to an arm, and `Some(reason)` also binds the reason.
            // A listed example that did not finish cleanly falls through to
            // the last arm and fails, even if its output happens to match.
            match varies {
                Some(reason) if language.finished_cleanly(code, &stderr, recorded) => {
                    Verdict::Varies {
                        reason: reason.to_string(),
                    }
                }
                None if actual == expected => Verdict::Match,
                _ => Verdict::Mismatch {
                    code,
                    expected,
                    actual,
                    stderr,
                },
            }
        }
    }
}

/// Runs every example in a folder of its own under `work`, and calls
/// `on_result` after each one. Each runner gets ready once, before the first
/// example: the Java one fetches the Maven jars, the Rust one checks the
/// pinned toolchain and the crate `deps`. The Rust builds share the target
/// folder `rust_target`, which is kept; `work` is removed at the end.
// Book ch. 13 (closures): `on_result` is any closure the caller passes, so
// the command line can print progress while the run goes on and a test can
// just collect the verdicts.
pub fn run(
    examples: &[Example],
    work: &Path,
    rust_target: &Path,
    mut on_result: impl FnMut(&Example, &Verdict),
) -> Result<(), RunError> {
    if work.exists() {
        fs::remove_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    }
    fs::create_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    let of = |language: Language| -> Vec<&Example> {
        examples
            .iter()
            .filter(|example| example.language == language)
            .collect()
    };
    let java = java::JavaRunner::prepare(&of(Language::Java), work)?;
    let rust = rust::RustRunner::prepare(&of(Language::Rust), rust_target)?;
    for (index, example) in examples.iter().enumerate() {
        let dir = work.join(format!("{index:04}"));
        // Book ch. 6 (`match`): the dispatch on `Language`. Adding a variant
        // makes the compiler point at every `match` that must handle it.
        let verdict = match example.language {
            Language::Java => java.run_example(example, &dir, TIMEOUT)?,
            Language::Rust => rust.run_example(example, index, &dir, TIMEOUT)?,
        };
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
        // stderr counts only when the recorded output shows an exception.
        let java = Language::Java;
        assert_eq!(actual_output(java, "out\n", "noise\n", "out"), "out");
        assert_eq!(
            actual_output(
                java,
                "out\n",
                "Exception in thread \"main\"\n",
                "out\nException"
            ),
            "out\nException in thread \"main\""
        );
        // For Rust, when it shows a panic.
        let panic = "thread 'main' panicked at src/main.rs:2:5:\nboom\n";
        assert_eq!(
            actual_output(
                Language::Rust,
                "out\n",
                panic,
                "out\nthread 'main' panicked at"
            ),
            "out\nthread 'main' panicked at src/main.rs:2:5:\nboom"
        );
        assert_eq!(actual_output(Language::Rust, "out\n", panic, "out"), "out");
    }

    #[test]
    fn deps_go_to_their_language() {
        let maven = "org.slf4j:slf4j-api:2.0.17";
        let krate = "itoa@=1.0.19";
        assert!(Language::Java.owns_dep(maven));
        assert!(!Language::Java.owns_dep(krate));
        assert!(Language::Rust.owns_dep(krate));
        assert!(!Language::Rust.owns_dep(maven));
        assert_eq!(Language::for_track(Track::Java), Some(Language::Java));
        assert_eq!(Language::for_track(Track::Rust), Some(Language::Rust));
        assert_eq!(Language::for_track(Track::Go), None);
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
}
