//! The Go runner (ADR 034, "Go"): every Go example runs on the pinned Go
//! toolchain, inside one copy of the pinned module of
//! `crates/content/data/go-examples/`.
//!
//! - **The toolchain.** The `toolchain` line of `go.mod` pins the exact
//!   release (`go1.27.5`). Every `go` command runs with `GOTOOLCHAIN=local`,
//!   so nothing downloads another toolchain in the middle of a run.
//! - **The pins.** `go.mod` requires every pinned module at an exact
//!   version and `go.sum` holds the hash of each one; `pins.toml` maps each
//!   pin name to the import paths it allows. `prepare` runs one
//!   `go mod download` per run, then every command runs with `GOPROXY=off`.
//!   An import check keeps each example to the modules of its own pins.
//! - **The checks.** Every file must be `gofmt`-formatted, and the examples
//!   outside `go/go-fundamentals` must pass `go vet`; both run once over the
//!   whole set in `prepare`.
//! - **The command** (`files.command`) decides the mode: run, compile
//!   error, vet, escape analysis, test, race or benchmark; see
//!   `GoCommand::parse` for the shapes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;

use super::RunnerKind;
use regex::Regex;
use serde::Deserialize;

use crate::error::RunError;

use super::rust::member_name;
use super::{
    Example, Outcome, Reading, Runner, Verdict, database_name, database_url, judge, normalize,
    psql, run_with_timeout,
};

/// The pin table: the module, the language version, the toolchain and
/// every pinned module at an exact version.
pub const GO_MOD: &str = include_str!("../../data/go-examples/go.mod");

/// The committed checksums of every module in the build list.
pub const GO_SUM: &str = include_str!("../../data/go-examples/go.sum");

/// One blank import per pin, behind `//go:build pins`, so `go mod tidy`
/// keeps every pin.
pub const PINS_GO: &str = include_str!("../../data/go-examples/pins.go");

/// The pin names and the import paths each one allows.
pub const PINS_TOML: &str = include_str!("../../data/go-examples/pins.toml");

/// How long `go mod download`, `go clean -testcache`, the batch `gofmt`
/// and the batch `go vet` of a run may take together. Only the program's
/// run counts against an example's timeout.
pub const PREPARE_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The pin whose examples get a fresh database.
pub const PGX_PIN: &str = "pgx";

/// The environment variables a command may set before `go`
/// (`GOTRACEBACK=all go run dump.go`), one at most.
pub const ENV_PREFIXES: [&str; 5] = ["GODEBUG", "GOGC", "GOMEMLIMIT", "GOMAXPROCS", "GOTRACEBACK"];

/// The island whose examples skip `go vet` (the first one, before the
/// lessons that teach it).
pub const NO_VET_ISLAND: &str = "go/go-fundamentals/";

/// The variable that names the cache folder.
pub const CACHE_VAR: &str = "LAMBDARIA_GO_EXAMPLES_CACHE";

/// The operating systems the `go` command knows as file name suffixes
/// (`x_linux.go`): such a file builds only there.
const KNOWN_OS: [&str; 18] = [
    "aix",
    "android",
    "darwin",
    "dragonfly",
    "freebsd",
    "hurd",
    "illumos",
    "ios",
    "js",
    "linux",
    "nacl",
    "netbsd",
    "openbsd",
    "plan9",
    "solaris",
    "wasip1",
    "windows",
    "zos",
];

/// The architectures the `go` command knows as file name suffixes
/// (`x_arm64.go`).
const KNOWN_ARCH: [&str; 24] = [
    "386",
    "amd64",
    "amd64p32",
    "arm",
    "armbe",
    "arm64",
    "arm64be",
    "loong64",
    "mips",
    "mipsle",
    "mips64",
    "mips64le",
    "mips64p32",
    "mips64p32le",
    "ppc",
    "ppc64",
    "ppc64le",
    "riscv",
    "riscv64",
    "s390",
    "s390x",
    "sparc",
    "sparc64",
    "wasm",
];

/// The build and module caches: `$LAMBDARIA_GO_EXAMPLES_CACHE` when set
/// (the `content` workflow sets it to the folder it caches), otherwise a
/// folder in the system's temporary folder. It is kept after a run, so the
/// next run rebuilds only what changed. Go's caches are safe for two runs
/// at once.
pub fn cache_dir() -> PathBuf {
    match env::var_os(CACHE_VAR) {
        Some(dir) => PathBuf::from(dir),
        None => env::temp_dir().join("lambdaria-go-examples-cache"),
    }
}

/// The pin table: each pin name with the import-path prefixes it allows
/// (`"pgx"` → `github.com/jackc/pgx/v5`).
pub type PinTable = BTreeMap<String, Vec<String>>;

/// The parts of `pins.toml` the runner reads.
#[derive(Deserialize)]
struct PinsFile {
    pins: PinTable,
}

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    /// The exact toolchain, `go1.27.5`.
    pub toolchain: String,
    /// The language version of the `go` line, `1.27.0`.
    pub language: String,
    /// Every required module with its exact version.
    pub modules: BTreeMap<String, String>,
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(GO_MOD, GO_SUM, PINS_GO, PINS_TOML)
}

/// One `require` line of a `go.mod`.
struct Require {
    module: String,
    version: String,
    /// Marked `// indirect`: needed only by another module.
    indirect: bool,
}

impl Require {
    fn new(module: &str, version: &str, indirect: bool) -> Require {
        Require {
            module: module.to_string(),
            version: version.to_string(),
            indirect,
        }
    }
}

/// What `read_go_mod` finds in a `go.mod`.
#[derive(Default)]
struct GoMod {
    /// The `go` line: the language version.
    language: Option<String>,
    /// The `toolchain` line: the exact release.
    toolchain: Option<String>,
    requires: Vec<Require>,
}

/// Reads the `go`, `toolchain` and `require` lines of a `go.mod`: the
/// language version, the toolchain, and each required module with its
/// version and whether it is `// indirect`.
fn read_go_mod(go_mod: &str) -> GoMod {
    let mut found = GoMod::default();
    let mut in_block = false;
    for line in go_mod.lines() {
        let indirect = line.contains("// indirect");
        let line = line.split("//").next().unwrap_or_default().trim();
        // Book ch. 8 (strings): `split_whitespace` yields the words of the
        // line as `&str` slices into it; collecting them into a `Vec` lets
        // the `match` below look at all of them at once.
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [")"] => in_block = false,
            ["require", "("] => in_block = true,
            ["go", version] => found.language = Some(version.to_string()),
            ["toolchain", name] => found.toolchain = Some(name.to_string()),
            ["require", module, version] => {
                found.requires.push(Require::new(module, version, indirect))
            }
            [module, version] if in_block => {
                found.requires.push(Require::new(module, version, indirect))
            }
            _ => {}
        }
    }
    found
}

/// Reads `go.mod`, `go.sum`, `pins.go` and `pins.toml`, and checks that
/// they agree: an exact toolchain of the `go` line's release, every module
/// at an exact version with its hash in `go.sum`, every prefix of a pin
/// under a module `go.mod` requires directly, and one blank import in
/// `pins.go` for each pin.
pub fn parse_pins(
    go_mod: &str,
    go_sum: &str,
    pins_go: &str,
    pins_toml: &str,
) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::GoPinFile(message);
    let file: PinsFile =
        toml::from_str(pins_toml).map_err(|err| bad(format!("pins.toml: {err}")))?;
    let GoMod {
        language,
        toolchain,
        requires,
    } = read_go_mod(go_mod);
    let language = language.ok_or_else(|| bad("go.mod has no `go` line".to_string()))?;
    let toolchain = toolchain.ok_or_else(|| bad("go.mod has no `toolchain` line".to_string()))?;
    let release = Regex::new(r"^1\.(\d+)\.\d+$").expect("a valid pattern");
    let exact_toolchain = Regex::new(r"^go1\.(\d+)\.\d+$").expect("a valid pattern");
    let (Some(minor), Some(toolchain_minor)) = (
        release.captures(&language).map(|caps| caps[1].to_string()),
        exact_toolchain
            .captures(&toolchain)
            .map(|caps| caps[1].to_string()),
    ) else {
        return Err(bad(format!(
            "go.mod: `go {language}` and `toolchain {toolchain}` must be exact releases (`1.x.y`, `go1.x.y`)"
        )));
    };
    if minor != toolchain_minor {
        return Err(bad(format!(
            "go.mod: `toolchain {toolchain}` is not a release of `go {language}`"
        )));
    }
    let exact = Regex::new(r"^v\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?(\+incompatible)?$")
        .expect("a valid pattern");
    let mut modules = BTreeMap::new();
    let mut direct = BTreeSet::new();
    for Require {
        module,
        version,
        indirect,
    } in requires
    {
        if !exact.is_match(&version) {
            return Err(bad(format!(
                "go.mod: `{module}` is at `{version}`, not an exact version"
            )));
        }
        if !go_sum.contains(&format!("{module} {version} h1:")) {
            return Err(bad(format!(
                "go.sum has no hash for `{module} {version}`; run `go mod tidy`"
            )));
        }
        if !indirect {
            direct.insert(module.clone());
        }
        modules.insert(module, version);
    }
    if !pins_go.contains("//go:build pins") {
        return Err(bad(
            "pins.go must start with the build constraint `//go:build pins`".to_string(),
        ));
    }
    let blank_imports: Vec<&str> = pins_go
        .lines()
        .filter_map(|line| line.trim().strip_prefix("_ \""))
        .filter_map(|rest| rest.strip_suffix('"'))
        .collect();
    for (pin, prefixes) in &file.pins {
        if prefixes.is_empty() {
            return Err(bad(format!("pins.toml: pin `{pin}` has no import path")));
        }
        for prefix in prefixes {
            if !direct.iter().any(|module| is_under(prefix, module)) {
                return Err(bad(format!(
                    "pins.toml: pin `{pin}` allows `{prefix}`, which is not under a module go.mod requires directly"
                )));
            }
            if !blank_imports.iter().any(|path| is_under(path, prefix)) {
                return Err(bad(format!(
                    "pins.go has no blank import under `{prefix}` (pin `{pin}`)"
                )));
            }
        }
    }
    Ok(Pins {
        toolchain,
        language,
        modules,
        table: file.pins,
    })
}

