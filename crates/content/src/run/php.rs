//! The PHP runner (ADR 034, "PHP"): every PHP example is one file that runs
//! on the pinned PHP release, with the committed `php.ini` and the Composer
//! packages of `crates/content/data/php-examples/`.
//!
//! - **The release.** `php-version.toml` pins the exact PHP release, the
//!   exact module list and Composer with its hash. PHP always runs as
//!   `php -n -c <our php.ini>`, so no setting of the machine is read.
//! - **The pins.** `composer.json` holds the exact version of every package
//!   and, under `extra.lambdaria-pins`, the namespaces each pin allows;
//!   `composer.lock` holds the hashes. `prepare` installs them once per run,
//!   without scripts or plugins. `scan.php` reads each example's names with
//!   PHP's tokenizer, so an example only uses its own pins.
//! - **The checks.** Every file is linted (one batch), and run and test
//!   examples outside `php/php-fundamentals` pass PHPStan at level 8.
//! - **The command** (`files.command`) decides the mode: `php <file>`,
//!   `php -l <file>`, `vendor/bin/phpunit <file>` or `vendor/bin/phpstan
//!   analyse --level <n> <file>`; see `PhpCommand::parse`.
//! - **The environment** of every PHP process is built from a list, never
//!   inherited (`clean`).
//!
//! To run these examples on your machine, use the image of
//! `php-version.toml` with the four extensions of `built`, plus the pinned
//! Composer on `PATH` (or named by `LAMBDARIA_COMPOSER_PHAR`).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::Exit;
use super::cache;
use super::child;
use super::rust::member_name;
use super::{
    Example, Outcome, Reading, Runner, RunnerKind, Verdict, database_name, judge, normalize, psql,
    run_with_timeout,
};
use crate::error::RunError;

/// The PHP, Composer and extension pins.
pub const PHP_VERSION_TOML: &str = include_str!("../../data/php-examples/php-version.toml");
/// The settings every example runs with.
pub const PHP_INI: &str = include_str!("../../data/php-examples/php.ini");
/// The pin table.
pub const COMPOSER_JSON: &str = include_str!("../../data/php-examples/composer.json");
/// The locked packages.
pub const COMPOSER_LOCK: &str = include_str!("../../data/php-examples/composer.lock");
/// The shared PHPStan configuration.
pub const PHPSTAN_NEON: &str = include_str!("../../data/php-examples/phpstan.neon");
/// The token scan behind the name check.
pub const SCAN_PHP: &str = include_str!("../../data/php-examples/scan.php");

/// How long the install, the lint, the name check and the PHPStan runs of a
/// run may take together. Only the program's run counts against an example's
/// timeout.
pub const PREPARE_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The pin (with no packages) whose examples get a fresh database.
pub const DATABASE_PIN: &str = "pdo-pgsql";
/// The pin a PHPUnit test file needs.
pub const PHPUNIT_PIN: &str = "phpunit";
/// The island whose examples are not analysed (the first one, which shows
/// what happens before types are taught).
pub const UNANALYSED_ISLAND: &str = "php/php-fundamentals/";
/// The command comment that allows `new $class` in one example.
pub const DYNAMIC_COMMENT: &str = "dynamic-class";

/// The variable that names the cache folder.
pub const CACHE_VAR: &str = "LAMBDARIA_PHP_EXAMPLES_CACHE";
/// The variable that names `composer.phar`, instead of `composer` on `PATH`.
pub const COMPOSER_VAR: &str = "LAMBDARIA_COMPOSER_PHAR";

/// Held while the runner writes to the shared cache folder and reads it
/// back, because the tests run many runners in parallel threads of one
/// process: two Composer installs writing one download cache can fail
/// ("exists and is not a directory"), and PHP can read `php.ini` of the
/// toolchain check while another thread is rewriting it (no extensions).
// Book ch. 16 (shared state): a `static` `Mutex` is one lock for the whole
// process; it guards no data (`()`), only the right to use the folder.
static CACHE_LOCK: Mutex<()> = Mutex::new(());

/// Takes `CACHE_LOCK`. A panic in another thread poisons it; it guards
/// nothing that could be left half-written, so it is taken anyway.
fn lock_cache() -> MutexGuard<'static, ()> {
    CACHE_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The settings a command may change with `-d`.
pub const INI_SETTINGS: [&str; 11] = [
    "error_reporting",
    "display_errors",
    "zend.assertions",
    "memory_limit",
    "opcache.enable_cli",
    "opcache.jit",
    "opcache.jit_buffer_size",
    "precision",
    "session.use_strict_mode",
    "session.cookie_httponly",
    "session.cookie_samesite",
];

/// The cache folder: Composer's downloads and the runner's `HOME`.
pub fn cache_dir() -> PathBuf {
    cache::resolve(env::var_os(CACHE_VAR), || {
        env::temp_dir().join("lambdaria-php-examples-cache")
    })
}

/// The pin table: each pin name with the namespace prefixes it allows.
// Book ch. 8 (hash maps): a `BTreeMap` keeps the pins sorted by name, so
// messages list them the same way every time.
pub type PinTable = BTreeMap<String, Vec<String>>;

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pins {
    /// The exact PHP release, `8.5.14`.
    pub php: String,
    /// The official image, pinned by digest.
    pub image: String,
    pub composer: String,
    pub composer_sha256: String,
    /// The extensions built with `docker-php-ext-install`.
    pub built: Vec<String>,
    /// Every module `php -m` must list.
    pub extensions: Vec<String>,
    /// Filled from `composer.json`.
    #[serde(skip)]
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(PHP_VERSION_TOML, COMPOSER_JSON, COMPOSER_LOCK)
}

/// Reads the pin files and checks that they agree: every required package
/// has an exact version that the lock holds with a commit reference.
// Book ch. 9 (error handling): each check returns its own message, so the
// error says which file disagrees.
pub fn parse_pins(version: &str, composer: &str, lock: &str) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::PhpPinFile(message);
    let mut pins: Pins =
        toml::from_str(version).map_err(|err| bad(format!("php-version.toml: {err}")))?;
    let composer: serde_json::Value =
        serde_json::from_str(composer).map_err(|err| bad(format!("composer.json: {err}")))?;
    let lock: serde_json::Value =
        serde_json::from_str(lock).map_err(|err| bad(format!("composer.lock: {err}")))?;
    if !pins.image.starts_with(&format!("php:{}-", pins.php)) || !pins.image.contains("@sha256:") {
        return Err(bad(format!(
            "the image must be php:{}-... pinned by digest",
            pins.php
        )));
    }
    let locked: BTreeMap<&str, &serde_json::Value> = lock["packages"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|package| Some((package["name"].as_str()?, package)))
        .collect();
    let exact = Regex::new(r"^\d+(\.\d+){1,3}$").expect("a valid pattern");
    let require = composer["require"]
        .as_object()
        .ok_or_else(|| bad("composer.json has no `require`".to_string()))?;
    for (name, wanted) in require.iter().filter(|(name, _)| *name != "php") {
        let wanted = wanted.as_str().unwrap_or_default();
        if !exact.is_match(wanted) {
            return Err(bad(format!(
                "{name} must have an exact version, not `{wanted}`"
            )));
        }
        let found = locked.get(name.as_str()).filter(|package| {
            package["version"]
                .as_str()
                .is_some_and(|version| version.trim_start_matches('v') == wanted)
                && package["dist"]["reference"].as_str().is_some()
        });
        if found.is_none() {
            return Err(bad(format!("{name} {wanted} is not in composer.lock")));
        }
    }
    pins.table = serde_json::from_value(composer["extra"]["lambdaria-pins"].clone())
        .map_err(|err| bad(format!("composer.json, extra.lambdaria-pins: {err}")))?;
    Ok(pins)
}

