//! The C and C++ runner (ADR 034, "C and C++"): every example is one file,
//! built with the pinned LLVM release and, for most modes, run.
//!
//! - **The toolchain.** `toolchain.toml` pins the LLVM release (clang,
//!   libc++, the sanitizers, clang-format, clang-tidy) and what the runner
//!   image adds (Valgrind, libpq). The info string picks the language: a `c`
//!   block is C23, a `cpp` or `c++` block is C++23 with libc++.
//! - **The pins.** `pins.toml` lists the single-header libraries `files.deps`
//!   may name. Each is downloaded once, checked against its SHA-256 on every
//!   use, and copied into the `include/` folder of the example that declares
//!   it.
//! - **The command** (`files.command`) decides the mode; see
//!   `CCppCommand::parse`. The runner builds and runs the program itself,
//!   not through a shell.
//! - **The checks.** `clang-format` with the committed `.clang-format`, and,
//!   outside `c-cpp/c-fundamentals`, a build with no warnings.
//! - **The build cache** keeps built programs between runs, keyed by
//!   everything that goes into them.
//! - **The environment** of every process is built from a list, never
//!   inherited (`environment`).
//!
//! These examples need x86-64 Linux, the pinned LLVM archive on `PATH`,
//! `valgrind`, `libpq-dev` and `pkg-config`, as the `c-cpp-examples` job has.

use std::collections::{BTreeMap, HashMap};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::Exit;
use super::c_cpp_report::{Paths, Source, normalize_output};
use super::cache;
use super::child;
use super::shell::run_in_group;
use super::{
    Example, Outcome, Reading, Runner, RunnerKind, Verdict, database_name, database_url, judge,
    normalize, psql, run_reporting_signal, run_with_timeout,
};
use crate::error::RunError;

/// The LLVM release and the tools of the runner image.
pub const TOOLCHAIN_TOML: &str = include_str!("../../data/c-cpp-examples/toolchain.toml");
/// The pin table.
pub const PINS_TOML: &str = include_str!("../../data/c-cpp-examples/pins.toml");
/// The house style.
pub const CLANG_FORMAT: &str = include_str!("../../data/c-cpp-examples/.clang-format");
/// Makes stdout line buffered in every program the runner runs.
pub const LINEBUF_C: &str = include_str!("../../data/c-cpp-examples/linebuf.c");

/// How long the downloads, checks and builds of a run may take together.
/// Only the program's run counts against an example's timeout (in compile
/// mode the build is the run).
pub const PREPARE_LIMIT: Duration = Duration::from_secs(15 * 60);

/// The variable that names the cache folder.
pub const CACHE_VAR: &str = "LAMBDARIA_C_CPP_EXAMPLES_CACHE";

/// The island whose examples may build with warnings (the first one, which
/// shows them before teaching how to fix them).
pub const WARNINGS_ISLAND: &str = "c-cpp/c-fundamentals/";

/// The pin of the test framework.
pub const TEST_PIN: &str = "doctest";
/// The pin of the system libpq: its examples get a fresh database.
pub const DATABASE_PIN: &str = "libpq";
/// How a command names libpq's flags.
const LIBPQ_FLAGS: &str = "$(pkg-config --cflags --libs libpq)";
/// The word `LIBPQ_FLAGS` becomes while the command is split into words.
const LIBPQ_WORD: &str = "@libpq@";

/// The sanitizer options of every run: plain, stable reports.
pub const SANITIZER_OPTIONS: [(&str, &str); 3] = [
    (
        "ASAN_OPTIONS",
        "color=never:detect_leaks=1:abort_on_error=0",
    ),
    (
        "UBSAN_OPTIONS",
        "color=never:print_stacktrace=0:halt_on_error=1",
    ),
    ("TSAN_OPTIONS", "color=never:halt_on_error=0"),
];

/// The variables a command may set in front of itself.
pub const ENV_PREFIXES: [&str; 4] = [
    "ASAN_OPTIONS",
    "UBSAN_OPTIONS",
    "TSAN_OPTIONS",
    "MALLOC_PERTURB_",
];

/// The flags a command may add; `-D_LIBCPP_HARDENING_MODE=<mode>` and
/// `-I include` are checked on their own.
pub const EXTRA_FLAGS: [&str; 8] = [
    "-Werror",
    "-Wconversion",
    "-Wsign-conversion",
    "-Wshadow",
    "-Wformat=2",
    "-pedantic",
    "-pthread",
    "-fno-exceptions",
];

const FORTIFY: &str = "-D_FORTIFY_SOURCE=3";

/// The cache folder: downloaded headers and built programs.
pub fn cache_dir() -> PathBuf {
    cache::cache_dir(CACHE_VAR, "c-cpp-examples")
}

/// `toolchain.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Toolchain {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub image: String,
    /// Valgrind's `major.minor`.
    pub valgrind: String,
    /// libpq's major.
    pub libpq: String,
}

/// One library of the pin table. `url`, `sha256` and `header` are absent for
/// a system library.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pin {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub sha256: Option<String>,
    pub license: String,
    #[serde(default)]
    pub header: Option<String>,
}

// Book ch. 8 (hash maps): a `BTreeMap` keeps the pins sorted by name, so
// messages list them the same way every time.
pub type PinTable = BTreeMap<String, Pin>;

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    pub toolchain: Toolchain,
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(TOOLCHAIN_TOML, PINS_TOML)
}

/// Reads and checks the two pin files.
// Book ch. 9 (error handling): each check returns its own message, so the
// error says which file is wrong.
pub fn parse_pins(toolchain: &str, table: &str) -> Result<Pins, RunError> {
    #[derive(Deserialize)]
    struct File {
        pins: Vec<Pin>,
    }
    let bad = RunError::CCppPinFile;
    let toolchain: Toolchain =
        toml::from_str(toolchain).map_err(|err| bad(format!("toolchain.toml: {err}")))?;
    if !toolchain.url.contains(&toolchain.version) || !is_sha256(&toolchain.sha256) {
        return Err(bad(format!(
            "toolchain.toml: the archive must be LLVM {} with its SHA-256",
            toolchain.version
        )));
    }
    let file: File = toml::from_str(table).map_err(|err| bad(format!("pins.toml: {err}")))?;
    let mut table = PinTable::new();
    for pin in file.pins {
        let whole = match (&pin.url, &pin.sha256, &pin.header) {
            (Some(url), Some(sha256), Some(header)) => {
                url.starts_with("https://") && is_sha256(sha256) && !header.contains('/')
            }
            (None, None, None) => true,
            _ => false,
        };
        if !whole {
            return Err(bad(format!(
                "pins.toml: `{}` needs an https `url`, a `sha256` and a `header`, or none of them",
                pin.name
            )));
        }
        table.insert(pin.name.clone(), pin);
    }
    Ok(Pins { toolchain, table })
}

fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Checks `deps`: every name must be a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownCCppPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The language of a block, from its info string.
// Book ch. 6 (enums) and ch. 19 (patterns): one `match` per question about
// the language, with `"cpp" | "c++"` as one arm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    C,
    Cpp,
}

impl Language {
    pub fn from_info(lang: &str) -> Option<Language> {
        match lang {
            "c" => Some(Language::C),
            "cpp" | "c++" => Some(Language::Cpp),
            _ => None,
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Language::C => ".c",
            Language::Cpp => ".cpp",
        }
    }

    fn driver(self) -> &'static str {
        match self {
            Language::C => "clang",
            Language::Cpp => "clang++",
        }
    }

    fn standard(self) -> &'static [&'static str] {
        match self {
            Language::C => &["-std=c23"],
            Language::Cpp => &["-std=c++23", "-stdlib=libc++"],
        }
    }

    /// `<cc>` as a command writes it.
    fn compiler_words(self) -> Vec<&'static str> {
        [self.driver()]
            .into_iter()
            .chain(self.standard().iter().copied())
            .collect()
    }
}

/// A file name of letters, digits and `_` with the extension of its
/// language.
pub fn check_file(file_name: &str, language: Language) -> Result<(), RunError> {
    let stem = file_name.strip_suffix(language.extension());
    let valid = Regex::new(r"^[A-Za-z][A-Za-z0-9_]*$").expect("a valid pattern");
    if stem.is_some_and(|stem| valid.is_match(stem)) {
        Ok(())
    } else {
        Err(RunError::BadCCppExample {
            example: file_name.to_string(),
            reason: format!(
                "use letters, digits and `_` (starting with a letter) and the `{}` extension of its info string",
                language.extension()
            ),
        })
    }
}

