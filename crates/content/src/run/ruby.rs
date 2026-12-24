//! The Ruby runner (ADR 034, "Ruby"): every Ruby example is one file that
//! runs on the pinned Ruby release with the gems of
//! `crates/content/data/ruby-examples/`.
//!
//! - **The release.** `.ruby-version` names the exact release; another one
//!   stops the run.
//! - **The pins.** `Gemfile` holds the exact version of every gem, one group
//!   per pin of `pins.toml`; `Gemfile.lock` holds their checksums. `prepare`
//!   installs them once, frozen. An example loads only the groups of its
//!   `deps`: Bundler leaves every other group out (`BUNDLE_WITHOUT`).
//! - **The checks.** Every file passes `ruby -c`, and run and test examples
//!   outside `ruby/ruby-fundamentals` pass RuboCop with `.rubocop.yml`. No
//!   file may switch every cop off with a `# rubocop:disable all` comment, or
//!   a whole department with one like `# rubocop:disable Lint`.
//! - **The command** (`files.command`) decides the mode: `ruby <file>`,
//!   `ruby -c <file>`, a Minitest file, `rspec <file>` or `rubocop <file>`;
//!   see `RubyCommand::parse`.
//! - **The environment** of every Ruby process is built from a list, never
//!   inherited.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use super::cache;
use super::child;
use super::rust::member_name;
use super::{
    Example, Exit, Outcome, Reading, Runner, RunnerKind, Verdict, database_name, database_url,
    judge, normalize, psql, run_with_timeout,
};
use crate::error::RunError;

/// The pinned release.
pub const RUBY_VERSION: &str = include_str!("../../data/ruby-examples/.ruby-version");
/// The pinned gems, one group per pin.
pub const GEMFILE: &str = include_str!("../../data/ruby-examples/Gemfile");
/// The locked gems, with their checksums.
pub const GEMFILE_LOCK: &str = include_str!("../../data/ruby-examples/Gemfile.lock");
/// The pin table.
pub const PINS_TOML: &str = include_str!("../../data/ruby-examples/pins.toml");
/// The lint configuration.
pub const RUBOCOP_YML: &str = include_str!("../../data/ruby-examples/.rubocop.yml");
/// The RSpec options.
pub const RSPEC_OPTIONS: &str = include_str!("../../data/ruby-examples/.rspec");

/// How long the install, the syntax checks and the RuboCop pass of a run may
/// take together. Only the program's run counts against an example's timeout.
pub const PREPARE_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The pins whose examples get a fresh database.
pub const DATABASE_PINS: [&str; 2] = ["pg", "rails"];
/// The pins one of which a Minitest file needs.
pub const MINITEST_PINS: [&str; 2] = ["minitest", "rails"];
/// The pin an RSpec file needs.
pub const RSPEC_PIN: &str = "rspec";
/// The pin of the linter.
pub const RUBOCOP_PIN: &str = "rubocop";
/// The island whose examples are not linted (the first one, which shows the
/// language before its style).
pub const UNLINTED_ISLAND: &str = "ruby/ruby-fundamentals/";
/// The variables a command may set in front of `ruby`, `rspec` or `rubocop`.
pub const ENV_PREFIXES: [&str; 6] = [
    "RUBY_YJIT_ENABLE",
    "RUBY_GC_HEAP_GROWTH_FACTOR",
    "RUBY_GC_MALLOC_LIMIT",
    "RACK_ENV",
    "RAILS_ENV",
    "SEED",
];
/// The options `ruby <file>` may take.
pub const RUBY_FLAGS: [&str; 4] = [
    "-w",
    "-W:deprecated",
    "--yjit",
    "--disable-frozen-string-literal",
];

/// The variable that names the cache folder.
pub const CACHE_VAR: &str = "LAMBDARIA_RUBY_EXAMPLES_CACHE";

/// The cache folder: the installed gems and the runner's `HOME`.
pub fn cache_dir() -> PathBuf {
    cache::cache_dir(CACHE_VAR, "ruby-examples")
}

/// One pin of `pins.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {
    /// The Gemfile group.
    pub group: String,
    /// What an example may `require` thanks to it.
    pub features: Vec<String>,
}

/// The pin table.
// Book ch. 8 (hash maps): a `BTreeMap` keeps the pins sorted by name, so
// messages and `BUNDLE_WITHOUT` list them the same way every time.
pub type PinTable = BTreeMap<String, Pin>;

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq)]
pub struct Pins {
    /// The exact Ruby release, `4.0.10`.
    pub ruby: String,
    pub table: PinTable,
    /// The locked versions of the two gems the runner starts by path.
    pub rspec_core: String,
    pub rubocop: String,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(RUBY_VERSION, GEMFILE, GEMFILE_LOCK, PINS_TOML)
}

/// The version of `gem` in the lock.
fn locked_version(lock: &str, gem: &str) -> Option<String> {
    let pattern = format!(r"(?m)^    {} \(([0-9][0-9.]*)\)$", regex::escape(gem));
    let found = Regex::new(&pattern)
        .expect("a valid pattern")
        .captures(lock);
    found.map(|captures| captures[1].to_string())
}

/// Reads the pin files and checks that they agree: an exact release, every
/// group of the Gemfile in the pin table and the other way round, and a lock
/// with checksums.
// Book ch. 9 (error handling): each check returns its own message, so the
// error says which file disagrees.
pub fn parse_pins(version: &str, gemfile: &str, lock: &str, table: &str) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::RubyPinFile(message);
    let ruby = version.trim().to_string();
    let exact = Regex::new(r"^\d+\.\d+\.\d+$").expect("a valid pattern");
    if !exact.is_match(&ruby) {
        return Err(bad(format!(".ruby-version is not a release: `{ruby}`")));
    }
    let table: PinTable = toml::from_str(table).map_err(|err| bad(format!("pins.toml: {err}")))?;
    let group = Regex::new(r#"(?m)^group :"?([a-z][a-z0-9-]*)"? do$"#).expect("a valid pattern");
    // Book ch. 8 (collections): two sets compare the names whatever their
    // order in the files.
    let in_gemfile: BTreeSet<&str> = group
        .captures_iter(gemfile)
        .filter_map(|captures| captures.get(1))
        .map(|name| name.as_str())
        .collect();
    let in_table: BTreeSet<&str> = table.values().map(|pin| pin.group.as_str()).collect();
    if in_gemfile != in_table {
        return Err(bad(format!(
            "the Gemfile groups {in_gemfile:?} and the groups of pins.toml {in_table:?} differ"
        )));
    }
    if !lock.contains("\nCHECKSUMS\n") {
        return Err(bad("Gemfile.lock has no CHECKSUMS".to_string()));
    }
    let version_of = |gem: &str| {
        locked_version(lock, gem).ok_or_else(|| bad(format!("{gem} is not in Gemfile.lock")))
    };
    Ok(Pins {
        ruby,
        rspec_core: version_of("rspec-core")?,
        rubocop: version_of("rubocop")?,
        table,
    })
}

/// Checks `deps`: every name must be a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownRubyPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// `BUNDLE_WITHOUT` for an example with these `deps`: every group of the pin
/// table that none of them names.
// Book ch. 13 (iterators): the adapters build the list of excluded groups
// without a loop that pushes by hand.
pub fn without_groups(deps: &[String], table: &PinTable) -> String {
    let wanted: BTreeSet<&str> = deps
        .iter()
        .filter_map(|dep| table.get(dep))
        .map(|pin| pin.group.as_str())
        .collect();
    let excluded: Vec<&str> = table
        .values()
        .map(|pin| pin.group.as_str())
        .filter(|group| !wanted.contains(group))
        .collect();
    excluded.join(":")
}

/// What a command does.
// Book ch. 6 (enums): each variant carries only the options its mode has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mode {
    /// `ruby [flags] <file>`: the program's output.
    Run { flags: Vec<String> },
    /// `ruby -c <file>`: the syntax check.
    Syntax,
    /// `ruby [flags] <file>_test.rb`: the Minitest report.
    Minitest { flags: Vec<String> },
    /// `rspec <file>_spec.rb`: the RSpec report.
    Rspec { documentation: bool },
    /// `rubocop <file>`: the offenses.
    Lint { only: Option<String> },
}

/// A parsed `files.command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RubyCommand {
    /// The one variable set in front of the command.
    pub variable: Option<(String, String)>,
    pub mode: Mode,
    pub file: String,
}

/// `NAME=value` with a name from `ENV_PREFIXES` and a plain value.
fn prefix(word: &str) -> Result<(String, String), &'static str> {
    let (name, value) = word.split_once('=').unwrap_or((word, ""));
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_.".contains(c));
    if ENV_PREFIXES.contains(&name) && plain {
        Ok((name.to_string(), value.to_string()))
    } else {
        Err("only one variable from the list in docs/content-format.md, with a plain value")
    }
}

