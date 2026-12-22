//! The Python runner (ADR 034, "Python"): every Python example runs on the
//! pinned CPython, in an environment that holds only the pins it declares.
//!
//! - **The tools.** uv, at the exact release of `required-version` in
//!   `crates/content/data/python-examples/pyproject.toml`, installs the
//!   CPython release of `.python-version` and builds the environments. The
//!   runner never calls a `python3` from `PATH`: every program runs from an
//!   environment uv created.
//! - **The pins.** Each pin name is one dependency group of
//!   `pyproject.toml`; the committed `uv.lock` holds every package of every
//!   group with its SHA-256. For each distinct set of pins in a run,
//!   `prepare` exports that set's packages with their hashes and installs
//!   them with `--require-hashes` into one fresh environment, so an
//!   undeclared `import` fails as it would for the reader.
//! - **The cache.** Environments are kept in `cache_dir`, keyed on the pin
//!   set, the lock, the CPython release and the uv release, and only read
//!   once they are complete.
//! - **The command** (`files.command`) decides the mode: run, test
//!   (pytest), type-check (mypy), lint (Ruff), bytecode (`dis`) or profile
//!   (`cProfile`); see `PythonCommand::parse` for the six shapes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;

use super::RunnerKind;
use regex::{Captures, Regex};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::RunError;

use super::rust::member_name;
use super::{
    Example, Outcome, Reading, Runner, Verdict, database_name, database_url, judge, normalize,
    psql, run_with_timeout,
};

/// The pin table: the uv release, the CPython series and one dependency
/// group per pin name.
pub const PYPROJECT: &str = include_str!("../../data/python-examples/pyproject.toml");

/// The exact CPython release.
pub const PYTHON_VERSION: &str = include_str!("../../data/python-examples/.python-version");

/// The committed lock: every package of every group, with its hashes.
pub const LOCK: &str = include_str!("../../data/python-examples/uv.lock");

/// How long creating all the environments of a run may take. Only the
/// program's run counts against an example's timeout.
pub const ENVIRONMENTS_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The environment variable that names the environment cache; see
/// `cache_dir`.
pub const CACHE_VAR: &str = "LAMBDARIA_PYTHON_EXAMPLES_CACHE";

/// Changes whenever how an environment is built changes, so old entries
/// are never used with new rules.
const CACHE_FORMAT: &str = "lambdaria-python-env-1";

/// Numbers the folders this process builds environments in, so two runners
/// of one process (the tests run in parallel) never share one.
// Book ch. 16 (shared state): an atomic counter can be shared by threads
// without a `Mutex`; `fetch_add` reads and increments it in one step.
static NEXT_BUILD: AtomicUsize = AtomicUsize::new(0);

/// The file that marks a complete environment in the cache.
const READY: &str = "ready";

/// The pin whose examples get a fresh database.
pub const SQLALCHEMY_PIN: &str = "sqlalchemy";

/// The scheme of the database URL a SQLAlchemy example gets: PostgreSQL
/// through the pure-Python `pg8000` driver of the pin.
const SQLALCHEMY_SCHEME: &str = "postgresql+pg8000";

/// The width every tool sees, so pytest's `====` lines do not depend on
/// the terminal the run was started from.
const COLUMNS: &str = "80";

/// The environment cache: `$LAMBDARIA_PYTHON_EXAMPLES_CACHE` when set (the
/// `content` workflow sets it to the folder it caches), otherwise
/// `python-examples` in the user's cache folder (`super::cache`). It is kept after a run, so the next
/// run builds only the environments it lacks.
pub fn cache_dir() -> PathBuf {
    super::cache::cache_dir(CACHE_VAR, "python-examples")
}

/// The parts of `pyproject.toml` the runner reads.
#[derive(Deserialize)]
struct Pyproject {
    project: Project,
    tool: Tool,
    #[serde(rename = "dependency-groups")]
    groups: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Project {
    #[serde(rename = "requires-python")]
    requires_python: String,
}

#[derive(Deserialize)]
struct Tool {
    uv: UvTool,
}

#[derive(Deserialize)]
struct UvTool {
    #[serde(rename = "required-version")]
    required_version: String,
}

/// The pin table: each pin name with its requirements (`fastapi==0.168.0`).
pub type PinTable = BTreeMap<String, Vec<String>>;

/// What `pyproject.toml` and `.python-version` pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    /// The exact uv release, `0.13.7`.
    pub uv: String,
    /// The exact CPython release, `3.15.2`.
    pub python: String,
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(PYPROJECT, PYTHON_VERSION)
}

/// Reads a pin table and a `.python-version`. The uv release and every
/// requirement must be exact (`==`), and the CPython release must be in the
/// series of `requires-python`.
pub fn parse_pins(pyproject: &str, python_version: &str) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::PythonPinFile(message);
    let file: Pyproject = toml::from_str(pyproject).map_err(|err| bad(err.to_string()))?;
    let exact =
        Regex::new(r"^[A-Za-z0-9][A-Za-z0-9._-]*(\[[A-Za-z0-9,._-]+\])?==[0-9][0-9A-Za-z.+!-]*$")
            .expect("a valid pattern");
    let uv = file
        .tool
        .uv
        .required_version
        .strip_prefix("==")
        .filter(|version| !version.contains(['*', ',', ' ']))
        .ok_or_else(|| {
            bad(format!(
                "`required-version` must be one exact release (`==x.y.z`), not `{}`",
                file.tool.uv.required_version
            ))
        })?
        .to_string();
    let python = python_version.trim().to_string();
    let series = file
        .project
        .requires_python
        .strip_prefix("==")
        .and_then(|series| series.strip_suffix('*'))
        .ok_or_else(|| {
            bad(format!(
                "`requires-python` must be one series (`==3.x.*`), not `{}`",
                file.project.requires_python
            ))
        })?;
    if !python.starts_with(series) || python.len() == series.len() {
        return Err(bad(format!(
            ".python-version `{python}` is not an exact release of `{}`",
            file.project.requires_python
        )));
    }
    for (name, requirements) in &file.groups {
        if requirements.is_empty() {
            return Err(bad(format!("pin `{name}` has no package")));
        }
        if let Some(loose) = requirements.iter().find(|req| !exact.is_match(req)) {
            return Err(bad(format!(
                "pin `{name}`: `{loose}` is not an exact version (`name==x.y.z`)"
            )));
        }
    }
    Ok(Pins {
        uv,
        python,
        table: file.groups,
    })
}

/// Checks that every name of `deps` is a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownPythonPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The pins of `deps`, each once.
// Book ch. 8 (collections): a `BTreeSet` keeps its items sorted and each
// once, so `["pytest", "fastapi", "pytest"]` and `["fastapi", "pytest"]`
// are the same set and share one environment.
pub fn pin_set(deps: &[String]) -> BTreeSet<String> {
    deps.iter().cloned().collect()
}

/// `uv export`'s arguments for one pin set: every package of those groups
/// (and only those), with their hashes, as a `requirements.txt`.
// Book ch. 8 (vectors): the fixed words first, then one `--group` pair
// pushed per pin.
pub fn export_args(pins: &BTreeSet<String>, output: &Path) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "export",
        "--locked",
        "--no-default-groups",
        "--no-emit-project",
        "--format",
        "requirements.txt",
        "--quiet",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    for pin in pins {
        args.push("--group".into());
        args.push(pin.into());
    }
    args.push("--output-file".into());
    args.push(output.into());
    args
}