/// What a command does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// With AddressSanitizer and UndefinedBehaviorSanitizer; the default.
    Sanitized,
    /// The build only: the compiler's and linker's messages.
    Compile,
    /// `-O2`, no sanitizers.
    Optimized,
    /// With ThreadSanitizer.
    Race,
    /// Run under Valgrind.
    Valgrind,
    /// A sanitized doctest binary.
    Test,
    /// `clang-tidy` with the checks written in the command.
    Tidy { checks: String },
}

impl Mode {
    /// The flags that make the mode, right after `-Wall -Wextra`.
    fn flags(&self) -> &'static [&'static str] {
        match self {
            Mode::Sanitized | Mode::Test => &["-g", "-fsanitize=address,undefined"],
            Mode::Optimized => &["-O2"],
            Mode::Race => &["-g", "-fsanitize=thread"],
            Mode::Valgrind => &["-g", "-O0"],
            Mode::Compile | Mode::Tidy { .. } => &[],
        }
    }

    /// Whether the program is built in `prepare` and run.
    fn runs(&self) -> bool {
        !matches!(self, Mode::Compile | Mode::Tidy { .. })
    }

    /// The program's file name.
    fn program(&self) -> &'static str {
        match self {
            Mode::Test => "tests",
            _ => "app",
        }
    }
}

/// A parsed `files.command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CCppCommand {
    /// The variable set in front of the command, with its value.
    pub env: Option<(String, String)>,
    pub mode: Mode,
    /// The flags after the mode's, in the order written.
    pub extra: Vec<String>,
    pub file: String,
    /// The command names libpq's flags.
    pub libpq: bool,
}

impl CCppCommand {
    /// Parses the shapes of command, where `<cc>` is `clang -std=c23` or
    /// `clang++ -std=c++23 -stdlib=libc++`:
    ///
    /// - `<cc> -Wall -Wextra -g -fsanitize=address,undefined [extra] -o app <file> && ./app`
    /// - `<cc> -Wall -Wextra [extra] -o app <file>`
    /// - `<cc> -Wall -Wextra -O2 [extra] -o app <file> && ./app`
    /// - `<cc> -Wall -Wextra -g -fsanitize=thread [extra] -o app <file> && ./app`
    /// - `<cc> -Wall -Wextra -g -O0 [extra] -o app <file> && valgrind --leak-check=full --error-exitcode=1 ./app`
    /// - `clang-tidy --checks=<list> <file> -- <cc>`
    /// - `<cc> -Wall -Wextra -g -fsanitize=address,undefined [extra] -o tests <file> && ./tests`
    ///
    /// `$(pkg-config --cflags --libs libpq)` goes after `<file>`. In a
    /// running shape, one assignment of `ENV_PREFIXES` may come before the
    /// program (`<build> && VAR=x ./app`), as a reader's shell takes it.
    // Book ch. 6 (`match`) and ch. 19 (patterns): slice patterns pick the
    // shape by its words.
    pub fn parse(command: &str, language: Language) -> Result<CCppCommand, RunError> {
        let bad = |reason: String| RunError::BadCCppCommand {
            command: command.to_string(),
            reason,
        };
        let replaced = command.replace(LIBPQ_FLAGS, LIBPQ_WORD);
        let mut words: Vec<&str> = replaced.split_whitespace().collect();
        // A variable before the compiler would reach the build in a shell,
        // not the program: the reader and the runner would differ.
        if words.first().is_some_and(|word| word.contains('=')) {
            return Err(bad(
                "a variable goes before the program: `<build> && VAR=x ./app`".to_string(),
            ));
        }
        let assignment = words
            .iter()
            .position(|word| *word == "&&")
            .map(|and| and + 1)
            .and_then(|at| Some((at, words.get(at)?.split_once('=')?)));
        let env = match assignment {
            Some((at, (name, value))) => {
                let plain = !value.is_empty()
                    && value
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "_=:.-".contains(c));
                if !ENV_PREFIXES.contains(&name) || !plain {
                    return Err(bad(format!(
                        "only {} may be set, to a plain value",
                        ENV_PREFIXES.join(", ")
                    )));
                }
                let env = (name.to_string(), value.to_string());
                words.remove(at);
                Some(env)
            }
            None => None,
        };
        let compiler = language.compiler_words();
        if let ["clang-tidy", checks, file, "--", rest @ ..] = words.as_slice() {
            let checks = checks
                .strip_prefix("--checks=")
                .map(|list| list.trim_matches('\''))
                .filter(|list| {
                    !list.is_empty()
                        && list
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric() || "_.,*-".contains(c))
                })
                .ok_or_else(|| bad("expected `--checks=<list>`".to_string()))?;
            if rest != compiler.as_slice() || file.starts_with('-') {
                return Err(bad(format!(
                    "expected `clang-tidy --checks=<list> <file> -- {}`",
                    compiler.join(" ")
                )));
            }
            return Ok(CCppCommand {
                env: None,
                mode: Mode::Tidy {
                    checks: checks.to_string(),
                },
                extra: Vec::new(),
                file: file.to_string(),
                libpq: false,
            });
        }
        let start: Vec<&str> = compiler.into_iter().chain(["-Wall", "-Wextra"]).collect();
        let rest = words.strip_prefix(start.as_slice()).ok_or_else(|| {
            bad(format!(
                "a `{}` command starts with `{}`",
                language.extension(),
                start.join(" ")
            ))
        })?;
        let output = rest
            .iter()
            .position(|word| *word == "-o")
            .ok_or_else(|| bad("no `-o`".to_string()))?;
        let (flags, after) = rest.split_at(output);
        let (program, file, after) = match after {
            ["-o", program, file, after @ ..] if !file.starts_with('-') => (*program, *file, after),
            _ => return Err(bad("expected `-o app <file>`".to_string())),
        };
        let (libpq, run) = match after {
            [LIBPQ_WORD, run @ ..] => (true, run),
            run => (false, run),
        };
        // The longest mode prefix first: `-g -O0` and `-g -fsanitize=...`.
        let mode = [Mode::Sanitized, Mode::Race, Mode::Valgrind, Mode::Optimized]
            .into_iter()
            .find(|mode| flags.starts_with(mode.flags()))
            .unwrap_or(Mode::Compile);
        let mode = match (mode, program, run) {
            (Mode::Sanitized, "tests", ["&&", "./tests"]) => Mode::Test,
            (mode @ (Mode::Sanitized | Mode::Race | Mode::Optimized), "app", ["&&", "./app"]) => {
                mode
            }
            (
                Mode::Valgrind,
                "app",
                [
                    "&&",
                    "valgrind",
                    "--leak-check=full",
                    "--error-exitcode=1",
                    "./app",
                ],
            ) => Mode::Valgrind,
            (Mode::Compile, "app", []) => Mode::Compile,
            _ => return Err(bad("not one of the C and C++ command shapes".to_string())),
        };
        let extra = extra_flags(&flags[mode.flags().len()..]).map_err(bad)?;
        Ok(CCppCommand {
            env,
            mode,
            extra,
            file: file.to_string(),
            libpq,
        })
    }

    /// The command of an example without `files.command`: the sanitized run.
    pub fn default_text(language: Language, file_name: &str) -> String {
        format!(
            "{} -Wall -Wextra -g -fsanitize=address,undefined -o app {file_name} && ./app",
            language.compiler_words().join(" ")
        )
    }
}

fn extra_flags(flags: &[&str]) -> Result<Vec<String>, String> {
    let hardening = Regex::new(
        r"^-D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_(NONE|FAST|EXTENSIVE|DEBUG)$",
    )
    .expect("a valid pattern");
    let mut extra = Vec::new();
    let mut rest = flags;
    // Book ch. 19 (patterns): `while let` with `[first, tail @ ..]` walks a
    // slice, taking one or two words at a time.
    loop {
        match rest {
            [] => return Ok(extra),
            ["-I", "include", tail @ ..] => {
                extra.extend(["-I".to_string(), "include".to_string()]);
                rest = tail;
            }
            [flag, tail @ ..]
                if EXTRA_FLAGS.contains(flag) || *flag == FORTIFY || hardening.is_match(flag) =>
            {
                extra.push((*flag).to_string());
                rest = tail;
            }
            [flag, ..] => return Err(format!("`{flag}` is not on the list of flags")),
        }
    }
}