/// Whether the import path `path` is `prefix` or inside it
/// (`github.com/jackc/pgx/v5/pgxpool` is under `github.com/jackc/pgx/v5`,
/// `github.com/jackc/pgx/v50` is not).
pub fn is_under(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Checks that every name of `deps` is a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownGoPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The import-path prefixes an example with `deps` may import.
// Book ch. 8 (collections): a `BTreeSet` holds each prefix once and keeps
// them sorted, so an error message lists them the same way every time.
pub fn allowed_prefixes(deps: &[String], table: &PinTable) -> BTreeSet<String> {
    // Book ch. 13 (iterators): `filter_map` looks each pin up and `flatten`
    // walks the prefixes of every pin as one sequence.
    deps.iter()
        .filter_map(|dep| table.get(dep))
        .flatten()
        .cloned()
        .collect()
}

/// Checks a Go example's file name: ASCII letters, digits and `_`, not
/// starting with `_` (the `go` command ignores such files), ending in
/// `.go`, and without a `_<GOOS>` or `_<GOARCH>` suffix, which would make
/// the file build only on that system.
pub fn check_file(file_name: &str) -> Result<(), RunError> {
    let bad = |reason: String| RunError::BadGoFile {
        file: file_name.to_string(),
        reason,
    };
    let shape = Regex::new(r"^[A-Za-z0-9][A-Za-z0-9_]*\.go$").expect("a valid pattern");
    if !shape.is_match(file_name) {
        return Err(bad(
            "the name must be ASCII letters, digits and `_`, not starting with `_`, ending in `.go`"
                .to_string(),
        ));
    }
    if let Some(suffix) = system_suffix(file_name) {
        return Err(bad(format!(
            "the suffix `_{suffix}` makes the `go` command build it only on that system; rename it"
        )));
    }
    Ok(())
}

/// The `GOOS`/`GOARCH` suffix of a file name, as the `go` command reads it:
/// after the first `_`, a last part (before `_test`) that is a known system
/// or architecture, or a system then an architecture.
fn system_suffix(file_name: &str) -> Option<String> {
    let stem = file_name.strip_suffix(".go")?;
    let stem = stem.strip_suffix("_test").unwrap_or(stem);
    let (_, after_first) = stem.split_once('_')?;
    let parts: Vec<&str> = after_first.split('_').collect();
    let last = *parts.last()?;
    let os = |part: &str| KNOWN_OS.contains(&part);
    let arch = |part: &str| KNOWN_ARCH.contains(&part);
    match parts.as_slice() {
        [.., before, last] if os(before) && arch(last) => Some(format!("{before}_{last}")),
        _ if os(last) || arch(last) => Some(last.to_string()),
        _ => None,
    }
}

/// Whether a file name is a test file (`preco_test.go`).
pub fn is_test_file(file_name: &str) -> bool {
    file_name.ends_with("_test.go")
}

/// The command of an example without `files.command`: the run shape.
pub fn default_command(file_name: &str) -> String {
    format!("go run {file_name}")
}

/// What a Go example's command does, and so what is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `go run <file>`: stdout, plus stderr when a panic, a fatal error or
    /// an `exit status N` is recorded.
    Run,
    /// `go build <file>`: the compiler's errors.
    CompileError,
    /// `go vet <file>`: vet's findings.
    Vet,
    /// `go build -gcflags=-m <file>`: the escape-analysis lines.
    Escape,
    /// `go test [-v] [-run <regexp>] <file>`: the test output.
    Test,
    /// `go run -race <file>` or `go test -race <file>`: the race report.
    Race,
    /// `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem <file>`.
    Bench,
}

/// A Go example's command, read by `parse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GoCommand {
    pub mode: Mode,
    /// The one environment assignment before `go`, if any
    /// (`("GOTRACEBACK", "all")`).
    pub env: Option<(String, String)>,
    /// The `go` command's arguments, without `go` and with the quotes of
    /// `'^$'` removed, as a shell would pass them.
    pub args: Vec<String>,
    /// The file the command names.
    pub file: String,
}

impl GoCommand {
    /// Reads `command`, which must have one of these shapes (`<file>` the
    /// heading's file), optionally after one `NAME=value` of
    /// `ENV_PREFIXES`:
    ///
    /// - `go run <file>`: run;
    /// - `go build <file>`: compile error;
    /// - `go vet <file>`: vet;
    /// - `go build -gcflags=-m <file>`: escape analysis;
    /// - `go test <file>`, `go test -v <file>`, each optionally with
    ///   `-run <regexp>` before `<file>`: test;
    /// - `go run -race <file>` or `go test -race <file>`: race;
    /// - `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem
    ///   <file>`: benchmark.
    ///
    /// A run, compile-error, vet, escape or `go run -race` file must not end
    /// in `_test.go`; a test, benchmark or `go test -race` file must.
    /// Anything else is an error: the run would not be the one the player
    /// sees.
    pub fn parse(command: &str) -> Result<GoCommand, RunError> {
        let bad = |reason: &str| RunError::BadGoCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let all: Vec<&str> = command.split_whitespace().collect();
        let (env, words) = match all.split_first() {
            Some((first, rest)) if first.contains('=') => {
                (Some(env_assignment(first).ok_or_else(|| bad(
                    "only one of GODEBUG=, GOGC=, GOMEMLIMIT=, GOMAXPROCS= or GOTRACEBACK= may come before `go`, with a plain value",
                ))?), rest)
            }
            _ => (None, all.as_slice()),
        };
        // Book ch. 6 (`match`) and ch. 19 (slice patterns): one arm per
        // shape. `["go", "run", file]` matches exactly three words and binds
        // the last; `flags @ ..` binds any number of words in the middle,
        // and a guard (`if ...`) checks what a pattern cannot, such as a
        // fixed iteration count. The arms are tried in order, so the
        // general test shape comes last.
        let (mode, file, test_file) = match words {
            ["go", "run", file] => (Mode::Run, *file, false),
            ["go", "run", "-race", file] => (Mode::Race, *file, false),
            ["go", "build", file] => (Mode::CompileError, *file, false),
            ["go", "build", "-gcflags=-m", file] => (Mode::Escape, *file, false),
            ["go", "vet", file] => (Mode::Vet, *file, false),
            ["go", "test", "-race", file] => (Mode::Race, *file, true),
            [
                "go",
                "test",
                "-run",
                none,
                "-bench",
                pattern,
                "-benchtime",
                count,
                "-benchmem",
                file,
            ] if unquote(none) == "^$" && !unquote(pattern).is_empty() => {
                if !is_fixed_count(count) {
                    return Err(bad(
                        "a benchmark needs a fixed iteration count, `-benchtime <N>x`, so the count is a fact",
                    ));
                }
                (Mode::Bench, *file, true)
            }
            ["go", "test", flags @ .., file] if test_flags_are_accepted(flags) => {
                (Mode::Test, *file, true)
            }
            [] => return Err(bad("it is empty")),
            _ if words.contains(&"-bench") => {
                return Err(bad(
                    "a benchmark runs `go test -run '^$' -bench <regexp> -benchtime <N>x -benchmem <file>`, with a fixed iteration count",
                ));
            }
            _ => return Err(bad("it is not one of the seven Go command shapes")),
        };
        if file.starts_with('-') || !file.ends_with(".go") {
            return Err(bad("it does not end with the example's `.go` file"));
        }
        if test_file && !is_test_file(file) {
            return Err(bad(
                "`go test` runs a test file: the file must end in `_test.go`",
            ));
        }
        if !test_file && is_test_file(file) {
            return Err(bad(
                "a `_test.go` file only builds under `go test`; use a test shape or rename the file",
            ));
        }
        Ok(GoCommand {
            mode,
            env,
            args: words[1..]
                .iter()
                .map(|word| unquote(word).to_string())
                .collect(),
            file: file.to_string(),
        })
    }

    /// Checks that the command's file is the heading's `file_name`.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        if self.file == file_name {
            Ok(())
        } else {
            Err(RunError::BadGoCommand {
                command: command.to_string(),
                reason: format!("`{}` is not the heading's file `{file_name}`", self.file),
            })
        }
    }

    /// Whether the run needs cgo (the race detector does).
    pub fn needs_cgo(&self) -> bool {
        self.mode == Mode::Race
    }
}

/// `word` without one pair of surrounding quotes (`'^$'` → `^$`), as a
/// shell would pass it; the runner starts `go` without a shell.
fn unquote(word: &str) -> &str {
    for quote in ['\'', '"'] {
        if let Some(inner) = word
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner;
        }
    }
    word
}

/// The name and value of `NAME=value`, if the name is one of
/// `ENV_PREFIXES` and the value is plain (letters, digits, `_ . , = : + -`).
fn env_assignment(word: &str) -> Option<(String, String)> {
    let (name, value) = word.split_once('=')?;
    let plain = Regex::new(r"^[A-Za-z0-9_.,=:+-]+$").expect("a valid pattern");
    (ENV_PREFIXES.contains(&name) && plain.is_match(value))
        .then(|| (name.to_string(), value.to_string()))
}

/// Whether `word` is a fixed iteration count, `<N>x` with N at least 1.
fn is_fixed_count(word: &str) -> bool {
    word.strip_suffix('x')
        .and_then(|n| n.parse::<u64>().ok())
        .is_some_and(|n| n > 0)
}

/// Whether `flags` are the test shape's: nothing, `-v`, `-run <regexp>` or
/// `-v -run <regexp>`.
fn test_flags_are_accepted(flags: &[&str]) -> bool {
    match flags {
        [] | ["-v"] => true,
        ["-run", pattern] | ["-v", "-run", pattern] => {
            !unquote(pattern).is_empty() && !pattern.starts_with('-')
        }
        _ => false,
    }
}