/// Checks `deps`: every name must be a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownPhpPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// What a command does.
// Book ch. 6 (enums): each variant carries only the options its mode has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// `php [-d name=value]... <file>`: the program's output.
    Run { settings: Vec<String> },
    /// `php -l <file>`: the syntax check.
    Lint,
    /// `vendor/bin/phpunit <file>`: the PHPUnit report.
    Test {
        filter: Option<String>,
        testdox: bool,
    },
    /// `vendor/bin/phpstan analyse --level <n> <file>`: the findings.
    Analyse { level: String },
}

/// A parsed `files.command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhpCommand {
    pub mode: Mode,
    pub file: String,
    /// The command ends with `# dynamic-class`.
    pub dynamic: bool,
}

impl PhpCommand {
    /// Parses the four shapes of command:
    ///
    /// - `php [-d name=value]{0,3} <file>.php`
    /// - `php -l <file>.php`
    /// - `vendor/bin/phpunit <file>Test.php [--filter name | --testdox]`
    /// - `vendor/bin/phpstan analyse --level <0-10|max> <file>.php`
    ///
    /// Any of them may end with ` # dynamic-class`.
    // Book ch. 6 (`match`) and ch. 19 (patterns): slice patterns pick the
    // shape by its words; `rest @ ..` binds the remaining ones.
    pub fn parse(command: &str) -> Result<PhpCommand, RunError> {
        let bad = |reason: &str| RunError::BadPhpCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let (words, comment) = match command.split_once('#') {
            Some((words, comment)) => (words, Some(comment.trim())),
            None => (command, None),
        };
        let dynamic = match comment {
            None => false,
            Some(DYNAMIC_COMMENT) => true,
            Some(_) => return Err(bad("the only comment allowed is `# dynamic-class`")),
        };
        let words: Vec<&str> = words.split_whitespace().collect();
        let (mode, file) = match words.as_slice() {
            ["php", "-l", file] => (Mode::Lint, *file),
            ["php", rest @ ..] => {
                let mut settings = Vec::new();
                let mut rest = rest;
                while let ["-d", setting, tail @ ..] = rest {
                    settings.push(ini_setting(setting).map_err(bad)?);
                    rest = tail;
                }
                if settings.len() > 3 {
                    return Err(bad("at most three `-d` settings"));
                }
                match rest {
                    [file] => (Mode::Run { settings }, *file),
                    _ => return Err(bad("expected `php [-d name=value] <file>.php`")),
                }
            }
            ["vendor/bin/phpunit", rest @ ..] => {
                let (file, options) = match rest {
                    [file, options @ ..] if !file.starts_with('-') => (file, options),
                    [options @ .., file] => (file, options),
                    [] => return Err(bad("no file")),
                };
                let (filter, testdox) = match options {
                    [] => (None, false),
                    ["--testdox"] => (None, true),
                    ["--filter", name] if !name.starts_with('-') => (Some(name.to_string()), false),
                    _ => return Err(bad("only `--filter <name>` or `--testdox`")),
                };
                (Mode::Test { filter, testdox }, *file)
            }
            ["vendor/bin/phpstan", "analyse", "--level", level, file] => {
                if *level != "max" && !level.parse::<u8>().is_ok_and(|level| level <= 10) {
                    return Err(bad("`--level` takes 0 to 10 or max"));
                }
                (
                    Mode::Analyse {
                        level: level.to_string(),
                    },
                    *file,
                )
            }
            _ => return Err(bad("not one of the four PHP command shapes")),
        };
        if file.starts_with('-') {
            return Err(bad("unknown option"));
        }
        Ok(PhpCommand {
            mode,
            file: file.to_string(),
            dynamic,
        })
    }

    /// The command's file must be the heading's.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        if self.file == file_name {
            Ok(())
        } else {
            Err(RunError::BadPhpCommand {
                command: command.to_string(),
                reason: format!(
                    "the file is `{}`, the heading's is `{file_name}`",
                    self.file
                ),
            })
        }
    }
}

/// `name=value` with a name from `INI_SETTINGS` and a plain value.
fn ini_setting(setting: &str) -> Result<String, &'static str> {
    let (name, value) = setting.split_once('=').ok_or("`-d` takes name=value")?;
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.-".contains(c));
    if INI_SETTINGS.contains(&name) && plain {
        Ok(setting.to_string())
    } else {
        Err(
            "`-d` takes name=value with a name from the list in docs/content-format.md and a plain value",
        )
    }
}

/// A file name: a PHP file of letters, digits and `_`.
pub fn check_file(file_name: &str) -> Result<(), RunError> {
    let valid = Regex::new(r"^[A-Za-z][A-Za-z0-9_]*\.php$").expect("a valid pattern");
    if valid.is_match(file_name) {
        Ok(())
    } else {
        Err(RunError::BadPhpExample {
            example: file_name.to_string(),
            reason: "use letters, digits and `_` (starting with a letter) and the `.php` extension"
                .to_string(),
        })
    }
}

/// What `scan.php` found in one file.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Scan {
    /// Names from outside the file that PHP does not declare.
    pub names: Vec<String>,
    /// The source of each `require`/`include` target.
    pub requires: Vec<String>,
    /// The lines with a `new $class`.
    pub dynamic: Vec<usize>,
    /// The file's namespaces that installed packages already use.
    pub claimed: Vec<String>,
}