impl RubyCommand {
    /// Parses the shapes of command, each with one optional `NAME=value` in
    /// front:
    ///
    /// - `ruby [-w] [-W:deprecated] [--yjit] [--disable-frozen-string-literal] <file>.rb`
    ///   (a `_test.rb` file is a Minitest run)
    /// - `ruby -c <file>.rb`
    /// - `rspec [--format documentation] <file>_spec.rb`
    /// - `rubocop [--only Department/Cop] <file>.rb`
    // Book ch. 6 (`match`) and ch. 19 (patterns): slice patterns pick the
    // shape by its words; `flags @ ..` binds the ones in the middle.
    pub fn parse(command: &str) -> Result<RubyCommand, RunError> {
        let bad = |reason: &str| RunError::BadRubyCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let mut words: Vec<&str> = command.split_whitespace().collect();
        let variable = match words.first() {
            Some(word) if word.contains('=') => {
                let variable = prefix(word).map_err(bad)?;
                words.remove(0);
                Some(variable)
            }
            _ => None,
        };
        let (mode, file) = match words.as_slice() {
            ["ruby", "-c", file] => (Mode::Syntax, *file),
            ["ruby", flags @ .., file] => {
                let distinct: BTreeSet<&str> = flags.iter().copied().collect();
                if distinct.len() != flags.len()
                    || !flags.iter().all(|flag| RUBY_FLAGS.contains(flag))
                {
                    return Err(bad("unknown or repeated `ruby` option"));
                }
                let flags = flags.iter().map(|flag| flag.to_string()).collect();
                if file.ends_with("_test.rb") {
                    (Mode::Minitest { flags }, *file)
                } else if file.ends_with("_spec.rb") {
                    return Err(bad("a `_spec.rb` file runs with `rspec`"));
                } else {
                    (Mode::Run { flags }, *file)
                }
            }
            ["rspec", options @ .., file] => {
                let documentation = match options {
                    [] => false,
                    ["--format", "documentation"] => true,
                    _ => return Err(bad("only `--format documentation`, before the file")),
                };
                if !file.ends_with("_spec.rb") {
                    return Err(bad("an RSpec run needs a `_spec.rb` file"));
                }
                (Mode::Rspec { documentation }, *file)
            }
            ["rubocop", options @ .., file] => {
                let cop =
                    Regex::new(r"^[A-Z][A-Za-z0-9]*/[A-Z][A-Za-z0-9]*$").expect("a valid pattern");
                let only = match options {
                    [] => None,
                    ["--only", name] if cop.is_match(name) => Some(name.to_string()),
                    _ => return Err(bad("only `--only Department/Cop`, before the file")),
                };
                (Mode::Lint { only }, *file)
            }
            _ => return Err(bad("not one of the Ruby command shapes")),
        };
        if file.starts_with('-') {
            return Err(bad("unknown option"));
        }
        Ok(RubyCommand {
            variable,
            mode,
            file: file.to_string(),
        })
    }

    /// The command's file must be the heading's.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        if self.file == file_name {
            Ok(())
        } else {
            Err(RunError::BadRubyCommand {
                command: command.to_string(),
                reason: format!(
                    "the file is `{}`, the heading's is `{file_name}`",
                    self.file
                ),
            })
        }
    }
}

/// A file name: a Ruby file of ASCII letters, digits and `_`.
pub fn check_file(file_name: &str) -> Result<(), RunError> {
    let valid = Regex::new(r"^[A-Za-z][A-Za-z0-9_]*\.rb$").expect("a valid pattern");
    if valid.is_match(file_name) {
        Ok(())
    } else {
        Err(RunError::BadRubyExample {
            example: file_name.to_string(),
            reason: "use letters, digits and `_` (starting with a letter) and the `.rb` extension"
                .to_string(),
        })
    }
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: RubyCommand,
    /// Whether it gets a fresh database.
    pub database: bool,
    /// Whether `ruby -c` must accept it in `prepare`.
    pub checked: bool,
    /// Whether RuboCop must accept it in `prepare`.
    pub styled: bool,
    /// Whether the lesson records that the file does not parse, so a
    /// rejection by `ruby -c` is the point of the example.
    pub may_not_parse: bool,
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
        .unwrap_or_else(|| format!("ruby {}", example.file_name));
    let command = RubyCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    let has = |pin: &str| example.deps.iter().any(|dep| dep == pin);
    let missing = match command.mode {
        Mode::Minitest { .. } if !MINITEST_PINS.iter().any(|pin| has(pin)) => {
            Some("a Minitest file needs the `minitest` or `rails` pin in `deps`")
        }
        Mode::Rspec { .. } if !has(RSPEC_PIN) => Some("an RSpec file needs the `rspec` pin"),
        _ => None,
    };
    if let Some(reason) = missing {
        return Err(RunError::BadRubyExample {
            example: place,
            reason: reason.to_string(),
        });
    }
    let executes = !matches!(command.mode, Mode::Syntax | Mode::Lint { .. });
    let database = executes && DATABASE_PINS.iter().any(|pin| has(pin));
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: "the pg or rails pin".to_string(),
        });
    }
    let checked = command.mode != Mode::Syntax;
    let styled = executes && !example.master.starts_with(UNLINTED_ISLAND);
    // The text alone proves nothing, a program can print it: `check_syntax`
    // skips a check only if `ruby -c` rejects the file too, and then the run
    // must really end with 1 and this output.
    let may_not_parse =
        matches!(command.mode, Mode::Run { .. }) && records_syntax_error(&example.expected);
    Ok(Plan {
        command,
        database,
        checked,
        styled,
        may_not_parse,
    })
}

/// The first line of an exception nobody rescued:
/// `file.rb:2:in 'name': message (ErrorClass)`, where the place may also be
/// `(eval at file.rb:2):1`, or Ruby's own line for a file that does not parse.
/// With an empty message the line ends in `unhandled exception` or in the
/// class alone.
// Book ch. 8 (strings): `concat!` joins the pieces at compile time, so a long
// pattern can be written one alternative per line.
pub fn shows_exception(text: &str) -> bool {
    Regex::new(concat!(
        r"(?m)^(?:",
        r"(?:\(eval at .*\)|\S+):\d+:in '.*': (?:unhandled exception|[A-Z]\w*(?:::\w+)*)",
        r"|(?:(?:\(eval at .*\)|\S+):\d+:in '.*|(?:ruby: )?\S+\.rb:\d+: .*)",
        r"\((?:[A-Z]\w*(?:::\w+)*)\)",
        r")$"
    ))
    .expect("a valid pattern")
    .is_match(text)
}