/// The import paths of a Go file: the single `import "path"` lines (with an
/// optional name, `_` or `.`) and every path of the `import ( ... )` blocks.
// Book ch. 8 (strings) and ch. 13 (iterators): regular expressions find the
// import declarations; `captures_iter` yields each match lazily, and
// `flat_map` turns each block into the paths inside it.
pub fn imports(code: &str) -> Vec<String> {
    let single = Regex::new(r#"(?m)^import[ \t]+(?:[\w.]+[ \t]+)?["`]([^"`\n]+)["`]"#)
        .expect("a valid pattern");
    let block = Regex::new(r"(?ms)^import[ \t]*\((.*?)^\)").expect("a valid pattern");
    let path = Regex::new(r#"^\s*(?:[\w.]+\s+)?["`]([^"`\n]+)["`]"#).expect("a valid pattern");
    let mut found: Vec<String> = single
        .captures_iter(code)
        .map(|caps| caps[1].to_string())
        .collect();
    found.extend(block.captures_iter(code).flat_map(|caps| {
        caps[1]
            .lines()
            .map(|line| line.split("//").next().unwrap_or_default())
            .filter_map(|line| path.captures(line).map(|found| found[1].to_string()))
            .collect::<Vec<_>>()
    }));
    found
}

/// Whether an import path is in the standard library: its first element
/// has no dot, as the `go` command decides.
pub fn is_standard(path: &str) -> bool {
    !path.split('/').next().unwrap_or_default().contains('.')
}

/// Checks every import of `code` against `allowed`: the standard library
/// and the paths under an allowed prefix pass; anything else stops the run,
/// naming the import.
pub fn check_imports(
    code: &str,
    allowed: &BTreeSet<String>,
    example: &str,
) -> Result<(), RunError> {
    for import in imports(code) {
        if is_standard(&import) || allowed.iter().any(|prefix| is_under(&import, prefix)) {
            continue;
        }
        let prefixes: Vec<&str> = allowed.iter().map(String::as_str).collect();
        let reason = if prefixes.is_empty() {
            "not in the standard library, and the example has no pins; add the pin to `deps`"
                .to_string()
        } else {
            format!(
                "not in the standard library or under the example's pins ({}); add the pin to `deps`",
                prefixes.join(", ")
            )
        };
        return Err(RunError::GoImport {
            example: example.to_string(),
            import,
            reason,
        });
    }
    Ok(())
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: GoCommand,
    /// The command as checked (`files.command`, or the default).
    pub shown: String,
    /// Whether it gets a fresh database (the `pgx` pin).
    pub database: bool,
    /// Whether `gofmt` checks it (all but a compile-error example whose
    /// recorded output is a syntax error).
    pub gofmt: bool,
    /// Whether `go vet` checks it (outside `go/go-fundamentals`, and not in
    /// vet or compile-error mode).
    pub vet: bool,
}

/// Checks one example (file name, command, pins, imports, database) and
/// says how to run it. `has_database` is whether `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem as the
// function's error, so the caller learns which example is wrong and why
// before anything is downloaded or built.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    check_file(&example.file_name)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| default_command(&example.file_name));
    let command = GoCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    check_imports(
        &example.code,
        &allowed_prefixes(&example.deps, table),
        &place,
    )?;
    let database = example.deps.iter().any(|dep| dep == PGX_PIN);
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: format!("the `{PGX_PIN}` pin"),
        });
    }
    let mode = command.mode;
    let syntax_error = mode == Mode::CompileError && example.expected.contains("syntax error");
    Ok(Plan {
        gofmt: !syntax_error,
        vet: !example.master.starts_with(NO_VET_ISLAND)
            && !matches!(mode, Mode::Vet | Mode::CompileError),
        command,
        shown,
        database,
    })
}

/// Splits the output of a batch `gofmt -l` or `go vet` over many example
/// folders into each example's lines. Both run in the runner's folder, so
/// each line starts with the example's folder (`ex-0007/preco.go:4:2: …`);
/// the folder is dropped, so it reads as the heading's file, and indented
/// lines stay with the line before. Package headers (`# …`) are skipped. A
/// line that names no example is an error: the tool failed in a way no
/// example explains.
// Book ch. 8 (hash maps): the example's index is the key, so `run` looks its
// findings up in one step; `entry(...).or_default()` creates the empty
// `String` the first time an example shows up.
pub fn split_by_example(output: &str) -> Result<HashMap<usize, String>, String> {
    let header = Regex::new(r"^ex-(\d+)/(.*)$").expect("a valid pattern");
    let mut by_example: HashMap<usize, String> = HashMap::new();
    let mut current: Option<usize> = None;
    for line in output.lines() {
        if line.trim().is_empty() || line.starts_with("# ") {
            continue;
        }
        if let Some(caps) = header.captures(line)
            && let Ok(index) = caps[1].parse::<usize>()
        {
            current = Some(index);
            let text = by_example.entry(index).or_default();
            text.push_str(&caps[2]);
            text.push('\n');
        } else if let (Some(index), true) = (current, line.starts_with(char::is_whitespace)) {
            let text = by_example.entry(index).or_default();
            text.push_str(line);
            text.push('\n');
        } else {
            return Err(output.trim().to_string());
        }
    }
    Ok(by_example)
}

/// Whether an inherited environment variable is removed before a `go`
/// command runs: every `GO*` variable (`GOFLAGS`, `GOOS`, `GOARCH`,
/// `GOEXPERIMENT`, `GODEBUG`, `GOPROXY`, …), every `CGO_*` one, anything
/// that forces colors, the inherited `DATABASE_URL`, and `LC_ALL` (it would
/// override `LANG`). `CI` and `BUILD_NUMBER` go too, so no tool switches
/// its output under CI.
pub fn is_removed(name: &str) -> bool {
    const PREFIXES: [&str; 2] = ["GO", "CGO_"];
    const NAMES: [&str; 6] = [
        "FORCE_COLOR",
        "CLICOLOR_FORCE",
        "CI",
        "BUILD_NUMBER",
        "DATABASE_URL",
        "LC_ALL",
    ];
    PREFIXES.iter().any(|prefix| name.starts_with(prefix)) || NAMES.contains(&name)
}

/// The places one example's output is rewritten with.
#[derive(Debug, Clone)]
pub struct Places<'a> {
    /// The folder the example ran in, `.../go/ex-0007`.
    pub dir: &'a Path,
    /// The heading file name, `preco.go`.
    pub file_name: &'a str,
    /// The toolchain's root (`go env GOROOT`).
    pub goroot: &'a Path,
    /// The module cache (`GOMODCACHE`).
    pub modcache: &'a Path,
}

/// The spellings of a folder in output: as given and, when it differs, as
/// the real path (macOS reaches the temporary folder through `/var` →
/// `/private/var`, and Go prints the real one). The real path goes first:
/// the other is a part of it.
fn spellings(dir: &Path) -> Vec<String> {
    let mut roots = Vec::new();
    if let Ok(real) = dir.canonicalize() {
        roots.push(real.display().to_string());
    }
    let given = dir.display().to_string();
    if !roots.contains(&given) {
        roots.push(given);
    }
    roots
}

/// Rewrites the paths of this run: the example's folder is removed (a frame
/// reads `preco.go:12 +0x0`), paths into this toolchain become
/// `$GOROOT/...` and paths into this module cache `$GOMODCACHE/...`; then
/// `generic_paths` handles what is left.
pub fn normalize_paths(text: &str, places: &Places) -> String {
    let mut text = text.to_string();
    for (dir, replacement) in [
        (places.modcache, "$GOMODCACHE/"),
        (places.goroot, "$GOROOT/"),
        (places.dir, ""),
    ] {
        for root in spellings(dir) {
            text = text.replace(&format!("{root}/"), replacement);
        }
    }
    generic_paths(&text, places.file_name)
}

/// Rewrites the paths any machine prints, so a recorded output pasted from
/// another machine compares the same: a module cache (`.../pkg/mod/`) →
/// `$GOMODCACHE/`, a Go install's source folder (`/usr/local/go/src/`,
/// `~/sdk/go1.27.5/src/`, `.../x64/src/` of a CI tool cache) →
/// `$GOROOT/src/`, and any other absolute path to the heading's file → the
/// file name.
// Book ch. 13 (iterators) and ch. 8 (strings): `replace_all` returns a
// `Cow<str>`, borrowed when nothing matched; each step takes the previous
// step's text, so the three rewrites chain.
pub fn generic_paths(text: &str, file_name: &str) -> String {
    let modcache = Regex::new(r"(^|[\s(])(?:/[^/\s:()]+)+?/pkg/mod/").expect("a valid pattern");
    let goroot =
        Regex::new(r"(^|[\s(])(?:/[^/\s:()]+)*?/(?:go|go1\.[0-9.]+|libexec|x64|arm64|amd64)/src/")
            .expect("a valid pattern");
    let file = Regex::new(&format!(
        r"(^|[\s(])(?:/[^/\s:()]+)+/({})\b",
        regex::escape(file_name)
    ))
    .expect("a valid pattern");
    let text = modcache.replace_all(text, "${1}$$GOMODCACHE/");
    let text = goroot.replace_all(&text, "${1}$$GOROOT/src/");
    file.replace_all(&text, "${1}${2}").into_owned()
}

/// Normalizes the runtime's own report (a panic, a fatal error, a race
/// report), from its first line (`panic: `, `fatal error: `,
/// `==================`, `goroutine N [`) to the end: every `0x<hex>`
/// becomes `0x0`, the argument list of a stack frame becomes `(...)`, and
/// every goroutine id becomes `N`. What the program printed before stays as
/// it is.
pub fn normalize_runtime(text: &str) -> String {
    let start = Regex::new(r"(?m)^(?:panic: |fatal error: |==================$|goroutine \d+ \[)")
        .expect("a valid pattern");
    let Some(found) = start.find(text) else {
        return text.to_string();
    };
    let (program, report) = text.split_at(found.start());
    let address = Regex::new(r"0x[0-9a-fA-F]+").expect("a valid pattern");
    let goroutine = Regex::new(r"\b([Gg]oroutine) \d+\b").expect("a valid pattern");
    let report = address.replace_all(report, "0x0");
    let report = goroutine.replace_all(&report, "${1} N");
    // Book ch. 13 (iterators): `lines` and `map` rewrite one frame line at a
    // time, and `collect` joins them back into a `Vec` of lines.
    let lines: Vec<String> = report.lines().map(frame_arguments).collect();
    let mut report = lines.join("\n");
    if text.ends_with('\n') {
        report.push('\n');
    }
    format!("{program}{report}")
}

/// A stack frame line `main.pegar({0x0, 0x3, 0x3}, 0x5)` →
/// `main.pegar(...)`. A frame line starts at the first column and its
/// arguments are only addresses, values in hex, `{}`, `,`, `?` and `...`;
/// any other line is left as it is.
fn frame_arguments(line: &str) -> String {
    let arguments = Regex::new(r"^[\s0-9a-fA-Fx{},?.]*$").expect("a valid pattern");
    if line.starts_with(char::is_whitespace) || !line.ends_with(')') {
        return line.to_string();
    }
    let Some(open) = line.rfind('(') else {
        return line.to_string();
    };
    let inside = &line[open + 1..line.len() - 1];
    if open > 0 && inside.contains("0x") && arguments.is_match(inside) {
        format!("{}(...)", &line[..open])
    } else {
        line.to_string()
    }
}

/// The durations of `go test`: each `(0.12s)` → `(0.00s)`, and the
/// `ok`/`FAIL` summary line → `<ok|FAIL>\t<package>\t0.000s`.
pub fn normalize_test(text: &str) -> String {
    let each = Regex::new(r"\(\d+\.\d+s\)").expect("a valid pattern");
    let summary =
        Regex::new(r"(?m)^(ok|FAIL)[ \t]+(\S+)[ \t]+\d+(?:\.\d+)?s$").expect("a valid pattern");
    let text = each.replace_all(text, "(0.00s)");
    summary
        .replace_all(&text, "${1}\t${2}\t0.000s")
        .into_owned()
}