/// Checks what an example refers to against its own pins.
pub fn check_names(
    scan: &Scan,
    deps: &[String],
    table: &PinTable,
    dynamic_allowed: bool,
    place: &str,
) -> Result<(), RunError> {
    let fail = |reason: String| RunError::BadPhpExample {
        example: place.to_string(),
        reason,
    };
    // Book ch. 13 (iterators): `flat_map` turns the deps into one stream of
    // the prefixes their pins allow.
    let prefixes: Vec<&String> = deps
        .iter()
        .filter_map(|dep| table.get(dep))
        .flatten()
        .collect();
    // Book ch. 13 (closures): `allowed` captures `prefixes` and is used
    // for both lists of names.
    let allowed = |name: &str| {
        let with_separator = format!("{name}\\");
        prefixes
            .iter()
            .any(|prefix| with_separator.starts_with(prefix.as_str()))
    };
    // Without `deps` there is no `vendor` folder, so nothing can be loaded.
    for name in scan.claimed.iter().filter(|_| !deps.is_empty()) {
        if !allowed(name) {
            return Err(fail(format!(
                "`namespace {name}` belongs to a package its `deps` pins do not allow"
            )));
        }
    }
    for name in &scan.names {
        if !allowed(name) {
            return Err(fail(format!(
                "`{name}` is not PHP's, the example's or allowed by its `deps` pins"
            )));
        }
    }
    for target in &scan.requires {
        let target = target.replace('"', "'");
        if target.contains("vendor") {
            if target != "__DIR__.'/vendor/autoload.php'" {
                return Err(fail(
                    "load packages with `require __DIR__ . '/vendor/autoload.php';`".to_string(),
                ));
            }
            if deps.is_empty() {
                return Err(fail(
                    "it requires vendor/autoload.php but has no `deps`".to_string(),
                ));
            }
        } else if target.contains("..") || target.starts_with("'/") {
            return Err(fail(format!(
                "`require {target}` leaves the example's folder"
            )));
        }
    }
    match scan.dynamic.first() {
        Some(line) if !dynamic_allowed => Err(fail(format!(
            "line {line}: `new` with a name built at run time needs `# {DYNAMIC_COMMENT}` in the command"
        ))),
        _ => Ok(()),
    }
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: PhpCommand,
    /// Whether it gets a fresh database.
    pub database: bool,
    /// Whether PHPStan at level 8 checks it in `prepare`.
    pub analysed: bool,
    /// Whether a parse error fails it in `prepare`.
    pub linted: bool,
}

/// Checks one example (file name, command, pins, database) and says how to
/// run it. `has_database` is whether `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem, so the
// caller learns which example is wrong before anything is installed.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    check_file(&example.file_name)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| format!("php {}", example.file_name));
    let command = PhpCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    if matches!(command.mode, Mode::Test { .. }) {
        let reason = if !example.file_name.ends_with("Test.php") {
            Some("a PHPUnit run needs a `*Test.php` file".to_string())
        } else if !example.deps.iter().any(|dep| dep == PHPUNIT_PIN) {
            Some(format!("a test needs the `{PHPUNIT_PIN}` pin in `deps`"))
        } else {
            None
        };
        if let Some(reason) = reason {
            return Err(RunError::BadPhpExample {
                example: place,
                reason,
            });
        }
    }
    let database = example.deps.iter().any(|dep| dep == DATABASE_PIN);
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: "the pdo-pgsql pin".to_string(),
        });
    }
    let recorded = &example.expected;
    let shows_parse_error = recorded.contains("Parse error:");
    let linted = command.mode != Mode::Lint && !shows_parse_error;
    let analysed = linted
        && matches!(command.mode, Mode::Run { .. } | Mode::Test { .. })
        && !example.master.starts_with(UNANALYSED_ISLAND);
    Ok(Plan {
        command,
        database,
        analysed,
        linted,
    })
}

/// The environment of every PHP and Composer process: nothing inherited but
/// `PATH`, so no `PHP_*`, `PHPRC`, `COMPOSER_*`, `XDEBUG_*`, `TERM` or
/// secret of this process can change an output or be printed by an example.
// Book ch. 8 (collections): `env_clear` then `env` for each name of a list
// is an allowlist; removing names one by one would miss the next one.
fn clean(mut command: Command, home: &Path) -> Command {
    command.env_clear();
    if let Some(path) = env::var_os("PATH") {
        command.env("PATH", path);
    }
    command
        .env("HOME", home)
        .env("LANG", "C.UTF-8")
        .env("TZ", "UTC")
        .env("NO_COLOR", "1");
    command
}