/// The cache key of the environment of one pin set: everything that
/// decides what is installed in it.
// Book ch. 13 (closures): `add` borrows the hasher mutably; each part goes
// in with its length first, so "ab" + "c" and "a" + "bc" give different
// keys.
pub fn environment_key(pins: &BTreeSet<String>, lock: &str, python: &str, uv: &str) -> String {
    let mut hasher = Sha256::new();
    let mut add = |part: &str| {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    };
    add(CACHE_FORMAT);
    add(uv);
    add(python.trim());
    add(lock);
    for pin in pins {
        add(pin);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Checks a Python example's file name: `<module>.py`, the module a valid
/// ASCII identifier (`preco.py`, `test_price.py`), so it can be imported and
/// prints the same in every traceback.
pub fn check_file_name(file_name: &str) -> Result<(), RunError> {
    let valid = file_name.strip_suffix(".py").is_some_and(|module| {
        module.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
            && module
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_')
    });
    if valid {
        Ok(())
    } else {
        Err(RunError::BadPythonFileName(file_name.to_string()))
    }
}

/// The command of an example without `files.command`: the run shape.
pub fn default_command(file_name: &str) -> String {
    format!("python3 {file_name}")
}

/// What a Python example's command does, and so what is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `python3 <file>`: stdout, plus stderr when a traceback is recorded.
    Run,
    /// `python3 -m pytest`: pytest's stdout.
    Test,
    /// `python3 -m mypy --strict`: mypy's stdout.
    TypeCheck,
    /// `ruff check` or `ruff format --diff`: Ruff's stdout and stderr.
    Lint,
    /// `python3 -m dis`: the bytecode listing.
    Bytecode,
    /// `python3 -m cProfile -s ncalls`: the profile, timings normalized.
    Profile,
}

impl Mode {
    /// The pin the mode's tool comes from, if it is not the interpreter.
    pub fn needs_pin(self) -> Option<&'static str> {
        match self {
            Mode::Test => Some("pytest"),
            Mode::TypeCheck => Some("mypy"),
            Mode::Lint => Some("ruff"),
            Mode::Run | Mode::Bytecode | Mode::Profile => None,
        }
    }
}

/// A Python example's command, read by `parse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonCommand {
    pub mode: Mode,
    /// The program, `python3` or `ruff`, taken from the example's
    /// environment.
    pub program: String,
    /// Its arguments, as written.
    pub args: Vec<String>,
    /// The `.py` file the command names.
    pub file: String,
}

impl PythonCommand {
    /// Reads `command`, which must have one of these shapes (`<file>` the
    /// heading's file):
    ///
    /// - `python3 <file>`, optionally with `-W error` and/or `-X dev` before
    ///   `<file>`: run;
    /// - `python3 -m pytest -q <file>` or `python3 -m pytest -v <file>`: test;
    /// - `python3 -m mypy --strict <file>`: type-check;
    /// - `ruff check <file>` or `ruff format --diff <file>`: lint;
    /// - `python3 -m dis <file>`: bytecode;
    /// - `python3 -m cProfile -s ncalls <file>`: profile.
    ///
    /// Anything else is an error: the run would not be the one the player
    /// sees.
    pub fn parse(command: &str) -> Result<PythonCommand, RunError> {
        let bad = |reason: &str| RunError::BadPythonCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let words: Vec<&str> = command.split_whitespace().collect();
        let Some((file, before)) = words.split_last() else {
            return Err(bad("it is empty"));
        };
        if !file.ends_with(".py") || file.starts_with('-') {
            return Err(bad("it does not end with the example's `.py` file"));
        }
        // Book ch. 6 (`match`) and ch. 19 (slice patterns): one arm per
        // shape. A pattern such as `["python3", "-m", "pytest", flag]`
        // matches exactly four words and binds the last; `"-q" | "-v"`
        // accepts either word in that place. The run arm's guard checks
        // what a pattern cannot: its flags come in accepted pairs.
        let mode = match before {
            ["python3", "-m", "pytest", "-q" | "-v"] => Mode::Test,
            ["python3", "-m", "mypy", "--strict"] => Mode::TypeCheck,
            ["ruff", "check"] | ["ruff", "format", "--diff"] => Mode::Lint,
            ["python3", "-m", "dis"] => Mode::Bytecode,
            ["python3", "-m", "cProfile", "-s", "ncalls"] => Mode::Profile,
            ["python3", flags @ ..] if run_flags_are_accepted(flags) => Mode::Run,
            _ => return Err(bad("it is not one of the six Python command shapes")),
        };
        Ok(PythonCommand {
            mode,
            program: before[0].to_string(),
            args: words[1..].iter().map(|word| word.to_string()).collect(),
            file: file.to_string(),
        })
    }

    /// Checks that the command's file is the heading's `file_name`.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        if self.file == file_name {
            Ok(())
        } else {
            Err(RunError::BadPythonCommand {
                command: command.to_string(),
                reason: format!("`{}` is not the heading's file `{file_name}`", self.file),
            })
        }
    }
}

/// Whether `flags` are pairs the run shape accepts: `-W error` (warnings
/// become errors) and `-X dev` (the development mode), each at most once.
fn run_flags_are_accepted(flags: &[&str]) -> bool {
    let pairs = flags.chunks(2);
    let unique: BTreeSet<&[&str]> = pairs.clone().collect();
    unique.len() == pairs.len()
        && flags
            .chunks(2)
            .all(|pair| matches!(pair, ["-W", "error"] | ["-X", "dev"]))
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: PythonCommand,
    /// The command as checked (`files.command`, or the default).
    pub shown: String,
    /// The example's pins.
    pub pins: BTreeSet<String>,
    /// Whether it gets a fresh database (the `sqlalchemy` pin).
    pub database: bool,
}

/// Checks one example (file name, command, pins, database) and says how to
/// run it. `has_database` is whether `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem as the
// function's error, so the caller learns which example is wrong and why
// before any environment is built.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    check_file_name(&example.file_name)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| default_command(&example.file_name));
    let command = PythonCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    let pins = pin_set(&example.deps);
    if let Some(pin) = command.mode.needs_pin()
        && !pins.contains(pin)
    {
        return Err(RunError::BadPythonCommand {
            command: shown,
            reason: format!("this shape needs the `{pin}` pin in `deps`"),
        });
    }
    let database = pins.contains(SQLALCHEMY_PIN);
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: format!("the `{SQLALCHEMY_PIN}` pin"),
        });
    }
    Ok(Plan {
        command,
        shown,
        pins,
        database,
    })
}

/// `admin` (a `postgres://` URL) as the SQLAlchemy URL of database `name` on
/// the same server, through pg8000:
/// `postgresql+pg8000://user:password@host:port/name`. The admin URL's
/// query (such as `sslmode`, which pg8000 does not take) is dropped.
pub fn sqlalchemy_url(admin: &str, name: &str) -> Option<String> {
    let (scheme, _) = admin.split_once("://")?;
    if scheme != "postgres" && scheme != "postgresql" {
        return None;
    }
    let url = database_url(admin, name)?;
    let (_, rest) = url.split_once("://")?;
    let rest = rest.split('?').next().unwrap_or(rest);
    Some(format!("{SQLALCHEMY_SCHEME}://{rest}"))
}

/// Whether an inherited environment variable is removed before an example
/// runs: every `PYTHON*` variable (`PYTHONPATH`, `PYTHONHASHSEED`,
/// `PYTHONWARNINGS`, ...), the tools' own settings, and anything that forces
/// colors or names another environment or database. `CI` and
/// `BUILD_NUMBER` go too: pytest stops shortening its summary lines when it
/// sees them, so a CI run would print more than a reader's terminal.
pub fn is_removed(name: &str) -> bool {
    const PREFIXES: [&str; 4] = ["PYTHON", "PYTEST_", "MYPY", "RUFF_"];
    const NAMES: [&str; 11] = [
        "CI",
        "BUILD_NUMBER",
        "VIRTUAL_ENV",
        "CONDA_PREFIX",
        "FORCE_COLOR",
        "PY_COLORS",
        "CLICOLOR_FORCE",
        "COLUMNS",
        "LINES",
        "DATABASE_URL",
        "XDG_CONFIG_HOME",
    ];
    PREFIXES.iter().any(|prefix| name.starts_with(prefix)) || NAMES.contains(&name)
}

/// The names one example's output is rewritten with.
#[derive(Debug, Clone)]
pub struct Names<'a> {
    /// The folder the example ran in, `.../0007/ex-0007`.
    pub dir: &'a Path,
    /// The heading file name, `preco.py`.
    pub file_name: &'a str,
}

