//! The workshop exercises under Python (M4.5 Task 15): for each exercise,
//! `solution.py` must pass `tests.py` and `start.py` must not.
//!
//! The answer comes from the harness the browser's worker runs,
//! `crates/client/workshop/harness.py`, compiled into this program. With
//! one file on both sides, an exercise accepted here behaves the same for
//! the player: same namespace, same choice of tests, same order. The
//! interpreters differ, though: the pinned CPython here, Pyodide there.
//!
//! "The start fails" is easy to get for a wrong reason, so what says
//! nothing about the start is reported as a problem of its own: tests that
//! do not compile, a program that ends without an answer, no interpreter.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use lambdaria_shared::workshop::RunOutcome;
use serde::Deserialize;

use super::python::{PythonRunner, clean_process};
use super::{Outcome, TIMEOUT, run_with_timeout};
use crate::error::RunError;
use crate::workshop::Exercise;

/// The harness, the browser's own file.
// Book ch. 7 (paths): `include_str!` reads the file when this crate is
// compiled, relative to this source file, so a moved harness breaks the
// build instead of the check.
const HARNESS: &str = include_str!("../../../client/workshop/harness.py");

/// Runs the harness once: `driver.py <harness> <code> <tests> <answer>`.
/// The answer goes to a file, because the code may print anything.
const DRIVER: &str = r#"import json
import sys


def read(path):
    with open(path, encoding="utf-8", newline="") as file:
        return file.read()


harness, code, tests, answer = sys.argv[1:]
harness, code, tests = read(harness), read(code), read(tests)
try:
    compile(tests, "tests.py", "exec")
except (SyntaxError, ValueError) as exc:
    result = json.dumps({"tests_do_not_compile": f"{type(exc).__name__}: {exc}"})
else:
    namespace = {"__name__": "harness"}
    exec(compile(harness, "harness.py", "exec"), namespace)
    result = namespace["lambdaria_run"](code, tests)
with open(answer, "w", encoding="utf-8") as file:
    file.write(result)
"#;

/// What is wrong with an exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExerciseProblem {
    /// `solution.py` does not pass `tests.py`; with how the run ended.
    SolutionDoesNotPass(RunOutcome),
    /// `start.py` already passes: there is nothing to solve.
    StartPasses,
    /// `tests.py` is not valid Python, so no run says anything.
    TestsDoNotCompile(String),
    /// The program ended without an answer (`os._exit`, a crash).
    NoAnswer { file: &'static str, stderr: String },
}

// Book ch. 10 (traits): implementing `Display` lets `println!("{problem}")`
// print the sentence for the writer; `Debug` stays for the tests.
impl fmt::Display for ExerciseProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExerciseProblem::SolutionDoesNotPass(outcome) => {
                write!(f, "solution.py does not pass tests.py: ")?;
                match outcome {
                    RunOutcome::Pass { .. } => write!(f, "it passed"),
                    RunOutcome::Fail { test, message, .. } => {
                        write!(f, "{test} failed: {message}")
                    }
                    RunOutcome::Error { message } => write!(f, "{message}"),
                    RunOutcome::Timeout => write!(f, "no answer within {TIMEOUT:?}"),
                }
            }
            ExerciseProblem::StartPasses => {
                write!(
                    f,
                    "start.py already passes tests.py: there is nothing to solve"
                )
            }
            ExerciseProblem::TestsDoNotCompile(message) => {
                write!(f, "tests.py does not compile: {message}")
            }
            ExerciseProblem::NoAnswer { file, stderr } => {
                write!(f, "{file} ended the program without an answer")?;
                match stderr.trim() {
                    "" => Ok(()),
                    stderr => write!(f, ": {stderr}"),
                }
            }
        }
    }
}

/// What the driver writes: its own answer, or the harness's.
// Book ch. 6 (enums): with `untagged`, serde tries the variants in order
// and keeps the first one whose fields are there.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum Answer {
    TestsDoNotCompile { tests_do_not_compile: String },
    Outcome(RunOutcome),
}

/// How one run ended.
#[derive(Debug)]
enum Run {
    Ended(RunOutcome),
    TestsDoNotCompile(String),
    NoAnswer { stderr: String },
}

/// Runs exercises on the pinned CPython.
#[derive(Debug)]
pub struct WorkshopRunner {
    /// The Python environment, with the standard library only, as in the
    /// browser.
    env: PathBuf,
    /// This run's folder.
    work: PathBuf,
    /// Numbers the runs, so each gets a folder of its own.
    // Book ch. 16 (shared state): an atomic can change through `&self`.
    next: AtomicUsize,
}