/// The variables of a database example: a PDO DSN, the user and the
/// password, from the `postgres://` URL of `DATABASE_URL`.
pub fn database_env(admin: &str, name: &str) -> Option<[(&'static str, String); 3]> {
    let rest = admin.split_once("://")?.1;
    let authority = rest.split(['/', '?']).next().filter(|a| !a.is_empty())?;
    let (user, host) = authority.rsplit_once('@').unwrap_or(("", authority));
    let (user, password) = user.split_once(':').unwrap_or((user, ""));
    let (host, port) = host.split_once(':').unwrap_or((host, "5432"));
    Some([
        (
            "DATABASE_URL",
            format!("pgsql:host={host};port={port};dbname={name}"),
        ),
        ("DB_USER", user.to_string()),
        ("DB_PASSWORD", password.to_string()),
    ])
}

/// Removes the paths of this run: the example's folder disappears and the
/// shared install's `vendor` keeps its name. `dirs` are the spellings of the
/// runner's folders, the real path first.
fn strip_run_paths(text: &str, folder: &Path, shared: &Path) -> String {
    let mut text = text.to_string();
    for (dir, replacement) in [(shared, ""), (folder, "")] {
        let mut roots = vec![dir.display().to_string()];
        if let Ok(real) = dir.canonicalize() {
            roots.insert(0, real.display().to_string());
        }
        for root in roots {
            text = text.replace(&format!("{root}/"), replacement);
        }
    }
    text
}

/// The normalization both the actual and the recorded output go through, so
/// a lesson may paste what a reader's terminal shows.
// Book ch. 13 (iterators) and ch. 8 (strings): each `replace_all` returns a
// `Cow<str>`, borrowed when nothing matched, and feeds the next one.
pub fn normalize_output(text: &str, file_name: &str) -> String {
    let rules: [(String, &str); 6] = [
        (
            // Any machine's absolute path to the heading's file.
            format!(
                r#"(^|[\s('"])(?:/[^/\s:()'"]+)+/({})\b"#,
                regex::escape(file_name)
            ),
            "${1}${2}",
        ),
        (
            r#"(^|[\s('"])(?:/[^/\s:()'"]+)+?/vendor/"#.to_string(),
            "${1}vendor/",
        ),
        // Object handles of `var_dump` and `debug_zval_dump`.
        (r"(object\([^)\n]*\))#\d+".to_string(), "${1}#N"),
        (r"(resource\(|Resource id #)\d+".to_string(), "${1}N"),
        // PHPUnit's closing line.
        (
            r"Time: [\d:.]+(?: \w+)?, Memory: [\d.]+ ?[KMG]B".to_string(),
            "Time: 00:00, Memory: N MB",
        ),
        (
            r"\(tried to allocate \d+ bytes\)".to_string(),
            "(tried to allocate N bytes)",
        ),
    ];
    rules
        .iter()
        .fold(text.to_string(), |text, (pattern, with)| {
            Regex::new(pattern)
                .expect("a valid pattern")
                .replace_all(&text, *with)
                .into_owned()
        })
}

/// Whether the recorded output shows PHP's own messages, which go to stderr.
pub fn shows_diagnostics(recorded: &str) -> bool {
    Regex::new(r"(?m)^(?:PHP )?(?:Warning|Notice|Deprecated|Fatal error|Parse error): ")
        .expect("a valid pattern")
        .is_match(recorded)
}

/// The code of a last line `exit status N`.
fn recorded_exit_status(recorded: &str) -> Option<i32> {
    normalize(recorded)
        .lines()
        .next_back()?
        .strip_prefix("exit status ")?
        .parse()
        .ok()
}

/// `normalize`, plus the blank lines at the start dropped (PHP writes one
/// before each message).
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the PHP rules read from a finished run, by mode. `stdout` and
/// `stderr` already have their paths normalized.
pub fn read(mode: &Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // Book ch. 6 (`match`): each mode says which exit code it must end with
    // and which text it compares.
    let (expected_code, actual) = match mode {
        Mode::Run { .. } => {
            let mut text = stdout.to_string();
            if shows_diagnostics(recorded) {
                text.push_str(stderr);
            }
            let fatal = recorded.contains("Fatal error:") || recorded.contains("Parse error:");
            match recorded_exit_status(recorded) {
                Some(status) => {
                    let shown = format!("exit status {}", code.unwrap_or(-1));
                    let text = compared(&text);
                    let text = if text.is_empty() {
                        shown
                    } else {
                        format!("{text}\n{shown}")
                    };
                    (status, text)
                }
                None => (if fatal { 255 } else { 0 }, text),
            }
        }
        // A terminal shows the parse error (stderr) before the summary.
        Mode::Lint => (
            if recorded.contains("No syntax errors detected") {
                0
            } else {
                255
            },
            format!("{stderr}{stdout}"),
        ),
        // PHPUnit: 1 for failed assertions, 2 for errors.
        Mode::Test { .. } => (
            if recorded.contains("ERRORS!") {
                2
            } else {
                i32::from(recorded.contains("FAILURES!"))
            },
            stdout.to_string(),
        ),
        Mode::Analyse { .. } => (
            i32::from(!recorded.contains("[OK] No errors")),
            stdout.to_string(),
        ),
    };
    let ends = code == Some(expected_code);
    Reading {
        actual: compared(&actual),
        ends_as_recorded: ends,
        expected_exit: Exit::Code(expected_code),
        clean: ends,
    }
}

/// `composer.phar`: the one named by `LAMBDARIA_COMPOSER_PHAR`, or the
/// `composer` found on `PATH`.
fn find_composer() -> Option<PathBuf> {
    if let Some(named) = env::var_os(COMPOSER_VAR) {
        return Some(PathBuf::from(named));
    }
    let path: OsString = env::var_os("PATH")?;
    env::split_paths(&path)
        .map(|dir| dir.join("composer"))
        .find(|candidate| candidate.is_file())
}

/// Runs a short command to completion and returns its stdout, or its output
/// as the error.
fn query(mut command: Command) -> Result<String, String> {
    let output = command.output().map_err(|err| format!("`php`: {err}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "php: {}{}",
            text.trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Compares the release and the module list of `php -m` with the pins.
pub fn check_modules(pins: &Pins, release: &str, modules: &str) -> Result<(), String> {
    if release.trim() != pins.php {
        return Err(format!(
            "PHP is {}, the pinned release is {} (use the image of php-version.toml)",
            release.trim(),
            pins.php
        ));
    }
    // `php -m` prints `[PHP Modules]` and `[Zend Modules]` headings.
    let loaded: BTreeSet<&str> = modules
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('['))
        .collect();
    let wanted: BTreeSet<&str> = pins.extensions.iter().map(String::as_str).collect();
    // Book ch. 8 (collections): set differences give what is missing and
    // what is extra.
    let missing: Vec<&str> = wanted.difference(&loaded).copied().collect();
    let extra: Vec<&str> = loaded.difference(&wanted).copied().collect();
    if missing.is_empty() && extra.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "the PHP {} extensions differ from php-version.toml: missing [{}], extra [{}]",
            pins.php,
            missing.join(", "),
            extra.join(", ")
        ))
    }
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// Its folder, `<root>/ex-<index>`, with its file in it.
    folder: PathBuf,
}

/// What a check found in one example in `prepare`.
#[derive(Debug, Clone, PartialEq)]
struct Finding {
    why: &'static str,
    output: String,
}

/// The PHP runner: the `php` program and the cache folder, and after
/// `prepare` the work folder, each example's plan and what the checks found.
pub struct PhpRunner {
    php: PathBuf,
    cache: PathBuf,
    /// The runner's folder: `shared/` (the install) and one folder per
    /// example.
    root: PathBuf,
    /// `DATABASE_URL`, for the examples with the `pdo-pgsql` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    findings: HashMap<usize, Finding>,
}

impl PhpRunner {
    /// A runner with the program `php` and the cache folder `cache`.
    pub fn new(php: PathBuf, cache: PathBuf) -> PhpRunner {
        PhpRunner {
            php,
            cache,
            root: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
            findings: HashMap::new(),
        }
    }

    fn home(&self) -> PathBuf {
        self.cache.join("home")
    }

    fn shared(&self) -> PathBuf {
        self.root.join("shared")
    }

    /// `php -n -c <ini>` with the cleaned environment.
    fn command(&self, ini: &Path) -> Command {
        let mut command = clean(child::command(&self.php, &[]), &self.home());
        command.arg("-n").arg("-c").arg(ini);
        command
    }

    fn php_command(&self) -> Command {
        self.command(&self.root.join("php.ini"))
    }

    /// The process that runs one prepared example, in its folder.
    fn process(&self, prepared: &Prepared) -> Command {
        let mut process = self.php_command();
        let file = &prepared.plan.command.file;
        // Book ch. 6 (`match`): one command line per mode.
        match &prepared.plan.command.mode {
            Mode::Run { settings } => {
                for setting in settings {
                    process.arg("-d").arg(setting);
                }
                process.arg(file);
            }
            Mode::Lint => {
                process.arg("-l").arg(file);
            }
            Mode::Test { filter, testdox } => {
                process.args([
                    "vendor/bin/phpunit",
                    "--no-configuration",
                    "--do-not-record-test-run-history",
                ]);
                if let Some(name) = filter {
                    process.arg("--filter").arg(name);
                }
                if *testdox {
                    process.arg("--testdox");
                }
                process.arg(file);
            }
            Mode::Analyse { level } => {
                self.phpstan_args(&mut process, &self.root.join("phpstan.neon"), level);
                process.arg(file);
            }
        }
        process.current_dir(&prepared.folder);
        process
    }

    fn phpstan_args(&self, command: &mut Command, neon: &Path, level: &str) {
        command
            .arg(self.shared().join("vendor/bin/phpstan"))
            .args(["analyse", "--configuration"])
            .arg(neon)
            .args(["--no-progress", "--memory-limit=512M", "--level", level]);
    }

    fn write(path: &Path, text: &str) -> Result<(), RunError> {
        fs::write(path, text).map_err(|err| RunError::io(path, &err))
    }

    fn create(path: &Path) -> Result<(), RunError> {
        fs::create_dir_all(path).map_err(|err| RunError::io(path, &err))
    }