/// Rewrites what is particular to this run: the example's absolute path
/// becomes the heading file name (`File "preco.py", line 4`), any other
/// path into its folder becomes relative to it, and paths into an
/// environment's `site-packages` or the interpreter's standard library get
/// fixed prefixes (`library_paths`).
pub fn normalize_paths(text: &str, names: &Names) -> String {
    // macOS reaches the temporary folder through a symbolic link
    // (`/var` → `/private/var`), and Python prints the real path. The real
    // path goes first: the other is a part of it.
    let mut roots = Vec::new();
    if let Ok(real) = names.dir.canonicalize() {
        roots.push(real.display().to_string());
    }
    roots.push(names.dir.display().to_string());
    let mut text = text.to_string();
    for root in &roots {
        text = text.replace(&format!("{root}/{}", names.file_name), names.file_name);
        text = text.replace(&format!("{root}/"), "");
    }
    library_paths(&text)
}

/// Replaces the environment's folder `env` by `/env`. The cache is under the
/// home folder, whose name may have a space, and `library_paths` reads paths
/// without spaces only.
fn hide_environment(text: &str, env: &Path) -> String {
    let mut text = text.to_string();
    // As in `normalize_paths`: the real path first, then the one given.
    if let Ok(real) = env.canonicalize() {
        text = text.replace(&format!("{}/", real.display()), "/env/");
    }
    text.replace(&format!("{}/", env.display()), "/env/")
}