/// What the runner needs to know about one example before building it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub language: Language,
    pub command: CCppCommand,
    /// Whether it gets a fresh database.
    pub database: bool,
    /// Whether `clang-format` must accept the file.
    pub formatted: bool,
    /// Whether the build of a running example must print nothing.
    pub no_warnings: bool,
}

/// Checks one example (file name, command, pins, database) and says how to
/// build it. `has_database` is whether `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem, so the
// caller learns which example is wrong before anything is built.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    let fail = |reason: String| RunError::BadCCppExample {
        example: place.clone(),
        reason,
    };
    let language = Language::from_info(&example.lang)
        .ok_or_else(|| fail(format!("`{}` is not `c`, `cpp` or `c++`", example.lang)))?;
    check_file(&example.file_name, language)?;
    check_deps(&example.deps, table, &place)?;
    if example.command.is_none() && !example.deps.is_empty() {
        return Err(fail(
            "an example with `deps` needs a `files.command` that shows how it uses them"
                .to_string(),
        ));
    }
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| CCppCommand::default_text(language, &example.file_name));
    let command = CCppCommand::parse(&shown, language)?;
    let bad = |reason: String| RunError::BadCCppCommand {
        command: shown.clone(),
        reason,
    };
    if command.file != example.file_name {
        return Err(bad(format!(
            "the file is `{}`, the heading's is `{}`",
            command.file, example.file_name
        )));
    }
    let has = |pin: &str| example.deps.iter().any(|dep| dep == pin);
    if command.mode == Mode::Test && !has(TEST_PIN) {
        return Err(bad(format!("a test needs the `{TEST_PIN}` pin in `deps`")));
    }
    if command.libpq && !has(DATABASE_PIN) {
        return Err(bad(format!(
            "libpq's flags need the `{DATABASE_PIN}` pin in `deps`"
        )));
    }
    let database = has(DATABASE_PIN);
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: "the libpq pin".to_string(),
        });
    }
    // A compile example that shows a syntax error cannot be formatted.
    let syntax_error =
        command.mode == Mode::Compile && example.expected.contains("error: expected ");
    Ok(Plan {
        language,
        database,
        formatted: !syntax_error,
        no_warnings: command.mode.runs() && !example.master.starts_with(WARNINGS_ISLAND),
        command,
    })
}

/// The key of a built program: the SHA-256 of everything that goes into it.
// Book ch. 8 (strings and collections): each part is written with its
// length first, so ("ab", "c") and ("a", "bc") give different keys.
pub fn cache_key(
    toolchain: &str,
    args: &[String],
    file_name: &str,
    code: &str,
    headers: &[(&str, &str)],
) -> String {
    let mut all = Vec::new();
    let mut add = |part: &str| {
        all.extend_from_slice(format!("{}:", part.len()).as_bytes());
        all.extend_from_slice(part.as_bytes());
    };
    add(toolchain);
    add(LINEBUF_C);
    add(&args.len().to_string());
    for arg in args {
        add(arg);
    }
    add(file_name);
    add(code);
    for (header, sha256) in headers {
        add(header);
        add(sha256);
    }
    hex_sha256(&all)
}

/// The line bash prints when a signal ends a program.
pub fn signal_line(signal: i32) -> String {
    match signal {
        4 => "Illegal instruction".to_string(),
        5 => "Trace/breakpoint trap".to_string(),
        6 => "Aborted".to_string(),
        7 => "Bus error".to_string(),
        8 => "Floating point exception".to_string(),
        11 => "Segmentation fault".to_string(),
        other => format!("signal {other}"),
    }
}

/// The signal of a recorded output whose last line is bash's.
fn recorded_signal(recorded: &str) -> Option<i32> {
    let last = recorded.lines().next_back()?;
    [4, 5, 6, 7, 8, 11]
        .into_iter()
        .find(|signal| signal_line(*signal) == last)
}

/// The code of a last line `exit status N`.
fn recorded_exit_status(recorded: &str) -> Option<i32> {
    recorded
        .lines()
        .next_back()?
        .strip_prefix("exit status ")?
        .parse()
        .ok()
}

/// Whether the recorded output shows what a sanitizer or an abort writes to
/// stderr.
pub fn shows_report(recorded: &str) -> bool {
    recorded.contains("Sanitizer")
        || recorded.contains("runtime error:")
        || recorded.lines().any(|line| line == "Aborted")
}

/// `normalize`, plus the empty lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// Adds `line` as the last line of `text`.
fn with_last_line(text: &str, line: &str) -> String {
    let text = compared(text);
    if text.is_empty() {
        line.to_string()
    } else {
        format!("{text}\n{line}")
    }
}

/// How a program ended: its exit code, or the signal that killed it.
#[derive(Debug, Clone, Copy)]
pub struct End {
    pub code: Option<i32>,
    pub signal: Option<i32>,
}

/// What the C and C++ rules read from a finished build or run, by mode.
/// `recorded` is already normalized.
pub fn read(mode: &Mode, end: End, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // What bash reports for a program killed by a signal is 128 + signal.
    let code = end.code.or_else(|| end.signal.map(|signal| 128 + signal));
    // Book ch. 6 (`match`): each mode says which text is compared and which
    // exit code it must end with.
    let (expected_exit, actual) = match mode {
        Mode::Sanitized | Mode::Optimized => {
            let mut text = stdout.to_string();
            if shows_report(recorded) {
                text.push_str(stderr);
            }
            if let Some(signal) = end.signal {
                text = with_last_line(&text, &signal_line(signal));
            }
            if let Some(signal) = recorded_signal(recorded) {
                (Exit::Code(128 + signal), text)
            } else if shows_report(recorded) {
                (Exit::Failure, text)
            } else if let Some(status) = recorded_exit_status(recorded) {
                let line = format!("exit status {}", code.unwrap_or(-1));
                (Exit::Code(status), with_last_line(&text, &line))
            } else {
                (Exit::Code(0), text)
            }
        }
        // ThreadSanitizer ends a racy program with 66.
        Mode::Race => (Exit::Code(66), stderr.to_string()),
        Mode::Valgrind => (
            Exit::Code(i32::from(!recorded.contains("ERROR SUMMARY: 0 errors"))),
            format!("{stdout}{stderr}"),
        ),
        Mode::Test => (
            Exit::Code(i32::from(recorded.contains("Status: FAILURE!"))),
            stdout.to_string(),
        ),
        Mode::Compile => (
            Exit::Code(i32::from(recorded.contains("error:"))),
            stderr.to_string(),
        ),
        Mode::Tidy { .. } => (Exit::Code(0), format!("{stderr}{stdout}")),
    };
    let actual = compared(&actual);
    let shows_what_it_must = match mode {
        Mode::Race => actual.contains("WARNING: ThreadSanitizer"),
        Mode::Compile => !actual.is_empty(),
        _ => true,
    };
    let ends = expected_exit.allows(code) && shows_what_it_must;
    Reading {
        actual,
        ends_as_recorded: ends,
        expected_exit,
        clean: ends,
    }
}

/// Where the pinned tools are.
#[derive(Debug, Clone)]
struct Llvm {
    /// The folder with `bin/` and `lib/`.
    root: PathBuf,
}

impl Llvm {
    /// The install that holds `clang`, found on `PATH` when it is a bare
    /// name. Symbolic links are followed to the real folder.
    fn locate(clang: &Path) -> Option<Llvm> {
        let found = if clang.components().count() == 1 {
            let path: OsString = env::var_os("PATH")?;
            env::split_paths(&path)
                .map(|dir| dir.join(clang))
                .find(|candidate| candidate.is_file())?
        } else {
            clang.to_path_buf()
        };
        let real = found.canonicalize().ok()?;
        let root = real.parent()?.parent()?.to_path_buf();
        Some(Llvm { root })
    }

    fn tool(&self, name: &str) -> PathBuf {
        self.root.join("bin").join(name)
    }

    /// libc++ and the other runtime libraries.
    fn library_dir(&self) -> PathBuf {
        self.root.join("lib/x86_64-unknown-linux-gnu")
    }
}