    /// Runs one preparation step, within what is left of the limit.
    fn step(
        &self,
        command: Command,
        name: &str,
        deadline: Instant,
    ) -> Result<(Option<i32>, String, String), RunError> {
        let logs = self.root.join("logs");
        Self::create(&logs)?;
        match run_with_timeout(
            command,
            &logs.join(format!("{name}.out")),
            &logs.join(format!("{name}.err")),
            deadline.saturating_duration_since(Instant::now()),
        )? {
            Outcome::TimedOut => Err(RunError::PhpPrepareTimedOut),
            Outcome::TooMuchOutput => Err(RunError::PrepareTooMuchOutput),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, stdout, stderr)),
        }
    }

    /// One `composer install` from the committed lock, after checking the
    /// hash of `composer.phar`.
    fn install(&self, pins: &Pins, composer: &Path, deadline: Instant) -> Result<(), RunError> {
        let bytes = fs::read(composer).map_err(|err| RunError::io(composer, &err))?;
        let hash: String = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if hash != pins.composer_sha256 {
            return Err(RunError::Php(format!(
                "{} is not the pinned Composer {}: its SHA-256 is {hash}",
                composer.display(),
                pins.composer
            )));
        }
        let shared = self.shared();
        Self::create(&shared)?;
        Self::write(&shared.join("composer.json"), COMPOSER_JSON)?;
        Self::write(&shared.join("composer.lock"), COMPOSER_LOCK)?;
        let mut install = self.php_command();
        install
            .arg(composer)
            .args([
                "install",
                "--no-interaction",
                "--no-scripts",
                "--no-plugins",
                "--no-progress",
                "--no-ansi",
                "--prefer-dist",
                "--classmap-authoritative",
            ])
            .env("COMPOSER_HOME", self.home().join("composer"))
            .env("COMPOSER_CACHE_DIR", self.cache.join("composer"))
            .env("COMPOSER_ALLOW_SUPERUSER", "1")
            // Without it Composer asks git for the version of the project
            // around the folder, which git refuses in a CI container.
            .env("COMPOSER_ROOT_VERSION", "1.0.0")
            .current_dir(&shared);
        let _lock = lock_cache();
        let (code, stdout, stderr) = self.step(install, "composer", deadline)?;
        let output = format!("{stdout}{stderr}");
        if code != Some(0) || output.contains("lock file is not up to date") {
            return Err(RunError::Php(format!(
                "composer install: {}",
                output.trim()
            )));
        }
        Ok(())
    }

    /// Scans every example's names with one `php scan.php`.
    fn scan(&self, deadline: Instant) -> Result<BTreeMap<String, Scan>, RunError> {
        let mut scan = self.php_command();
        scan.arg("scan.php").current_dir(&self.root);
        for prepared in self.prepared.values() {
            scan.arg(format!(
                "{}/{}",
                folder_name(&prepared.folder),
                prepared.plan.command.file
            ));
        }
        let (code, stdout, stderr) = self.step(scan, "scan", deadline)?;
        let bad = |why: String| RunError::Php(format!("the name check failed: {why}"));
        if code != Some(0) {
            return Err(bad(format!("{}{}", stdout.trim(), stderr.trim())));
        }
        serde_json::from_str(&stdout).map_err(|err| bad(err.to_string()))
    }

    /// One `php -l` over every file that must parse.
    fn lint(&mut self, deadline: Instant) -> Result<(), RunError> {
        let mut files: Vec<(usize, String)> = self
            .prepared
            .iter()
            .filter(|(_, prepared)| prepared.plan.linted)
            .map(|(index, prepared)| {
                (
                    *index,
                    format!("{}/{}", member_name(*index), prepared.plan.command.file),
                )
            })
            .collect();
        if files.is_empty() {
            return Ok(());
        }
        files.sort_unstable();
        let mut lint = self.php_command();
        lint.arg("-l")
            .args(files.iter().map(|(_, file)| file))
            .current_dir(&self.root);
        let (code, stdout, stderr) = self.step(lint, "lint", deadline)?;
        if code == Some(0) {
            return Ok(());
        }
        let mut found = false;
        for (index, file) in &files {
            if !stdout
                .lines()
                .any(|line| line == format!("Errors parsing {file}"))
            {
                continue;
            }
            let folder = format!("{}/", member_name(*index));
            let output = stderr
                .lines()
                .filter(|line| line.contains(file.as_str()))
                .map(|line| line.replace(&folder, ""))
                .collect::<Vec<_>>()
                .join("\n");
            self.findings.insert(
                *index,
                Finding {
                    why: "`php -l` rejected the file",
                    output,
                },
            );
            found = true;
        }
        if found {
            Ok(())
        } else {
            Err(RunError::Php(format!(
                "lint: {}",
                format!("{stdout}{stderr}").trim()
            )))
        }
    }

    /// PHPStan at level 8 over one example. `Some` is what it found.
    fn analyse_one(&self, index: usize, deadline: Instant) -> Result<Option<Finding>, RunError> {
        let prepared = &self.prepared[&index];
        // Each example has its own configuration that only adds a result
        // cache folder of its own, so parallel runs never share one.
        let neon = self
            .root
            .join("neon")
            .join(format!("{}.neon", member_name(index)));
        Self::write(
            &neon,
            &format!(
                "includes:\n    - {}\nparameters:\n    tmpDir: {}\n",
                self.root.join("phpstan.neon").display(),
                self.root
                    .join("phpstan-tmp")
                    .join(member_name(index))
                    .display()
            ),
        )?;
        let mut analyse = self.php_command();
        self.phpstan_args(&mut analyse, &neon, "8");
        analyse
            .args(["--error-format=raw", &prepared.plan.command.file])
            .current_dir(&prepared.folder);
        let (code, stdout, stderr) = self.step(analyse, &member_name(index), deadline)?;
        let output = strip_run_paths(&stdout, &prepared.folder, &self.shared());
        match code {
            Some(0) => Ok(None),
            Some(1) if !output.trim().is_empty() => Ok(Some(Finding {
                why: "PHPStan level 8 found problems; every run and test example outside php/php-fundamentals passes it",
                output,
            })),
            _ => Err(RunError::Php(format!(
                "phpstan of {}: {}{}",
                member_name(index),
                output.trim(),
                stderr.trim()
            ))),
        }
    }

    /// PHPStan over every example that needs it, one process per example so
    /// two examples that declare the same class never meet, and in parallel.
    // Book ch. 16 (threads): `thread::scope` lets the workers borrow `self`
    // for as long as the scope lasts; an atomic counter hands out the next
    // example and a `Mutex` collects the results.
    fn analyse_all(&mut self, deadline: Instant) -> Result<(), RunError> {
        let mut todo: Vec<usize> = self
            .prepared
            .iter()
            .filter(|(index, prepared)| {
                prepared.plan.analysed && !self.findings.contains_key(index)
            })
            .map(|(index, _)| *index)
            .collect();
        todo.sort_unstable();
        Self::create(&self.root.join("neon"))?;
        let next = AtomicUsize::new(0);
        let results = Mutex::new(Vec::new());
        let workers = thread::available_parallelism().map_or(2, |n| n.get());
        let runner = &*self;
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    while let Some(&index) = todo.get(next.fetch_add(1, Ordering::SeqCst)) {
                        let outcome = runner.analyse_one(index, deadline);
                        results
                            .lock()
                            .expect("no worker panics")
                            .push((index, outcome));
                    }
                });
            }
        });
        for (index, outcome) in results.into_inner().expect("no worker panics") {
            if let Some(finding) = outcome? {
                self.findings.insert(index, finding);
            }
        }
        Ok(())
    }
}