impl WorkshopRunner {
    /// Checks `uv` and gets the environment, from `cache` or built now.
    /// A missing `uv` is an error here, before any exercise is judged.
    pub fn prepare(uv: PathBuf, cache: PathBuf, work: &Path) -> Result<WorkshopRunner, RunError> {
        let env = PythonRunner::new(uv, cache).bare_environment(work)?;
        Ok(WorkshopRunner {
            env,
            work: std::path::absolute(work).map_err(|err| RunError::io(work, &err))?,
            next: AtomicUsize::new(0),
        })
    }

    /// Every problem of `exercise`; none when it is a good one.
    pub fn check(&self, exercise: &Exercise) -> Result<Vec<ExerciseProblem>, RunError> {
        let mut problems = Vec::new();
        match self.run(&exercise.solution, &exercise.tests)? {
            Run::Ended(RunOutcome::Pass { .. }) => {}
            Run::Ended(outcome) => problems.push(ExerciseProblem::SolutionDoesNotPass(outcome)),
            // The start would end the same way and prove nothing.
            Run::TestsDoNotCompile(message) => {
                return Ok(vec![ExerciseProblem::TestsDoNotCompile(message)]);
            }
            Run::NoAnswer { stderr } => problems.push(ExerciseProblem::NoAnswer {
                file: "solution.py",
                stderr,
            }),
        }
        match self.run(&exercise.start, &exercise.tests)? {
            Run::Ended(RunOutcome::Pass { .. }) => problems.push(ExerciseProblem::StartPasses),
            // A failed test, an exception or an endless loop: not solved.
            Run::Ended(_) => {}
            Run::TestsDoNotCompile(message) => {
                problems.push(ExerciseProblem::TestsDoNotCompile(message));
            }
            Run::NoAnswer { stderr } => problems.push(ExerciseProblem::NoAnswer {
                file: "start.py",
                stderr,
            }),
        }
        Ok(problems)
    }

    /// Runs `tests` on `code` once, for a caller that only wants the
    /// harness's outcome.
    pub fn run_tests(&self, code: &str, tests: &str) -> Result<RunOutcome, RunError> {
        Ok(match self.run(code, tests)? {
            Run::Ended(outcome) => outcome,
            Run::TestsDoNotCompile(message) => RunOutcome::Error { message },
            Run::NoAnswer { stderr } => RunOutcome::Error { message: stderr },
        })
    }

    fn run(&self, code: &str, tests: &str) -> Result<Run, RunError> {
        let number = self.next.fetch_add(1, Ordering::Relaxed);
        let folder = self.work.join(format!("workshop-{number}"));
        // The program starts in an empty folder of its own, away from the
        // files it is made of.
        let inside = folder.join("run");
        fs::create_dir_all(&inside).map_err(|err| RunError::io(&inside, &err))?;
        let answer = folder.join("answer.json");
        // `-I` keeps the script's folder and the user's settings out of the
        // import path; `-B` writes no bytecode.
        let mut process = clean_process(&self.env, "python3", &inside);
        process.args(["-I", "-B"]);
        for (name, text) in [
            ("driver.py", DRIVER),
            ("harness.py", HARNESS),
            ("main.py", code),
            ("tests.py", tests),
        ] {
            let path = folder.join(name);
            fs::write(&path, text).map_err(|err| RunError::io(&path, &err))?;
            process.arg(path);
        }
        process.arg(&answer);
        let outcome = run_with_timeout(
            process,
            &folder.join("stdout.txt"),
            &folder.join("stderr.txt"),
            TIMEOUT,
        )?;
        let stderr = match outcome {
            Outcome::TimedOut => return Ok(Run::Ended(RunOutcome::Timeout)),
            Outcome::TooMuchOutput => {
                return Ok(Run::Ended(RunOutcome::Error {
                    message: "the program wrote too much output and was stopped".to_string(),
                }));
            }
            Outcome::Finished { stderr, .. } => stderr,
        };
        // Book ch. 9 (error handling): a missing or cut answer is not an
        // error of this program; it is something the exercise did.
        let answer = fs::read_to_string(&answer)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok());
        Ok(match answer {
            Some(Answer::Outcome(outcome)) => Run::Ended(outcome),
            Some(Answer::TestsDoNotCompile {
                tests_do_not_compile,
            }) => Run::TestsDoNotCompile(tests_do_not_compile),
            None => Run::NoAnswer { stderr },
        })
    }
}