/// The environment of every process of the runner: nothing inherited but
/// `PATH`, so no `CFLAGS`, `CPATH`, `LD_PRELOAD`, `ASAN_OPTIONS`, `MALLOC_*`
/// or secret of this process can change a build or be printed by an example.
// Book ch. 8 (collections): `env_clear` then `env` for each name of a list
// is an allowlist; removing names one by one would miss the next one.
fn environment(mut command: Command, llvm: &Llvm, home: &Path, tmp: &Path) -> Command {
    command.env_clear();
    let inherited = env::var_os("PATH").unwrap_or_default();
    let paths = [llvm.root.join("bin")]
        .into_iter()
        .chain(env::split_paths(&inherited));
    // `join_paths` only fails for a folder with a `:` in its name.
    command.env("PATH", env::join_paths(paths).unwrap_or(inherited));
    command
        .env("HOME", home)
        .env("TMPDIR", tmp)
        .env("LC_ALL", "C.UTF-8")
        .env("TZ", "UTC")
        .env("LD_LIBRARY_PATH", llvm.library_dir());
    command
}

/// The versions the machine has, as the tools print them.
pub struct Found<'a> {
    pub clang: &'a str,
    pub clang_format: &'a str,
    pub clang_tidy: &'a str,
    pub valgrind: &'a str,
    pub libpq: &'a str,
}

/// Compares the machine with the pins.
pub fn check_versions(
    toolchain: &Toolchain,
    x86_64_linux: bool,
    found: &Found<'_>,
) -> Result<(), String> {
    if !x86_64_linux {
        return Err(format!(
            "these examples run on x86-64 Linux ({}), with LLVM {}",
            toolchain.image, toolchain.version
        ));
    }
    let llvm = format!("version {}", toolchain.version);
    for (tool, output) in [
        ("clang", found.clang),
        ("clang-format", found.clang_format),
        ("clang-tidy", found.clang_tidy),
    ] {
        // Each word followed by a space, so `23.1.8` is not `23.1.80`.
        if !output
            .split_whitespace()
            .map(|word| format!("{word} "))
            .collect::<String>()
            .contains(&format!("{llvm} "))
        {
            return Err(format!(
                "{tool} is not LLVM {} (get {}): {}",
                toolchain.version,
                toolchain.url,
                output.trim()
            ));
        }
    }
    let valgrind = found.valgrind.trim();
    if !valgrind.starts_with(&format!("valgrind-{}.", toolchain.valgrind)) {
        return Err(format!(
            "Valgrind must be {} (the package of {}), not `{valgrind}`",
            toolchain.valgrind, toolchain.image
        ));
    }
    let libpq = found.libpq.trim();
    if libpq.split('.').next() != Some(toolchain.libpq.as_str()) {
        return Err(format!(
            "libpq must be {} (`libpq-dev` of {}), not `{libpq}`",
            toolchain.libpq, toolchain.image
        ));
    }
    Ok(())
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// Its folder, `<root>/ex-<index>`, with its file, its headers and, for
    /// a running mode, its program.
    folder: PathBuf,
    /// The compiler arguments of a build.
    args: Vec<String>,
}

/// What a check or a build found in one example in `prepare`.
#[derive(Debug, Clone, PartialEq)]
struct Finding {
    why: &'static str,
    output: String,
}

/// The C and C++ runner: the `clang` program and the cache folder, and after
/// `prepare` the work folder, each example's plan and what the builds found.
pub struct CCppRunner {
    clang: PathBuf,
    cache: PathBuf,
    /// The runner's folder: one folder per example.
    root: PathBuf,
    llvm: Llvm,
    /// `DATABASE_URL`, for the examples with the `libpq` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    findings: HashMap<usize, Finding>,
}

impl CCppRunner {
    /// A runner with the program `clang` (the other LLVM tools are taken
    /// from its folder) and the cache folder `cache`.
    pub fn new(clang: PathBuf, cache: PathBuf) -> CCppRunner {
        CCppRunner {
            clang,
            cache,
            root: PathBuf::new(),
            llvm: Llvm {
                root: PathBuf::new(),
            },
            database: None,
            prepared: HashMap::new(),
            findings: HashMap::new(),
        }
    }

    fn missing(message: String) -> RunError {
        RunError::Toolchain {
            track: Track::CCpp,
            message,
        }
    }

    fn locate(&self) -> Result<Llvm, RunError> {
        Llvm::locate(&self.clang).ok_or_else(|| {
            Self::missing(format!(
                "`{}` was not found: put the `bin` folder of the LLVM archive of toolchain.toml on PATH",
                self.clang.display()
            ))
        })
    }

    /// A command of `program` with the cleaned environment, to run in
    /// `folder`.
    fn command(&self, program: impl AsRef<std::ffi::OsStr>, folder: &Path) -> Command {
        let command = child::command(program, &[]);
        let mut command = environment(
            command,
            &self.llvm,
            &self.root.join("home"),
            &self.root.join("tmp"),
        );
        command.current_dir(folder);
        command
    }

    /// The command of an example's program (or of Valgrind). With
    /// `no_core_file`, `prlimit` (util-linux) starts it with a core file
    /// limit of 0: a program that crashes on purpose must not fill the disk.
    /// Only this child gets the limit, not the tool and what it runs later.
    /// `prlimit` replaces itself with the program, which keeps the name
    /// written here, the process group and the way it ends.
    fn program_command(&self, program: &str, folder: &Path, no_core_file: bool) -> Command {
        if no_core_file {
            let mut command = self.command("prlimit", folder);
            command.args(["--core=0", program]);
            command
        } else {
            self.command(program, folder)
        }
    }

    /// The compiler of `language`, ready for its arguments.
    fn compiler(&self, language: Language, folder: &Path) -> Command {
        self.command(self.llvm.tool(language.driver()), folder)
    }

    fn write(path: &Path, text: &str) -> Result<(), RunError> {
        fs::write(path, text).map_err(|err| RunError::io(path, &err))
    }

    fn create(path: &Path) -> Result<(), RunError> {
        fs::create_dir_all(path).map_err(|err| RunError::io(path, &err))
    }

    fn copy(from: &Path, to: &Path) -> Result<(), RunError> {
        fs::copy(from, to)
            .map(drop)
            .map_err(|err| RunError::io(from, &err))
    }