/// The benchmark output: the `goos`, `goarch`, `pkg` and `cpu` header lines
/// become fixed values, and each `Benchmark…` line loses its
/// `-<GOMAXPROCS>` suffix, its `ns/op` value (`N ns/op`) and its `B/op`
/// value (`N B/op`), with its columns joined by one tab. `B/op` is an
/// average over the run, so the runtime's own background allocations can
/// move it a few bytes (64 one run, 69 the next). The iteration count and
/// `allocs/op` stay: `allocs/op` is a whole-number average that those few
/// stray bytes do not move, and it is the fact a lesson teaches.
pub fn normalize_bench(text: &str) -> String {
    let suffix = Regex::new(r"-\d+$").expect("a valid pattern");
    let lines: Vec<String> = text
        .lines()
        .map(|line| {
            if line.starts_with("goos: ") {
                "goos: linux".to_string()
            } else if line.starts_with("goarch: ") {
                "goarch: amd64".to_string()
            } else if line.starts_with("pkg: ") {
                "pkg: command-line-arguments".to_string()
            } else if line.starts_with("cpu: ") {
                "cpu: N".to_string()
            } else if line.starts_with("Benchmark") {
                bench_line(line, &suffix)
            } else {
                line.to_string()
            }
        })
        .collect();
    let mut joined = lines.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    joined
}

/// One `Benchmark…` result line, normalized (see `normalize_bench`).
fn bench_line(line: &str, suffix: &Regex) -> String {
    let words: Vec<&str> = line.split_whitespace().collect();
    let Some((name, rest)) = words.split_first() else {
        return line.to_string();
    };
    let mut columns = vec![suffix.replace(name, "").into_owned()];
    let mut index = 0;
    while index < rest.len() {
        match rest.get(index + 1) {
            // Book ch. 18 (patterns): an or-pattern `|` matches either
            // unit; `@` binds the matched value to `unit`.
            Some(unit @ (&"ns/op" | &"B/op")) => {
                columns.push(format!("N {unit}"));
                index += 2;
            }
            Some(unit) if unit.contains('/') => {
                columns.push(format!("{} {unit}", rest[index]));
                index += 2;
            }
            _ => {
                columns.push(rest[index].to_string());
                index += 1;
            }
        }
    }
    columns.join("\t")
}

/// Whether the recorded output of a run shows a failure: a `panic:` or
/// `fatal error:` line, or a last line `exit status N`. Then stderr is part
/// of the output and the `go` command's exit code must be 1.
pub fn shows_run_failure(recorded: &str) -> bool {
    let exit = Regex::new(r"^exit status \d+$").expect("a valid pattern");
    let last = recorded.lines().rev().find(|line| !line.trim().is_empty());
    last.is_some_and(|line| exit.is_match(line.trim_end()))
        || recorded
            .lines()
            .any(|line| line.starts_with("panic: ") || line.starts_with("fatal error: "))
}

/// Whether the recorded output of a test shows a failure (`--- FAIL` or a
/// `FAIL` line), in which case the exit code must be 1.
pub fn shows_failed_tests(recorded: &str) -> bool {
    let failed = Regex::new(r"(?m)^(?:\s*--- FAIL|FAIL\b)").expect("a valid pattern");
    failed.is_match(recorded)
}

/// The race detector's headline, which a race example must show.
pub const DATA_RACE: &str = "WARNING: DATA RACE";

/// The recorded output as it is compared: the same run-to-run values
/// normalized as in the actual output (`read`), so a lesson may paste the
/// text the reader's terminal shows.
pub fn recorded_for(mode: Mode, recorded: &str, file_name: &str) -> String {
    let recorded = normalize_runtime(&generic_paths(recorded, file_name));
    match mode {
        Mode::Test | Mode::Race => normalize_test(&recorded),
        Mode::Bench => normalize_bench(&normalize_test(&recorded)),
        Mode::Run | Mode::CompileError | Mode::Vet | Mode::Escape => recorded,
    }
}

/// `normalize`, plus the blank lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the Go rules read from a finished run, by mode (ADR 034).
/// `stdout` and `stderr` already have their paths normalized
/// (`normalize_paths`).
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // Book ch. 6 (`match`): each mode says which exit code it must end
    // with and which text it compares; a guard picks the run arm that
    // shows a failure.
    let (ends, actual) = match mode {
        Mode::Run if shows_run_failure(recorded) => (code == Some(1), format!("{stdout}{stderr}")),
        Mode::Run => (code == Some(0), stdout.to_string()),
        Mode::CompileError => (
            code == Some(1)
                && recorded
                    .trim_start()
                    .starts_with("# command-line-arguments"),
            stderr.to_string(),
        ),
        Mode::Vet => (
            code == Some(i32::from(!normalize(recorded).is_empty())),
            stderr.to_string(),
        ),
        Mode::Escape => (code == Some(0), stderr.to_string()),
        Mode::Test => (
            code == Some(i32::from(shows_failed_tests(recorded))),
            normalize_test(stdout),
        ),
        Mode::Race => {
            let both = format!("{stdout}{stderr}");
            (
                code == Some(1) && both.contains(DATA_RACE) && recorded.contains(DATA_RACE),
                normalize_test(&both),
            )
        }
        Mode::Bench => (code == Some(0), normalize_bench(&normalize_test(stdout))),
    };
    Reading {
        actual: compared(&normalize_runtime(&actual)),
        ends_as_recorded: ends,
        clean: ends,
    }
}

/// Runs `go env <names>` with `GOTOOLCHAIN=local` and returns its lines.
fn go_env(go: &Path, names: &[&str]) -> Result<Vec<String>, String> {
    let mut command = Command::new(go);
    command.arg("env").args(names).stdin(Stdio::null());
    for (name, _) in env::vars_os() {
        if is_removed(&name.to_string_lossy()) {
            command.env_remove(&name);
        }
    }
    command
        .env("GOTOOLCHAIN", "local")
        .env("GOENV", "off")
        .env("GOWORK", "off")
        .current_dir(env::temp_dir());
    let output = command
        .output()
        .map_err(|err| format!("cannot start `{}` ({err})", go.display()))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "`{} env {}` failed: {}",
            go.display(),
            names.join(" "),
            stderr.trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

/// Checks that `go env GOVERSION`, with `GOTOOLCHAIN=local`, is the pinned
/// toolchain.
pub fn check_go(go: &Path, pins: &Pins) -> Result<(), RunError> {
    let missing = |message: String| RunError::Toolchain {
        track: Track::Go,
        message: format!(
            "{message}; the Go examples need {} (https://go.dev/dl/, or run `go env GOVERSION` in crates/content/data/go-examples with the default GOTOOLCHAIN=auto to have the go command fetch it)",
            pins.toolchain
        ),
    };
    let lines = go_env(go, &["GOVERSION"]).map_err(missing)?;
    let version = lines.first().map(String::as_str).unwrap_or_default();
    if version != pins.toolchain {
        return Err(missing(format!("`{}` is {version}", go.display())));
    }
    Ok(())
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// Its folder, `<root>/ex-<index>`, with its file in it.
    folder: PathBuf,
}

/// What `gofmt` or `go vet` found in one example in `prepare`.
#[derive(Debug, Clone, PartialEq)]
struct Finding {
    /// The tool, `gofmt -l` or `go vet`.
    tool: &'static str,
    /// Its lines about the example, named by the heading's file.
    output: String,
}

/// The Go runner: the `go` program and the cache folder, and after
/// `prepare` the module folder, the toolchain's root, each example's plan
/// and what `gofmt` and `go vet` found.
pub struct GoRunner {
    go: PathBuf,
    cache: PathBuf,
    /// The runner's folder: the copy of `go.mod`, `go.sum` and `pins.go`,
    /// and one folder per example.
    root: PathBuf,
    /// The toolchain's root (`go env GOROOT`); its `bin/` comes first on
    /// `PATH`.
    goroot: PathBuf,
    /// `DATABASE_URL`, for the examples with the `pgx` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    findings: HashMap<usize, Finding>,
}

impl GoRunner {
    /// A runner with the program `go` and the cache folder `cache`.
    pub fn new(go: PathBuf, cache: PathBuf) -> GoRunner {
        GoRunner {
            go,
            cache,
            root: PathBuf::new(),
            goroot: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
            findings: HashMap::new(),
        }
    }

    /// The pinned `go` program, from the toolchain's root.
    fn go_bin(&self) -> PathBuf {
        self.goroot.join("bin").join("go")
    }

    /// The module cache inside the cache folder.
    fn modcache(&self) -> PathBuf {
        self.cache.join("mod")
    }

    /// `PATH` with the toolchain's `bin/` first, so a program that starts
    /// `go` or `gofmt` gets the pinned one.
    fn path(&self) -> Option<OsString> {
        // Book ch. 8 (vectors): the pinned folder first, then the inherited
        // `PATH`.
        let mut path = vec![self.goroot.join("bin")];
        if let Some(inherited) = env::var_os("PATH") {
            path.extend(env::split_paths(&inherited));
        }
        env::join_paths(path).ok()
    }

    /// `command` with the cleaned environment: `inherited` are the names of
    /// the variables this process has. `offline` sets `GOPROXY=off` (every
    /// command after the download); `cgo` turns cgo on (race mode).
    fn clean(
        &self,
        mut command: Command,
        inherited: &[String],
        offline: bool,
        cgo: bool,
    ) -> Command {
        for name in inherited.iter().filter(|name| is_removed(name)) {
            command.env_remove(name);
        }
        if let Some(path) = self.path() {
            command.env("PATH", path);
        }
        command
            .env("GOTOOLCHAIN", "local")
            .env("GOENV", "off")
            .env("GOWORK", "off")
            .env("GOFLAGS", "-mod=readonly")
            .env("CGO_ENABLED", if cgo { "1" } else { "0" })
            .env("GOCACHE", self.cache.join("build"))
            .env("GOMODCACHE", self.modcache())
            .env("TZ", "UTC")
            .env("LANG", "C.UTF-8");
        if offline {
            command.env("GOPROXY", "off");
        }
        command
    }

    /// The process that runs one prepared example, in its folder.
    fn process(&self, prepared: &Prepared, inherited: &[String]) -> Command {
        let command = &prepared.plan.command;
        let mut process = Command::new(self.go_bin());
        process.args(&command.args).current_dir(&prepared.folder);
        let mut process = self.clean(process, inherited, true, command.needs_cgo());
        if let Some((name, value)) = &command.env {
            process.env(name, value);
        }
        process
    }

    /// The names of the variables this process has.
    fn inherited() -> Vec<String> {
        env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect()
    }

    /// Runs one preparation step in the runner's folder, within what is left
    /// of `PREPARE_LIMIT`, and returns its exit code, stdout and stderr.
    fn step(
        &self,
        command: Command,
        name: &str,
        offline: bool,
        deadline: Instant,
    ) -> Result<(Option<i32>, String, String), RunError> {
        let mut command = self.clean(command, &Self::inherited(), offline, false);
        command.current_dir(&self.root);
        let left = deadline.saturating_duration_since(Instant::now());
        let outcome = run_with_timeout(
            command,
            &self.root.join(format!("{name}.out")),
            &self.root.join(format!("{name}.err")),
            left,
        )?;
        match outcome {
            Outcome::TimedOut => Err(RunError::GoPrepareTimedOut),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, stdout, stderr)),
        }
    }

    /// Writes `text` to `path`.
    fn write(path: &Path, text: &str) -> Result<(), RunError> {
        fs::write(path, text).map_err(|err| RunError::io(path, &err))
    }

    /// Writes one example's folder: its file under the heading's name.
    fn write_folder(&self, index: usize, example: &Example) -> Result<PathBuf, RunError> {
        let folder = self.root.join(member_name(index));
        fs::create_dir_all(&folder).map_err(|err| RunError::io(&folder, &err))?;
        Self::write(&folder.join(&example.file_name), &example.code)?;
        Ok(folder)
    }

    /// Keeps what a batch tool found in each example; an output that names
    /// no example is an error.
    fn keep_findings(&mut self, tool: &'static str, output: &str) -> Result<(), RunError> {
        let by_example =
            split_by_example(output).map_err(|text| RunError::Go(format!("{tool}: {text}")))?;
        if by_example.is_empty() {
            return Err(RunError::Go(format!("{tool}: {}", output.trim())));
        }
        for (index, output) in by_example {
            self.findings
                .entry(index)
                .or_insert(Finding { tool, output });
        }
        Ok(())
    }

    /// The prepared examples whose plan says `wanted`, without a finding
    /// yet, as `ex-NNNN` folder names, sorted.
    fn folders(&self, wanted: impl Fn(&Plan) -> bool) -> Vec<String> {
        let mut folders: Vec<String> = self
            .prepared
            .iter()
            .filter(|(index, prepared)| {
                wanted(&prepared.plan) && !self.findings.contains_key(index)
            })
            .map(|(index, _)| member_name(*index))
            .collect();
        folders.sort();
        folders
    }

    /// Checks every example's file with one `gofmt -l`: a listed file is not
    /// formatted; a parse error on stderr is a syntax error.
    fn check_format(&mut self, deadline: Instant) -> Result<(), RunError> {
        let files: Vec<String> = self
            .folders(|plan| plan.gofmt)
            .into_iter()
            .map(|folder| {
                let index: usize = folder["ex-".len()..].parse().expect("an ex-NNNN folder");
                format!("{folder}/{}", self.prepared[&index].plan.command.file)
            })
            .collect();
        if files.is_empty() {
            return Ok(());
        }
        let mut gofmt = Command::new(self.goroot.join("bin").join("gofmt"));
        gofmt.arg("-l").args(&files);
        let (code, stdout, stderr) = self.step(gofmt, "gofmt", true, deadline)?;
        let output = format!("{stdout}{stderr}");
        if code == Some(0) && output.trim().is_empty() {
            return Ok(());
        }
        self.keep_findings("gofmt -l", &output)
    }

    /// Runs one `go vet` over the folders of every example it checks.
    fn check_vet(&mut self, deadline: Instant) -> Result<(), RunError> {
        let folders = self.folders(|plan| plan.vet);
        if folders.is_empty() {
            return Ok(());
        }
        let mut vet = Command::new(self.go_bin());
        vet.arg("vet")
            .args(folders.iter().map(|folder| format!("./{folder}")));
        let (code, stdout, stderr) = self.step(vet, "vet", true, deadline)?;
        if code == Some(0) {
            return Ok(());
        }
        self.keep_findings("go vet", &format!("{stdout}{stderr}"))
    }
}