/// Paths into a `site-packages` folder → `.../site-packages/`, and into the
/// standard library → `.../lib/python3.15/`, so a frame inside FastAPI or
/// `asyncio` reads the same on every machine.
// Book ch. 8 (strings): `replace_all` returns a `Cow<str>`, borrowed when
// nothing matched; `into_owned` makes it a `String` either way.
pub fn library_paths(text: &str) -> String {
    let site = Regex::new(r#"(?:/[^/\s"'<>()]+)+/site-packages/"#).expect("a valid pattern");
    let stdlib = Regex::new(r#"(?:/[^/\s"'<>()]+)+/lib/python(3\.\d+)/"#).expect("a valid pattern");
    let text = site.replace_all(text, ".../site-packages/");
    stdlib.replace_all(&text, ".../lib/python$1/").into_owned()
}

/// `at 0x7f3a...` → `at 0x0`: the address in `<code object f at 0x...>`
/// and in a few library messages.
pub fn normalize_addresses(text: &str) -> String {
    let address = Regex::new(r"\bat 0x[0-9a-fA-F]+").expect("a valid pattern");
    address.replace_all(text, "at 0x0").into_owned()
}

/// pytest's run-to-run values: the duration (`in 0.12s` → `in 0.00s`, and
/// the `====` around the summary line, whose width follows it, down to
/// one), the header's platform and interpreter path, and the `rootdir`
/// (→ `work`). The `cachedir` line is dropped.
// Book ch. 13 (iterators): `lines`, `filter` and `map` are lazy; nothing
// runs until `collect` builds the `String`.
pub fn normalize_pytest(text: &str) -> String {
    let duration = Regex::new(r"(?m) in \d+(?:\.\d+)?s(?: \(\d+:\d{2}:\d{2}\))?((?: =+)?)$")
        .expect("a valid pattern");
    let summary = Regex::new(r"(?m)^=+ (.* in 0\.00s) =+$").expect("a valid pattern");
    let platform = Regex::new(r"(?m)^platform \S+ -- (.+?)(?: -- \S+)?$").expect("a valid pattern");
    let rootdir = Regex::new(r"(?m)^rootdir: .*$").expect("a valid pattern");
    let text = duration.replace_all(text, " in 0.00s$1");
    let text = summary.replace_all(&text, "= $1 =");
    let text = platform.replace_all(&text, "platform linux -- $1");
    let text = rootdir.replace_all(&text, "rootdir: work");
    text.lines()
        .filter(|line| !line.starts_with("cachedir: "))
        .map(|line| format!("{line}\n"))
        .collect()
}

/// cProfile's timings → `0.000`: the header's `in N seconds` and the four
/// time columns. The call counts and the order stay.
pub fn normalize_profile(text: &str) -> String {
    let header = Regex::new(
        r"(?m)^(\s*\d+ function calls(?: \(\d+ primitive calls\))? in )\d+\.\d+( seconds)$",
    )
    .expect("a valid pattern");
    let row = Regex::new(r"(?m)^\s*(\d+(?:/\d+)?)(?:\s+\d+\.\d+){4} ").expect("a valid pattern");
    let text = header.replace_all(text, "${1}0.000$2");
    // The columns as `pstats` lays them out: the call count right-aligned in
    // 9, then each time in 8.
    row.replace_all(&text, |caps: &Captures| {
        format!("{:>9}    0.000    0.000    0.000    0.000 ", &caps[1])
    })
    .into_owned()
}

/// Whether the recorded output of a run shows a traceback or a syntax
/// error, in which case stderr is part of the output and the exit code
/// must be 1.
pub fn shows_traceback(recorded: &str) -> bool {
    recorded.contains("Traceback (most recent call last):")
        || recorded.lines().any(|line| {
            ["SyntaxError: ", "IndentationError: ", "TabError: "]
                .iter()
                .any(|error| line.starts_with(error))
        })
}

/// Whether the recorded output of a test example shows failed tests, in
/// which case pytest's exit code must be 1.
pub fn shows_failed_tests(recorded: &str) -> bool {
    let failed = Regex::new(r"\b[1-9]\d* failed\b").expect("a valid pattern");
    failed.is_match(recorded)
}

/// Whether the recorded output of a type-check example ends in mypy's
/// success line, in which case its exit code must be 0 (else 1).
pub fn shows_type_check_success(recorded: &str) -> bool {
    recorded
        .lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .is_some_and(|line| line.starts_with("Success: no issues found"))
}

/// Whether the recorded output of a lint example shows findings or a
/// diff, in which case Ruff's exit code must be 1 (else 0).
pub fn shows_lint_findings(recorded: &str) -> bool {
    let found =
        Regex::new(r"(?m)^Found \d+ errors?\b|^@@ |would be reformatted").expect("a valid pattern");
    found.is_match(recorded)
}

/// The recorded output as it is compared: the same run-to-run values
/// normalized as in the actual output (`read`), so a lesson may show the
/// duration, platform or library paths of the run it was recorded with.
pub fn recorded_for(mode: Mode, recorded: &str) -> String {
    let recorded = library_paths(recorded);
    match mode {
        Mode::Run if shows_traceback(&recorded) => {
            // Only the stderr part: from the traceback (or the syntax
            // error's first `File` line) on.
            let start = recorded
                .find("Traceback (most recent call last):")
                .or_else(|| recorded.find("  File \""))
                .unwrap_or(0);
            let (stdout, stderr) = recorded.split_at(start);
            format!("{stdout}{}", normalize_addresses(stderr))
        }
        Mode::Bytecode => normalize_addresses(&recorded),
        Mode::Test => normalize_pytest(&recorded),
        Mode::Profile => normalize_profile(&recorded),
        Mode::Run | Mode::TypeCheck | Mode::Lint => recorded,
    }
}

/// `normalize`, plus the blank lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the Python rules read from a finished run, by mode (ADR 034).
/// `stdout` and `stderr` already have their paths normalized
/// (`normalize_paths`).
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // The exit code each mode must end with, and the text it compares.
    let (expected_code, actual) = match mode {
        Mode::Run if shows_traceback(recorded) => {
            (1, format!("{stdout}{}", normalize_addresses(stderr)))
        }
        Mode::Run => (0, stdout.to_string()),
        Mode::Test => (
            i32::from(shows_failed_tests(recorded)),
            normalize_pytest(stdout),
        ),
        Mode::TypeCheck => (
            i32::from(!shows_type_check_success(recorded)),
            stdout.to_string(),
        ),
        Mode::Lint => (
            i32::from(shows_lint_findings(recorded)),
            format!("{stdout}{stderr}"),
        ),
        Mode::Bytecode => (0, normalize_addresses(stdout)),
        Mode::Profile => (0, normalize_profile(stdout)),
    };
    let ends = code == Some(expected_code);
    Reading {
        actual: compared(&actual),
        ends_as_recorded: ends,
        clean: ends,
    }
}

/// The release `uv --version` prints (`uv 0.13.7 (Homebrew ...)` →
/// `0.13.7`).
pub fn uv_release(version_output: &str) -> Option<&str> {
    let mut words = version_output.split_whitespace();
    match (words.next(), words.next()) {
        (Some("uv"), Some(release)) => Some(release),
        _ => None,
    }
}

/// Runs `uv --version` with the program `uv` and checks it is `expected`.
pub fn check_uv(uv: &Path, expected: &str) -> Result<(), RunError> {
    let missing = |message: String| RunError::Toolchain {
        track: Track::Python,
        message,
    };
    let output = Command::new(uv)
        .arg("--version")
        .stdin(Stdio::null())
        .output()
        .map_err(|err| {
            missing(format!(
                "cannot start `{}` ({err}); install uv {expected} (https://docs.astral.sh/uv/)",
                uv.display()
            ))
        })?;
    let version = String::from_utf8_lossy(&output.stdout).into_owned();
    match uv_release(&version) {
        Some(release) if output.status.success() && release == expected => Ok(()),
        _ => Err(missing(format!(
            "the Python examples need uv {expected}; `{}` is {}",
            uv.display(),
            version.trim()
        ))),
    }
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// The environment of its pin set.
    env: PathBuf,
}

/// The Python runner: the `uv` program, the environment cache, and after
/// `prepare` each example's plan and environment.
pub struct PythonRunner {
    uv: PathBuf,
    cache: PathBuf,
    root: PathBuf,
    /// `DATABASE_URL`, for the examples with the `sqlalchemy` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
}

impl PythonRunner {
    /// A runner with the program `uv` and the environment cache `cache`.
    pub fn new(uv: PathBuf, cache: PathBuf) -> PythonRunner {
        PythonRunner {
            uv,
            cache,
            root: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
        }
    }

    /// Runs one `uv` step in `dir`, within what is left of the limit.
    fn uv(&self, args: &[OsString], dir: &Path, deadline: Instant) -> Result<(), RunError> {
        let mut command = Command::new(&self.uv);
        command.args(args).current_dir(dir);
        let left = deadline.saturating_duration_since(Instant::now());
        let outcome = run_with_timeout(
            command,
            &self.root.join("uv.out"),
            &self.root.join("uv.err"),
            left,
        )?;
        match outcome {
            Outcome::TimedOut => Err(RunError::EnvironmentsTimedOut),
            Outcome::Finished { code: Some(0), .. } => Ok(()),
            Outcome::Finished { stdout, stderr, .. } => {
                Err(RunError::Uv(format!("{stdout}{stderr}").trim().to_string()))
            }
        }
    }

    /// The environment of `pins`, from the cache or built now: `uv venv`
    /// on the pinned CPython, then, if there are pins, `uv export` of their
    /// packages with hashes and `uv pip install --require-hashes`. It is
    /// built in a folder of this process and renamed when complete, so two
    /// runs at once never use half an environment.
    fn environment(
        &self,
        pins: &BTreeSet<String>,
        python: &str,
        uv_release: &str,
        project: &Path,
        deadline: Instant,
    ) -> Result<PathBuf, RunError> {
        let key = environment_key(pins, LOCK, python, uv_release);
        let entry = self.cache.join(&key);
        if entry.join(READY).is_file() {
            return Ok(entry.join("env"));
        }
        let partial = self.cache.join(format!(
            "{key}.partial-{}-{}",
            std::process::id(),
            NEXT_BUILD.fetch_add(1, Ordering::Relaxed)
        ));
        if partial.exists() {
            fs::remove_dir_all(&partial).map_err(|err| RunError::io(&partial, &err))?;
        }
        fs::create_dir_all(&partial).map_err(|err| RunError::io(&partial, &err))?;
        let env = partial.join("env");
        // Book ch. 8 (vectors and strings): each argument is an `OsString`,
        // because paths need not be valid UTF-8; `into` converts both the
        // fixed `&str` words and the `PathBuf`s.
        let venv: Vec<OsString> = vec![
            "venv".into(),
            "--quiet".into(),
            "--no-project".into(),
            "--no-config".into(),
            "--relocatable".into(),
            "--managed-python".into(),
            "--python".into(),
            python.into(),
            env.clone().into(),
        ];
        self.uv(&venv, &partial, deadline)?;
        if !pins.is_empty() {
            let requirements = partial.join("requirements.txt");
            self.uv(&export_args(pins, &requirements), project, deadline)?;
            let install: Vec<OsString> = vec![
                "pip".into(),
                "install".into(),
                "--quiet".into(),
                "--no-config".into(),
                "--require-hashes".into(),
                "--no-deps".into(),
                "--python".into(),
                env.join("bin").join("python3").into(),
                "--requirement".into(),
                requirements.into(),
            ];
            self.uv(&install, &partial, deadline)?;
        }
        let ready = partial.join(READY);
        fs::write(&ready, format!("{key}\n")).map_err(|err| RunError::io(&ready, &err))?;
        if fs::rename(&partial, &entry).is_err() {
            // Another run finished the same environment first: use its
            // copy and drop this one.
            fs::remove_dir_all(&partial).map_err(|err| RunError::io(&partial, &err))?;
            if !entry.join(READY).is_file() {
                return Err(RunError::io(
                    &entry,
                    &std::io::Error::other("cannot store the environment"),
                ));
            }
        }
        Ok(entry.join("env"))
    }

    /// The process that runs one example in `dir`, from its environment,
    /// with a cleaned environment: `inherited` are the names of the
    /// variables this process has.
    fn process(&self, prepared: &Prepared, dir: &Path, inherited: &[String]) -> Command {
        let command = &prepared.plan.command;
        let mut process = clean_process(&prepared.env, &command.program, dir, inherited);
        process
            .args(&command.args)
            .env("MYPY_CACHE_DIR", dir.join(".mypy_cache"));
        if command.mode == Mode::Test {
            process.env("PYTEST_ADDOPTS", "-p no:cacheprovider");
        }
        process
    }

    /// The environment with no pins, only the standard library: what the
    /// workshop exercises run on. Checks uv first.
    pub(super) fn bare_environment(&mut self, work: &Path) -> Result<PathBuf, RunError> {
        let pins = pins()?;
        check_uv(&self.uv, &pins.uv)?;
        self.open(work)?;
        let deadline = Instant::now() + ENVIRONMENTS_LIMIT;
        self.environment(
            &BTreeSet::new(),
            &pins.python,
            &pins.uv,
            &self.root,
            deadline,
        )
    }

    /// Takes `work` as this run's folder and makes sure it and the cache
    /// exist, both as absolute paths: the programs run in other folders.
    /// `uv` writes its `uv.out` in the run's folder, so it must be there
    /// even when nothing else has made it (the workshop check).
    fn open(&mut self, work: &Path) -> Result<(), RunError> {
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        self.cache =
            std::path::absolute(&self.cache).map_err(|err| RunError::io(&self.cache, &err))?;
        for dir in [&self.root, &self.cache] {
            fs::create_dir_all(dir).map_err(|err| RunError::io(dir, &err))?;
        }
        Ok(())
    }
}

/// `program` of the environment `env`, to run in `dir` with a cleaned
/// environment: `inherited` are the names of the variables this process has.
pub(super) fn clean_process(
    env: &Path,
    program: &str,
    dir: &Path,
    inherited: &[String],
) -> Command {
    let bin = env.join("bin");
    let mut process = Command::new(bin.join(program));
    process.current_dir(dir);
    for name in inherited.iter().filter(|name| is_removed(name)) {
        process.env_remove(name);
    }
    // Book ch. 8 (vectors): the environment's `bin/` first, then the
    // inherited `PATH`, so `python3` in a program's own subprocess is
    // the pinned one too.
    let mut path = vec![bin];
    if let Some(inherited) = env::var_os("PATH") {
        path.extend(env::split_paths(&inherited));
    }
    if let Ok(path) = env::join_paths(path) {
        process.env("PATH", path);
    }
    process
        .env("VIRTUAL_ENV", env)
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("PYTHON_COLORS", "0")
        .env("NO_COLOR", "1")
        .env("COLUMNS", COLUMNS)
        // The tools read user settings from the home folder (Ruff's
        // and mypy's user config); the example's own folder has none.
        .env("HOME", dir)
        .env("XDG_CONFIG_HOME", dir.join(".config"));
    process
}

/// The names of the variables this process has, for [`clean_process`].
pub(super) fn inherited_names() -> Vec<String> {
    env::vars_os()
        .map(|(name, _)| name.to_string_lossy().into_owned())
        .collect()
}

impl Runner for PythonRunner {
    // Book ch. 18 (trait objects): this is the same `Runner` trait as the
    // Java, Rust and Kotlin runners, so `runners()` holds a
    // `Box<dyn Runner>` of this type next to theirs and the shared loop
    // calls it without knowing it is Python.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Python)
    }

    /// Runs `uv --version`: the release of `required-version`.
    fn check_toolchain(&self) -> Result<(), RunError> {
        check_uv(&self.uv, &pins()?.uv)
    }

    /// Checks every example (file name, command, pins, database), then gets
    /// the environment of each distinct pin set, from the cache or built
    /// now, within `ENVIRONMENTS_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, so an unknown pin or a missing `DATABASE_URL` stops
        // the run before any environment is built.
        let plans: Vec<(usize, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some()).map(|plan| (*index, plan))
            })
            .collect::<Result<_, _>>()?;
        self.open(work)?;
        let project = self.root.join("project");
        fs::create_dir_all(&project).map_err(|err| RunError::io(&project, &err))?;
        for (name, text) in [
            ("pyproject.toml", PYPROJECT),
            ("uv.lock", LOCK),
            (".python-version", PYTHON_VERSION),
        ] {
            let path = project.join(name);
            fs::write(&path, text).map_err(|err| RunError::io(&path, &err))?;
        }
        let deadline = Instant::now() + ENVIRONMENTS_LIMIT;
        // Book ch. 8 (hash maps): one environment per distinct pin set; the
        // set is the key, so examples with the same pins look up the same
        // environment instead of building it again.
        let mut envs: HashMap<BTreeSet<String>, PathBuf> = HashMap::new();
        for (index, plan) in plans {
            let env = match envs.get(&plan.pins) {
                Some(env) => env.clone(),
                None => {
                    let env =
                        self.environment(&plan.pins, &pins.python, &pins.uv, &project, deadline)?;
                    envs.insert(plan.pins.clone(), env.clone());
                    env
                }
            };
            self.prepared.insert(index, Prepared { plan, env });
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
        let Some(prepared) = self.prepared.get(&index) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::Python)));
        };
        let folder = dir.join(member_name(index));
        fs::create_dir_all(&folder).map_err(|err| RunError::io(&folder, &err))?;
        let source = folder.join(&example.file_name);
        fs::write(&source, &example.code).map_err(|err| RunError::io(&source, &err))?;
        let mut process = self.process(prepared, &folder, &inherited_names());
        let database = match (prepared.plan.database, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let url = sqlalchemy_url(admin, &name).ok_or_else(|| {
                    RunError::Database(format!(
                        "cannot read DATABASE_URL as a postgres URL: {name}"
                    ))
                })?;
                psql(
                    admin,
                    &[
                        format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"),
                        format!("CREATE DATABASE {name}"),
                    ],
                )?;
                process.env("DATABASE_URL", url);
                Some((admin, name))
            }
            _ => None,
        };
        // Book ch. 16 (concurrency): the example is a separate process that
        // runs alongside this one, with its own copy of the cleaned
        // environment; `run_with_timeout` waits for it and stops it once
        // `timeout` is spent.
        let outcome = run_with_timeout(
            process,
            &dir.join("stdout.txt"),
            &dir.join("stderr.txt"),
            timeout,
        )?;
        if let Some((admin, name)) = database {
            psql(
                admin,
                &[format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")],
            )?;
        }
        let mode = prepared.plan.command.mode;
        let names = Names {
            dir: &folder,
            file_name: &example.file_name,
        };
        Ok(judge(
            outcome,
            &recorded_for(mode, &example.expected),
            example.varies.as_deref(),
            |code, stdout, stderr| {
                read(
                    mode,
                    code,
                    &normalize_paths(&hide_environment(stdout, &prepared.env), &names),
                    &normalize_paths(&hide_environment(stderr, &prepared.env), &names),
                    &example.expected,
                )
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson;
    use crate::run::{collect, runners};
    use crate::varies::VariesList;
    use lambdaria_shared::content::Lang;
    use std::ffi::OsStr;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    fn example(file_name: &str, command: Option<&str>, deps: &[&str]) -> Example {
        Example {
            kind: RunnerKind::Track(Track::Python),
            lang: "python".to_string(),
            path: PathBuf::from("pt.md"),
            master: "python/python-basics/01-hello".to_string(),
            line: 7,
            file_name: file_name.to_string(),
            code: "print(1)\n".to_string(),
            expected: String::new(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn set(pins: &[&str]) -> BTreeSet<String> {
        pins.iter().map(|pin| pin.to_string()).collect()
    }

    /// A fresh scratch folder of this test.
    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "lambdaria-python-unit-{name}-{}",
            std::process::id()
        ));
        if dir.exists() {
            fs::remove_dir_all(&dir).unwrap();
        }
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[cfg(unix)]
    fn script(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn prepared(command: &str, deps: &[&str], env: &Path) -> Prepared {
        let file = command.split_whitespace().last().unwrap();
        let example = example(file, Some(command), deps);
        Prepared {
            plan: plan(&example, &pins().unwrap().table, true).unwrap(),
            env: env.to_path_buf(),
        }
    }

    #[test]
    fn python_runner_takes_python_blocks() {
        let tree = lesson::load_tree(&fixture("python-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::Pt, None);
        let python: Vec<&str> = examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Python))
            .map(|example| example.file_name.as_str())
            .collect();
        assert_eq!(
            python,
            [
                "soma.py",
                "ola.py",
                "converte.py",
                "sintaxe.py",
                "tarefas.py",
                "tipos.py",
                "tipado.py",
                "test_preco.py",
                "estilo.py",
                "formato.py",
                "dobro.py",
                "fib.py",
                "api.py",
                "grade.py",
                "banco.py",
            ]
        );
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert!(
            kinds.contains(&RunnerKind::Track(Track::Python)),
            "{kinds:?}"
        );
        assert_eq!(
            PythonRunner::new(PathBuf::from("uv"), PathBuf::from("cache")).kind(),
            RunnerKind::Track(Track::Python)
        );
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        for name in ["kotlin-content", "rust-content"] {
            let tree = lesson::load_tree(&fixture(name)).expect("the fixture loads");
            let examples = collect(&tree, Lang::Pt, None);
            assert!(!examples.is_empty());
            assert!(
                examples
                    .iter()
                    .all(|example| example.kind != RunnerKind::Track(Track::Python)),
                "{name}"
            );
        }
        // The Python fixture's Java file stays a Java example.
        let tree = lesson::load_tree(&fixture("python-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::En, None);
        assert!(
            examples
                .iter()
                .any(|example| example.kind == RunnerKind::Track(Track::Java)
                    && example.file_name == "Total.java")
        );
    }

    #[test]
    fn python_command_shapes_are_parsed() {
        let cases = [
            ("python3 ola.py", Mode::Run),
            ("python3 -W error ola.py", Mode::Run),
            ("python3 -X dev ola.py", Mode::Run),
            ("python3 -W error -X dev ola.py", Mode::Run),
            ("python3 -m pytest -q test_a.py", Mode::Test),
            ("python3 -m pytest -v test_a.py", Mode::Test),
            ("python3 -m mypy --strict a.py", Mode::TypeCheck),
            ("ruff check a.py", Mode::Lint),
            ("ruff format --diff a.py", Mode::Lint),
            ("python3 -m dis a.py", Mode::Bytecode),
            ("python3 -m cProfile -s ncalls a.py", Mode::Profile),
        ];
        for (command, mode) in cases {
            let parsed = PythonCommand::parse(command).unwrap();
            assert_eq!(parsed.mode, mode, "{command}");
        }
        let parsed = PythonCommand::parse("python3 -m pytest -q test_a.py").unwrap();
        assert_eq!(parsed.program, "python3");
        assert_eq!(parsed.args, ["-m", "pytest", "-q", "test_a.py"]);
        assert_eq!(parsed.file, "test_a.py");
        assert_eq!(
            PythonCommand::parse("ruff check a.py").unwrap().args,
            ["check", "a.py"]
        );
        assert_eq!(default_command("ola.py"), "python3 ola.py");
    }

    #[test]
    fn unknown_python_command_is_an_error() {
        for command in [
            "",
            "python ola.py",
            "python3.15 ola.py",
            "python3 -W ignore ola.py",
            "python3 -W error -W error ola.py",
            "python3 -O ola.py",
            "python3 -m pytest ola.py",
            "python3 -m pytest -x ola.py",
            "python3 -m mypy ola.py",
            "ruff format ola.py",
            "ruff check --fix ola.py",
            "python3 -m cProfile ola.py",
            "python3 -c print(1)",
            "python3 ola.py && rm -rf x.py",
            "pip install x.py",
            "python3 -m dis",
        ] {
            assert!(
                matches!(
                    PythonCommand::parse(command),
                    Err(RunError::BadPythonCommand { .. })
                ),
                "{command:?}"
            );
        }
    }

    #[test]
    fn command_file_must_match_heading() {
        let table = pins().unwrap().table;
        let wrong = example("preco.py", Some("python3 price.py"), &[]);
        assert!(matches!(
            plan(&wrong, &table, false),
            Err(RunError::BadPythonCommand { .. })
        ));
        let right = example("preco.py", Some("python3 preco.py"), &[]);
        assert_eq!(
            plan(&right, &table, false).unwrap().shown,
            "python3 preco.py"
        );
        // No command: the default run shape of the heading's file.
        let bare = example("preco.py", None, &[]);
        assert_eq!(plan(&bare, &table, false).unwrap().command.mode, Mode::Run);
        // The file must be an importable module name.
        for name in ["preço.py", "1a.py", "a-b.py", "a.txt", "a.py.py"] {
            assert!(
                matches!(check_file_name(name), Err(RunError::BadPythonFileName(_))),
                "{name}"
            );
        }
        assert!(check_file_name("test_preco.py").is_ok());
        assert!(check_file_name("_a1.py").is_ok());
    }

    #[test]
    fn python_deps_must_be_pin_names() {
        let pins = pins().unwrap();
        assert_eq!(pins.uv, "0.13.7");
        assert_eq!(pins.python, "3.15.2");
        let names: Vec<&str> = pins.table.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "fastapi",
                "mypy",
                "numpy",
                "pydantic",
                "pytest",
                "ruff",
                "sqlalchemy"
            ]
        );
        // A package name that is not a pin, even one inside a pin, fails.
        for dep in ["httpx", "requests", "fastapi==0.168.0"] {
            let example = example("a.py", None, &[dep]);
            assert!(
                matches!(
                    plan(&example, &pins.table, true),
                    Err(RunError::UnknownPythonPin { .. })
                ),
                "{dep}"
            );
        }
        // A tool's shape needs its pin.
        let example = example("a.py", Some("python3 -m mypy --strict a.py"), &[]);
        assert!(matches!(
            plan(&example, &pins.table, false),
            Err(RunError::BadPythonCommand { .. })
        ));
        // Loose versions in the pin table are refused.
        let loose = PYPROJECT.replace("\"numpy==2.5.5\"", "\"numpy>=2\"");
        assert!(matches!(
            parse_pins(&loose, PYTHON_VERSION),
            Err(RunError::PythonPinFile(_))
        ));
        let loose_uv = PYPROJECT.replace("==0.13.7", ">=0.13");
        assert!(parse_pins(&loose_uv, PYTHON_VERSION).is_err());
        assert!(parse_pins(PYPROJECT, "3.14.1\n").is_err());
        assert!(parse_pins(PYPROJECT, "3.15\n").is_err());
    }

    #[test]
    fn each_pin_set_gets_its_own_environment() {
        let table = pins().unwrap().table;
        let plans: Vec<BTreeSet<String>> = [
            vec!["pytest", "fastapi"],
            vec!["fastapi", "pytest", "pytest"],
            vec![],
            vec!["numpy"],
            vec![],
        ]
        .iter()
        .map(|deps| {
            let example = example("a.py", None, deps);
            plan(&example, &table, false).unwrap().pins
        })
        .collect();
        assert_eq!(plans[0], plans[1]);
        assert_eq!(plans[2], plans[4]);
        let distinct: BTreeSet<&BTreeSet<String>> = plans.iter().collect();
        assert_eq!(distinct.len(), 3);
        // The export takes exactly the set's groups, never the defaults.
        let args = export_args(&plans[0], Path::new("req.txt"));
        let args: Vec<&str> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(
            args,
            [
                "export",
                "--locked",
                "--no-default-groups",
                "--no-emit-project",
                "--format",
                "requirements.txt",
                "--quiet",
                "--group",
                "fastapi",
                "--group",
                "pytest",
                "--output-file",
                "req.txt"
            ]
        );
    }

    #[test]
    fn environment_key_covers_pins_lock_python_and_uv() {
        let base = environment_key(&set(&["numpy"]), LOCK, "3.15.2", "0.13.7");
        assert_eq!(base.len(), 64);
        assert_eq!(
            base,
            environment_key(&set(&["numpy"]), LOCK, "3.15.2\n", "0.13.7")
        );
        let others = [
            environment_key(&set(&[]), LOCK, "3.15.2", "0.13.7"),
            environment_key(&set(&["numpy", "pytest"]), LOCK, "3.15.2", "0.13.7"),
            environment_key(&set(&["numpy"]), "other lock", "3.15.2", "0.13.7"),
            environment_key(&set(&["numpy"]), LOCK, "3.15.3", "0.13.7"),
            environment_key(&set(&["numpy"]), LOCK, "3.15.2", "0.13.8"),
        ];
        for other in &others {
            assert_ne!(&base, other);
        }
    }

    #[test]
    fn traceback_output_includes_stderr_and_exit_1() {
        let recorded = "antes\nTraceback (most recent call last):\n  File \"preco.py\", line 2, in <module>\nValueError: x\n";
        let stderr = "Traceback (most recent call last):\n  File \"preco.py\", line 2, in <module>\nValueError: x\n";
        let reading = read(Mode::Run, Some(1), "antes\n", stderr, recorded);
        assert_eq!(reading.actual, normalize(recorded));
        assert!(reading.ends_as_recorded);
        // Exit 0 is not what a traceback ends with.
        assert!(!read(Mode::Run, Some(0), "antes\n", stderr, recorded).ends_as_recorded);
        // Without a recorded traceback, stderr is not compared and the run
        // must end with 0.
        let plain = read(Mode::Run, Some(0), "ok\n", "a warning\n", "ok\n");
        assert_eq!(plain.actual, "ok");
        assert!(plain.ends_as_recorded);
        assert!(!read(Mode::Run, Some(1), "ok\n", "", "ok\n").ends_as_recorded);
    }

    #[test]
    fn syntax_error_output_is_a_traceback() {
        let recorded =
            "  File \"a.py\", line 1\n    def f(n)\n            ^\nSyntaxError: expected ':'\n";
        assert!(shows_traceback(recorded));
        assert!(shows_traceback("IndentationError: unexpected indent\n"));
        assert!(!shows_traceback("print('SyntaxError: no')\n"));
        let reading = read(Mode::Run, Some(1), "", recorded, recorded);
        assert!(reading.ends_as_recorded);
        // Leading spaces of the first line stay.
        assert!(reading.actual.starts_with("  File"));
    }

    #[test]
    fn type_check_exit_code_follows_recorded_output() {
        let success = "Success: no issues found in 1 source file\n";
        assert!(read(Mode::TypeCheck, Some(0), success, "", success).ends_as_recorded);
        assert!(!read(Mode::TypeCheck, Some(1), success, "", success).ends_as_recorded);
        let errors =
            "a.py:3: error: x  [arg-type]\nFound 1 error in 1 file (checked 1 source file)\n";
        assert!(read(Mode::TypeCheck, Some(1), errors, "", errors).ends_as_recorded);
        assert!(!read(Mode::TypeCheck, Some(0), errors, "", errors).ends_as_recorded);
    }

    #[test]
    fn lint_exit_code_follows_recorded_output() {
        let clean = "All checks passed!\n";
        assert!(read(Mode::Lint, Some(0), clean, "", clean).ends_as_recorded);
        assert!(!read(Mode::Lint, Some(1), clean, "", clean).ends_as_recorded);
        let found = "F401 [*] `os` imported but unused\nFound 1 error.\n";
        assert!(read(Mode::Lint, Some(1), found, "", found).ends_as_recorded);
        // `ruff format --diff`: the diff on stdout, the count on stderr,
        // both compared.
        let diff = "--- a.py\n+++ a.py\n@@ -1 +1 @@\n-x=1\n+x = 1\n";
        let stderr = "1 file would be reformatted\n";
        let recorded = format!("{diff}\n{stderr}");
        let reading = read(Mode::Lint, Some(1), &format!("{diff}\n"), stderr, &recorded);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(&recorded));
        assert!(read(Mode::Lint, Some(0), "", "", "").ends_as_recorded);
    }

    #[test]
    fn traceback_paths_are_normalized_to_heading_name() {
        let dir = scratch("paths");
        let names = Names {
            dir: &dir,
            file_name: "preco.py",
        };
        let raw = format!(
            "  File \"{}/preco.py\", line 2, in <module>\n  File \"{}/outro.py\", line 1\n",
            dir.display(),
            dir.canonicalize().unwrap().display()
        );
        assert_eq!(
            normalize_paths(&raw, &names),
            "  File \"preco.py\", line 2, in <module>\n  File \"outro.py\", line 1\n"
        );
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn library_paths_get_fixed_prefixes() {
        let text = "  File \"/home/u/.cache/env/lib/python3.15/site-packages/fastapi/routing.py\", line 9\n  File \"/Users/u/.local/share/uv/python/cpython-3.15.2-macos-aarch64-none/lib/python3.15/asyncio/runners.py\", line 1\n";
        assert_eq!(
            library_paths(text),
            "  File \".../site-packages/fastapi/routing.py\", line 9\n  File \".../lib/python3.15/asyncio/runners.py\", line 1\n"
        );
        assert_eq!(library_paths("no paths here\n"), "no paths here\n");
    }

    #[test]
    fn addresses_are_normalized_in_stderr_only() {
        let stdout = "<object object at 0x7f3a2b1c>\n";
        let stderr = "Traceback (most recent call last):\nValueError: <A at 0x10af807b0>\n";
        let recorded = "<object object at 0x7f3a2b1c>\nTraceback (most recent call last):\nValueError: <A at 0x1234>\n";
        let reading = read(Mode::Run, Some(1), stdout, stderr, recorded);
        assert_eq!(
            reading.actual,
            "<object object at 0x7f3a2b1c>\nTraceback (most recent call last):\nValueError: <A at 0x0>"
        );
        assert_eq!(
            normalize(&recorded_for(Mode::Run, recorded)),
            "<object object at 0x7f3a2b1c>\nTraceback (most recent call last):\nValueError: <A at 0x0>"
        );
        // The bytecode listing's code objects too.
        let dis = "<code object f at 0x10af807b0, file \"a.py\", line 1>\n";
        assert_eq!(
            read(Mode::Bytecode, Some(0), dis, "", dis).actual,
            "<code object f at 0x0, file \"a.py\", line 1>"
        );
        // A plain run keeps stdout as printed.
        assert_eq!(
            read(Mode::Run, Some(0), stdout, "", stdout).actual,
            "<object object at 0x7f3a2b1c>"
        );
    }

    #[test]
    fn pytest_duration_and_header_are_normalized() {
        let raw = "============================= test session starts ==============================\nplatform darwin -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0 -- /private/tmp/env/bin/python3\ncachedir: .pytest_cache\nrootdir: /private/tmp/x/ex-0003\ncollecting ... collected 2 items\n========================= 1 failed, 1 passed in 0.04s ==========================\n";
        assert_eq!(
            normalize_pytest(raw),
            "============================= test session starts ==============================\nplatform linux -- Python 3.15.2, pytest-9.2.0, pluggy-1.7.0\nrootdir: work\ncollecting ... collected 2 items\n= 1 failed, 1 passed in 0.00s =\n"
        );
        // The width of the summary line follows the duration, so lines of
        // different widths read the same.
        assert_eq!(
            normalize_pytest(
                "======================== 1 failed, 1 passed in 12.34s =========================\n"
            ),
            "= 1 failed, 1 passed in 0.00s =\n"
        );
        assert_eq!(
            normalize_pytest("2 passed in 0.31s\n"),
            "2 passed in 0.00s\n"
        );
        // A test failure in -q mode: exit 1 when the recorded output says so.
        let quiet = "1 failed, 1 passed in 0.01s\n";
        assert!(read(Mode::Test, Some(1), quiet, "", quiet).ends_as_recorded);
        assert!(!read(Mode::Test, Some(0), quiet, "", quiet).ends_as_recorded);
        let passed = "2 passed in 0.01s\n";
        assert!(read(Mode::Test, Some(0), passed, "", passed).ends_as_recorded);
        assert!(shows_failed_tests("1 failed"));
        assert!(!shows_failed_tests("0 failed"));
    }

    #[test]
    fn profile_timings_are_normalized() {
        let raw = "55\n         181 function calls (5 primitive calls) in 0.002 seconds\n\n   Ordered by: call count\n\n   ncalls  tottime  percall  cumtime  percall filename:lineno(function)\n    177/1    0.001    0.000    0.002    0.002 fib.py:1(fib)\n        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}\n";
        assert_eq!(
            normalize_profile(raw),
            "55\n         181 function calls (5 primitive calls) in 0.000 seconds\n\n   Ordered by: call count\n\n   ncalls  tottime  percall  cumtime  percall filename:lineno(function)\n    177/1    0.000    0.000    0.000    0.000 fib.py:1(fib)\n        1    0.000    0.000    0.000    0.000 {built-in method builtins.exec}\n"
        );
        // Long rows keep the columns of `pstats`.
        assert_eq!(
            normalize_profile("   123456   12.345    0.001   20.000    0.002 a.py:1(f)\n"),
            "   123456    0.000    0.000    0.000    0.000 a.py:1(f)\n"
        );
        assert_eq!(
            normalize_profile("         3 function calls in 1.250 seconds\n"),
            "         3 function calls in 0.000 seconds\n"
        );
    }

    #[test]
    fn inherited_python_variables_are_removed() {
        for name in [
            "PYTHONPATH",
            "PYTHONHASHSEED",
            "PYTHONWARNINGS",
            "PYTHONSTARTUP",
            "PYTEST_ADDOPTS",
            "MYPYPATH",
            "RUFF_CACHE_DIR",
            "VIRTUAL_ENV",
            "FORCE_COLOR",
            "DATABASE_URL",
            "CI",
            "BUILD_NUMBER",
        ] {
            assert!(is_removed(name), "{name}");
        }
        for name in ["PATH", "LANG", "TMPDIR", "USER", "CIRCLE"] {
            assert!(!is_removed(name), "{name}");
        }
        let runner = PythonRunner::new(PathBuf::from("uv"), PathBuf::from("cache"));
        let env = PathBuf::from("/cache/k/env");
        let dir = Path::new("/work/0001/ex-0001");
        let inherited: Vec<String> = ["PYTHONPATH", "PYTHONHASHSEED", "LANG", "PYTEST_ADDOPTS"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let process = runner.process(&prepared("python3 a.py", &[], &env), dir, &inherited);
        let envs: HashMap<&OsStr, Option<&OsStr>> = process.get_envs().collect();
        assert_eq!(envs[OsStr::new("PYTHONPATH")], None);
        assert_eq!(envs[OsStr::new("PYTHONHASHSEED")], None);
        assert_eq!(envs[OsStr::new("PYTEST_ADDOPTS")], None);
        assert!(!envs.contains_key(OsStr::new("LANG")));
        let set = |name: &str| envs[OsStr::new(name)].map(|value| value.to_owned());
        assert_eq!(set("PYTHONDONTWRITEBYTECODE"), Some("1".into()));
        assert_eq!(set("PYTHON_COLORS"), Some("0".into()));
        assert_eq!(set("NO_COLOR"), Some("1".into()));
        assert_eq!(
            set("MYPY_CACHE_DIR"),
            Some(dir.join(".mypy_cache").into_os_string())
        );
        let path = set("PATH").unwrap();
        assert_eq!(
            env::split_paths(&path).next(),
            Some(env.join("bin")),
            "the environment's bin/ comes first"
        );
        assert_eq!(process.get_program(), env.join("bin/python3"));
        assert_eq!(process.get_current_dir(), Some(dir));
        // Test mode turns pytest's cache off.
        let test = runner.process(
            &prepared("python3 -m pytest -q test_a.py", &["pytest"], &env),
            dir,
            &inherited,
        );
        let envs: HashMap<&OsStr, Option<&OsStr>> = test.get_envs().collect();
        assert_eq!(
            envs[OsStr::new("PYTEST_ADDOPTS")],
            Some(OsStr::new("-p no:cacheprovider"))
        );
        // Ruff runs from the environment's bin/ too.
        let lint = runner.process(&prepared("ruff check a.py", &["ruff"], &env), dir, &[]);
        assert_eq!(lint.get_program(), env.join("bin/ruff"));
    }

    #[test]
    fn python_variant_of_core_file_is_collected() {
        let tree = lesson::load_tree(&fixture("python-content")).expect("the fixture loads");
        for (lang, name) in [(Lang::Pt, "soma.py"), (Lang::En, "total.py")] {
            let examples = collect(&tree, lang, None);
            let variant = examples
                .iter()
                .find(|example| {
                    example.master == "core/money/01-cents"
                        && example.kind == RunnerKind::Track(Track::Python)
                })
                .expect("the Python variant is an example");
            assert_eq!(variant.file_name, name);
            assert_eq!(variant.command, None);
            assert_eq!(variant.expected, "425\n");
        }
    }

    #[test]
    fn varies_entry_matches_python_track() {
        let tree = lesson::load_tree(&fixture("python-content")).expect("the fixture loads");
        let mut examples = collect(&tree, Lang::Pt, None);
        let list = VariesList::parse(
            Path::new("varies.toml"),
            "[[examples]]\nmaster = \"core/money/01-cents\"\nfile = \"soma.py\"\ntrack = \"python\"\nreason = \"timing\"\n",
        )
        .unwrap();
        list.mark(&mut examples);
        let marked: Vec<(&str, RunnerKind)> = examples
            .iter()
            .filter(|example| example.varies.is_some())
            .map(|example| (example.file_name.as_str(), example.kind))
            .collect();
        assert_eq!(marked, [("soma.py", RunnerKind::Track(Track::Python))]);
    }

    #[cfg(unix)]
    #[test]
    fn timeout_applies_to_run_not_prepare() {
        assert_ne!(ENVIRONMENTS_LIMIT, super::super::TIMEOUT);
        assert!(ENVIRONMENTS_LIMIT > super::super::TIMEOUT);
        let root = scratch("timeout");
        let env = root.join("env");
        script(&env.join("bin/python3"), "sleep 5");
        let example = example("a.py", None, &[]);
        let mut runner = PythonRunner::new(PathBuf::from("uv"), root.join("cache"));
        runner
            .prepared
            .insert(0, prepared("python3 a.py", &[], &env));
        let dir = root.join("0000");
        fs::create_dir_all(&dir).unwrap();
        let started = Instant::now();
        let verdict = runner
            .run(0, &example, &dir, Duration::from_millis(200))
            .unwrap();
        assert_eq!(verdict, Verdict::TimedOut);
        assert!(started.elapsed() < Duration::from_secs(4));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn missing_uv_or_wrong_release_is_an_error() {
        let runner = PythonRunner::new(PathBuf::from("/nonexistent/bin/uv"), PathBuf::from("c"));
        assert!(matches!(
            runner.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::Python,
                ..
            })
        ));
        assert_eq!(
            uv_release("uv 0.13.7 (Homebrew 2026-11-03)\n"),
            Some("0.13.7")
        );
        assert_eq!(uv_release("uv 0.13.7\n"), Some("0.13.7"));
        assert_eq!(uv_release("pip 25\n"), None);
        #[cfg(unix)]
        {
            let root = scratch("uv");
            let old = root.join("uv");
            script(&old, "echo 'uv 0.9.0'");
            let result = check_uv(&old, "0.13.7");
            assert!(
                matches!(&result, Err(RunError::Toolchain { message, .. }) if message.contains("0.13.7") && message.contains("0.9.0")),
                "{result:?}"
            );
            script(&old, "echo 'uv 0.13.7 (abc 2026-11-03)'");
            assert!(check_uv(&old, "0.13.7").is_ok());
            fs::remove_dir_all(&root).unwrap();
        }
    }

    /// The workshop check asks for an environment before anything has made
    /// the run's folder, and on an empty cache `uv` has to run.
    #[cfg(unix)]
    #[test]
    fn empty_cache_and_new_work_folder_build_the_environment() {
        let root = scratch("cold");
        let uv = root.join("uv");
        script(&uv, &format!("echo 'uv {}'", pins().unwrap().uv));
        let cache = root.join("a/b/c");
        let work = root.join("work");
        let env = PythonRunner::new(uv, cache.clone())
            .bare_environment(&work)
            .unwrap();
        assert!(env.starts_with(&cache), "{env:?}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn an_environment_under_a_folder_with_spaces_is_normalized() {
        let env = Path::new("/Users/Jo Doe/Library/Caches/lambdaria/python-examples/k/env");
        let text = format!(
            "  File \"{}/lib/python3.15/site-packages/fastapi/routing.py\", line 9\n",
            env.display()
        );
        assert_eq!(
            library_paths(&hide_environment(&text, env)),
            "  File \".../site-packages/fastapi/routing.py\", line 9\n"
        );
    }

    /// `run` itself, with a shell script as the environment's interpreter
    /// that prints paths inside the environment to both streams.
    #[cfg(unix)]
    #[test]
    fn run_hides_the_environment_path_in_both_streams() {
        let root = scratch("hide-env");
        let env = root.join("a cache/env");
        script(
            &env.join("bin/python3"),
            &format!(
                "echo '{env}/out.txt'\n\
                 echo 'Traceback (most recent call last):' >&2\n\
                 echo '{env}/err.txt' >&2\n\
                 exit 1",
                env = env.display()
            ),
        );
        let mut runner = PythonRunner::new(PathBuf::from("uv"), root.join("a cache"));
        runner
            .prepared
            .insert(0, prepared("python3 main.py", &[], &env));
        let mut example = example("main.py", None, &[]);
        example.expected =
            "/env/out.txt\nTraceback (most recent call last):\n/env/err.txt\n".to_string();
        let verdict = runner
            .run(0, &example, &root.join("work"), Duration::from_secs(30))
            .unwrap();
        assert!(matches!(verdict, Verdict::Match), "{verdict:?}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn sqlalchemy_pin_needs_database_url() {
        let table = pins().unwrap().table;
        let example = example("banco.py", None, &["sqlalchemy"]);
        let result = plan(&example, &table, false);
        assert!(
            matches!(&result, Err(RunError::NoDatabase { example, .. }) if example == "pt.md:7"),
            "{result:?}"
        );
        assert!(plan(&example, &table, true).unwrap().database);
        let other = example_without_db();
        assert!(!plan(&other, &table, false).unwrap().database);
        assert_eq!(
            sqlalchemy_url(
                "postgres://u:p@localhost:5432/postgres?sslmode=disable",
                "ex_3"
            )
            .as_deref(),
            Some("postgresql+pg8000://u:p@localhost:5432/ex_3")
        );
        assert_eq!(
            sqlalchemy_url("postgresql://u@db/x", "ex_0").as_deref(),
            Some("postgresql+pg8000://u@db/ex_0")
        );
        assert_eq!(sqlalchemy_url("mysql://u@db/x", "ex_0"), None);
    }

    fn example_without_db() -> Example {
        example("api.py", None, &["fastapi"])
    }
}