    /// Runs one preparation step in `folder`, within what is left of the
    /// limit; returns its exit code, stdout and stderr.
    fn step(
        command: Command,
        folder: &Path,
        name: &str,
        deadline: Instant,
    ) -> Result<(Option<i32>, String, String), RunError> {
        match run_with_timeout(
            command,
            &folder.join(format!("{name}.out")),
            &folder.join(format!("{name}.err")),
            deadline.saturating_duration_since(Instant::now()),
        )? {
            Outcome::TimedOut => Err(RunError::CCppPrepareTimedOut),
            Outcome::TooMuchOutput => Err(RunError::PrepareTooMuchOutput),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, stdout, stderr)),
        }
    }

    /// The header of `pin` in the cache, downloaded if needed and checked
    /// against its SHA-256. `None` for a system library.
    // Book ch. 8 (hashing): the hash of the bytes on disk is compared on
    // every use, not only after the download.
    fn header(&self, pin: &Pin, deadline: Instant) -> Result<Option<PathBuf>, RunError> {
        let (Some(url), Some(sha256), Some(header)) = (&pin.url, &pin.sha256, &pin.header) else {
            return Ok(None);
        };
        let folder = self
            .cache
            .join("pins")
            .join(format!("{}-{}", pin.name, pin.version));
        let file = folder.join(header);
        if !file.is_file() {
            Self::create(&folder)?;
            let part = folder.join(format!("{header}.{}", std::process::id()));
            let mut curl = self.command("curl", &folder);
            curl.args(["-fsSL", "--retry", "3", "-o"])
                .arg(&part)
                .arg(url);
            let (code, _, stderr) = Self::step(curl, &folder, "curl", deadline)?;
            if code != Some(0) {
                return Err(RunError::CCpp(format!(
                    "the download of the pin `{}` failed: {}",
                    pin.name,
                    stderr.trim()
                )));
            }
            fs::rename(&part, &file).map_err(|err| RunError::io(&file, &err))?;
        }
        let bytes = fs::read(&file).map_err(|err| RunError::io(&file, &err))?;
        let found = hex_sha256(&bytes);
        if found != *sha256 {
            // Removed so that the next run downloads it again.
            fs::remove_file(&file).map_err(|err| RunError::io(&file, &err))?;
            return Err(RunError::CCpp(format!(
                "the pin `{}` {} has the SHA-256 {found}, not the {sha256} of pins.toml",
                pin.name, pin.version
            )));
        }
        Ok(Some(file))
    }

    /// Libpq's flags, as the shell of a reader would expand them.
    fn libpq_flags(&self, deadline: Instant) -> Result<Vec<String>, RunError> {
        let mut pkg_config = self.command("pkg-config", &self.root);
        pkg_config.args(["--cflags", "--libs", "libpq"]);
        let (code, stdout, stderr) = Self::step(pkg_config, &self.root, "pkg-config", deadline)?;
        if code == Some(0) {
            Ok(stdout.split_whitespace().map(str::to_string).collect())
        } else {
            Err(RunError::CCpp(format!("pkg-config: {}", stderr.trim())))
        }
    }

    /// The `clang-format` check of one example.
    fn format_check(
        &self,
        prepared: &Prepared,
        deadline: Instant,
    ) -> Result<Option<Finding>, RunError> {
        let style = format!("--style=file:{}", self.root.join(".clang-format").display());
        let mut format = self.command(self.llvm.tool("clang-format"), &prepared.folder);
        format
            .args(["--dry-run", "--Werror", &style])
            .arg(&prepared.plan.command.file);
        let (code, _, stderr) = Self::step(format, &prepared.folder, "format", deadline)?;
        Ok((code != Some(0)).then_some(Finding {
            why: "`clang-format` with the committed .clang-format would change the file",
            output: stderr,
        }))
    }

    /// Builds the program of one running example, or takes it from the
    /// cache, and puts it in the example's folder.
    fn build(
        &self,
        index: usize,
        example: &Example,
        prepared: &Prepared,
        key: &str,
        deadline: Instant,
    ) -> Result<Option<Finding>, RunError> {
        let program = prepared.plan.command.mode.program();
        let built = self.cache.join("builds").join(key);
        if !built.join("app").is_file() {
            // Built aside and renamed at the end, so that another run never
            // sees half a build.
            let staging = self
                .cache
                .join("builds")
                .join(format!("tmp-{}-{index}-{key}", std::process::id()));
            Self::create(&staging.join("include"))?;
            Self::write(&staging.join(&example.file_name), &example.code)?;
            let headers = prepared.folder.join("include");
            for entry in fs::read_dir(&headers).map_err(|err| RunError::io(&headers, &err))? {
                let entry = entry.map_err(|err| RunError::io(&headers, &err))?;
                Self::copy(
                    &entry.path(),
                    &staging.join("include").join(entry.file_name()),
                )?;
            }
            let mut compile = self.compiler(prepared.plan.language, &staging);
            compile
                .args(&prepared.args)
                .arg(self.root.join("linebuf.o"));
            let (code, stdout, stderr) = Self::step(compile, &staging, "build", deadline)?;
            if code != Some(0) {
                fs::remove_dir_all(&staging).map_err(|err| RunError::io(&staging, &err))?;
                return Ok(Some(Finding {
                    why: "the build failed",
                    output: format!("{stdout}{stderr}"),
                }));
            }
            Self::write(&staging.join("build.err"), &stderr)?;
            // The cache always names the program `app`.
            fs::rename(staging.join(program), staging.join("app"))
                .map_err(|err| RunError::io(&staging, &err))?;
            // Another run may have put the same build there first.
            if fs::rename(&staging, &built).is_err() {
                fs::remove_dir_all(&staging).map_err(|err| RunError::io(&staging, &err))?;
            }
        }
        // The saved warnings, so a warm run judges them as a cold one did.
        let warnings = built.join("build.err");
        let warnings =
            fs::read_to_string(&warnings).map_err(|err| RunError::io(&warnings, &err))?;
        if prepared.plan.no_warnings && !warnings.trim().is_empty() {
            return Ok(Some(Finding {
                why: "the build has warnings, which only the first C island may have",
                output: warnings,
            }));
        }
        Self::copy(&built.join("app"), &prepared.folder.join(program))?;
        Ok(None)
    }

    /// Checks and builds every example, one thread per CPU.
    // Book ch. 16 (threads): `thread::scope` lets the threads borrow `self`
    // and the examples, and waits for all of them. An atomic counter hands
    // the next example to whichever thread is free.
    fn check_and_build(
        &self,
        examples: &[(usize, &Example)],
        keys: &HashMap<usize, String>,
        deadline: Instant,
    ) -> Result<Vec<(usize, Finding)>, RunError> {
        let next = AtomicUsize::new(0);
        let workers = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            let threads: Vec<_> = (0..workers.min(examples.len()))
                .map(|_| {
                    scope.spawn(|| {
                        let mut findings = Vec::new();
                        while let Some((index, example)) =
                            examples.get(next.fetch_add(1, Ordering::Relaxed))
                        {
                            let prepared = &self.prepared[index];
                            let mut finding = if prepared.plan.formatted {
                                self.format_check(prepared, deadline)?
                            } else {
                                None
                            };
                            if finding.is_none() && prepared.plan.command.mode.runs() {
                                finding =
                                    self.build(*index, example, prepared, &keys[index], deadline)?;
                            }
                            findings.extend(finding.map(|finding| (*index, finding)));
                        }
                        Ok::<_, RunError>(findings)
                    })
                })
                .collect();
            let mut all = Vec::new();
            for thread in threads {
                all.extend(thread.join().expect("a build thread panicked")?);
            }
            Ok(all)
        })
    }

    /// The process of one example: its program, or for the two modes
    /// without one, the compiler or clang-tidy.
    fn process(&self, prepared: &Prepared) -> Command {
        let folder = &prepared.folder;
        let command = &prepared.plan.command;
        // Only Linux has `prlimit`; the examples need Linux anyway.
        let limit = cfg!(target_os = "linux");
        // Book ch. 6 (`match`): one command line per mode.
        let mut process = match &command.mode {
            Mode::Compile => {
                let mut compile = self.compiler(prepared.plan.language, folder);
                compile.args(&prepared.args);
                compile
            }
            Mode::Tidy { checks } => {
                let mut tidy = self.command(self.llvm.tool("clang-tidy"), folder);
                // `--config={}`: no `.clang-tidy` file of the machine is read.
                tidy.arg(format!("--checks={checks}"))
                    .args(["--config={}", &command.file, "--"])
                    .args(prepared.plan.language.compiler_words());
                tidy
            }
            Mode::Valgrind => {
                let mut valgrind = self.program_command("valgrind", folder, limit);
                valgrind.args(["--leak-check=full", "--error-exitcode=1", "./app"]);
                valgrind
            }
            // The name the program sees is the one of the command.
            Mode::Sanitized | Mode::Optimized | Mode::Race | Mode::Test => {
                self.program_command(&format!("./{}", command.mode.program()), folder, limit)
            }
        };
        if command.mode.runs() {
            for (name, value) in SANITIZER_OPTIONS {
                process.env(name, value);
            }
            if let Some((name, value)) = &command.env {
                // Added after the fixed options: the later value wins.
                let fixed = SANITIZER_OPTIONS.iter().find(|(fixed, _)| fixed == name);
                let value = match fixed {
                    Some((_, fixed)) => format!("{fixed}:{value}"),
                    None => value.clone(),
                };
                process.env(name, value);
            }
        }
        process
    }

    /// The compiler arguments of an example's build, without the shim.
    fn build_args(plan: &Plan, libpq: &[String]) -> Vec<String> {
        let command = &plan.command;
        let owned = |words: &[&str]| {
            words
                .iter()
                .map(|word| word.to_string())
                .collect::<Vec<_>>()
        };
        let mut args = owned(plan.language.standard());
        args.extend(owned(&["-Wall", "-Wextra"]));
        args.extend(owned(command.mode.flags()));
        args.extend(command.extra.iter().cloned());
        args.extend(owned(&["-o", command.mode.program(), &command.file]));
        if command.libpq {
            args.extend_from_slice(libpq);
        }
        args
    }

    fn paths(&self) -> Paths {
        // A tool may print a folder as given or with its links resolved.
        let mut roots: Vec<String> = [&self.root, &self.cache]
            .into_iter()
            .flat_map(|folder| [Some(folder.clone()), fs::canonicalize(folder).ok()])
            .flatten()
            .map(|folder| folder.display().to_string())
            .filter(|folder| !folder.is_empty())
            .collect();
        // The longest first, for a folder inside another one.
        roots.sort_by_key(|root| std::cmp::Reverse(root.len()));
        roots.dedup();
        Paths {
            llvm: Some(self.llvm.root.display().to_string()),
            roots,
        }
    }
}