/// The `ex-NNNN` name of an example's folder.
fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

impl Runner for PhpRunner {
    // Book ch. 18 (trait objects): the same `Runner` trait as the other
    // runners, so `runners()` holds one more `Box<dyn Runner>`.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Php)
    }

    /// Checks the pinned release and the exact module list.
    fn check_toolchain(&self) -> Result<(), RunError> {
        let toolchain = |message: String| RunError::Toolchain {
            track: Track::Php,
            message,
        };
        let pins = pins()?;
        let dir = self.cache.join("toolchain-check");
        Self::create(&dir)?;
        let ini = dir.join("php.ini");
        // Kept until both PHP processes below have read the file.
        let _lock = lock_cache();
        Self::write(&ini, PHP_INI)?;
        let mut release = self.command(&ini);
        release.args(["-r", "echo PHP_VERSION, PHP_EOL;"]);
        let release = query(release).map_err(toolchain)?;
        let mut modules = self.command(&ini);
        modules.arg("-m");
        let modules = query(modules).map_err(toolchain)?;
        check_modules(&pins, &release, &modules).map_err(toolchain)
    }

    /// Checks every example, installs the pins once, writes each example's
    /// folder, checks its names, lints and analyses, within `PREPARE_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, before anything is installed.
        let plans: Vec<(usize, &Example, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some())
                    .map(|plan| (*index, *example, plan))
            })
            .collect::<Result<_, _>>()?;
        Self::create(&self.home())?;
        Self::create(&self.root)?;
        for (name, text) in [
            ("php.ini", PHP_INI),
            ("phpstan.neon", PHPSTAN_NEON),
            ("scan.php", SCAN_PHP),
        ] {
            Self::write(&self.root.join(name), text)?;
        }
        let deadline = Instant::now() + PREPARE_LIMIT;
        let composer = find_composer().ok_or_else(|| {
            RunError::Php(format!(
                "Composer {} is not on PATH (or set {COMPOSER_VAR})",
                pins.composer
            ))
        })?;
        self.install(&pins, &composer, deadline)?;
        let vendor = self.shared().join("vendor");
        for (index, example, plan) in &plans {
            let folder = self.root.join(member_name(*index));
            Self::create(&folder)?;
            let mut code = example.code.clone();
            if !code.ends_with('\n') {
                code.push('\n');
            }
            Self::write(&folder.join(&example.file_name), &code)?;
            if !example.deps.is_empty() {
                let link = folder.join("vendor");
                symlink(&vendor, &link).map_err(|err| RunError::io(&link, &err))?;
            }
            self.prepared.insert(
                *index,
                Prepared {
                    plan: plan.clone(),
                    folder,
                },
            );
        }
        let scans = self.scan(deadline)?;
        for (index, example, plan) in &plans {
            let file = format!("{}/{}", member_name(*index), example.file_name);
            let Some(scan) = scans.get(&file) else {
                return Err(RunError::Php(format!("the name check skipped {file}")));
            };
            check_names(
                scan,
                &example.deps,
                &pins.table,
                plan.command.dynamic,
                &format!("{}:{}", example.path.display(), example.line),
            )?;
        }
        self.lint(deadline)?;
        self.analyse_all(deadline)
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let Some(prepared) = self.prepared.get(&index) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::Php)));
        };
        let recorded = normalize_output(&example.expected, &example.file_name);
        // A file a check rejected fails without running.
        if let Some(finding) = self.findings.get(&index) {
            return Ok(Verdict::Mismatch {
                code: None,
                expected_exit: Exit::Any,
                expected: normalize(&recorded),
                actual: normalize(&finding.output),
                stderr: finding.why.to_string(),
            });
        }
        let mut process = self.process(prepared);
        let database = match (prepared.plan.database, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let variables = database_env(admin, &name).ok_or_else(|| {
                    RunError::Database("cannot read DATABASE_URL as a postgres URL".to_string())
                })?;
                psql(
                    admin,
                    &[
                        format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)"),
                        format!("CREATE DATABASE {name}"),
                    ],
                )?;
                process.envs(variables);
                Some((admin, name))
            }
            _ => None,
        };
        // Book ch. 16 (concurrency): the example is a separate process; a
        // timeout stops its whole group, forked children included, and so
        // does a normal end or an error.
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
        let shared = self.shared();
        Ok(judge(
            outcome,
            &recorded,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                let normalized = |text: &str| {
                    let text = strip_run_paths(text, &prepared.folder, &shared);
                    normalize_output(&text, &example.file_name)
                };
                read(
                    &prepared.plan.command.mode,
                    code,
                    &normalized(stdout),
                    &normalized(stderr),
                    &recorded,
                )
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::collect;
    use lambdaria_shared::content::Lang;

    fn table() -> PinTable {
        pins().expect("the bundled pins are good").table
    }

    fn example(file: &str, command: Option<&str>, deps: &[&str]) -> Example {
        Example {
            kind: RunnerKind::Track(Track::Php),
            lang: "php".to_string(),
            path: PathBuf::from("en.md"),
            master: "php/php-tooling/01-a".to_string(),
            line: 3,
            file_name: file.to_string(),
            code: String::new(),
            expected: String::new(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn mode(command: &str) -> Mode {
        PhpCommand::parse(command).expect("a valid command").mode
    }

    fn run_mode() -> Mode {
        Mode::Run {
            settings: Vec::new(),
        }
    }

    fn fixture(lang: Lang) -> Vec<Example> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/php-content");
        let tree = crate::lesson::load_tree(&root).expect("the fixture loads");
        collect(&tree, lang, None)
    }

    #[test]
    fn php_runner_takes_php_blocks() {
        let runner = PhpRunner::new(PathBuf::from("php"), PathBuf::new());
        assert_eq!(runner.kind(), RunnerKind::Track(Track::Php));
        assert!(
            fixture(Lang::En)
                .iter()
                .any(|example| example.kind == runner.kind() && example.file_name == "hello.php")
        );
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
    fn php_variant_of_core_file_is_collected() {
        assert!(
            fixture(Lang::Pt)
                .iter()
                .any(|example| example.master.starts_with("core/")
                    && example.kind == RunnerKind::Track(Track::Php)
                    && example.file_name == "total.php")
        );
    }

    #[test]
    fn varies_entry_matches_php_track() {
        let text = "[[examples]]\nmaster = \"php/php-tooling/01-a\"\nfile = \"a.php\"\ntrack = \"php\"\nreason = \"why\"\n";
        let list = crate::varies::VariesList::parse(Path::new("v.toml"), text).unwrap();
        assert_eq!(list.reason(&example("a.php", None, &[])), Some("why"));
    }

    #[test]
    fn php_command_shapes_are_parsed() {
        assert_eq!(mode("php a.php"), run_mode());
        assert_eq!(
            mode("php -d precision=17 -d zend.assertions=-1 a.php"),
            Mode::Run {
                settings: vec!["precision=17".into(), "zend.assertions=-1".into()]
            }
        );
        assert_eq!(mode("php -l a.php"), Mode::Lint);
        assert_eq!(
            mode("vendor/bin/phpunit ATest.php --testdox"),
            Mode::Test {
                filter: None,
                testdox: true
            }
        );
        assert_eq!(
            mode("vendor/bin/phpunit --filter testA ATest.php"),
            Mode::Test {
                filter: Some("testA".into()),
                testdox: false
            }
        );
        assert_eq!(
            mode("vendor/bin/phpstan analyse --level max a.php"),
            Mode::Analyse {
                level: "max".into()
            }
        );
        assert!(
            PhpCommand::parse("php a.php # dynamic-class")
                .unwrap()
                .dynamic
        );
    }

    #[test]
    fn unknown_php_command_is_an_error() {
        for command in [
            "composer test",
            "php -S localhost:8000",
            "php a.php b.php",
            "php a.php # why",
            "vendor/bin/phpstan analyse --level 11 a.php",
            "vendor/bin/phpunit --testdox --filter a ATest.php",
        ] {
            assert!(
                matches!(
                    PhpCommand::parse(command),
                    Err(RunError::BadPhpCommand { .. })
                ),
                "{command}"
            );
        }
    }

    #[test]
    fn ini_setting_must_be_on_the_list() {
        assert!(PhpCommand::parse("php -d memory_limit=16M a.php").is_ok());
        assert!(PhpCommand::parse("php -d extension=ffi a.php").is_err());
        assert!(PhpCommand::parse("php -d precision=$(id) a.php").is_err());
        let four = "php -d precision=1 -d precision=2 -d precision=3 -d precision=4 a.php";
        assert!(PhpCommand::parse(four).is_err());
    }

    #[test]
    fn command_file_must_match_heading() {
        let wrong = example("a.php", Some("php b.php"), &[]);
        assert!(matches!(
            plan(&wrong, &table(), false),
            Err(RunError::BadPhpCommand { .. })
        ));
    }

    #[test]
    fn test_mode_needs_a_test_file() {
        let plain = example(
            "price.php",
            Some("vendor/bin/phpunit price.php"),
            &["phpunit"],
        );
        assert!(plan(&plain, &table(), false).is_err());
        let test = example(
            "PriceTest.php",
            Some("vendor/bin/phpunit PriceTest.php"),
            &["phpunit"],
        );
        assert!(plan(&test, &table(), false).unwrap().analysed);
    }

    #[test]
    fn php_deps_must_be_pin_names() {
        let wrong = example("a.php", None, &["phpunit/phpunit"]);
        assert!(matches!(
            plan(&wrong, &table(), false),
            Err(RunError::UnknownPhpPin { .. })
        ));
    }

    fn scan_of(names: &[&str], requires: &[&str]) -> Scan {
        Scan {
            names: names.iter().map(|name| name.to_string()).collect(),
            requires: requires.iter().map(|target| target.to_string()).collect(),
            dynamic: Vec::new(),
            claimed: Vec::new(),
        }
    }

    fn check(scan: &Scan, deps: &[&str], dynamic: bool) -> Result<(), RunError> {
        let deps: Vec<String> = deps.iter().map(|dep| dep.to_string()).collect();
        check_names(scan, &deps, &table(), dynamic, "en.md:3")
    }

    #[test]
    fn undeclared_namespace_is_an_error() {
        let laravel = scan_of(&["Illuminate\\Container\\Container"], &[]);
        assert!(check(&laravel, &["laravel"], false).is_ok());
        assert!(check(&laravel, &["psr7"], false).is_err());
        let symfony = scan_of(&["Symfony\\Component\\HttpFoundation\\Request"], &[]);
        assert!(check(&symfony, &["laravel"], false).is_err());
        let built = Scan {
            dynamic: vec![7],
            ..Scan::default()
        };
        assert!(check(&built, &[], false).is_err());
        assert!(check(&built, &[], true).is_ok());
    }

    #[test]
    fn claiming_a_package_namespace_needs_its_pin() {
        let scan = Scan {
            claimed: vec!["Illuminate\\Support".to_string()],
            ..Scan::default()
        };
        assert!(check(&scan, &["laravel"], false).is_ok());
        assert!(check(&scan, &["log"], false).is_err());
        assert!(check(&scan, &[], false).is_ok());
    }

    #[test]
    fn vendor_autoload_without_deps_is_an_error() {
        let autoload = scan_of(&[], &["__DIR__.\"/vendor/autoload.php\""]);
        assert!(check(&autoload, &[], false).is_err());
        assert!(check(&autoload, &["log"], false).is_ok());
        assert!(check(&scan_of(&[], &["'vendor/autoload.php'"]), &["log"], false).is_err());
        assert!(check(&scan_of(&[], &["'/etc/passwd'"]), &[], false).is_err());
    }

    fn matches(mode: &Mode, code: i32, stdout: &str, stderr: &str, recorded: &str) -> bool {
        let reading = read(mode, Some(code), stdout, stderr, recorded);
        reading.ends_as_recorded && reading.actual == compared(recorded)
    }

    #[test]
    fn fatal_output_includes_stderr_and_exit_255() {
        let stderr = "\nFatal error: Uncaught TypeError: x in a.php:2\n";
        let recorded = "before\n\nFatal error: Uncaught TypeError: x in a.php:2";
        assert!(matches(&run_mode(), 255, "before\n", stderr, recorded));
        assert!(!matches(&run_mode(), 0, "before\n", stderr, recorded));
        let exit = "bye\nexit status 3";
        assert!(matches(&run_mode(), 3, "bye\n", "", exit));
        assert!(!matches(&run_mode(), 0, "bye\n", "", exit));
    }

    #[test]
    fn warning_lines_are_compared_from_stderr() {
        let stderr = "\nWarning: Undefined array key \"k\" in a.php on line 3\n";
        let recorded = "a\n\nWarning: Undefined array key \"k\" in a.php on line 3";
        assert!(matches(&run_mode(), 0, "a\n", stderr, recorded));
        // Without a message in the recorded output, stderr is not compared.
        assert!(matches(&run_mode(), 0, "a\n", "noise", "a"));
    }

    #[test]
    fn lint_exit_code_follows_recorded_output() {
        let ok = "No syntax errors detected in a.php";
        assert!(matches(&Mode::Lint, 0, ok, "", ok));
        let error = "Parse error: bad in a.php on line 2\nErrors parsing a.php";
        assert!(matches(
            &Mode::Lint,
            255,
            "Errors parsing a.php\n",
            "Parse error: bad in a.php on line 2\n",
            error
        ));
    }

    #[test]
    fn analyse_exit_code_follows_recorded_output() {
        let analyse = Mode::Analyse { level: "8".into() };
        assert!(matches(&analyse, 0, "[OK] No errors", "", "[OK] No errors"));
        assert!(matches(
            &analyse,
            1,
            "[ERROR] Found 1 error",
            "",
            "[ERROR] Found 1 error"
        ));
        assert!(!matches(
            &analyse,
            0,
            "[ERROR] Found 1 error",
            "",
            "[ERROR] Found 1 error"
        ));
    }

    #[test]
    fn example_paths_are_removed() {
        let text = strip_run_paths(
            "in /w/ex-1/a.php /w/shared/vendor/x.php /w/ex-1/vendor/y.php",
            Path::new("/w/ex-1"),
            Path::new("/w/shared"),
        );
        assert_eq!(text, "in a.php vendor/x.php vendor/y.php");
        assert_eq!(
            normalize_output(
                "in /home/me/code/a.php on line 2\n#0 /tmp/x/a.php(3): f()\n#1 /srv/app/vendor/p/q.php(1)",
                "a.php"
            ),
            "in a.php on line 2\n#0 a.php(3): f()\n#1 vendor/p/q.php(1)"
        );
    }

    #[test]
    fn object_handles_are_normalized() {
        assert_eq!(
            normalize_output(
                "object(Order)#3 (2) {\nresource(5) of type (stream)",
                "a.php"
            ),
            "object(Order)#N (2) {\nresource(N) of type (stream)"
        );
        assert_eq!(normalize_output("item #3", "a.php"), "item #3");
    }

    #[test]
    fn phpunit_time_and_memory_are_normalized() {
        assert_eq!(
            normalize_output("Time: 00:00.004, Memory: 12.00 MB", "a.php"),
            "Time: 00:00, Memory: N MB"
        );
    }

    #[test]
    fn memory_exhausted_size_is_normalized() {
        assert_eq!(
            normalize_output(
                "size of 134217728 bytes exhausted (tried to allocate 200003584 bytes)",
                "a.php"
            ),
            "size of 134217728 bytes exhausted (tried to allocate N bytes)"
        );
    }

    #[test]
    fn inherited_php_variables_are_removed() {
        // Cargo gives this test process variables of its own, such as
        // `CARGO_MANIFEST_DIR`: none of them may reach the child.
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let output = clean(Command::new("env"), Path::new("/h"))
            .output()
            .expect("env runs");
        let text = String::from_utf8_lossy(&output.stdout);
        let names: BTreeSet<&str> = text
            .lines()
            .filter_map(|line| Some(line.split_once('=')?.0))
            .collect();
        assert_eq!(
            names,
            BTreeSet::from(["HOME", "LANG", "NO_COLOR", "PATH", "TZ"])
        );
    }

    // A shell script stands for `php`: it records what `composer install`
    // would receive.
    #[cfg(unix)]
    #[test]
    fn composer_install_gets_a_clean_environment() {
        // Cargo sets this one for every test: it stands for a secret.
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let dir = env::temp_dir().join(format!("lambdaria-php-install-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let program = dir.join("php");
        // Another process writes the script, so no test thread that is
        // starting a program can hold it open for writing ("text file busy").
        let script = r#"printf '#!/bin/sh\nenv > "$HOME/seen"\n' > "$0" && chmod +x "$0""#;
        let written = Command::new("sh")
            .args(["-c", script])
            .arg(&program)
            .status();
        assert!(written.unwrap().success());
        let composer = dir.join("composer.phar");
        fs::write(&composer, "").unwrap();
        let mut pins = pins().unwrap();
        // The SHA-256 of an empty file.
        pins.composer_sha256 =
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855".to_string();
        let mut runner = PhpRunner::new(program, dir.join("cache"));
        runner.root = dir.join("work");
        PhpRunner::create(&runner.home()).unwrap();
        PhpRunner::create(&runner.root).unwrap();
        runner
            .install(&pins, &composer, Instant::now() + Duration::from_secs(30))
            .unwrap();
        let seen = fs::read_to_string(runner.home().join("seen")).unwrap();
        fs::remove_dir_all(&dir).unwrap();
        // The shell adds `PWD`, `SHLVL`, `OLDPWD` and `_` itself.
        let names: BTreeSet<&str> = seen
            .lines()
            .filter_map(|line| Some(line.split_once('=')?.0))
            .filter(|name| !["PWD", "OLDPWD", "SHLVL", "_"].contains(name))
            .collect();
        // `child::command` also copies these, when the machine has them.
        let optional = ["TMPDIR", "SSL_CERT_FILE", "SSL_CERT_DIR"];
        let extra: Vec<&&str> = names
            .iter()
            .filter(|name| !optional.contains(*name))
            .collect();
        assert_eq!(
            extra,
            [
                &"COMPOSER_ALLOW_SUPERUSER",
                &"COMPOSER_CACHE_DIR",
                &"COMPOSER_HOME",
                &"COMPOSER_ROOT_VERSION",
                &"HOME",
                &"LANG",
                &"NO_COLOR",
                &"PATH",
                &"TZ",
            ]
        );
    }

    #[test]
    fn timeout_applies_to_run_not_prepare() {
        assert_eq!(crate::run::TIMEOUT, Duration::from_secs(30));
        assert_eq!(PREPARE_LIMIT, Duration::from_secs(600));
    }

    #[test]
    fn missing_php_wrong_release_or_extension_is_an_error() {
        let runner = PhpRunner::new(
            PathBuf::from("/no/such/php"),
            env::temp_dir().join(format!("lambdaria-php-check-{}", std::process::id())),
        );
        assert!(matches!(
            runner.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::Php,
                ..
            })
        ));
        let pins = pins().unwrap();
        let all = format!("[PHP Modules]\n{}\n", pins.extensions.join("\n"));
        assert!(check_modules(&pins, &pins.php, &all).is_ok());
        assert!(
            check_modules(&pins, "8.4.0", &all)
                .unwrap_err()
                .contains(&pins.php)
        );
        let less = all.replace("intl\n", "");
        assert!(
            check_modules(&pins, &pins.php, &less)
                .unwrap_err()
                .contains("missing [intl]")
        );
        let more = format!("{all}xdebug\n");
        assert!(
            check_modules(&pins, &pins.php, &more)
                .unwrap_err()
                .contains("extra [xdebug]")
        );
    }

    #[test]
    fn pdo_pgsql_needs_database_url() {
        let database = example("a.php", None, &["pdo-pgsql"]);
        assert!(matches!(
            plan(&database, &table(), false),
            Err(RunError::NoDatabase { .. })
        ));
        assert!(plan(&database, &table(), true).unwrap().database);
        assert_eq!(
            database_env("postgres://u:p@h:5433/db", "ex_1").unwrap(),
            [
                (
                    "DATABASE_URL",
                    "pgsql:host=h;port=5433;dbname=ex_1".to_string()
                ),
                ("DB_USER", "u".to_string()),
                ("DB_PASSWORD", "p".to_string()),
            ]
        );
    }
}