impl Runner for GoRunner {
    // Book ch. 10 (traits) and ch. 18 (trait objects): this is the same
    // `Runner` trait as the other runners, so `runners()` holds a
    // `Box<dyn Runner>` of this type next to theirs and the shared loop
    // calls it without knowing it is Go.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Go)
    }

    /// Runs `go env GOVERSION` with `GOTOOLCHAIN=local`: the toolchain of
    /// `go.mod`.
    fn check_toolchain(&self) -> Result<(), RunError> {
        check_go(&self.go, &pins()?)
    }

    /// Checks every example (file, command, pins, imports, database), then
    /// downloads the pins with one `go mod download`, writes each example's
    /// folder and checks them with one `gofmt -l` and one `go vet`, within
    /// `PREPARE_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, so a bad command, an unknown pin, an import outside
        // the pins or a missing `DATABASE_URL` stops the run before
        // anything is downloaded.
        let plans: Vec<(usize, &Example, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some())
                    .map(|plan| (*index, *example, plan))
            })
            .collect::<Result<_, _>>()?;
        fs::create_dir_all(&self.root).map_err(|err| RunError::io(&self.root, &err))?;
        for (name, text) in [("go.mod", GO_MOD), ("go.sum", GO_SUM), ("pins.go", PINS_GO)] {
            Self::write(&self.root.join(name), text)?;
        }
        let goroot = go_env(&self.go, &["GOROOT"]).map_err(|message| RunError::Toolchain {
            track: Track::Go,
            message,
        })?;
        self.goroot = PathBuf::from(goroot.first().map(String::as_str).unwrap_or_default());
        let deadline = Instant::now() + PREPARE_LIMIT;
        // The one step that may reach the network: the default proxy and
        // checksum database, checked against the committed `go.sum`.
        let mut download = Command::new(self.go_bin());
        download.args(["mod", "download"]);
        let (code, stdout, stderr) = self.step(download, "download", false, deadline)?;
        if code != Some(0) {
            return Err(RunError::Go(format!(
                "go mod download: {}",
                format!("{stdout}{stderr}").trim()
            )));
        }
        let mut clean = Command::new(self.go_bin());
        clean.args(["clean", "-testcache"]);
        let (code, stdout, stderr) = self.step(clean, "clean", true, deadline)?;
        if code != Some(0) {
            return Err(RunError::Go(format!(
                "go clean -testcache: {}",
                format!("{stdout}{stderr}").trim()
            )));
        }
        for (index, example, plan) in plans {
            let folder = self.write_folder(index, example)?;
            self.prepared.insert(index, Prepared { plan, folder });
        }
        self.check_format(deadline)?;
        self.check_vet(deadline)
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let Some(prepared) = self.prepared.get(&index) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::Go)));
        };
        let mode = prepared.plan.command.mode;
        let recorded = recorded_for(mode, &example.expected, &example.file_name);
        // A file `gofmt` or `go vet` rejected fails without running.
        if let Some(finding) = self.findings.get(&index) {
            return Ok(Verdict::Mismatch {
                code: None,
                expected: normalize(&recorded),
                actual: normalize(&finding.output),
                stderr: format!(
                    "{} rejected the file; every Go example is gofmt-formatted and, outside go/go-fundamentals, passes go vet",
                    finding.tool
                ),
            });
        }
        let mut process = self.process(prepared, &Self::inherited());
        let database = match (prepared.plan.database, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let url = database_url(admin, &name).ok_or_else(|| {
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
        // `timeout` is spent. The download and the checks ran in `prepare`,
        // under their own limit.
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
        let modcache = self.modcache();
        let places = Places {
            dir: &prepared.folder,
            file_name: &example.file_name,
            goroot: &self.goroot,
            modcache: &modcache,
        };
        Ok(judge(
            outcome,
            &recorded,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                read(
                    mode,
                    code,
                    &normalize_paths(stdout, &places),
                    &normalize_paths(stderr, &places),
                    &example.expected,
                )
            },
        ))
    }
}