// Book ch. 18 (trait objects): `CCppRunner` is one more `Box<dyn Runner>`;
// the loop of `run` does not change for C and C++.
impl Runner for CCppRunner {
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::CCpp)
    }

    fn check_toolchain(&self) -> Result<(), RunError> {
        let pins = pins()?;
        let llvm = self.locate()?;
        // A folder that exists, for a command that reads nothing from it.
        let here = env::temp_dir();
        let query = |program: &Path, args: &[&str]| -> Result<String, RunError> {
            let mut command = environment(child::command(program, &[]), &llvm, &here, &here);
            let output = command
                .args(args)
                .current_dir(&here)
                .output()
                .map_err(|err| Self::missing(format!("`{}`: {err}", program.display())))?;
            Ok(String::from_utf8_lossy(&output.stdout).into_owned())
        };
        let found = [
            query(&llvm.tool("clang"), &["--version"])?,
            query(&llvm.tool("clang-format"), &["--version"])?,
            query(&llvm.tool("clang-tidy"), &["--version"])?,
            query(Path::new("valgrind"), &["--version"])?,
            query(Path::new("pkg-config"), &["--modversion", "libpq"])?,
        ];
        let [clang, clang_format, clang_tidy, valgrind, libpq] = &found;
        check_versions(
            &pins.toolchain,
            cfg!(all(target_os = "linux", target_arch = "x86_64")),
            &Found {
                clang,
                clang_format,
                clang_tidy,
                valgrind,
                libpq,
            },
        )
        .map_err(Self::missing)
    }

    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        // Every example is checked before anything is downloaded or built.
        let plans = examples
            .iter()
            .map(|(index, example)| {
                Ok((*index, plan(example, &pins.table, self.database.is_some())?))
            })
            .collect::<Result<HashMap<usize, Plan>, RunError>>()?;
        self.llvm = self.locate()?;
        let deadline = Instant::now() + PREPARE_LIMIT;
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        for folder in ["home", "tmp"] {
            Self::create(&self.root.join(folder))?;
        }
        Self::create(&self.cache.join("builds"))?;
        Self::write(&self.root.join(".clang-format"), CLANG_FORMAT)?;
        Self::write(&self.root.join("linebuf.c"), LINEBUF_C)?;
        let mut shim = self.compiler(Language::C, &self.root);
        shim.args(["-std=c23", "-O2", "-c", "linebuf.c", "-o", "linebuf.o"]);
        let (code, _, stderr) = Self::step(shim, &self.root, "linebuf", deadline)?;
        if code != Some(0) {
            return Err(RunError::CCpp(format!("linebuf.c: {}", stderr.trim())));
        }
        let libpq = if plans.values().any(|plan| plan.command.libpq) {
            self.libpq_flags(deadline)?
        } else {
            Vec::new()
        };
        let mut keys = HashMap::new();
        for (index, example) in examples {
            let plan = plans[index].clone();
            let folder = self.root.join(format!("ex-{index}"));
            Self::create(&folder.join("include"))?;
            Self::write(&folder.join(&example.file_name), &example.code)?;
            let mut headers = Vec::new();
            for dep in &example.deps {
                // `plan` checked that every dep is a pin.
                let pin = &pins.table[dep];
                // A system library has neither a file nor a header name.
                if let (Some(file), Some(name)) = (self.header(pin, deadline)?, &pin.header) {
                    Self::copy(&file, &folder.join("include").join(name))?;
                    headers.push((name.clone(), pin.sha256.clone().unwrap_or_default()));
                }
            }
            let args = Self::build_args(&plan, &libpq);
            let headers: Vec<(&str, &str)> = headers
                .iter()
                .map(|(name, sha256)| (name.as_str(), sha256.as_str()))
                .collect();
            let key = cache_key(
                &format!("{TOOLCHAIN_TOML}{}", plan.language.driver()),
                &args,
                &example.file_name,
                &example.code,
                &headers,
            );
            keys.insert(*index, key);
            self.prepared
                .insert(*index, Prepared { plan, folder, args });
        }
        let findings = self.check_and_build(examples, &keys, deadline)?;
        self.findings.extend(findings);
        Ok(())
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let prepared = self
            .prepared
            .get(&index)
            .ok_or_else(|| RunError::CCpp(format!("example {index} was not prepared")))?;
        let paths = self.paths();
        let file = &example.file_name;
        // A build or a check writes its own output; a running program's lines
        // are its own, apart from the reports.
        let source = if prepared.plan.command.mode.runs() {
            Source::Program
        } else {
            Source::Tool
        };
        let recorded = compared(&normalize_output(&example.expected, file, &paths, source));
        if let Some(finding) = self.findings.get(&index) {
            return Ok(Verdict::Mismatch {
                code: None,
                expected_exit: Exit::Any,
                expected: recorded,
                actual: compared(&normalize_output(
                    &finding.output,
                    file,
                    &paths,
                    Source::Tool,
                )),
                stderr: finding.why.to_string(),
            });
        }
        let mut process = self.process(prepared);
        // Book ch. 8 (strings): the database is named by the example's
        // index, so two examples never share one.
        let database = match (&self.database, prepared.plan.database) {
            (Some(admin), true) => {
                let name = database_name(index);
                let url = database_url(admin, &name).ok_or_else(|| {
                    RunError::Database("DATABASE_URL is not a postgres:// URL".to_string())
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
        // Valgrind reports while the program runs: both go to one file, in
        // the order a terminal shows them.
        let outcome = if prepared.plan.command.mode == Mode::Valgrind {
            run_in_group(process, &dir.join("stdout"), timeout).map(|outcome| (outcome, None))
        } else {
            run_reporting_signal(process, &dir.join("stdout"), &dir.join("stderr"), timeout)
        };
        if let Some((admin, name)) = database {
            psql(
                admin,
                &[format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")],
            )?;
        }
        let (outcome, signal) = outcome?;
        Ok(judge(
            outcome,
            &recorded,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                read(
                    &prepared.plan.command.mode,
                    End { code, signal },
                    &normalize_output(stdout, file, &paths, source),
                    &normalize_output(stderr, file, &paths, source),
                    &recorded,
                )
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt;

    use lambdaria_shared::content::Lang;

    use super::*;
    use crate::run::{TIMEOUT, collect};

    fn example(lang: &str, file: &str, command: Option<&str>, deps: &[&str]) -> Example {
        Example {
            kind: RunnerKind::Track(Track::CCpp),
            lang: lang.to_string(),
            path: PathBuf::from("pt.md"),
            master: "c-cpp/c-tooling/01-a".to_string(),
            line: 3,
            file_name: file.to_string(),
            code: "int main(void) {}\n".to_string(),
            expected: "hi\n".to_string(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    const CC: &str = "clang -std=c23 -Wall -Wextra";
    const CXX: &str = "clang++ -std=c++23 -stdlib=libc++ -Wall -Wextra";

    fn parse(command: &str) -> Result<CCppCommand, RunError> {
        CCppCommand::parse(command, Language::C)
    }

    fn table() -> PinTable {
        pins().unwrap().table
    }

    fn fixture(lang: Lang) -> Vec<Example> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/c-cpp-content");
        let tree = crate::lesson::load_tree(&root).expect("the fixture loads");
        collect(&tree, lang, None)
    }

    fn temp(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("lambdaria-c-cpp-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_bundled_pins_are_complete() {
        let pins = pins().unwrap();
        let names: Vec<&String> = pins.table.keys().collect();
        assert_eq!(names, ["doctest", "httplib", "json", "libpq"]);
        assert_eq!(pins.toolchain.version, "23.1.8");
    }

    #[test]
    fn c_cpp_runner_takes_c_and_cpp_blocks() {
        let runner = CCppRunner::new(PathBuf::from("clang"), PathBuf::new());
        assert_eq!(runner.kind(), RunnerKind::Track(Track::CCpp));
        let mine: Vec<String> = fixture(Lang::En)
            .into_iter()
            .filter(|example| example.kind == runner.kind())
            .map(|example| example.lang)
            .collect();
        for lang in ["c", "cpp"] {
            assert!(mine.iter().any(|found| found == lang), "{lang}: {mine:?}");
        }
        assert_eq!(Language::from_info("c++"), Some(Language::Cpp));
        assert_eq!(Language::from_info("rust"), None);
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        let java: Vec<String> = fixture(Lang::En)
            .into_iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Java))
            .map(|example| example.file_name)
            .collect();
        assert_eq!(java, ["Total.java"]);
    }

    #[test]
    fn variant_of_core_file_is_collected() {
        assert!(fixture(Lang::Pt).iter().any(|example| {
            example.master.starts_with("core/")
                && example.kind == RunnerKind::Track(Track::CCpp)
                && example.file_name == "total.cpp"
        }));
    }

    #[test]
    fn varies_entry_matches_c_cpp_track() {
        let text = "[[examples]]\nmaster = \"c-cpp/c-tooling/01-a\"\nfile = \"a.c\"\ntrack = \"c-cpp\"\nreason = \"why\"\n";
        let list = crate::varies::VariesList::parse(Path::new("v.toml"), text).unwrap();
        assert_eq!(list.reason(&example("c", "a.c", None, &[])), Some("why"));
    }

    #[test]
    fn extension_must_match_info_string() {
        for (lang, file) in [("c", "a.cpp"), ("cpp", "a.c"), ("c", "a.h"), ("c", "1a.c")] {
            assert!(
                matches!(
                    plan(&example(lang, file, None, &[]), &table(), false),
                    Err(RunError::BadCCppExample { .. })
                ),
                "{lang} {file}"
            );
        }
        for (lang, file) in [("c", "a.c"), ("cpp", "a.cpp"), ("c++", "a_1.cpp")] {
            plan(&example(lang, file, None, &[]), &table(), false).unwrap();
        }
    }

    #[test]
    fn command_shapes_are_parsed() {
        let mode = |text: String| parse(&text).unwrap().mode;
        assert_eq!(
            mode(format!(
                "{CC} -g -fsanitize=address,undefined -o app a.c && ./app"
            )),
            Mode::Sanitized
        );
        assert_eq!(mode(format!("{CC} -o app a.c")), Mode::Compile);
        assert_eq!(
            mode(format!("{CC} -O2 -o app a.c && ./app")),
            Mode::Optimized
        );
        assert_eq!(
            mode(format!(
                "{CC} -g -fsanitize=thread -pthread -o app a.c && ./app"
            )),
            Mode::Race
        );
        assert_eq!(
            mode(format!(
                "{CC} -g -O0 -o app a.c && valgrind --leak-check=full --error-exitcode=1 ./app"
            )),
            Mode::Valgrind
        );
        assert_eq!(
            mode("clang-tidy --checks='-*,bugprone-*' a.c -- clang -std=c23".to_string()),
            Mode::Tidy {
                checks: "-*,bugprone-*".to_string()
            }
        );
        let test = CCppCommand::parse(
            &format!("{CXX} -g -fsanitize=address,undefined -I include -o tests a.cpp && ./tests"),
            Language::Cpp,
        )
        .unwrap();
        assert_eq!(test.mode, Mode::Test);
        assert_eq!(test.extra, ["-I", "include"]);
        let pq = parse(&format!(
            "{CC} -o app a.c $(pkg-config --cflags --libs libpq)"
        ))
        .unwrap();
        assert!(pq.libpq);
        let hardened = CCppCommand::parse(
            &format!(
                "{CXX} -D_LIBCPP_HARDENING_MODE=_LIBCPP_HARDENING_MODE_FAST -D_FORTIFY_SOURCE=3 -Werror -o app a.cpp"
            ),
            Language::Cpp,
        )
        .unwrap();
        assert_eq!(hardened.mode, Mode::Compile);
        assert_eq!(hardened.extra.len(), 3);
    }

    #[test]
    fn unknown_command_or_flag_is_an_error() {
        for command in [
            "gcc -std=c23 -Wall -Wextra -o app a.c".to_string(),
            "clang -Wall -Wextra -o app a.c".to_string(),
            format!("{CC} -O3 -o app a.c && ./app"),
            format!("{CC} -g -o app a.c"),
            format!("{CC} -include /etc/passwd -o app a.c"),
            format!("{CC} -I /usr -o app a.c"),
            format!("{CC} -o app a.c && ./app"),
            format!("{CC} -O2 -o app a.c"),
            format!("{CC} -O2 -o app a.c && ./app; env"),
            format!("{CC} -o app a.c -lm"),
            format!("{CC} -o tests a.c && ./tests"),
            format!("{CXX} -o app a.c"),
            "clang-tidy a.c -- clang -std=c23".to_string(),
            "clang-tidy --checks=x a.c -- clang -std=c17".to_string(),
            "make".to_string(),
        ] {
            assert!(
                matches!(parse(&command), Err(RunError::BadCCppCommand { .. })),
                "{command}"
            );
        }
    }

    #[test]
    fn default_command_is_sanitized_run() {
        for (lang, file, start) in [("c", "a.c", CC), ("cpp", "a.cpp", CXX)] {
            let plan = plan(&example(lang, file, None, &[]), &table(), false).unwrap();
            assert_eq!(plan.command.mode, Mode::Sanitized);
            assert_eq!(
                CCppCommand::default_text(plan.language, file),
                format!("{start} -g -fsanitize=address,undefined -o app {file} && ./app")
            );
        }
    }

    #[test]
    fn command_file_must_match_heading() {
        let command = format!("{CC} -o app b.c");
        assert!(matches!(
            plan(&example("c", "a.c", Some(&command), &[]), &table(), false),
            Err(RunError::BadCCppCommand { .. })
        ));
    }

    #[test]
    fn test_mode_needs_doctest_and_tests_binary() {
        let command =
            format!("{CXX} -g -fsanitize=address,undefined -I include -o tests a.cpp && ./tests");
        assert!(
            plan(
                &example("cpp", "a.cpp", Some(&command), &[]),
                &table(),
                false
            )
            .is_err()
        );
        plan(
            &example("cpp", "a.cpp", Some(&command), &["doctest"]),
            &table(),
            false,
        )
        .unwrap();
        let app = command.replace("-o tests", "-o app");
        assert!(
            plan(
                &example("cpp", "a.cpp", Some(&app), &["doctest"]),
                &table(),
                false
            )
            .is_err()
        );
    }

    #[test]
    fn deps_must_be_pin_names() {
        assert!(matches!(
            plan(&example("c", "a.c", None, &["boost"]), &table(), false),
            Err(RunError::UnknownCCppPin { .. })
        ));
        // A pin with no command would add flags the reader cannot see.
        assert!(matches!(
            plan(&example("c", "a.c", None, &["json"]), &table(), false),
            Err(RunError::BadCCppExample { .. })
        ));
    }

    #[test]
    fn libpq_flags_need_libpq_dep() {
        let command = format!("{CC} -o app a.c $(pkg-config --cflags --libs libpq)");
        assert!(matches!(
            plan(&example("c", "a.c", Some(&command), &[]), &table(), true),
            Err(RunError::BadCCppCommand { .. })
        ));
        plan(
            &example("c", "a.c", Some(&command), &["libpq"]),
            &table(),
            true,
        )
        .unwrap();
    }

    #[test]
    fn libpq_dep_needs_database_url() {
        let command = format!("{CC} -o app a.c $(pkg-config --cflags --libs libpq)");
        let example = example("c", "a.c", Some(&command), &["libpq"]);
        assert!(matches!(
            plan(&example, &table(), false),
            Err(RunError::NoDatabase { .. })
        ));
    }

    #[test]
    fn env_prefix_must_be_on_the_list() {
        let build = format!("{CC} -g -fsanitize=address,undefined -o app a.c");
        let command = parse(&format!("{build} && ASAN_OPTIONS=detect_leaks=0 ./app")).unwrap();
        assert_eq!(
            command.env,
            Some(("ASAN_OPTIONS".to_string(), "detect_leaks=0".to_string()))
        );
        let valgrind = format!(
            "{CC} -g -O0 -o app a.c && MALLOC_PERTURB_=1 valgrind --leak-check=full \
             --error-exitcode=1 ./app"
        );
        assert!(parse(&valgrind).unwrap().env.is_some());
        for bad in [
            format!("{build} && LD_PRELOAD=x.so ./app"),
            format!("{build} && ASAN_OPTIONS='a b' ./app"),
            format!("{build} && ASAN_OPTIONS=log_path=/tmp/x ./app"),
            format!("MALLOC_PERTURB_=1 {CC} -o app a.c"),
        ] {
            assert!(parse(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn variable_before_the_compiler_is_rejected_with_the_correct_form() {
        for command in [
            format!(
                "ASAN_OPTIONS=detect_leaks=0 {CC} -g -fsanitize=address,undefined -o app a.c && ./app"
            ),
            format!(
                "MALLOC_PERTURB_=1 {CC} -g -O0 -o app a.c && valgrind --leak-check=full --error-exitcode=1 ./app"
            ),
        ] {
            let error = parse(&command).unwrap_err().to_string();
            assert!(error.contains("<build> && VAR=x ./app"), "{error}");
        }
    }

    #[test]
    fn only_the_program_gets_no_core_file() {
        let runner = CCppRunner::new(PathBuf::from("clang"), PathBuf::new());
        let command = runner.program_command("./app", Path::new("."), true);
        assert_eq!(command.get_program(), "prlimit");
        let args: Vec<_> = command.get_args().collect();
        assert_eq!(args, ["--core=0", "./app"]);
    }

    #[test]
    fn inherited_compiler_and_sanitizer_variables_are_removed() {
        // Cargo sets `CARGO_MANIFEST_DIR` for this process: it stands for a
        // secret, or a `CFLAGS`, that must not reach an example.
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let dir = temp("environment");
        let llvm = Llvm { root: dir.clone() };
        let mut command = environment(child::command("env", &[]), &llvm, &dir, &dir);
        let output = command.output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        let mut names: Vec<&str> = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, _)| name)
            .collect();
        names.sort_unstable();
        assert_eq!(
            names,
            ["HOME", "LC_ALL", "LD_LIBRARY_PATH", "PATH", "TMPDIR", "TZ"]
        );
        fs::remove_dir_all(dir).unwrap();
    }

    fn reading(mode: Mode, code: i32, stdout: &str, stderr: &str, recorded: &str) -> Reading {
        let end = End {
            code: Some(code),
            signal: None,
        };
        read(&mode, end, stdout, stderr, recorded)
    }

    #[test]
    fn sanitizer_report_includes_stderr_and_nonzero_exit() {
        let report = "a.c:3:5: runtime error: signed integer overflow";
        let read = reading(Mode::Sanitized, 1, "", report, report);
        assert_eq!(read.actual, report);
        assert!(read.ends_as_recorded);
        assert!(!reading(Mode::Sanitized, 0, "", report, report).ends_as_recorded);
        // Without a report in the record, stderr is not compared.
        let read = reading(Mode::Sanitized, 0, "hi\n", "noise", "hi");
        assert_eq!(read.actual, "hi");
        assert!(read.ends_as_recorded);
        let read = reading(Mode::Sanitized, 3, "hi\n", "", "hi\nexit status 3");
        assert_eq!(read.actual, "hi\nexit status 3");
        assert!(read.ends_as_recorded);
    }

    #[test]
    fn compile_mode_exit_code_follows_recorded_output() {
        let error = "a.c:1:1: error: use of undeclared identifier 'x'";
        assert!(reading(Mode::Compile, 1, "", error, error).ends_as_recorded);
        assert!(!reading(Mode::Compile, 0, "", error, error).ends_as_recorded);
        let warning = "a.c:1:1: warning: unused variable 'x'";
        assert!(reading(Mode::Compile, 0, "", warning, warning).ends_as_recorded);
        // A clean build shows nothing: this mode is for diagnostics.
        assert!(!reading(Mode::Compile, 0, "", "", "").ends_as_recorded);
    }

    #[test]
    fn signal_death_records_bash_line_and_code() {
        let end = End {
            code: None,
            signal: Some(11),
        };
        let recorded = "before\nSegmentation fault";
        let read = read(&Mode::Optimized, end, "before\n", "", recorded);
        assert_eq!(read.actual, recorded);
        assert_eq!(read.expected_exit, Exit::Code(139));
        assert!(read.ends_as_recorded);
        assert_eq!(signal_line(6), "Aborted");
    }

    #[test]
    fn build_cache_key_covers_toolchain_command_source_and_headers() {
        let args = |arg: &str| vec![arg.to_string()];
        let base = cache_key("23", &args("-O2"), "a.c", "code", &[("json.hpp", "1")]);
        assert_eq!(
            base,
            cache_key("23", &args("-O2"), "a.c", "code", &[("json.hpp", "1")])
        );
        for other in [
            cache_key("24", &args("-O2"), "a.c", "code", &[("json.hpp", "1")]),
            cache_key("23", &args("-O0"), "a.c", "code", &[("json.hpp", "1")]),
            cache_key("23", &args("-O2"), "b.c", "code", &[("json.hpp", "1")]),
            cache_key("23", &args("-O2"), "a.c", "code2", &[("json.hpp", "1")]),
            cache_key("23", &args("-O2"), "a.c", "code", &[("json.hpp", "2")]),
            cache_key("23", &args("-O2"), "a.c", "code", &[]),
        ] {
            assert_ne!(base, other);
        }
    }

    #[test]
    fn pin_checksum_mismatch_is_an_error() {
        let cache = temp("pin");
        let runner = CCppRunner::new(PathBuf::from("clang"), cache.clone());
        let pin = &table()["json"];
        let folder = cache.join("pins").join(format!("json-{}", pin.version));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("json.hpp"), "not the header").unwrap();
        let error = runner.header(pin, Instant::now() + TIMEOUT).unwrap_err();
        assert!(error.to_string().contains("`json`"), "{error}");
        assert!(!folder.join("json.hpp").exists());
        fs::remove_dir_all(cache).unwrap();
    }

    fn versions(clang: &str, valgrind: &str, libpq: &str, linux: bool) -> Result<(), String> {
        check_versions(
            &pins().unwrap().toolchain,
            linux,
            &Found {
                clang,
                clang_format: "clang-format version 23.1.8",
                clang_tidy: "LLVM (http://llvm.org/):\n  LLVM version 23.1.8\n",
                valgrind,
                libpq,
            },
        )
    }

    #[test]
    fn missing_or_wrong_toolchain_is_an_error() {
        let clang = "clang version 23.1.8 (https://github.com/llvm/llvm-project)";
        versions(clang, "valgrind-3.22.0", "16.9", true).unwrap();
        assert!(versions("clang version 23.1.80", "valgrind-3.22.0", "16.9", true).is_err());
        assert!(versions("clang version 18.1.3", "valgrind-3.22.0", "16.9", true).is_err());
        assert!(versions(clang, "valgrind-3.18.1", "16.9", true).is_err());
        assert!(versions(clang, "valgrind-3.22.0", "14.2", true).is_err());
        assert!(versions(clang, "valgrind-3.22.0", "16.9", false).is_err());
        let runner = CCppRunner::new(PathBuf::from("/no/such/clang"), PathBuf::new());
        assert!(matches!(
            runner.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::CCpp,
                ..
            })
        ));
    }

    /// An install whose "compiler" takes a second and writes a script as
    /// the program.
    fn fake_llvm(dir: &Path) -> PathBuf {
        let bin = dir.join("llvm/bin");
        fs::create_dir_all(&bin).unwrap();
        let clang = "#!/bin/sh\n\
            out=\n\
            while [ $# -gt 0 ]; do\n\
            \x20 if [ \"$1\" = -o ]; then out=$2; shift; fi\n\
            \x20 shift\n\
            done\n\
            sleep 1\n\
            printf '#!/bin/sh\\necho hi\\n' > \"$out\"\n\
            chmod +x \"$out\"\n";
        for (name, script) in [("clang", clang), ("clang-format", "#!/bin/sh\nexit 0\n")] {
            let path = bin.join(name);
            fs::write(&path, script).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        bin.join("clang")
    }

    #[test]
    fn timeout_applies_to_run_not_build() {
        let dir = temp("timeout");
        let mut runner = CCppRunner::new(fake_llvm(&dir), dir.join("cache"));
        let example = example("c", "a.c", None, &[]);
        runner.prepare(&[(0, &example)], &dir.join("work")).unwrap();
        let run = dir.join("run");
        fs::create_dir_all(&run).unwrap();
        // The build took a second; the run has half a second and fits.
        let verdict = runner.run(0, &example, &run, Duration::from_millis(500));
        assert_eq!(verdict, Ok(Verdict::Match));
        fs::remove_dir_all(dir).unwrap();
    }
}