/// Whether a line of the output is Ruby's report of an uncaught `SyntaxError`.
fn records_syntax_error(recorded: &str) -> bool {
    normalize(recorded)
        .lines()
        .any(|line| line.ends_with("(SyntaxError)") && shows_exception(line))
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

/// `normalize`, plus the blank lines at the start dropped (RSpec's
/// documentation format starts with one, which a lesson's block may lose).
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the Ruby rules read from a finished run, by mode. `stdout` and
/// `stderr` already have their paths normalized.
pub fn read(mode: &Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    let found = |pattern: &str| {
        Regex::new(pattern)
            .expect("a valid pattern")
            .is_match(recorded)
    };
    let warns = recorded.contains("warning:");
    let with_stderr = |wanted: bool| {
        let mut text = stdout.to_string();
        if wanted {
            text.push_str(stderr);
        }
        text
    };
    // Set when a thread's report makes both endings possible: the program
    // exits 1 if it joins the thread and 0 if it does not.
    let mut either = false;
    // Book ch. 6 (`match`): each mode says which exit code it must end with
    // and which text it compares.
    let (expected_code, actual) = match mode {
        Mode::Run { .. } => {
            let status = recorded_exit_status(recorded);
            let text = with_stderr(warns || status.is_some() || shows_exception(recorded));
            match status {
                Some(status) => {
                    let shown = format!("exit status {}", code.unwrap_or(-1));
                    let text = normalize(&text);
                    let text = if text.is_empty() {
                        shown
                    } else {
                        format!("{text}\n{shown}")
                    };
                    (status, text)
                }
                None => {
                    // Only an exception on stderr ends the program; one
                    // printed by the program itself does not.
                    let raised = shows_exception(recorded) && shows_exception(stderr);
                    either = raised && stderr.contains("terminated with exception");
                    (i32::from(raised), text)
                }
            }
        }
        // A terminal shows the error (stderr) or `Syntax OK` (stdout).
        Mode::Syntax => (
            i32::from(!recorded.contains("Syntax OK")),
            format!("{stderr}{stdout}"),
        ),
        Mode::Minitest { .. } => (
            i32::from(found(r"\b[1-9]\d* (?:failures|errors)\b")),
            with_stderr(warns),
        ),
        Mode::Rspec { .. } => (
            i32::from(found(
                r"\b[1-9]\d* failures?\b|errors? occurred outside of examples",
            )),
            with_stderr(warns),
        ),
        Mode::Lint { .. } => (
            i32::from(!recorded.contains("no offenses detected")),
            stdout.to_string(),
        ),
    };
    let ends = code == Some(expected_code) || (either && code == Some(0));
    Reading {
        actual: compared(&actual),
        ends_as_recorded: ends,
        expected_exit: Exit::Code(expected_code),
        clean: ends,
    }
}

/// A folder of this run and the text that replaces it in an output.
pub type Root = (PathBuf, &'static str);

/// Replaces the folders of this run, in both their spellings (as given and
/// with links resolved). Longer folders go first, so a folder inside another
/// is not cut in half.
fn strip_run_paths(text: &str, roots: &[Root]) -> String {
    let mut spellings: Vec<(String, &str)> = Vec::new();
    for (dir, replacement) in roots {
        spellings.push((dir.display().to_string(), replacement));
        if let Ok(real) = dir.canonicalize() {
            spellings.push((real.display().to_string(), replacement));
        }
    }
    spellings.sort_by_key(|(dir, _)| std::cmp::Reverse(dir.len()));
    let mut text = text.to_string();
    for (dir, replacement) in spellings {
        text = text.replace(&format!("{dir}/"), replacement);
    }
    text
}

/// Replaces each match of every `(pattern, replacement)` rule, in order.
// Book ch. 13 (iterators) and ch. 8 (strings): `fold` feeds each result to
// the next rule; `replace_all` borrows the text when nothing matched.
fn apply(rules: &[(&str, &str)], text: &str) -> String {
    rules
        .iter()
        .fold(text.to_string(), |text, (pattern, with)| {
            Regex::new(pattern)
                .expect("a valid pattern")
                .replace_all(&text, *with)
                .into_owned()
        })
}

/// Any machine's paths into an installed gem or Ruby's library, but only as
/// the place of a stack or warning line (`from <path>:1`, `# <path>:1`,
/// `<path>:1:in '...'`, `<path>:1: warning:`). Anywhere else a path may be
/// text the program printed, and it is compared as it is.
fn normalize_frame_paths(text: &str) -> String {
    let frame = Regex::new(
        r#"(?m)^(?P<lead>[ \t]*(?:(?:from|#) )?)(?P<path>/[^\s:'"()]+)(?P<line>:\d+(?P<kind>:in '|: warning:)?)"#,
    )
    .expect("a valid pattern");
    let rules = [
        (
            r"^/.*?/gems/([A-Za-z0-9_.-]+-\d+(?:\.\w+)*(?:-[a-z0-9_-]+)?)/",
            "$$GEMS/${1}/",
        ),
        (r"^/.*?/lib/ruby/\d+\.\d+\.\d+/", "$$RUBY_LIB/"),
    ];
    // Book ch. 13 (closures): the closure decides match by match whether the
    // line is a stack or warning line.
    frame
        .replace_all(text, |found: &regex::Captures| {
            let lead = &found["lead"];
            let marked = lead.ends_with("from ") || lead.ends_with("# ");
            if marked || found.name("kind").is_some() {
                format!("{lead}{}{}", apply(&rules, &found["path"]), &found["line"])
            } else {
                found[0].to_string()
            }
        })
        .into_owned()
}

/// The normalization both the actual and the recorded output go through, so
/// a lesson may paste what a reader's terminal shows. The example's own
/// folder is removed by `strip_run_paths`. The duration lines are rewritten
/// only for the test reports: in a plain run they are the program's output.
pub fn normalize_output(mode: &Mode, text: &str) -> String {
    let text = normalize_frame_paths(text);
    // The address in `#<Name:0x...>` and `#<Class:...>:0x...>`; a
    // hexadecimal number the program prints by itself is compared.
    let text = apply(
        &[(
            r"((?:#<[A-Za-z_][\w:]*|>):)0x[0-9a-f]{16}\b",
            "${1}0x0000000000000000",
        )],
        &text,
    );
    match mode {
        Mode::Minitest { .. } => apply(
            &[(
                r"(?m)^Finished in \d+\.\d+s, \d+\.\d+ runs/s, \d+\.\d+ assertions/s\.",
                "Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s.",
            )],
            &text,
        ),
        Mode::Rspec { .. } => apply(
            &[(
                r"(?m)^Finished in [^(\n]*\(files took [^)\n]*\)",
                "Finished in 0 seconds (files took 0 seconds to load)",
            )],
            &text,
        ),
        Mode::Run { .. } | Mode::Syntax | Mode::Lint { .. } => text,
    }
}

/// What `ruby` says about the installation the runner found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Installation {
    /// Ruby's own library.
    library: PathBuf,
    /// The folder name of the gems of this release, `4.0.0`.
    abi: String,
    /// Where Ruby keeps the gems it ships with.
    own_gems: PathBuf,
}

/// The script that prints `Installation`, one value per line.
const QUERY: &str = r#"puts RUBY_VERSION, RbConfig::CONFIG["rubylibdir"], RbConfig::CONFIG["ruby_version"], Gem.default_dir"#;

/// Reads the answer of `QUERY`, checking the release.
fn installation(answer: &str, release: &str) -> Result<Installation, String> {
    match answer.lines().collect::<Vec<_>>().as_slice() {
        [found, library, abi, gems] if *found == release => Ok(Installation {
            library: PathBuf::from(library),
            abi: abi.to_string(),
            own_gems: PathBuf::from(gems).join("gems"),
        }),
        [found, ..] => Err(format!(
            "Ruby is {found}, the pinned release is {release} (see CONTRIBUTING.md)"
        )),
        [] => Err("`ruby` printed nothing".to_string()),
    }
}

/// The name of the install's folder: a lock or a release change installs
/// into a new one.
fn install_key() -> String {
    let hash = Sha256::digest(format!("{RUBY_VERSION}{GEMFILE_LOCK}").as_bytes());
    hash.iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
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
    /// The exit code of the check's process; `None` if a signal killed it.
    code: Option<i32>,
    output: String,
}

const STYLE: &str = "RuboCop found offenses; every run and test example outside \
     ruby/ruby-fundamentals passes it";

const ALL_COPS_OFF: &str = "a RuboCop comment turns off every cop or a whole department; \
     name the cops it disables instead";

/// Asks RuboCop's own directive parser which comments of each file switch
/// every cop, or a whole department, off, so the runner and the linter never
/// disagree on what a directive is (a string that looks like one is not a comment). Prints
/// `{"file": [line, ...]}` for every file and exits 1 if any line is listed.
///
/// `disable`, `todo` and their `-next` forms count, with `all` or a department
/// (`Lint`) alone or in a list, and so do `push -Lint` and `next -Lint`.
/// `Lint/UselessAssignment` names one cop and is allowed. `push -all` and
/// `next -all` switch nothing off in the pinned RuboCop.
// Book ch. 3 (data types): a raw string (`r#"..."#`) needs no escapes, so
// the Ruby script reads as Ruby.
const DIRECTIVES: &str = r#"
require "json"
require "rubocop"
registry = RuboCop::Cop::Registry.global
found = ARGV.to_h do |path|
  source = RuboCop::ProcessedSource.new(File.read(path, encoding: "UTF-8"), 4.0, path, parser_engine: :parser_prism)
  lines = source.comments.filter_map do |comment|
    directive = RuboCop::DirectiveComment.new(comment)
    names = []
    names = directive.raw_cop_names if directive.disabled?
    names = directive.signed_args.fetch("-", []) if directive.push? || directive.next?
    wide = names.map(&:strip).any? do |name|
      registry.department?(name) || (name == "all" && directive.disabled?)
    end
    comment.loc.line if wide
  end
  [path, lines]
end
puts JSON.generate(found)
exit(found.values.all?(&:empty?) ? 0 : 1)
"#;

/// The part of RuboCop's JSON report the runner reads.
#[derive(Deserialize)]
struct Report {
    files: Vec<ReportedFile>,
}

#[derive(Deserialize)]
struct ReportedFile {
    path: String,
    offenses: Vec<Offense>,
}

#[derive(Deserialize)]
struct Offense {
    cop_name: String,
    message: String,
    location: Location,
}

#[derive(Deserialize)]
struct Location {
    start_line: usize,
    start_column: usize,
}

fn drop_database(name: &str) -> String {
    format!("DROP DATABASE IF EXISTS {name} WITH (FORCE)")
}

/// The SQL that gives an example an empty database. The drop comes first: a
/// run that was interrupted may have left one behind, with its tables.
// Book ch. 8 (collections): a fixed-size array, since there are always two.
fn fresh_database(name: &str) -> [String; 2] {
    [drop_database(name), format!("CREATE DATABASE {name}")]
}

/// The Ruby runner: the `ruby` program and the cache folder, and after
/// `prepare` the work folder, each example's plan and what the checks found.
pub struct RubyRunner {
    ruby: PathBuf,
    cache: PathBuf,
    /// The runner's folder: `project/` (the Gemfile) and one folder per
    /// example.
    root: PathBuf,
    pins: Option<Pins>,
    installation: Installation,
    /// `DATABASE_URL`, for the examples with the `pg` or `rails` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    findings: HashMap<usize, Finding>,
}

impl RubyRunner {
    /// A runner with the program `ruby` and the cache folder `cache`.
    pub fn new(ruby: PathBuf, cache: PathBuf) -> RubyRunner {
        RubyRunner {
            ruby,
            cache,
            root: PathBuf::new(),
            pins: None,
            installation: Installation::default(),
            database: None,
            prepared: HashMap::new(),
            findings: HashMap::new(),
        }
    }

    fn home(&self) -> PathBuf {
        self.cache.join("home")
    }

    fn bundle(&self) -> PathBuf {
        self.cache.join(install_key()).join("bundle")
    }

    fn project(&self) -> PathBuf {
        self.root.join("project")
    }

    /// The folder of the installed gems.
    fn gem_folder(&self) -> PathBuf {
        self.bundle()
            .join("ruby")
            .join(&self.installation.abi)
            .join("gems")
    }

    /// The folder of an installed gem.
    fn gem(&self, name: &str) -> PathBuf {
        self.gem_folder().join(name)
    }

    /// `ruby` with a cleaned environment: the allow-list of `child::command`
    /// and ours, so no `RUBY*`, `GEM_*`, `BUNDLE_*`, `DATABASE_URL` or
    /// secret of this process changes an output or reaches an example.
    // Book ch. 8 (collections): an allow-list is safer than removing names
    // one by one, which would miss the next one.
    fn command(&self) -> Command {
        let mut command = child::command(&self.ruby, &[]);
        command
            .env("HOME", self.home())
            .env("LANG", "C.UTF-8")
            .env("TZ", "UTC")
            .env("NO_COLOR", "1");
        command
    }

    /// `ruby` under Bundler with the committed Gemfile, frozen.
    fn bundled(&self) -> Command {
        let mut command = self.command();
        command
            .env("BUNDLE_GEMFILE", self.project().join("Gemfile"))
            .env("BUNDLE_PATH", self.bundle())
            .env("BUNDLE_FROZEN", "true")
            .env("BUNDLE_APP_CONFIG", self.cache.join("config"))
            .env("BUNDLE_USER_HOME", self.home().join(".bundle"));
        command
    }

    /// `bundled`, with only the groups of `deps` loadable.
    fn with_gems(&self, deps: &[String], table: &PinTable) -> Command {
        let mut command = self.bundled();
        command
            .env("BUNDLE_WITHOUT", without_groups(deps, table))
            .env("RUBYOPT", "-rbundler/setup");
        command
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
            Outcome::TimedOut => Err(RunError::RubyPrepareTimedOut),
            Outcome::TooMuchOutput => Err(RunError::PrepareTooMuchOutput),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, stdout, stderr)),
        }
    }

    /// Takes the lock of the cache folder, which other processes (parallel
    /// tests, another worktree) share. It is released when the file is
    /// dropped.
    // Book ch. 15 (`Drop`): the returned `File` holds the lock for as long
    // as it lives, so it cannot be forgotten on an early `?` return.
    fn lock_cache(&self) -> Result<File, RunError> {
        Self::create(&self.cache)?;
        let path = self.cache.join("install.lock");
        let file = File::create(&path).map_err(|err| RunError::io(&path, &err))?;
        file.lock().map_err(|err| RunError::io(&path, &err))?;
        Ok(file)
    }

    /// One frozen `bundle install` of every group into the cache; with
    /// everything already there it reaches no network. The limit starts once
    /// the lock is held.
    fn install(&self) -> Result<Instant, RunError> {
        let _lock = self.lock_cache()?;
        let deadline = Instant::now() + PREPARE_LIMIT;
        let mut install = self.bundled();
        install
            .args(["-e", r#"load Gem.bin_path("bundler", "bundle")"#])
            .args(["install", "--jobs", "4"])
            .current_dir(self.project());
        let (code, stdout, stderr) = self.step(install, "bundle", deadline)?;
        if code == Some(0) {
            Ok(deadline)
        } else {
            Err(RunError::Ruby(format!(
                "bundle install: {}",
                format!("{stdout}{stderr}").trim()
            )))
        }
    }

    /// The prepared indices a check applies to, in order.
    fn selected(&self, wanted: impl Fn(&Plan) -> bool) -> Vec<usize> {
        let mut indices: Vec<usize> = self
            .prepared
            .iter()
            .filter(|(_, prepared)| wanted(&prepared.plan))
            .map(|(index, _)| *index)
            .collect();
        indices.sort_unstable();
        indices
    }

    /// `ruby -c` over every file that must parse.
    fn check_syntax(&mut self, deadline: Instant) -> Result<(), RunError> {
        for index in self.selected(|plan| plan.checked) {
            let prepared = &self.prepared[&index];
            let mut check = self.command();
            check
                .args(["-c", &prepared.plan.command.file])
                .current_dir(&prepared.folder);
            let (code, stdout, stderr) = self.step(check, &member_name(index), deadline)?;
            if code == Some(0) {
                continue;
            }
            if prepared.plan.may_not_parse {
                // RuboCop cannot lint what does not parse.
                if let Some(prepared) = self.prepared.get_mut(&index) {
                    prepared.plan.styled = false;
                }
            } else {
                self.findings.insert(
                    index,
                    Finding {
                        why: "`ruby -c` rejected the file",
                        code,
                        output: format!("{stderr}{stdout}"),
                    },
                );
            }
        }
        Ok(())
    }

    /// The files a check still has to look at, as paths from `root`, with
    /// the index of their example.
    fn unrejected(&self, wanted: impl Fn(&Plan) -> bool) -> BTreeMap<String, usize> {
        self.selected(wanted)
            .into_iter()
            .filter(|index| !self.findings.contains_key(index))
            .map(|index| {
                let file = &self.prepared[&index].plan.command.file;
                (format!("{}/{file}", member_name(index)), index)
            })
            .collect()
    }

    /// Rejects every file that switches all cops off. Every example is
    /// checked, linted or not.
    fn check_directives(&mut self, pins: &Pins, deadline: Instant) -> Result<(), RunError> {
        let files = self.unrejected(|_| true);
        if files.is_empty() {
            return Ok(());
        }
        let mut scan = self.with_gems(&[RUBOCOP_PIN.to_string()], &pins.table);
        scan.args(["-e", DIRECTIVES])
            .args(files.keys())
            .current_dir(&self.root);
        let (code, stdout, stderr) = self.step(scan, "directives", deadline)?;
        let bad = |why: String| RunError::Ruby(format!("rubocop directives: {why}"));
        if !matches!(code, Some(0 | 1)) {
            return Err(bad(format!("{}{}", stdout.trim(), stderr.trim())));
        }
        // Book ch. 9 (error handling): `map_err` turns the JSON error into
        // ours, and `?` returns it.
        let report: BTreeMap<String, Vec<usize>> = serde_json::from_str(&stdout)
            .map_err(|err| bad(format!("{err}: {}", stderr.trim())))?;
        if !report.keys().eq(files.keys()) {
            return Err(bad(format!(
                "it inspected {} of {} files",
                report.len(),
                files.len()
            )));
        }
        for (path, lines) in report.iter().filter(|(_, lines)| !lines.is_empty()) {
            let index = files[path];
            let name = &self.prepared[&index].plan.command.file;
            let output: Vec<String> = lines.iter().map(|line| format!("{name}:{line}")).collect();
            self.findings.insert(
                index,
                Finding {
                    why: ALL_COPS_OFF,
                    code,
                    output: output.join("\n"),
                },
            );
        }
        Ok(())
    }

    /// RuboCop once over every file that must be clean.
    fn check_style(&mut self, pins: &Pins, deadline: Instant) -> Result<(), RunError> {
        let files = self.unrejected(|plan| plan.styled);
        if files.is_empty() {
            return Ok(());
        }
        let mut lint = self.rubocop(pins);
        lint.args(["--format", "json"])
            .args(files.keys())
            .current_dir(&self.root);
        let (code, stdout, stderr) = self.step(lint, "rubocop", deadline)?;
        let bad = |why: String| RunError::Ruby(format!("rubocop: {why}"));
        if !matches!(code, Some(0 | 1)) {
            return Err(bad(format!("{}{}", stdout.trim(), stderr.trim())));
        }
        let report: Report = serde_json::from_str(&stdout).map_err(|err| bad(err.to_string()))?;
        if report.files.len() != files.len() {
            return Err(bad(format!(
                "it inspected {} of {} files",
                report.files.len(),
                files.len()
            )));
        }
        for file in report.files.iter().filter(|file| !file.offenses.is_empty()) {
            let Some(&index) = files.get(&file.path) else {
                return Err(bad(format!("unknown file {}", file.path)));
            };
            let name = &self.prepared[&index].plan.command.file;
            let output: Vec<String> = file
                .offenses
                .iter()
                .map(|offense| {
                    format!(
                        "{name}:{}:{}: {}: {}",
                        offense.location.start_line,
                        offense.location.start_column,
                        offense.cop_name,
                        offense.message
                    )
                })
                .collect();
            self.findings.insert(
                index,
                Finding {
                    why: STYLE,
                    code,
                    output: output.join("\n"),
                },
            );
        }
        Ok(())
    }

    /// The `rubocop` command line, with only its group loadable.
    fn rubocop(&self, pins: &Pins) -> Command {
        let mut command = self.with_gems(&[RUBOCOP_PIN.to_string()], &pins.table);
        command
            .arg(
                self.gem(&format!("rubocop-{}", pins.rubocop))
                    .join("exe/rubocop"),
            )
            .arg("--config")
            .arg(self.project().join(".rubocop.yml"))
            .args(["--cache", "false", "--no-color"]);
        command
    }

    /// The process that runs one prepared example, in its folder.
    fn process(&self, prepared: &Prepared, deps: &[String], pins: &Pins) -> Command {
        let command = &prepared.plan.command;
        // Book ch. 6 (`match`): one command line per mode.
        let mut process = match &command.mode {
            Mode::Run { flags } => {
                let mut process = self.with_gems(deps, &pins.table);
                process.args(flags).arg(&command.file);
                process
            }
            Mode::Syntax => {
                let mut process = self.command();
                process.args(["-c", &command.file]);
                process
            }
            Mode::Minitest { flags } => {
                let mut process = self.with_gems(deps, &pins.table);
                // Minitest's own variable: the same test order every time.
                process.env("SEED", "0").args(flags).arg(&command.file);
                process
            }
            Mode::Rspec { documentation } => {
                let mut process = self.with_gems(deps, &pins.table);
                process.arg(
                    self.gem(&format!("rspec-core-{}", pins.rspec_core))
                        .join("exe/rspec"),
                );
                if *documentation {
                    process.args(["--format", "documentation"]);
                }
                process.arg(&command.file);
                process
            }
            Mode::Lint { only } => {
                let mut process = self.rubocop(pins);
                if let Some(cop) = only {
                    process.args(["--only", cop]);
                }
                process.arg(&command.file);
                process
            }
        };
        if let Some((name, value)) = &command.variable {
            process.env(name, value);
        }
        process.current_dir(&prepared.folder);
        process
    }

    /// The folders an example's output may name.
    fn roots(&self, folder: &Path) -> Vec<Root> {
        vec![
            (folder.to_path_buf(), ""),
            (self.gem_folder(), "$GEMS/"),
            (self.installation.own_gems.clone(), "$GEMS/"),
            (self.installation.library.clone(), "$RUBY_LIB/"),
        ]
    }

    /// Asks `ruby` for its release and folders.
    fn ask(&self, release: &str) -> Result<Installation, RunError> {
        let toolchain = |message: String| RunError::Toolchain {
            track: Track::Ruby,
            message,
        };
        let mut query = self.command();
        query.args(["-e", QUERY]);
        let output = query
            .output()
            .map_err(|err| toolchain(format!("`ruby`: {err}")))?;
        if !output.status.success() {
            return Err(toolchain(
                String::from_utf8_lossy(&output.stderr).trim().to_string(),
            ));
        }
        installation(&String::from_utf8_lossy(&output.stdout), release).map_err(toolchain)
    }
}

impl Runner for RubyRunner {
    // Book ch. 18 (trait objects): the same `Runner` trait as the other
    // runners, so `runners()` holds one more `Box<dyn Runner>`.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Ruby)
    }

    /// Checks the exact release.
    fn check_toolchain(&self) -> Result<(), RunError> {
        self.ask(&pins()?.ruby).map(drop)
    }

    /// Checks every example, installs the gems once, writes each example's
    /// folder, checks its syntax and its style, within `PREPARE_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, before anything is installed.
        let plans: Vec<(usize, &Example, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some())
                    .map(|plan| (*index, *example, plan))
            })
            .collect::<Result<_, _>>()?;
        self.installation = self.ask(&pins.ruby)?;
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        Self::create(&self.home())?;
        Self::create(&self.project())?;
        for (name, text) in [
            (".ruby-version", RUBY_VERSION),
            ("Gemfile", GEMFILE),
            ("Gemfile.lock", GEMFILE_LOCK),
            (".rubocop.yml", RUBOCOP_YML),
        ] {
            Self::write(&self.project().join(name), text)?;
        }
        let deadline = self.install()?;
        for (index, example, plan) in &plans {
            let folder = self.root.join(member_name(*index));
            Self::create(&folder)?;
            let mut code = example.code.clone();
            if !code.ends_with('\n') {
                code.push('\n');
            }
            Self::write(&folder.join(&example.file_name), &code)?;
            if matches!(plan.command.mode, Mode::Rspec { .. }) {
                Self::write(&folder.join(".rspec"), RSPEC_OPTIONS)?;
            }
            self.prepared.insert(
                *index,
                Prepared {
                    plan: plan.clone(),
                    folder,
                },
            );
        }
        self.check_syntax(deadline)?;
        self.check_directives(&pins, deadline)?;
        self.check_style(&pins, deadline)?;
        self.pins = Some(pins);
        Ok(())
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let (Some(prepared), Some(pins)) = (self.prepared.get(&index), &self.pins) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::Ruby)));
        };
        let mode = &prepared.plan.command.mode;
        let recorded = compared(&normalize_output(mode, &example.expected));
        // A file a check rejected fails without running.
        if let Some(finding) = self.findings.get(&index) {
            return Ok(Verdict::Mismatch {
                code: finding.code,
                expected_exit: Exit::Any,
                expected: normalize(&recorded),
                actual: normalize(&finding.output),
                stderr: finding.why.to_string(),
            });
        }
        let mut process = self.process(prepared, &example.deps, pins);
        let database = match (prepared.plan.database, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let url = database_url(admin, &name).ok_or_else(|| {
                    RunError::Database("cannot read DATABASE_URL as a postgres URL".to_string())
                })?;
                psql(admin, &fresh_database(&name))?;
                process.env("DATABASE_URL", url);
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
            psql(admin, &[drop_database(&name)])?;
        }
        let roots = self.roots(&prepared.folder);
        Ok(judge(
            outcome,
            &recorded,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                let normalized =
                    |text: &str| normalize_output(mode, &strip_run_paths(text, &roots));
                read(
                    mode,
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
    use lambdaria_shared::content::Lang;

    use super::*;

    fn table() -> PinTable {
        pins().unwrap().table
    }

    fn example(file: &str, command: Option<&str>, deps: &[&str]) -> Example {
        Example {
            kind: RunnerKind::Track(Track::Ruby),
            lang: "ruby".to_string(),
            path: PathBuf::from("en.md"),
            master: "ruby/ruby-tooling/01-tests".to_string(),
            line: 7,
            file_name: file.to_string(),
            code: "puts 1\n".to_string(),
            expected: "1".to_string(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn mode(command: &str) -> Mode {
        RubyCommand::parse(command).unwrap().mode
    }

    fn run_mode() -> Mode {
        mode("ruby a.rb")
    }

    fn fixture(lang: Lang) -> Vec<Example> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/ruby-content");
        let tree = crate::lesson::load_tree(&root).unwrap();
        crate::run::collect(&tree, lang, None)
    }

    fn matches(mode: &Mode, code: i32, stdout: &str, stderr: &str, recorded: &str) -> bool {
        let reading = read(mode, Some(code), stdout, stderr, recorded);
        reading.ends_as_recorded && reading.actual == normalize(recorded)
    }

    #[test]
    fn bundled_pin_files_agree() {
        let pins = pins().unwrap();
        assert_eq!(pins.ruby, "4.0.10");
        assert_eq!(pins.table["rails"].group, "rails");
        assert!(parse_pins("4.0", GEMFILE, GEMFILE_LOCK, PINS_TOML).is_err());
        assert!(parse_pins("4.0.10", "", GEMFILE_LOCK, PINS_TOML).is_err());
        let no_checksums = GEMFILE_LOCK.replace("CHECKSUMS", "");
        assert!(parse_pins("4.0.10", GEMFILE, &no_checksums, PINS_TOML).is_err());
    }

    #[test]
    fn ruby_runner_takes_ruby_and_rb_blocks() {
        let runner = RubyRunner::new(PathBuf::from("ruby"), cache_dir());
        assert_eq!(runner.kind(), RunnerKind::Track(Track::Ruby));
        for lang in ["ruby", "rb"] {
            assert_eq!(crate::lesson::track_for_lang(lang), Some(Track::Ruby));
        }
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        // The core master holds a Java file with a Ruby variant: each block
        // goes to its own track.
        let core: Vec<(String, RunnerKind)> = fixture(Lang::En)
            .into_iter()
            .filter(|example| example.master.starts_with("core/"))
            .map(|example| (example.file_name, example.kind))
            .collect();
        assert_eq!(
            core,
            [
                ("Total.java".to_string(), RunnerKind::Track(Track::Java)),
                ("total.rb".to_string(), RunnerKind::Track(Track::Ruby)),
            ]
        );
    }

    #[test]
    fn timeout_applies_to_run_not_prepare() {
        assert_eq!(crate::run::TIMEOUT, Duration::from_secs(30));
        assert_eq!(PREPARE_LIMIT, Duration::from_secs(600));
    }

    #[test]
    fn ruby_variant_of_core_file_is_collected() {
        for lang in Lang::ALL {
            assert!(
                fixture(lang)
                    .iter()
                    .any(|example| example.master.starts_with("core/")),
                "{lang:?}"
            );
        }
    }

    #[test]
    fn varies_entry_matches_ruby_track() {
        let mut entry = crate::varies::VariesEntry {
            master: "ruby/ruby-tooling/01-tests".to_string(),
            file: "a.rb".to_string(),
            track: Some(Track::Ruby),
            reason: "time".to_string(),
        };
        let example = example("a.rb", None, &[]);
        assert!(entry.names(&example));
        entry.track = None;
        assert!(!entry.names(&example));
    }

    #[test]
    fn ruby_command_shapes_are_parsed() {
        assert_eq!(run_mode(), Mode::Run { flags: vec![] });
        assert_eq!(
            mode("ruby -w -W:deprecated --yjit --disable-frozen-string-literal a.rb"),
            Mode::Run {
                flags: RUBY_FLAGS.map(str::to_string).to_vec()
            }
        );
        assert_eq!(mode("ruby -c a.rb"), Mode::Syntax);
        assert_eq!(mode("ruby a_test.rb"), Mode::Minitest { flags: vec![] });
        assert_eq!(
            mode("rspec a_spec.rb"),
            Mode::Rspec {
                documentation: false
            }
        );
        assert_eq!(
            mode("rspec --format documentation a_spec.rb"),
            Mode::Rspec {
                documentation: true
            }
        );
        assert_eq!(mode("rubocop a.rb"), Mode::Lint { only: None });
        assert_eq!(
            mode("rubocop --only Lint/UselessAssignment a.rb"),
            Mode::Lint {
                only: Some("Lint/UselessAssignment".to_string())
            }
        );
    }

    #[test]
    fn unknown_ruby_command_is_an_error() {
        for command in [
            "ruby",
            "ruby -e puts a.rb",
            "ruby -w -w a.rb",
            "ruby a.rb extra",
            "ruby a_spec.rb",
            "bundle exec rspec a_spec.rb",
            "rspec a_spec.rb --format documentation",
            "rspec --require x a_spec.rb",
            "rubocop -a a.rb",
            "rubocop --only nothing a.rb",
            "ruby --yjit",
            "irb a.rb",
        ] {
            assert!(RubyCommand::parse(command).is_err(), "{command}");
        }
    }

    #[test]
    fn env_prefix_must_be_on_the_list() {
        let command = RubyCommand::parse("RUBY_YJIT_ENABLE=1 ruby a.rb").unwrap();
        assert_eq!(
            command.variable,
            Some(("RUBY_YJIT_ENABLE".to_string(), "1".to_string()))
        );
        for command in [
            "PATH=/tmp ruby a.rb",
            "RUBYOPT=-rx ruby a.rb",
            "SEED= ruby a.rb",
            "SEED=$(id) ruby a.rb",
            "SEED=1 RACK_ENV=test ruby a.rb",
        ] {
            assert!(RubyCommand::parse(command).is_err(), "{command}");
        }
    }

    #[test]
    fn command_file_must_match_heading() {
        let wrong = example("a.rb", Some("ruby b.rb"), &[]);
        assert!(plan(&wrong, &table(), false).is_err());
        assert!(plan(&example("a.rb", None, &[]), &table(), false).is_ok());
        for name in ["a.py", "../a.rb", "-a.rb", "é.rb"] {
            assert!(check_file(name).is_err(), "{name}");
        }
    }

    #[test]
    fn minitest_needs_test_file_and_rspec_needs_spec_file() {
        assert!(RubyCommand::parse("rspec a_test.rb").is_err());
        assert_eq!(mode("ruby a_tests.rb"), Mode::Run { flags: vec![] });
        let plan_of = |file: &str, command: Option<&str>, deps: &[&str]| {
            plan(&example(file, command, deps), &table(), true)
        };
        assert!(plan_of("a_test.rb", None, &[]).is_err());
        assert!(plan_of("a_test.rb", None, &["minitest"]).is_ok());
        assert!(plan_of("a_test.rb", None, &["rails"]).is_ok());
        assert!(plan_of("a_spec.rb", Some("rspec a_spec.rb"), &[]).is_err());
        assert!(plan_of("a_spec.rb", Some("rspec a_spec.rb"), &["rspec"]).is_ok());
    }

    #[test]
    fn ruby_deps_must_be_pin_names() {
        let error = plan(&example("a.rb", None, &["sinatra"]), &table(), false).unwrap_err();
        assert!(matches!(error, RunError::UnknownRubyPin { ref name, .. } if name == "sinatra"));
    }

    #[test]
    fn undeclared_pin_groups_are_excluded() {
        let table = table();
        let none = without_groups(&[], &table);
        assert_eq!(none.split(':').count(), table.len());
        let pg = without_groups(&["pg".to_string()], &table);
        assert!(!pg.split(':').any(|group| group == "pg"), "{pg}");
        assert!(pg.split(':').any(|group| group == "rails"), "{pg}");
    }

    #[test]
    fn pg_pin_needs_database_url() {
        for pin in DATABASE_PINS {
            let example = example("a.rb", None, &[pin]);
            let error = plan(&example, &table(), false).unwrap_err();
            assert!(error.to_string().contains("DATABASE_URL"), "{error}");
            assert!(plan(&example, &table(), true).unwrap().database);
        }
        // A syntax check runs no code.
        let checked = example("a.rb", Some("ruby -c a.rb"), &["pg"]);
        assert!(!plan(&checked, &table(), false).unwrap().database);
    }

    #[test]
    fn checks_depend_on_the_island_and_the_mode() {
        let plan_of = |example: &Example| plan(example, &table(), true).unwrap();
        let mut one = example("a.rb", None, &[]);
        assert!(plan_of(&one).checked && plan_of(&one).styled);
        one.master = "ruby/ruby-fundamentals/01-values".to_string();
        assert!(plan_of(&one).checked && !plan_of(&one).styled);
        let lint = example("a.rb", Some("rubocop a.rb"), &[]);
        assert!(plan_of(&lint).checked && !plan_of(&lint).styled);
        let syntax = example("a.rb", Some("ruby -c a.rb"), &[]);
        assert!(!plan_of(&syntax).checked && !plan_of(&syntax).styled);
    }

    #[test]
    fn exception_output_includes_stderr_and_exit_1() {
        let error = "a.rb:2:in '<main>': undefined method 'upcase' for nil (NoMethodError)\n";
        let recorded = format!("before\n{error}");
        assert!(matches(&run_mode(), 1, "before\n", error, &recorded));
        assert!(!matches(&run_mode(), 0, "before\n", error, &recorded));
        // The same line printed by the program is not an exception.
        assert!(matches(&run_mode(), 0, error, "", error));
        // Not recorded, so not compared, and the exit code tells.
        assert!(!matches(&run_mode(), 1, "before\n", error, "before"));
        // A warning is compared from stderr, and the program goes on.
        let warning = "a.rb:1: warning: something\n";
        assert!(matches(
            &run_mode(),
            0,
            "1\n",
            warning,
            &format!("1\n{warning}")
        ));
        // `exit` on purpose.
        assert!(matches(&run_mode(), 2, "1\n", "", "1\nexit status 2"));
        assert!(matches(&run_mode(), 1, "", "no\n", "no\nexit status 1"));
        assert!(!matches(&run_mode(), 0, "1\n", "", "1\nexit status 2"));
        // A thread's report alone ends with 0, a joined one with 1.
        let report = format!("#<Thread:0x0 run> terminated with exception:\n{error}");
        assert!(matches(&run_mode(), 0, "", &report, &report));
        assert!(matches(&run_mode(), 1, "", &report, &report));
    }

    #[test]
    fn syntax_check_must_fail_unless_syntax_ok_recorded() {
        assert!(matches(&Mode::Syntax, 0, "Syntax OK\n", "", "Syntax OK"));
        let error = "ruby: a.rb:2: syntax errors found (SyntaxError)\n";
        assert!(matches(&Mode::Syntax, 1, "", error, error));
        assert!(!matches(&Mode::Syntax, 0, "", error, error));
        assert!(shows_exception(error));
    }

    #[test]
    fn lint_exit_code_follows_recorded_output() {
        let lint = Mode::Lint { only: None };
        let clean = "1 file inspected, no offenses detected";
        let dirty = "1 file inspected, 1 offense detected";
        assert!(matches(&lint, 0, clean, "", clean));
        assert!(matches(&lint, 1, dirty, "", dirty));
        assert!(!matches(&lint, 0, dirty, "", dirty));
        let tests = Mode::Minitest { flags: vec![] };
        for (recorded, code) in [
            ("1 runs, 1 assertions, 0 failures, 0 errors, 0 skips", 0),
            ("2 runs, 2 assertions, 1 failures, 0 errors, 0 skips", 1),
            ("1 runs, 0 assertions, 0 failures, 1 errors, 0 skips", 1),
        ] {
            assert!(matches(&tests, code, recorded, "", recorded), "{recorded}");
        }
        let specs = Mode::Rspec {
            documentation: false,
        };
        for (recorded, code) in [("10 examples, 0 failures", 0), ("2 examples, 1 failure", 1)] {
            assert!(matches(&specs, code, recorded, "", recorded), "{recorded}");
        }
    }

    #[test]
    fn backtrace_paths_are_normalized() {
        let text = "/tmp/w/ex-0001/a.rb:2:in 'f': x (RuntimeError)\n\tfrom /tmp/w/ex-0001/a.rb:4:in '<main>'";
        let roots: Vec<Root> = vec![(PathBuf::from("/tmp/w/ex-0001"), "")];
        let expected = "a.rb:2:in 'f': x (RuntimeError)\n\tfrom a.rb:4:in '<main>'";
        assert_eq!(strip_run_paths(text, &roots), expected);
    }

    #[test]
    fn ruby_lib_and_gem_paths_get_fixed_prefixes() {
        let roots: Vec<Root> = vec![
            (PathBuf::from("/c é/k/bundle/ruby/4.0.0/gems"), "$GEMS/"),
            (PathBuf::from("/opt/rb/lib/ruby/4.0.0"), "$RUBY_LIB/"),
        ];
        let text = "\tfrom /c é/k/bundle/ruby/4.0.0/gems/rack-3.2.9/lib/rack.rb:1\n\
                    \tfrom /opt/rb/lib/ruby/4.0.0/json.rb:2";
        let expected = "\tfrom $GEMS/rack-3.2.9/lib/rack.rb:1\n\tfrom $RUBY_LIB/json.rb:2";
        assert_eq!(strip_run_paths(text, &roots), expected);
        let pasted = "\tfrom /usr/lib/ruby/gems/4.0.0/gems/rack-3.2.9/lib/rack.rb:1\n\
                      \tfrom /usr/local/lib/ruby/4.0.0/json.rb:2";
        assert_eq!(normalize_output(&run_mode(), pasted), expected);
    }

    #[test]
    fn inspect_addresses_are_normalized() {
        let text = "#<Pedido:0x000000011d6faf90> #<Class:0x000000011d6faf91>\n\
                    #<#<Class:0x000000011d6faf92>:0x000000011d6faf93>\n\
                    #<Thread:0x000000011d6faf94 a.rb:4 run>\n\
                    mask = 0x00000000ffffffff";
        let zero = "0x0000000000000000";
        assert_eq!(
            normalize_output(&run_mode(), text),
            format!(
                "#<Pedido:{zero}> #<Class:{zero}>\n#<#<Class:{zero}>:{zero}>\n\
                 #<Thread:{zero} a.rb:4 run>\nmask = 0x00000000ffffffff"
            )
        );
    }

    #[test]
    fn minitest_and_rspec_timings_are_normalized() {
        let minitest = "Finished in 0.000501s, 3992.0160 runs/s, 3992.0160 assertions/s.";
        let rspec = "Finished in 0.00123 seconds (files took 0.1 seconds to load)";
        let tests = mode("ruby a_test.rb");
        let specs = mode("rspec a_spec.rb");
        assert_eq!(
            normalize_output(&tests, minitest),
            "Finished in 0.000000s, 0.00 runs/s, 0.00 assertions/s."
        );
        assert_eq!(
            normalize_output(&specs, rspec),
            "Finished in 0 seconds (files took 0 seconds to load)"
        );
        // In a plain run the same lines are what the program printed.
        for own in [
            minitest,
            rspec,
            "Finished in 3 days (files took 7 copies)",
            "Finished in 1.5s, 2.0 runs/s, 3.0 assertions/s.",
        ] {
            assert_eq!(normalize_output(&run_mode(), own), own);
        }
    }

    #[test]
    fn printed_gem_and_library_paths_are_compared() {
        for printed in [
            "/home/ana/gems/shop-1.2/price.rb",
            "/home/ana/gems/shop-1.2/price.rb:12",
            "see /home/ana/gems/shop-1.2/price.rb:12:in 'x'",
            "/opt/a/lib/ruby/4.0.0/json.rb",
            "a.rb:2:in '<main>': /home/ana/gems/shop-1.2/price.rb (RuntimeError)",
        ] {
            assert_eq!(normalize_output(&run_mode(), printed), printed);
        }
    }

    #[test]
    fn stack_and_warning_lines_get_fixed_prefixes() {
        let pasted = "/srv/g/gems/rack-3.2.9/lib/rack.rb:1:in 'call': no (RuntimeError)\n\
                      /usr/lib/ruby/4.0.0/json.rb:2: warning: old\n     \
                      # /srv/g/gems/rack-3.2.9/lib/rack.rb:3";
        let expected = "$GEMS/rack-3.2.9/lib/rack.rb:1:in 'call': no (RuntimeError)\n\
                        $RUBY_LIB/json.rb:2: warning: old\n     \
                        # $GEMS/rack-3.2.9/lib/rack.rb:3";
        assert_eq!(normalize_output(&run_mode(), pasted), expected);
    }

    #[test]
    fn printed_syntax_error_text_skips_no_check_by_itself() {
        let mut printed = example("a.rb", None, &[]);
        printed.expected = "1\n(SyntaxError)".to_string();
        let plan_of = |example: &Example| plan(example, &table(), true).unwrap();
        assert!(!plan_of(&printed).may_not_parse);
        assert!(plan_of(&printed).checked && plan_of(&printed).styled);
        printed.expected = "ruby: a.rb:2: syntax errors found (SyntaxError)".to_string();
        assert!(plan_of(&printed).may_not_parse);
        // Even then both checks stay planned: `ruby -c` has the last word.
        assert!(plan_of(&printed).checked && plan_of(&printed).styled);
    }

    // `true` and `false` stand for `ruby -c` accepting and rejecting a file.
    #[cfg(unix)]
    #[test]
    fn only_a_file_ruby_rejects_is_left_unlinted() {
        let mut recorded = example("a.rb", None, &[]);
        recorded.expected = "ruby: a.rb:2: syntax errors found (SyntaxError)".to_string();
        for (ruby, styled) in [("true", true), ("false", false)] {
            let dir = env::temp_dir().join(format!("lambdaria-ruby-{ruby}-{}", std::process::id()));
            let mut runner = RubyRunner::new(PathBuf::from(ruby), dir.join("cache"));
            runner.root = dir.clone();
            RubyRunner::create(&dir).unwrap();
            let plan = plan(&recorded, &table(), false).unwrap();
            let folder = dir.clone();
            runner.prepared.insert(0, Prepared { plan, folder });
            let deadline = Instant::now() + Duration::from_secs(60);
            runner.check_syntax(deadline).unwrap();
            assert_eq!(runner.prepared[&0].plan.styled, styled, "{ruby}");
            assert!(runner.findings.is_empty(), "{ruby}");
            fs::remove_dir_all(&dir).unwrap();
        }
    }

    fn prepared(command: &str, file: &str) -> Prepared {
        let example = example(file, Some(command), &["minitest"]);
        Prepared {
            plan: plan(&example, &table(), true).unwrap(),
            folder: PathBuf::from("/w/ex-0000"),
        }
    }

    fn variables(command: &Command) -> BTreeMap<String, String> {
        command
            .get_envs()
            .filter_map(|(name, value)| {
                Some((
                    name.to_string_lossy().into_owned(),
                    value?.to_string_lossy().into_owned(),
                ))
            })
            .collect()
    }

    #[test]
    fn minitest_seed_is_fixed() {
        let runner = RubyRunner::new(PathBuf::from("ruby"), cache_dir());
        let pins = pins().unwrap();
        let seed = |command: &str| {
            let process = runner.process(&prepared(command, "a_test.rb"), &[], &pins);
            variables(&process)["SEED"].clone()
        };
        assert_eq!(seed("ruby a_test.rb"), "0");
        assert_eq!(seed("SEED=42 ruby a_test.rb"), "42");
    }

    // A real child reads its environment, so this needs `env`, not `ruby`.
    #[test]
    fn inherited_ruby_variables_are_removed() {
        let runner = RubyRunner::new(PathBuf::from("env"), PathBuf::from("/c"));
        // Cargo sets `CARGO_MANIFEST_DIR` for this process: it stands for a
        // `GITHUB_TOKEN` or an inherited `RUBYLIB`.
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let output = runner
            .with_gems(&[], &table())
            .output()
            .expect("`env` runs");
        let text = String::from_utf8_lossy(&output.stdout);
        let allowed = [
            "PATH",
            "HOME",
            "TMPDIR",
            "LANG",
            "TZ",
            "SSL_CERT_FILE",
            "SSL_CERT_DIR",
            "NO_COLOR",
            "BUNDLE_GEMFILE",
            "BUNDLE_PATH",
            "BUNDLE_FROZEN",
            "BUNDLE_APP_CONFIG",
            "BUNDLE_USER_HOME",
            "BUNDLE_WITHOUT",
            "RUBYOPT",
        ];
        for (name, _) in text.lines().filter_map(|line| line.split_once('=')) {
            assert!(allowed.contains(&name), "{name}");
        }
        assert!(text.contains("\nLANG=C.UTF-8\n"), "{text}");
    }

    #[test]
    fn bundler_runs_frozen() {
        let runner = RubyRunner::new(PathBuf::from("ruby"), cache_dir());
        let table = table();
        for command in [runner.bundled(), runner.with_gems(&[], &table)] {
            let frozen = variables(&command).get("BUNDLE_FROZEN").cloned();
            assert_eq!(frozen.as_deref(), Some("true"));
        }
    }

    #[test]
    fn database_is_dropped_before_it_is_created() {
        assert_eq!(
            fresh_database("ex_3"),
            [
                "DROP DATABASE IF EXISTS ex_3 WITH (FORCE)",
                "CREATE DATABASE ex_3"
            ]
        );
    }

    // `true` stands for `ruby`: it accepts any arguments and succeeds, so
    // only the lock decides when `install` returns.
    #[cfg(unix)]
    #[test]
    fn install_waits_for_the_cache_lock() {
        let dir = env::temp_dir().join(format!("lambdaria-ruby-lock-{}", std::process::id()));
        let mut runner = RubyRunner::new(PathBuf::from("true"), dir.join("cache"));
        runner.root = dir.clone();
        RubyRunner::create(&runner.project()).unwrap();
        let held = runner.lock_cache().unwrap();
        // Book ch. 16 (threads): a scoped thread may borrow `runner`, because
        // the scope waits for it to end.
        std::thread::scope(|scope| {
            let install = scope.spawn(|| runner.install());
            std::thread::sleep(Duration::from_millis(500));
            let waited = !install.is_finished();
            drop(held);
            install.join().unwrap().unwrap();
            assert!(waited, "install ran while another holder had the lock");
        });
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn test_reports_show_recorded_warnings() {
        let warning = "a.rb:1: warning: something\n";
        for (mode, report) in [
            (
                mode("ruby a_test.rb"),
                "1 runs, 1 assertions, 0 failures, 0 errors, 0 skips\n",
            ),
            (mode("rspec a_spec.rb"), "1 example, 0 failures\n"),
        ] {
            let recorded = format!("{report}{warning}");
            assert!(matches(&mode, 0, report, warning, &recorded), "{mode:?}");
        }
    }

    fn arguments(command: &Command) -> Vec<String> {
        command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect()
    }

    #[test]
    fn run_mode_passes_the_ruby_flags() {
        let runner = RubyRunner::new(PathBuf::from("ruby"), cache_dir());
        let prepared = prepared("ruby -w --yjit a.rb", "a.rb");
        let process = runner.process(&prepared, &[], &pins().unwrap());
        assert_eq!(arguments(&process), ["-w", "--yjit", "a.rb"]);
    }

    #[test]
    fn lint_mode_passes_only() {
        let runner = RubyRunner::new(PathBuf::from("ruby"), cache_dir());
        let prepared = prepared("rubocop --only Lint/UselessAssignment a.rb", "a.rb");
        let process = runner.process(&prepared, &[], &pins().unwrap());
        let args = arguments(&process);
        assert_eq!(
            args[args.len() - 3..],
            ["--only", "Lint/UselessAssignment", "a.rb"]
        );
    }

    // `sh` stands for `ruby`: its first argument is the RuboCop program, here
    // a script that reports that it inspected nothing.
    #[cfg(unix)]
    #[test]
    fn rubocop_must_inspect_every_file() {
        let dir = env::temp_dir().join(format!("lambdaria-ruby-lint-{}", std::process::id()));
        let pins = pins().unwrap();
        let mut runner = RubyRunner::new(PathBuf::from("sh"), dir.join("cache"));
        runner.root = dir.clone();
        runner.prepared.insert(0, prepared("ruby a.rb", "a.rb"));
        let program = runner.gem(&format!("rubocop-{}", pins.rubocop)).join("exe");
        RubyRunner::create(&program).unwrap();
        RubyRunner::write(&program.join("rubocop"), "echo '{\"files\":[]}'\n").unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        let error = runner.check_style(&pins, deadline).unwrap_err();
        fs::remove_dir_all(&dir).unwrap();
        assert!(error.to_string().contains("0 of 1 files"), "{error}");
    }

    #[test]
    fn a_folder_inside_another_is_replaced_first() {
        let roots: Vec<Root> = vec![
            (PathBuf::from("/w/ruby"), "$RUBY_LIB/"),
            (PathBuf::from("/w/ruby/gems"), "$GEMS/"),
        ];
        assert_eq!(
            strip_run_paths("/w/ruby/gems/rack/lib.rb", &roots),
            "$GEMS/rack/lib.rb"
        );
    }

    #[test]
    fn gem_folder_is_replaced_as_it_is_spelled() {
        // No such folder, so only the spelling as given can match.
        let mut runner = RubyRunner::new(PathBuf::from("ruby"), PathBuf::from("/no such/c"));
        runner.installation.abi = "4.0.0".to_string();
        runner.installation.library = PathBuf::from("/no such/lib");
        runner.installation.own_gems = PathBuf::from("/no such/own");
        let text = format!("{}/rack-3.2.9/a.rb", runner.gem_folder().display());
        assert_eq!(
            strip_run_paths(&text, &runner.roots(Path::new("/w/ex-0000"))),
            "$GEMS/rack-3.2.9/a.rb"
        );
    }

    #[test]
    fn uncaught_exceptions_of_every_shape_can_be_recorded() {
        for error in [
            "(eval at ev.rb:2):1:in '<class:Foo>': boom (RuntimeError)\n",
            "(eval at (eval at ev.rb:2):1):1:in '<main>': boom (RuntimeError)\n",
            "ev.rb:1:in '<main>': unhandled exception\n",
            "ev.rb:2:in '<main>': MyError\n",
            "ev.rb:2:in '<main>': A::E\n",
            "tpl:3:in '<main>': x (TypeError)\n",
        ] {
            assert!(matches(&run_mode(), 1, "", error, error), "{error}");
        }
    }

    #[test]
    fn a_printed_path_outside_the_run_is_compared() {
        let printed = normalize_output(&run_mode(), "/etc/app/pa.rb");
        assert_ne!(printed, normalize_output(&run_mode(), "/var/other/pa.rb"));
    }

    #[test]
    fn missing_ruby_or_wrong_release_is_an_error() {
        let runner = RubyRunner::new(PathBuf::from("/no/such/ruby"), cache_dir());
        let error = runner.check_toolchain().unwrap_err();
        assert!(matches!(
            error,
            RunError::Toolchain {
                track: Track::Ruby,
                ..
            }
        ));
        let error = installation("3.4.1\n/l\n3.4.0\n/g\n", "4.0.10").unwrap_err();
        assert!(error.contains("4.0.10"), "{error}");
        assert!(installation("", "4.0.10").is_err());
        assert!(installation("4.0.10\n/l\n4.0.0\n/g\n", "4.0.10").is_ok());
    }
}