// Book ch. 11 (tests): `#[cfg(test)]` compiles this module only for
// `cargo test`; each `#[test]` function is one test, and `assert!`,
// `assert_eq!` and `matches!` say what must hold.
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
            kind: RunnerKind::Track(Track::Go),
            lang: "go".to_string(),
            path: PathBuf::from("pt.md"),
            master: "go/go-tooling/01-checks".to_string(),
            line: 7,
            file_name: file_name.to_string(),
            code: "package main\n\nfunc main() {}\n".to_string(),
            expected: String::new(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn table() -> PinTable {
        pins().unwrap().table
    }

    fn allowed(deps: &[&str]) -> BTreeSet<String> {
        let deps: Vec<String> = deps.iter().map(|dep| dep.to_string()).collect();
        allowed_prefixes(&deps, &table())
    }

    /// A fresh scratch folder of this test.
    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("lambdaria-go-unit-{name}-{}", std::process::id()));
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

    /// A runner with `example` prepared in `<root>/ex-0000`, as `prepare`
    /// leaves it, with the toolchain's root `goroot`, without downloading
    /// anything.
    fn prepared_runner(root: &Path, goroot: &Path, example: &Example) -> GoRunner {
        let mut runner = GoRunner::new(PathBuf::from("go"), root.join("cache"));
        runner.root = root.to_path_buf();
        runner.goroot = goroot.to_path_buf();
        let plan = plan(example, &table(), true).unwrap();
        let folder = runner.write_folder(0, example).unwrap();
        runner.prepared.insert(0, Prepared { plan, folder });
        runner
    }

    fn names_of(examples: &[Example]) -> Vec<&str> {
        examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Go))
            .map(|example| example.file_name.as_str())
            .collect()
    }

    #[test]
    fn go_runner_takes_go_blocks() {
        let tree = lesson::load_tree(&fixture("go-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::Pt, None);
        assert_eq!(
            names_of(&examples),
            [
                "soma.go",
                "ola.go",
                "panico.go",
                "erro.go",
                "sintaxe.go",
                "travado.go",
                "verbo.go",
                "escapa.go",
                "preco_test.go",
                "nome_test.go",
                "prazo_test.go",
                "corrida.go",
                "soma_test.go",
                "servidor.go",
                "eco.go",
                "grupo.go",
                "banco.go",
            ]
        );
        // `config.go` has no `output` block: shown, never run.
        assert!(!names_of(&examples).contains(&"config.go"));
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert!(kinds.contains(&RunnerKind::Track(Track::Go)), "{kinds:?}");
        assert_eq!(
            GoRunner::new(PathBuf::from("go"), PathBuf::from("cache")).kind(),
            RunnerKind::Track(Track::Go)
        );
        // Every fixture example passes the checks of `plan`.
        for example in examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Go))
        {
            assert!(
                plan(example, &table(), true).is_ok(),
                "{}",
                example.file_name
            );
        }
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        for name in [
            "js-ts-content",
            "python-content",
            "kotlin-content",
            "rust-content",
        ] {
            let tree = lesson::load_tree(&fixture(name)).expect("the fixture loads");
            let examples = collect(&tree, Lang::Pt, None);
            assert!(!examples.is_empty());
            assert!(
                examples
                    .iter()
                    .all(|example| example.kind != RunnerKind::Track(Track::Go)),
                "{name}"
            );
        }
        // The Go fixture's Java file stays a Java example.
        let tree = lesson::load_tree(&fixture("go-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::En, None);
        assert!(
            examples
                .iter()
                .any(|example| example.kind == RunnerKind::Track(Track::Java)
                    && example.file_name == "Total.java")
        );
    }

    #[test]
    fn go_command_shapes_are_parsed() {
        let mode = |command: &str| GoCommand::parse(command).map(|parsed| parsed.mode);
        assert_eq!(mode("go run ola.go").unwrap(), Mode::Run);
        assert_eq!(mode("go build erro.go").unwrap(), Mode::CompileError);
        assert_eq!(mode("go vet verbo.go").unwrap(), Mode::Vet);
        assert_eq!(
            mode("go build -gcflags=-m escapa.go").unwrap(),
            Mode::Escape
        );
        for test in [
            "go test preco_test.go",
            "go test -v preco_test.go",
            "go test -run TestDobro preco_test.go",
            "go test -v -run 'TestDobro/dois' preco_test.go",
        ] {
            assert_eq!(mode(test).unwrap(), Mode::Test, "{test}");
        }
        assert_eq!(mode("go run -race corrida.go").unwrap(), Mode::Race);
        assert_eq!(mode("go test -race corrida_test.go").unwrap(), Mode::Race);
        let bench =
            GoCommand::parse("go test -run '^$' -bench . -benchtime 1000x -benchmem soma_test.go")
                .unwrap();
        assert_eq!(bench.mode, Mode::Bench);
        // The quotes go, as a shell would remove them.
        assert_eq!(
            bench.args,
            [
                "test",
                "-run",
                "^$",
                "-bench",
                ".",
                "-benchtime",
                "1000x",
                "-benchmem",
                "soma_test.go"
            ]
        );
        assert_eq!(bench.file, "soma_test.go");
        let traced = GoCommand::parse("GOTRACEBACK=all go run panico.go").unwrap();
        assert_eq!(traced.mode, Mode::Run);
        assert_eq!(
            traced.env,
            Some(("GOTRACEBACK".to_string(), "all".to_string()))
        );
        assert_eq!(traced.args, ["run", "panico.go"]);
        assert!(
            GoCommand::parse("go run -race corrida.go")
                .unwrap()
                .needs_cgo()
        );
        assert!(!GoCommand::parse("go run ola.go").unwrap().needs_cgo());
        assert_eq!(default_command("ola.go"), "go run ola.go");
    }

    #[test]
    fn unknown_go_command_is_an_error() {
        for command in [
            "",
            "go",
            "go run",
            "go run .",
            "go run ola.go extra.go",
            "go run -gcflags=-N ola.go",
            "go build -tags dev ola.go",
            "go install ola.go",
            "go test -fuzz FuzzX nome_test.go",
            "go test -count 2 preco_test.go",
            "go vet -json verbo.go",
            "gofmt ola.go",
            "cd /tmp && go run ola.go",
            "go run ola.go | sort",
            "go run ola",
        ] {
            assert!(
                matches!(
                    GoCommand::parse(command),
                    Err(RunError::BadGoCommand { .. })
                ),
                "{command}"
            );
        }
    }

    #[test]
    fn command_file_must_match_heading() {
        let parsed = GoCommand::parse("go run ola.go").unwrap();
        assert!(parsed.check_heading("go run ola.go", "ola.go").is_ok());
        assert!(matches!(
            parsed.check_heading("go run ola.go", "hello.go"),
            Err(RunError::BadGoCommand { .. })
        ));
        let result = plan(
            &example("hello.go", Some("go run ola.go"), &[]),
            &table(),
            false,
        );
        assert!(
            matches!(&result, Err(RunError::BadGoCommand { reason, .. }) if reason.contains("hello.go")),
            "{result:?}"
        );
    }

    #[test]
    fn test_mode_needs_a_test_file() {
        for command in [
            "go test preco.go",
            "go test -race corrida.go",
            "go test -run '^$' -bench . -benchtime 10x -benchmem soma.go",
            "go run preco_test.go",
            "go build preco_test.go",
            "go vet preco_test.go",
            "go run -race corrida_test.go",
        ] {
            assert!(
                matches!(
                    GoCommand::parse(command),
                    Err(RunError::BadGoCommand { .. })
                ),
                "{command}"
            );
        }
        // Without `files.command`, a test file would be `go run`: an error.
        assert!(plan(&example("preco_test.go", None, &[]), &table(), false).is_err());
    }

    #[test]
    fn goos_goarch_file_suffix_is_an_error() {
        for name in [
            "ola_linux.go",
            "ola_windows.go",
            "ola_arm64.go",
            "ola_linux_amd64.go",
            "ola_darwin_test.go",
            "a_b_wasm.go",
        ] {
            assert!(
                matches!(check_file(name), Err(RunError::BadGoFile { .. })),
                "{name}"
            );
        }
        // Only a suffix after the first `_` counts, as for the `go` command.
        for name in [
            "linux.go",
            "windows.go",
            "ola.go",
            "preco_test.go",
            "meu_linux_x.go",
        ] {
            assert!(check_file(name).is_ok(), "{name}");
        }
        for name in ["_ola.go", "ola.txt", "olá.go", "ola-mundo.go", ".go"] {
            assert!(
                matches!(check_file(name), Err(RunError::BadGoFile { .. })),
                "{name}"
            );
        }
    }

    #[test]
    fn go_deps_must_be_pin_names() {
        let table = table();
        assert_eq!(
            table.keys().map(String::as_str).collect::<Vec<_>>(),
            ["pgx", "websocket", "x-sync"]
        );
        let ok: Vec<String> = vec!["pgx".to_string(), "x-sync".to_string()];
        assert!(check_deps(&ok, &table, "pt.md:7").is_ok());
        // A module path is not a pin name.
        let result = plan(
            &example("eco.go", None, &["github.com/coder/websocket"]),
            &table,
            false,
        );
        assert!(
            matches!(&result, Err(RunError::UnknownGoPin { name, example }) if name == "github.com/coder/websocket" && example == "pt.md:7"),
            "{result:?}"
        );
        // The bundled files agree, and a pin outside go.mod is an error.
        let pins = pins().unwrap();
        assert_eq!(pins.toolchain, "go1.27.5");
        assert_eq!(pins.language, "1.27.0");
        assert!(pins.modules.contains_key("github.com/jackc/pgx/v5"));
        let extra = format!("{PINS_TOML}\nchi = [\"github.com/go-chi/chi/v5\"]\n");
        assert!(matches!(
            parse_pins(GO_MOD, GO_SUM, PINS_GO, &extra),
            Err(RunError::GoPinFile(_))
        ));
        let loose = GO_MOD.replace("v1.8.16", "latest");
        assert!(matches!(
            parse_pins(&loose, GO_SUM, PINS_GO, PINS_TOML),
            Err(RunError::GoPinFile(_))
        ));
        let no_toolchain = GO_MOD.replace("toolchain go1.27.5", "");
        assert!(matches!(
            parse_pins(&no_toolchain, GO_SUM, PINS_GO, PINS_TOML),
            Err(RunError::GoPinFile(_))
        ));
        assert!(matches!(
            parse_pins(GO_MOD, "", PINS_GO, PINS_TOML),
            Err(RunError::GoPinFile(_))
        ));
    }

    #[test]
    fn undeclared_module_import_is_an_error() {
        let pgx = "package main\n\nimport (\n\t\"context\"\n\t\"fmt\"\n\n\t\"github.com/jackc/pgx/v5/pgxpool\" // the pool\n)\n";
        assert_eq!(
            imports(pgx),
            ["context", "fmt", "github.com/jackc/pgx/v5/pgxpool"]
        );
        let result = check_imports(pgx, &allowed(&[]), "pt.md:7");
        assert!(
            matches!(&result, Err(RunError::GoImport { import, .. }) if import == "github.com/jackc/pgx/v5/pgxpool"),
            "{result:?}"
        );
        assert!(check_imports(pgx, &allowed(&["pgx"]), "pt.md:7").is_ok());
        // Another pin's module is not allowed either.
        assert!(check_imports(pgx, &allowed(&["websocket"]), "pt.md:7").is_err());
        // A single import, with a name, outside every pin.
        let single = "package main\n\nimport chi \"github.com/go-chi/chi/v5\"\n";
        assert_eq!(imports(single), ["github.com/go-chi/chi/v5"]);
        assert!(check_imports(single, &allowed(&["pgx", "x-sync"]), "pt.md:7").is_err());
        // A prefix only matches whole path elements.
        let near = "package main\n\nimport _ \"github.com/jackc/pgx/v50\"\n";
        assert!(check_imports(near, &allowed(&["pgx"]), "pt.md:7").is_err());
        // The standard library always passes.
        let std = "package main\n\nimport (\n\t\"net/http\"\n\t\"testing/synctest\"\n)\n";
        assert!(check_imports(std, &allowed(&[]), "pt.md:7").is_ok());
        assert!(is_standard("encoding/json"));
        assert!(!is_standard("golang.org/x/sync/errgroup"));
    }

    #[test]
    fn env_prefix_must_be_on_the_list() {
        for prefix in [
            "GODEBUG=gctrace=1",
            "GOGC=50",
            "GOMEMLIMIT=64MiB",
            "GOMAXPROCS=2",
        ] {
            let command = format!("{prefix} go run ola.go");
            assert!(GoCommand::parse(&command).is_ok(), "{command}");
        }
        for command in [
            "GOFLAGS=-tags=dev go run ola.go",
            "GOEXPERIMENT=arenas go run ola.go",
            "CGO_ENABLED=1 go run ola.go",
            "GOOS=linux go run ola.go",
            "GOGC=50 GOMAXPROCS=2 go run ola.go",
            "GODEBUG=$(id) go run ola.go",
        ] {
            assert!(
                matches!(
                    GoCommand::parse(command),
                    Err(RunError::BadGoCommand { .. })
                ),
                "{command}"
            );
        }
    }

    #[test]
    fn panic_output_includes_stderr_and_exit_1() {
        let stderr = "panic: boom\n\ngoroutine 1 [running]:\nmain.main()\n\tpanico.go:6 +0x1d\nexit status 2\n";
        let recorded = "antes\npanic: boom\n\ngoroutine 1 [running]:\nmain.main()\n\tpanico.go:6 +0x54\nexit status 2\n";
        assert!(shows_run_failure(recorded));
        let reading = read(Mode::Run, Some(1), "antes\n", stderr, recorded);
        assert!(reading.ends_as_recorded);
        assert_eq!(
            reading.actual,
            normalize(&recorded_for(Mode::Run, recorded, "panico.go"))
        );
        // Without a failure in the recorded output, only stdout counts and
        // the exit code must be 0.
        assert!(!shows_run_failure("antes\n"));
        let clean = read(Mode::Run, Some(0), "antes\n", "", "antes\n");
        assert!(clean.ends_as_recorded);
        assert_eq!(clean.actual, "antes");
        assert!(!read(Mode::Run, Some(1), "antes\n", stderr, "antes\n").ends_as_recorded);
        // A recorded `os.Exit(3)`, shown by `go run` as `exit status 3`.
        assert!(shows_run_failure("adeus\nexit status 3\n"));
    }

    #[test]
    fn compile_error_must_fail_and_start_with_package_line() {
        let stderr = "# command-line-arguments\n./erro.go:4:2: declared and not used: x\n";
        let reading = read(Mode::CompileError, Some(1), "", stderr, stderr);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(stderr));
        // A build that succeeds is not a compile error.
        assert!(!read(Mode::CompileError, Some(0), "", "", stderr).ends_as_recorded);
        // The recorded output must start with the package line.
        let bare = "./erro.go:4:2: declared and not used: x\n";
        assert!(!read(Mode::CompileError, Some(1), "", stderr, bare).ends_as_recorded);
        // A syntax error skips `gofmt`, which cannot read the file.
        let mut syntax = example("sintaxe.go", Some("go build sintaxe.go"), &[]);
        syntax.expected =
            "# command-line-arguments\n./sintaxe.go:5:1: syntax error: unexpected }\n".to_string();
        let plan_of = |example: &Example| plan(example, &table(), false).unwrap();
        assert!(!plan_of(&syntax).gofmt);
        assert!(!plan_of(&syntax).vet);
        let mut unused = example("erro.go", Some("go build erro.go"), &[]);
        unused.expected = stderr.to_string();
        assert!(plan_of(&unused).gofmt);
    }

    #[test]
    fn vet_exit_code_follows_recorded_output() {
        let finding = "verbo.go:7:14: fmt.Printf format %d has arg nome of wrong type string\n";
        assert!(read(Mode::Vet, Some(1), "", finding, finding).ends_as_recorded);
        assert!(!read(Mode::Vet, Some(0), "", "", finding).ends_as_recorded);
        assert!(read(Mode::Vet, Some(0), "", "", "").ends_as_recorded);
        assert!(!read(Mode::Vet, Some(1), "", finding, "").ends_as_recorded);
        // The batch `go vet` skips the first island and the vet and
        // compile-error modes.
        let plan_of = |example: &Example| plan(example, &table(), false).unwrap();
        let mut early = example("ola.go", None, &[]);
        early.master = "go/go-fundamentals/01-hello".to_string();
        assert!(!plan_of(&early).vet);
        assert!(plan_of(&example("ola.go", None, &[])).vet);
        assert!(!plan_of(&example("verbo.go", Some("go vet verbo.go"), &[])).vet);
    }

    #[test]
    fn stack_paths_are_normalized() {
        let root = scratch("paths");
        let dir = root.join("ex-0003");
        fs::create_dir_all(&dir).unwrap();
        let places = Places {
            dir: &dir,
            file_name: "panico.go",
            goroot: Path::new("/opt/go"),
            modcache: Path::new("/cache/mod"),
        };
        let real = dir.canonicalize().unwrap();
        let stderr = format!(
            "main.main()\n\t{}/panico.go:12 +0x54\nmain.f()\n\t{}/panico.go:6\n",
            real.display(),
            dir.display()
        );
        assert_eq!(
            normalize_paths(&stderr, &places),
            "main.main()\n\tpanico.go:12 +0x54\nmain.f()\n\tpanico.go:6\n"
        );
        // A path from another machine, in a recorded output, too.
        assert_eq!(
            generic_paths("\t/home/ana/lambdaria/panico.go:12 +0x54\n", "panico.go"),
            "\tpanico.go:12 +0x54\n"
        );
        // Another file's name is left alone.
        assert_eq!(
            generic_paths("\t/home/ana/outro.go:3\n", "panico.go"),
            "\t/home/ana/outro.go:3\n"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn goroot_and_modcache_paths_get_fixed_prefixes() {
        let places = Places {
            dir: Path::new("/work/ex-0001"),
            file_name: "eco.go",
            goroot: Path::new("/opt/hostedtoolcache/go/1.27.5/x64"),
            modcache: Path::new("/cache/go/mod"),
        };
        let text = "\t/opt/hostedtoolcache/go/1.27.5/x64/src/sync/waitgroup.go:238\n\t/cache/go/mod/github.com/coder/websocket@v1.8.16/conn.go:10\n";
        assert_eq!(
            normalize_paths(text, &places),
            "\t$GOROOT/src/sync/waitgroup.go:238\n\t$GOMODCACHE/github.com/coder/websocket@v1.8.16/conn.go:10\n"
        );
        // The places another machine prints get the same prefixes.
        for goroot in [
            "/usr/local/go",
            "/home/ana/sdk/go1.27.5",
            "/opt/homebrew/Cellar/go/1.27.5/libexec",
        ] {
            let line = format!("      {goroot}/src/sync/waitgroup.go:238 +0x6c\n");
            assert_eq!(
                generic_paths(&line, "x.go"),
                "      $GOROOT/src/sync/waitgroup.go:238 +0x6c\n",
                "{goroot}"
            );
        }
        assert_eq!(
            generic_paths(
                "\t/home/ana/go/pkg/mod/golang.org/x/sync@v0.25.0/errgroup/errgroup.go:9\n",
                "x.go"
            ),
            "\t$GOMODCACHE/golang.org/x/sync@v0.25.0/errgroup/errgroup.go:9\n"
        );
    }

    #[test]
    fn addresses_and_frame_args_are_normalized_in_stderr_only() {
        let report = "antes 0x10\npanic: boom [recovered]\n\ngoroutine 1 [running]:\nmain.pegar({0x14000112000, 0x3, 0x3}, 0x5)\n\tpanico.go:6 +0x1d0\n";
        assert_eq!(
            normalize_runtime(report),
            "antes 0x10\npanic: boom [recovered]\n\ngoroutine N [running]:\nmain.pegar(...)\n\tpanico.go:6 +0x0\n"
        );
        // What the program prints, without a runtime report, stays.
        assert_eq!(normalize_runtime("0xff\n"), "0xff\n");
        let run = read(Mode::Run, Some(0), "0xff\n", "", "0xff\n");
        assert_eq!(run.actual, "0xff");
        assert_eq!(recorded_for(Mode::Run, "0xff\n", "a.go"), "0xff\n");
        // A frame whose arguments are not addresses keeps them.
        assert_eq!(
            normalize_runtime("panic: x\nmain.f(sem, hex)\n"),
            "panic: x\nmain.f(sem, hex)\n"
        );
    }

    #[test]
    fn goroutine_ids_are_normalized() {
        let text = "fatal error: all goroutines are asleep - deadlock!\n\ngoroutine 1 [chan send]:\nmain.main()\n\ngoroutine 18 [chan receive]:\nPrevious write by goroutine 7:\nGoroutine 7 (finished) created at:\n";
        assert_eq!(
            normalize_runtime(text),
            "fatal error: all goroutines are asleep - deadlock!\n\ngoroutine N [chan send]:\nmain.main()\n\ngoroutine N [chan receive]:\nPrevious write by goroutine N:\nGoroutine N (finished) created at:\n"
        );
    }

    #[test]
    fn test_durations_are_normalized() {
        let stdout = "=== RUN   TestDobro\n--- FAIL: TestDobro (0.13s)\n    --- PASS: TestDobro/dois (12.50s)\nFAIL\nFAIL\tcommand-line-arguments\t0.194s\nFAIL\n";
        assert_eq!(
            normalize_test(stdout),
            "=== RUN   TestDobro\n--- FAIL: TestDobro (0.00s)\n    --- PASS: TestDobro/dois (0.00s)\nFAIL\nFAIL\tcommand-line-arguments\t0.000s\nFAIL\n"
        );
        assert_eq!(
            normalize_test("ok  \tcommand-line-arguments\t1.2s\n"),
            "ok\tcommand-line-arguments\t0.000s\n"
        );
        let reading = read(Mode::Test, Some(1), stdout, "", stdout);
        assert!(reading.ends_as_recorded);
        assert!(shows_failed_tests(stdout));
        assert!(!shows_failed_tests("PASS\nok  \tx\t0.1s\n"));
        assert!(!read(Mode::Test, Some(0), "PASS\n", "", stdout).ends_as_recorded);
    }

    #[test]
    fn bench_header_suffix_and_ns_are_normalized() {
        let stdout = "goos: darwin\ngoarch: arm64\ncpu: Apple M4 Pro\nBenchmarkSoma-14    \t    1000\t        28.83 ns/op\t      64 B/op\t       1 allocs/op\nPASS\nok  \tcommand-line-arguments\t0.205s\n";
        let linux = "goos: linux\ngoarch: amd64\npkg: command-line-arguments\ncpu: AMD EPYC 7763 64-Core Processor\nBenchmarkSoma-4   \t1000\t       9.1 ns/op\t      64 B/op\t       1 allocs/op\nPASS\nok  \tcommand-line-arguments\t0.010s\n";
        let expected = "goos: linux\ngoarch: amd64\ncpu: N\nBenchmarkSoma\t1000\tN ns/op\tN B/op\t1 allocs/op\nPASS\nok\tcommand-line-arguments\t0.000s";
        let reading = read(Mode::Bench, Some(0), stdout, "", stdout);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, expected);
        assert_eq!(
            normalize(&recorded_for(Mode::Bench, stdout, "soma_test.go")),
            expected
        );
        // The `pkg:` line stays a line, with a fixed value.
        assert!(normalize_bench(linux).contains("pkg: command-line-arguments\n"));
        // `B/op` becomes `N`; the allocation count stays: it is what a
        // lesson teaches.
        assert!(normalize_bench(linux).contains("\tN B/op\t1 allocs/op"));
    }

    #[test]
    fn bench_bytes_per_op_are_normalized() {
        // The flaky CI run: 69 B/op where the lesson recorded 64.
        let line = "BenchmarkX\t1000\t123 ns/op\t69 B/op\t1 allocs/op";
        assert_eq!(
            normalize_bench(line),
            "BenchmarkX\t1000\tN ns/op\tN B/op\t1 allocs/op"
        );
        // So a recorded 64 and an actual 69 compare equal.
        let recorded = "BenchmarkX-14\t1000\t11.88 ns/op\t64 B/op\t1 allocs/op";
        assert_eq!(normalize_bench(recorded), normalize_bench(line));
    }

    #[test]
    fn bench_needs_fixed_iterations() {
        for command in [
            "go test -bench . soma_test.go",
            "go test -run '^$' -bench . -benchmem soma_test.go",
            "go test -run '^$' -bench . -benchtime 1s -benchmem soma_test.go",
            "go test -run '^$' -bench . -benchtime 0x -benchmem soma_test.go",
        ] {
            let result = GoCommand::parse(command);
            assert!(
                matches!(&result, Err(RunError::BadGoCommand { reason, .. }) if reason.contains("benchtime")),
                "{command}: {result:?}"
            );
        }
    }

    #[test]
    fn race_report_is_normalized() {
        let ours = "==================\nWARNING: DATA RACE\nRead at 0x00c0000121a8 by main goroutine:\n  main.main()\n      corrida.go:16 +0xd4\n\nPrevious write at 0x00c0000121a8 by goroutine 7:\n  main.main.func1()\n      corrida.go:13 +0x3c\n\nGoroutine 7 (finished) created at:\n  sync.(*WaitGroup).Go()\n      $GOROOT/src/sync/waitgroup.go:238 +0x6c\n==================\nFound 1 data race(s)\nexit status 66\n";
        let recorded = "contador: 2\n==================\nWARNING: DATA RACE\nRead at 0x00c000098008 by main goroutine:\n  main.main()\n      /home/ana/corrida.go:16 +0xc8\n\nPrevious write at 0x00c000098008 by goroutine 9:\n  main.main.func1()\n      /home/ana/corrida.go:13 +0x44\n\nGoroutine 9 (finished) created at:\n  sync.(*WaitGroup).Go()\n      /usr/local/go/src/sync/waitgroup.go:238 +0x70\n==================\nFound 1 data race(s)\nexit status 66\n";
        let reading = read(Mode::Race, Some(1), "contador: 2\n", ours, recorded);
        assert!(reading.ends_as_recorded);
        assert_eq!(
            reading.actual,
            normalize(&recorded_for(Mode::Race, recorded, "corrida.go"))
        );
        // A run without a race fails, whatever it prints.
        assert!(!read(Mode::Race, Some(0), "contador: 2\n", "", recorded).ends_as_recorded);
        assert!(
            !read(Mode::Race, Some(1), "contador: 2\n", ours, "contador: 2\n").ends_as_recorded
        );
    }

    #[test]
    fn inherited_go_variables_are_removed() {
        for name in [
            "GOFLAGS",
            "GOOS",
            "GOARCH",
            "GOEXPERIMENT",
            "GODEBUG",
            "GOPROXY",
            "GOPATH",
            "GOROOT",
            "GOTOOLCHAIN",
            "CGO_ENABLED",
            "CGO_CFLAGS",
            "FORCE_COLOR",
            "CLICOLOR_FORCE",
            "CI",
            "BUILD_NUMBER",
            "DATABASE_URL",
            "LC_ALL",
        ] {
            assert!(is_removed(name), "{name}");
        }
        for name in ["PATH", "HOME", "TMPDIR", "USER", "CIRCLE", "CC"] {
            assert!(!is_removed(name), "{name}");
        }
        let root = scratch("env");
        let goroot = Path::new("/pinned/go");
        let runner = prepared_runner(&root, goroot, &example("ola.go", None, &[]));
        let inherited: Vec<String> = ["GOFLAGS", "GOEXPERIMENT", "CGO_ENABLED", "HOME"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let process = runner.process(&runner.prepared[&0], &inherited);
        let envs: HashMap<&OsStr, Option<&OsStr>> = process.get_envs().collect();
        assert_eq!(envs[OsStr::new("GOEXPERIMENT")], None);
        assert!(!envs.contains_key(OsStr::new("HOME")));
        let set = |name: &str| envs[OsStr::new(name)].map(|value| value.to_owned());
        assert_eq!(set("GOTOOLCHAIN"), Some("local".into()));
        assert_eq!(set("GOENV"), Some("off".into()));
        assert_eq!(set("GOWORK"), Some("off".into()));
        assert_eq!(set("GOFLAGS"), Some("-mod=readonly".into()));
        assert_eq!(set("GOPROXY"), Some("off".into()));
        assert_eq!(set("CGO_ENABLED"), Some("0".into()));
        assert_eq!(set("TZ"), Some("UTC".into()));
        assert_eq!(set("LANG"), Some("C.UTF-8".into()));
        assert_eq!(set("GOCACHE"), Some(root.join("cache/build").into()));
        assert_eq!(set("GOMODCACHE"), Some(root.join("cache/mod").into()));
        let path = set("PATH").unwrap();
        assert_eq!(
            env::split_paths(&path).next(),
            Some(PathBuf::from("/pinned/go/bin")),
            "the pinned go's folder comes first"
        );
        assert_eq!(process.get_program(), Path::new("/pinned/go/bin/go"));
        let args: Vec<&OsStr> = process.get_args().collect();
        assert_eq!(args, ["run", "ola.go"]);
        assert_eq!(
            process.get_current_dir(),
            Some(root.join("ex-0000").as_path())
        );
        // Race mode turns cgo on; an allowed prefix is set on top.
        let race = example(
            "corrida.go",
            Some("GOMAXPROCS=2 go run -race corrida.go"),
            &[],
        );
        let runner = prepared_runner(&root, goroot, &race);
        let process = runner.process(&runner.prepared[&0], &[]);
        let envs: HashMap<&OsStr, Option<&OsStr>> = process.get_envs().collect();
        assert_eq!(envs[OsStr::new("CGO_ENABLED")], Some(OsStr::new("1")));
        assert_eq!(envs[OsStr::new("GOMAXPROCS")], Some(OsStr::new("2")));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn go_variant_of_core_file_is_collected() {
        let tree = lesson::load_tree(&fixture("go-content")).expect("the fixture loads");
        for (lang, name) in [(Lang::Pt, "soma.go"), (Lang::En, "total.go")] {
            let examples = collect(&tree, lang, None);
            let variant = examples
                .iter()
                .find(|example| {
                    example.master == "core/money/01-cents"
                        && example.kind == RunnerKind::Track(Track::Go)
                })
                .expect("the Go variant is an example");
            assert_eq!(variant.file_name, name);
            assert_eq!(variant.lang, "go");
            assert_eq!(variant.command, None);
            assert_eq!(variant.expected, "425\n");
            assert!(plan(variant, &table(), false).is_ok());
        }
    }

    #[test]
    fn varies_entry_matches_go_track() {
        let tree = lesson::load_tree(&fixture("go-content")).expect("the fixture loads");
        let mut examples = collect(&tree, Lang::Pt, None);
        let list = VariesList::parse(
            Path::new("varies.toml"),
            "[[examples]]\nmaster = \"core/money/01-cents\"\nfile = \"soma.go\"\ntrack = \"go\"\nreason = \"timing\"\n",
        )
        .unwrap();
        list.mark(&mut examples);
        let marked: Vec<(&str, RunnerKind)> = examples
            .iter()
            .filter(|example| example.varies.is_some())
            .map(|example| (example.file_name.as_str(), example.kind))
            .collect();
        assert_eq!(marked, [("soma.go", RunnerKind::Track(Track::Go))]);
    }

    #[cfg(unix)]
    #[test]
    fn timeout_applies_to_run_not_prepare() {
        assert_ne!(PREPARE_LIMIT, super::super::TIMEOUT);
        assert!(PREPARE_LIMIT > super::super::TIMEOUT);
        let root = scratch("timeout");
        let goroot = root.join("goroot");
        script(&goroot.join("bin/go"), "sleep 5");
        let example = example("ola.go", None, &[]);
        let runner = prepared_runner(&root, &goroot, &example);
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
    fn missing_go_or_wrong_release_is_an_error() {
        let runner = GoRunner::new(PathBuf::from("/nonexistent/bin/go"), PathBuf::from("cache"));
        assert!(matches!(
            runner.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::Go,
                ..
            })
        ));
        #[cfg(unix)]
        {
            let pins = pins().unwrap();
            let root = scratch("go");
            let go = root.join("go");
            script(&go, "echo go1.24.4");
            let result = check_go(&go, &pins);
            assert!(
                matches!(&result, Err(RunError::Toolchain { message, .. }) if message.contains("go1.27.5") && message.contains("go1.24.4")),
                "{result:?}"
            );
            // The toolchain must be exact: a newer patch is not the pin.
            script(&go, "echo go1.27.6");
            assert!(check_go(&go, &pins).is_err());
            script(&go, &format!("echo {}", pins.toolchain));
            assert!(check_go(&go, &pins).is_ok());
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn pgx_pin_needs_database_url() {
        let table = table();
        let mut banco = example("banco.go", None, &["pgx"]);
        banco.code =
            "package main\n\nimport \"github.com/jackc/pgx/v5/pgxpool\"\n\nvar _ = pgxpool.New\n"
                .to_string();
        let result = plan(&banco, &table, false);
        assert!(
            matches!(&result, Err(RunError::NoDatabase { example, uses }) if example == "pt.md:7" && uses.contains("pgx")),
            "{result:?}"
        );
        assert!(plan(&banco, &table, true).unwrap().database);
        assert!(
            !plan(&example("ola.go", None, &[]), &table, false)
                .unwrap()
                .database
        );
        // `prepare` stops before anything is written or downloaded.
        let root = scratch("pgx");
        let mut runner = GoRunner::new(PathBuf::from("/nonexistent/go"), root.join("cache"));
        // Only checked when `DATABASE_URL` is not set: tests run in
        // parallel threads, so this test does not change the environment.
        if env::var_os("DATABASE_URL").is_none() {
            let work = root.join("work");
            let result = runner.prepare(&[(0, &banco)], &work);
            assert!(
                matches!(&result, Err(RunError::NoDatabase { .. })),
                "{result:?}"
            );
            assert!(!work.join("go.mod").exists());
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn findings_are_split_by_example() {
        let output = "ex-0012/feio.go\nex-0003/sintaxe.go:5:1: expected operand, found '}'\n";
        let split = split_by_example(output).unwrap();
        assert_eq!(split[&12], "feio.go\n");
        assert_eq!(split[&3], "sintaxe.go:5:1: expected operand, found '}'\n");
        let vet = "# lambdaria.example/goexamples/ex-0004\n# [lambdaria.example/goexamples/ex-0004]\nex-0004/vet.go:7:14: fmt.Printf format %d has arg nome of wrong type string\n";
        assert_eq!(
            split_by_example(vet).unwrap()[&4],
            "vet.go:7:14: fmt.Printf format %d has arg nome of wrong type string\n"
        );
        assert!(split_by_example("go: cannot find main module\n").is_err());
    }
}
