//! The JavaScript/TypeScript runner (ADR 034, "JavaScript/TypeScript"):
//! every JS/TS example runs on the pinned Node.js, with the pinned npm
//! packages of `crates/content/data/js-ts-examples/`.
//!
//! - **The tools.** The Node.js release of `node-version.toml` and its
//!   bundled npm. `.ts` files run with plain `node <file>`: Node strips the
//!   types itself, so no transpiler sits between the code and the run.
//! - **The pins.** `package.json` pins every library at an exact version and
//!   maps each pin name to the packages it allows (`lambdariaPins`); the
//!   committed `package-lock.json` holds every package with its integrity
//!   hash. `prepare` runs one `npm ci --ignore-scripts` per run, in the
//!   runner's folder, and each example's folder sits inside it, so Node finds
//!   the packages the way it does for a reader. An import check keeps each
//!   example to the packages of its own pins.
//! - **The types.** Every TypeScript example is type-checked by one batch
//!   `tsc` over all of them; a type error fails a run or test example.
//! - **The command** (`files.command`) decides the mode: run, test
//!   (`node --test`), type-check (`tsc`), lint (ESLint, Prettier) or bytecode
//!   (`--print-bytecode`); see `JsTsCommand::parse` for the five shapes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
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

/// The pin table: every library at an exact version, and `lambdariaPins`.
pub const PACKAGE_JSON: &str = include_str!("../../data/js-ts-examples/package.json");

/// The committed lock: every package with its `resolved` URL and integrity.
pub const PACKAGE_LOCK: &str = include_str!("../../data/js-ts-examples/package-lock.json");

/// The exact Node.js and npm releases.
pub const NODE_VERSION_TOML: &str = include_str!("../../data/js-ts-examples/node-version.toml");

/// The same Node.js release, for `actions/setup-node` and version managers.
pub const DOT_NODE_VERSION: &str = include_str!("../../data/js-ts-examples/.node-version");

/// The type-check configuration every TypeScript example uses.
pub const TSCONFIG: &str = include_str!("../../data/js-ts-examples/tsconfig.json");

/// The fixed ESLint configuration of lint mode.
pub const ESLINT_CONFIG: &str = include_str!("../../data/js-ts-examples/eslint.config.js");

/// The fixed Prettier configuration of lint mode.
pub const PRETTIER_CONFIG: &str = include_str!("../../data/js-ts-examples/.prettierrc.json");

/// How long `npm ci` and the batch `tsc` of a run may take together. Only
/// the program's run counts against an example's timeout.
pub const PREPARE_LIMIT: Duration = Duration::from_secs(10 * 60);

/// The pin whose examples get a fresh database.
pub const PG_PIN: &str = "pg";

/// The packages every example may import without a pin name.
pub const ALWAYS_ALLOWED: [&str; 2] = ["typescript", "@types/node"];

/// The stricter `tsc` options a type-check example may add on the command
/// line (`npx tsc --noEmit --noUncheckedIndexedAccess`); the shared
/// `tsconfig.json` never changes.
pub const STRICTER_TSC_FLAGS: [&str; 8] = [
    "--noUncheckedIndexedAccess",
    "--exactOptionalPropertyTypes",
    "--noImplicitReturns",
    "--noImplicitOverride",
    "--noFallthroughCasesInSwitch",
    "--noPropertyAccessFromIndexSignature",
    "--noUnusedLocals",
    "--noUnusedParameters",
];

/// The parts of `node-version.toml` the runner reads.
#[derive(Deserialize)]
struct NodeVersionFile {
    node: String,
    npm: String,
    #[serde(rename = "linux-x64-sha256")]
    linux_x64_sha256: String,
}

/// The parts of `package.json` the runner reads.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PackageFile {
    dependencies: BTreeMap<String, String>,
    engines: Engines,
    package_manager: String,
    lambdaria_pins: PinTable,
}

#[derive(Deserialize)]
struct Engines {
    node: String,
}

/// The pin table: each pin name with the packages it allows
/// (`"fastify-rate-limit"` → `fastify`, `@fastify/rate-limit`).
pub type PinTable = BTreeMap<String, Vec<String>>;

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    /// The exact Node.js release, `26.15.0`.
    pub node: String,
    /// The npm release bundled with it, `11.21.3`.
    pub npm: String,
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(PACKAGE_JSON, NODE_VERSION_TOML, DOT_NODE_VERSION)
}

/// Reads `package.json`, `node-version.toml` and `.node-version`, and checks
/// that they agree: one Node.js release in all three, the npm release in
/// `packageManager`, every library at an exact version, and every package a
/// pin allows among the libraries.
pub fn parse_pins(
    package_json: &str,
    node_version: &str,
    dot_node_version: &str,
) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::JsTsPinFile(message);
    let package: PackageFile =
        serde_json::from_str(package_json).map_err(|err| bad(format!("package.json: {err}")))?;
    let versions: NodeVersionFile =
        toml::from_str(node_version).map_err(|err| bad(format!("node-version.toml: {err}")))?;
    let exact = Regex::new(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$").expect("a valid pattern");
    let sha256 = Regex::new(r"^[0-9a-f]{64}$").expect("a valid pattern");
    if !exact.is_match(&versions.node) || !exact.is_match(&versions.npm) {
        return Err(bad(
            "node-version.toml: `node` and `npm` must be exact releases (`x.y.z`)".to_string(),
        ));
    }
    if !sha256.is_match(&versions.linux_x64_sha256) {
        return Err(bad(
            "node-version.toml: `linux-x64-sha256` must be a SHA-256 in hex".to_string(),
        ));
    }
    if dot_node_version.trim() != versions.node {
        return Err(bad(format!(
            ".node-version `{}` is not node-version.toml's `{}`",
            dot_node_version.trim(),
            versions.node
        )));
    }
    if package.engines.node != versions.node {
        return Err(bad(format!(
            "package.json `engines.node` `{}` is not node-version.toml's `{}`",
            package.engines.node, versions.node
        )));
    }
    if package.package_manager != format!("npm@{}", versions.npm) {
        return Err(bad(format!(
            "package.json `packageManager` `{}` is not `npm@{}`",
            package.package_manager, versions.npm
        )));
    }
    if let Some((name, version)) = package
        .dependencies
        .iter()
        .find(|(_, version)| !exact.is_match(version))
    {
        return Err(bad(format!(
            "`{name}` is at `{version}`, not an exact version (`x.y.z`)"
        )));
    }
    let listed = |package_name: &str| package.dependencies.contains_key(package_name);
    if let Some(missing) = ALWAYS_ALLOWED.iter().find(|name| !listed(name)) {
        return Err(bad(format!("`{missing}` must be in `dependencies`")));
    }
    for (pin, packages) in &package.lambdaria_pins {
        if packages.is_empty() {
            return Err(bad(format!("pin `{pin}` has no package")));
        }
        if let Some(missing) = packages.iter().find(|name| !listed(name)) {
            return Err(bad(format!(
                "pin `{pin}` allows `{missing}`, which is not in `dependencies`"
            )));
        }
    }
    Ok(Pins {
        node: versions.node,
        npm: versions.npm,
        table: package.lambdaria_pins,
    })
}

/// Checks that every name of `deps` is a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownJsTsPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The packages an example with `deps` may import: those of its pins, and
/// `typescript` and `@types/node`.
// Book ch. 8 (collections): a `BTreeSet` holds each package once, however
// many pins allow it (`fastify` comes with two), and answers `contains`
// for the import check.
pub fn allowed_packages(deps: &[String], table: &PinTable) -> BTreeSet<String> {
    // Book ch. 13 (iterators): `filter_map` looks each pin up, `flatten`
    // walks the packages of every pin as one sequence, and `chain` adds the
    // two that are always there.
    deps.iter()
        .filter_map(|dep| table.get(dep))
        .flatten()
        .cloned()
        .chain(ALWAYS_ALLOWED.iter().map(|name| name.to_string()))
        .collect()
}

/// The two languages of the track.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    JavaScript,
    TypeScript,
}

impl Language {
    /// The language of a code block's info string, if it is one of the
    /// track's.
    pub fn of_block(lang: &str) -> Option<Language> {
        match lang {
            "javascript" | "js" => Some(Language::JavaScript),
            "typescript" | "ts" => Some(Language::TypeScript),
            _ => None,
        }
    }

    /// The language of a file name, by its extension.
    pub fn of_file(file_name: &str) -> Option<Language> {
        let (_, extension) = file_name.rsplit_once('.')?;
        match extension {
            "js" | "mjs" => Some(Language::JavaScript),
            "ts" | "mts" => Some(Language::TypeScript),
            _ => None,
        }
    }
}

/// Checks a JS/TS example's file name (ASCII letters, digits, `_`, `-` and
/// `.`, ending in `.js`, `.mjs`, `.ts` or `.mts`, so it prints the same in
/// every stack trace and diagnostic) and that its extension fits the code
/// block's info string `lang`. Returns its language.
pub fn check_file(file_name: &str, lang: &str) -> Result<Language, RunError> {
    let bad = |reason: String| RunError::BadJsTsFile {
        file: file_name.to_string(),
        reason,
    };
    let shape =
        Regex::new(r"^[A-Za-z0-9_][A-Za-z0-9_.-]*\.(js|mjs|ts|mts)$").expect("a valid pattern");
    if !shape.is_match(file_name) {
        return Err(bad(
            "the name must be ASCII letters, digits, `_`, `-` and `.`, ending in `.js`, `.mjs`, `.ts` or `.mts`"
                .to_string(),
        ));
    }
    let file = Language::of_file(file_name).expect("the pattern checked the extension");
    match Language::of_block(lang) {
        Some(block) if block == file => Ok(file),
        Some(block) => Err(bad(format!(
            "its extension is {file:?} but its code block is ```{lang} ({block:?})"
        ))),
        None => Err(bad(format!("its code block is ```{lang}, not JS/TS"))),
    }
}

/// The command of an example without `files.command`: the run shape.
pub fn default_command(file_name: &str) -> String {
    format!("node {file_name}")
}

/// What a JS/TS example's command does, and so what is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `node <file>`: stdout, plus stderr when an uncaught error is recorded.
    Run,
    /// `node --test --test-reporter=spec <file>`: the reporter's stdout.
    Test,
    /// `npx tsc --noEmit`: `tsc`'s diagnostics.
    TypeCheck,
    /// `npx eslint <file>` or `npx prettier --check <file>`: the tool's
    /// stdout and stderr.
    Lint,
    /// `node --print-bytecode --print-bytecode-filter=<name> <file>`: V8's
    /// bytecode listing.
    Bytecode,
}

/// The program a command starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Node,
    Tsc,
    Eslint,
    Prettier,
}

impl Tool {
    /// The pin the tool comes from, if it is not always installed.
    pub fn needs_pin(self) -> Option<&'static str> {
        match self {
            Tool::Eslint => Some("eslint"),
            Tool::Prettier => Some("prettier"),
            Tool::Node | Tool::Tsc => None,
        }
    }

    /// The tool's file in `node_modules/.bin/`, for the ones `npx` runs.
    pub fn bin(self) -> Option<&'static str> {
        match self {
            Tool::Tsc => Some("tsc"),
            Tool::Eslint => Some("eslint"),
            Tool::Prettier => Some("prettier"),
            Tool::Node => None,
        }
    }
}

/// A JS/TS example's command, read by `parse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsTsCommand {
    pub mode: Mode,
    pub tool: Tool,
    /// The tool's arguments, as written (without `npx` and the tool).
    pub args: Vec<String>,
    /// The file the command names; `None` for `tsc`, which checks the
    /// example's own file through its `tsconfig.json`.
    pub file: Option<String>,
}

impl JsTsCommand {
    /// Reads `command`, which must have one of these shapes (`<file>` the
    /// heading's file):
    ///
    /// - `node <file>`, optionally with `--allow-natives-syntax`,
    ///   `--expose-gc` and/or `--stack-trace-limit=<n>` before `<file>`, each
    ///   at most once: run;
    /// - `node --test --test-reporter=spec <file>`: test;
    /// - `npx tsc --noEmit`, optionally followed by stricter options of
    ///   `STRICTER_TSC_FLAGS`, each at most once: type-check;
    /// - `npx eslint <file>` or `npx prettier --check <file>`: lint;
    /// - `node --print-bytecode --print-bytecode-filter=<name> <file>`:
    ///   bytecode.
    ///
    /// Anything else is an error: the run would not be the one the player
    /// sees.
    pub fn parse(command: &str) -> Result<JsTsCommand, RunError> {
        let bad = |reason: &str| RunError::BadJsTsCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let words: Vec<&str> = command.split_whitespace().collect();
        // Book ch. 6 (`match`) and ch. 19 (slice patterns): one arm per
        // shape. `["npx", "eslint", file]` matches exactly three words and
        // binds the last; `flags @ ..` binds any number of words in the
        // middle, and a guard (`if ...`) checks what a pattern cannot, such
        // as each flag coming at most once. The arms are tried in order, so
        // the plain run shape comes last.
        let (mode, tool, file) = match words.as_slice() {
            ["node", "--test", "--test-reporter=spec", file] => {
                (Mode::Test, Tool::Node, Some(*file))
            }
            ["node", "--print-bytecode", filter, file] if bytecode_filter(filter).is_some() => {
                (Mode::Bytecode, Tool::Node, Some(*file))
            }
            ["npx", "tsc", "--noEmit", flags @ ..] if tsc_flags_are_accepted(flags) => {
                (Mode::TypeCheck, Tool::Tsc, None)
            }
            ["npx", "eslint", file] => (Mode::Lint, Tool::Eslint, Some(*file)),
            ["npx", "prettier", "--check", file] => (Mode::Lint, Tool::Prettier, Some(*file)),
            ["node", flags @ .., file] if run_flags_are_accepted(flags) => {
                (Mode::Run, Tool::Node, Some(*file))
            }
            [] => return Err(bad("it is empty")),
            _ => return Err(bad("it is not one of the five JS/TS command shapes")),
        };
        if let Some(file) = file
            && (file.starts_with('-') || Language::of_file(file).is_none())
        {
            return Err(bad(
                "it does not end with the example's `.js`, `.mjs`, `.ts` or `.mts` file",
            ));
        }
        let skip = if tool == Tool::Node { 1 } else { 2 };
        Ok(JsTsCommand {
            mode,
            tool,
            args: words[skip..].iter().map(|word| word.to_string()).collect(),
            file: file.map(str::to_string),
        })
    }

    /// Checks that the command fits the heading's `file_name`: its file is
    /// that one, and `tsc` checks a TypeScript file.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        let bad = |reason: String| RunError::BadJsTsCommand {
            command: command.to_string(),
            reason,
        };
        match &self.file {
            Some(file) if file != file_name => Err(bad(format!(
                "`{file}` is not the heading's file `{file_name}`"
            ))),
            None if Language::of_file(file_name) != Some(Language::TypeScript) => Err(bad(
                format!("`tsc` checks TypeScript, and the heading's file is `{file_name}`"),
            )),
            _ => Ok(()),
        }
    }
}

/// The function name of `--print-bytecode-filter=<name>`, if `word` is that
/// option with a JavaScript identifier.
fn bytecode_filter(word: &str) -> Option<&str> {
    let name = word.strip_prefix("--print-bytecode-filter=")?;
    let identifier = Regex::new(r"^[A-Za-z_$][A-Za-z0-9_$]*$").expect("a valid pattern");
    identifier.is_match(name).then_some(name)
}

/// Whether `flags` are options the run shape accepts, each at most once.
fn run_flags_are_accepted(flags: &[&str]) -> bool {
    let kind = |flag: &str| match flag {
        "--allow-natives-syntax" => Some("natives"),
        "--expose-gc" => Some("gc"),
        _ => flag
            .strip_prefix("--stack-trace-limit=")
            .filter(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
            .map(|_| "stack"),
    };
    let kinds: Option<BTreeSet<&str>> = flags.iter().map(|flag| kind(flag)).collect();
    kinds.is_some_and(|kinds| kinds.len() == flags.len())
}

/// Whether `flags` are stricter `tsc` options, each at most once.
fn tsc_flags_are_accepted(flags: &[&str]) -> bool {
    let unique: BTreeSet<&&str> = flags.iter().collect();
    unique.len() == flags.len() && flags.iter().all(|flag| STRICTER_TSC_FLAGS.contains(flag))
}

/// The module specifiers `code` imports: from `import … from '…'`,
/// `export … from '…'`, `import '…'`, and literal `import('…')` and
/// `require('…')`. An `import(…)` or `require(…)` whose argument is not one
/// string literal is an error, with the text that starts it: the check
/// could not know what it loads.
// Book ch. 8 (strings) and ch. 13 (iterators): the scanner works on the
// source text with regular expressions; `captures_iter` yields each match
// lazily, and `filter_map` keeps the quote style that matched.
pub fn specifiers(code: &str) -> Result<Vec<String>, String> {
    let static_import =
        Regex::new(r#"(?m)^[ \t]*(?:import|export)\s[^;'"]*?\bfrom\s*(?:'([^'\n]+)'|"([^"\n]+)")"#)
            .expect("a valid pattern");
    let side_effect =
        Regex::new(r#"(?m)^[ \t]*import\s*(?:'([^'\n]+)'|"([^"\n]+)")"#).expect("a valid pattern");
    let call = Regex::new(r"\b(?:import|require)\s*\(").expect("a valid pattern");
    let literal = Regex::new(r#"^\s*(?:'([^'\n]+)'|"([^"\n]+)")\s*[,)]"#).expect("a valid pattern");
    let quoted = |caps: regex::Captures| {
        caps.get(1)
            .or_else(|| caps.get(2))
            .map(|found| found.as_str().to_string())
    };
    let mut found: Vec<String> = static_import
        .captures_iter(code)
        .chain(side_effect.captures_iter(code))
        .filter_map(quoted)
        .collect();
    for start in call.find_iter(code) {
        let rest = &code[start.end()..];
        match literal.captures(rest).and_then(quoted) {
            Some(specifier) => found.push(specifier),
            None => {
                let line = code[start.start()..].lines().next().unwrap_or_default();
                return Err(line.trim().to_string());
            }
        }
    }
    Ok(found)
}

/// The package a bare specifier names: `fastify` for `fastify/types`,
/// `@fastify/rate-limit` for `@fastify/rate-limit/x`.
pub fn package_name(specifier: &str) -> &str {
    let segments = if specifier.starts_with('@') { 2 } else { 1 };
    let end = specifier
        .match_indices('/')
        .nth(segments - 1)
        .map_or(specifier.len(), |(at, _)| at);
    &specifier[..end]
}

/// Checks every import of `code` against `allowed`: `node:` built-ins,
/// relative paths and the allowed packages pass; anything else stops the
/// run, naming the specifier.
pub fn check_imports(
    code: &str,
    allowed: &BTreeSet<String>,
    example: &str,
) -> Result<(), RunError> {
    let rejected = |specifier: String, reason: String| RunError::JsTsImport {
        example: example.to_string(),
        specifier,
        reason,
    };
    let found = specifiers(code).map_err(|text| {
        rejected(
            text,
            "an `import()` or `require()` must load one string literal, so the import check can read it"
                .to_string(),
        )
    })?;
    for specifier in found {
        let local = specifier.starts_with("./") || specifier.starts_with("../");
        if specifier.starts_with("node:") || local {
            continue;
        }
        if !allowed.contains(package_name(&specifier)) {
            let pins: Vec<&str> = allowed.iter().map(String::as_str).collect();
            return Err(rejected(
                specifier,
                format!(
                    "not a `node:` built-in, a relative path or a package of the example's pins ({}); add the pin to `deps`",
                    pins.join(", ")
                ),
            ));
        }
    }
    Ok(())
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: JsTsCommand,
    /// The command as checked (`files.command`, or the default).
    pub shown: String,
    pub language: Language,
    /// Whether it gets a fresh database (the `pg` pin).
    pub database: bool,
}

/// Checks one example (file name and language, command, pins, imports,
/// database) and says how to run it. `has_database` is whether
/// `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem as the
// function's error, so the caller learns which example is wrong and why
// before anything is installed.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    let language = check_file(&example.file_name, &example.lang)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| default_command(&example.file_name));
    let command = JsTsCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    if let Some(pin) = command.tool.needs_pin()
        && !example.deps.iter().any(|dep| dep == pin)
    {
        return Err(RunError::BadJsTsCommand {
            command: shown,
            reason: format!("this shape needs the `{pin}` pin in `deps`"),
        });
    }
    check_imports(
        &example.code,
        &allowed_packages(&example.deps, table),
        &place,
    )?;
    let database = example.deps.iter().any(|dep| dep == PG_PIN);
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: format!("the `{PG_PIN}` pin"),
        });
    }
    Ok(Plan {
        command,
        shown,
        language,
        database,
    })
}

/// Splits the batch `tsc` output into each example's diagnostics. `tsc`
/// runs in the runner's folder, so each diagnostic starts with the
/// example's folder (`ex-0007/preco.ts(4,9): error TS2322: …`); the folder
/// is dropped, so it reads as the heading's file, and the indented lines
/// that continue a diagnostic stay with it. A line that names no example
/// is an error: `tsc` failed in a way no example explains.
// Book ch. 8 (hash maps): the example's index is the key, so `run` looks its
// diagnostics up in one step; `entry(...).or_default()` creates the empty
// `String` the first time an example shows up.
pub fn split_diagnostics(output: &str) -> Result<HashMap<usize, String>, String> {
    let header = Regex::new(r"^ex-(\d+)/(.*)$").expect("a valid pattern");
    let mut by_example: HashMap<usize, String> = HashMap::new();
    let mut current: Option<usize> = None;
    for line in output.lines() {
        if line.trim().is_empty() {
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

/// Whether an inherited environment variable is removed before an example
/// runs: every `NODE_*` variable (`NODE_OPTIONS`, `NODE_PATH`, `NODE_ENV`,
/// …) and `ESLINT_*`, anything that forces colors, the inherited
/// `DATABASE_URL`, and `LC_ALL` (it would override `LANG`). `CI` and
/// `BUILD_NUMBER` go too, so no tool switches its output under CI.
pub fn is_removed(name: &str) -> bool {
    const PREFIXES: [&str; 2] = ["NODE_", "ESLINT_"];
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

/// The names one example's output is rewritten with.
#[derive(Debug, Clone)]
pub struct Names<'a> {
    /// The folder the example ran in, `.../js-ts/ex-0007`.
    pub dir: &'a Path,
    /// The heading file name, `preco.ts`.
    pub file_name: &'a str,
}

/// Rewrites what is particular to this run: paths into the shared
/// `node_modules` get the fixed prefix `node_modules/`, and the example's
/// absolute path, bare or as a `file://` URL, becomes the heading's file
/// name (`at total (file:///tmp/…/ex-0007/preco.ts:4:9)` →
/// `at total (preco.ts:4:9)`). Any other path into its folder becomes
/// relative to it. `node:internal/…` frames stay as Node prints them.
pub fn normalize_paths(text: &str, names: &Names) -> String {
    // macOS reaches the temporary folder through a symbolic link
    // (`/var` → `/private/var`), and Node prints the real path. The real
    // path goes first: the other is a part of it.
    let mut roots = Vec::new();
    if let Ok(real) = names.dir.canonicalize() {
        roots.push(real.display().to_string());
    }
    roots.push(names.dir.display().to_string());
    let file = names.file_name;
    // Book ch. 13 (iterators): `fold` threads the text through one rewrite
    // per root, each step taking the previous step's `String`.
    roots.iter().fold(node_modules_paths(text), |text, root| {
        text.replace(&format!("file://{root}/{file}"), file)
            .replace(&format!("{root}/{file}"), file)
            .replace(&format!("file://{root}/"), "")
            .replace(&format!("{root}/"), "")
    })
}

/// A path into a `node_modules` folder, bare or as a `file://` URL, up to
/// that folder → `node_modules/`, so a frame inside Fastify reads the same
/// on every machine.
// Book ch. 8 (strings): `replace_all` returns a `Cow<str>`, borrowed when
// nothing matched; `into_owned` makes it a `String` either way.
pub fn node_modules_paths(text: &str) -> String {
    let path =
        Regex::new(r#"(?:file://)?(?:/[^/\s"'<>()]+)+?/node_modules/"#).expect("a valid pattern");
    path.replace_all(text, "node_modules/").into_owned()
}

/// The test reporter's durations → `(0ms)` and `duration_ms 0`.
pub fn normalize_durations(text: &str) -> String {
    let each = Regex::new(r"\(\d+(?:\.\d+)?ms\)").expect("a valid pattern");
    let total = Regex::new(r"(?m)^(\S+ duration_ms )\d+(?:\.\d+)?$").expect("a valid pattern");
    let text = each.replace_all(text, "(0ms)");
    total.replace_all(&text, "${1}0").into_owned()
}

/// `0x<hex>` addresses → `0x0`, for the bytecode listing.
pub fn normalize_addresses(text: &str) -> String {
    let address = Regex::new(r"0x[0-9a-fA-F]+").expect("a valid pattern");
    address.replace_all(text, "0x0").into_owned()
}

/// Whether the recorded output of a run shows an uncaught error (a stack
/// trace ending in `Node.js v…`) or a syntax error, in which case stderr is
/// part of the output and the exit code must be 1.
pub fn shows_uncaught_error(recorded: &str) -> bool {
    let last = recorded.lines().rev().find(|line| !line.trim().is_empty());
    last.is_some_and(|line| line.starts_with("Node.js v"))
        || recorded
            .lines()
            .any(|line| line.starts_with("SyntaxError: "))
}

/// Whether the recorded output of a test example shows failed tests, in
/// which case the exit code must be 1.
pub fn shows_failed_tests(recorded: &str) -> bool {
    let failed = Regex::new(r"(?m)^\S+ fail [1-9]\d*$|failing tests:").expect("a valid pattern");
    failed.is_match(recorded)
}

/// Whether the recorded output of a type-check example shows `tsc` errors,
/// in which case the exit code must not be 0.
pub fn shows_type_errors(recorded: &str) -> bool {
    let error = Regex::new(r": error TS\d+: ").expect("a valid pattern");
    error.is_match(recorded)
}

/// Whether the recorded output of a lint example shows findings (ESLint's
/// `✖ N problems` or Prettier's `[warn]` lines), in which case the exit
/// code must be 1 (else 0).
pub fn shows_lint_findings(recorded: &str) -> bool {
    let found = Regex::new(r"(?m)^✖ \d+ problems? |^\[warn\] ").expect("a valid pattern");
    found.is_match(recorded)
}

/// The recorded output as it is compared: the same run-to-run values
/// normalized as in the actual output (`read`), so a lesson may show the
/// paths, durations or addresses of the run it was recorded with.
pub fn recorded_for(mode: Mode, recorded: &str) -> String {
    let recorded = node_modules_paths(recorded);
    match mode {
        Mode::Test => normalize_durations(&recorded),
        Mode::Bytecode => normalize_addresses(&recorded),
        Mode::Run | Mode::TypeCheck | Mode::Lint => recorded,
    }
}

/// `normalize`, plus the blank lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the JS/TS rules read from a finished run, by mode (ADR 034).
/// `stdout` and `stderr` already have their paths normalized
/// (`normalize_paths`).
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // Book ch. 6 (`match`): each mode says which exit code it must end
    // with and which text it compares; a guard picks the run arm that
    // shows an uncaught error.
    let (ends, actual) = match mode {
        Mode::Run if shows_uncaught_error(recorded) => {
            (code == Some(1), format!("{stdout}{stderr}"))
        }
        Mode::Run => (code == Some(0), stdout.to_string()),
        Mode::Test => (
            code == Some(i32::from(shows_failed_tests(recorded))),
            normalize_durations(stdout),
        ),
        Mode::TypeCheck if shows_type_errors(recorded) => {
            (code.is_some_and(|code| code != 0), stdout.to_string())
        }
        Mode::TypeCheck => (code == Some(0), stdout.to_string()),
        Mode::Lint => (
            code == Some(i32::from(shows_lint_findings(recorded))),
            format!("{stdout}{stderr}"),
        ),
        Mode::Bytecode => (code == Some(0), normalize_addresses(stdout)),
    };
    Reading {
        actual: compared(&actual),
        ends_as_recorded: ends,
        clean: ends,
    }
}

/// Runs `program --version` and returns what it prints, trimmed.
fn version_of(program: &Path, path: Option<&std::ffi::OsStr>) -> Result<String, String> {
    let mut command = Command::new(program);
    command.arg("--version").stdin(Stdio::null());
    if let Some(path) = path {
        command.env("PATH", path);
    }
    let output = command
        .output()
        .map_err(|err| format!("cannot start `{}` ({err})", program.display()))?;
    let printed = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if output.status.success() {
        Ok(printed)
    } else {
        Err(format!("`{} --version` failed", program.display()))
    }
}

/// Checks that `node --version` is `v<node>` and `npm --version` is `npm`.
pub fn check_node(node: &Path, npm: &Path, pins: &Pins) -> Result<(), RunError> {
    let missing = |message: String| RunError::Toolchain {
        track: Track::JsTs,
        message: format!(
            "{message}; the JS/TS examples need Node.js {} with its npm {} (https://nodejs.org/, or a version manager reading crates/content/data/js-ts-examples/.node-version)",
            pins.node, pins.npm
        ),
    };
    let node_version = version_of(node, None).map_err(missing)?;
    if node_version != format!("v{}", pins.node) {
        return Err(missing(format!("`{}` is {node_version}", node.display())));
    }
    let npm_version = version_of(npm, None).map_err(missing)?;
    if npm_version != pins.npm {
        return Err(missing(format!("`{}` is {npm_version}", npm.display())));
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

/// What the batch `tsc` found in one example.
#[derive(Debug, Clone, PartialEq)]
struct TypeErrors {
    /// `tsc`'s exit code.
    code: Option<i32>,
    /// The example's diagnostics, named by its heading's file.
    diagnostics: String,
}

/// The JS/TS runner: the `node` and `npm` programs, and after `prepare` the
/// install folder, the pinned `node`'s absolute path, each example's plan
/// and the type errors of the batch `tsc`.
pub struct JsTsRunner {
    node: PathBuf,
    npm: PathBuf,
    /// The runner's folder: the copy of `data/js-ts-examples/`, its
    /// `node_modules`, and one folder per example.
    root: PathBuf,
    /// The absolute path of the pinned `node`, put first on `PATH`.
    node_bin: PathBuf,
    /// `DATABASE_URL`, for the examples with the `pg` pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    type_errors: HashMap<usize, TypeErrors>,
}

impl JsTsRunner {
    /// A runner with the programs `node` and `npm`.
    pub fn new(node: PathBuf, npm: PathBuf) -> JsTsRunner {
        JsTsRunner {
            node_bin: node.clone(),
            node,
            npm,
            root: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
            type_errors: HashMap::new(),
        }
    }

    /// `PATH` with the pinned `node`'s folder first, so the tools of
    /// `node_modules/.bin/` (whose first line is `#!/usr/bin/env node`) and
    /// a program's own subprocesses run on the pinned Node too.
    fn path(&self) -> Option<std::ffi::OsString> {
        // Book ch. 8 (vectors): the pinned folder first, then the inherited
        // `PATH`.
        let mut path: Vec<PathBuf> = self
            .node_bin
            .parent()
            .map(Path::to_path_buf)
            .into_iter()
            .collect();
        if let Some(inherited) = env::var_os("PATH") {
            path.extend(env::split_paths(&inherited));
        }
        env::join_paths(path).ok()
    }

    /// `command` with the cleaned environment: `inherited` are the names of
    /// the variables this process has.
    fn clean(&self, mut command: Command, inherited: &[String]) -> Command {
        for name in inherited.iter().filter(|name| is_removed(name)) {
            command.env_remove(name);
        }
        if let Some(path) = self.path() {
            command.env("PATH", path);
        }
        command
            .env("NO_COLOR", "1")
            .env("NODE_DISABLE_COLORS", "1")
            .env("TZ", "UTC")
            .env("LANG", "C.UTF-8");
        command
    }

    /// The process that runs one prepared example, in its folder.
    fn process(&self, prepared: &Prepared, inherited: &[String]) -> Command {
        let command = &prepared.plan.command;
        // The tools `npx` would run are called from `node_modules/.bin/`
        // directly, so nothing is ever downloaded.
        let program = match command.tool.bin() {
            Some(bin) => self.root.join("node_modules").join(".bin").join(bin),
            None => self.node_bin.clone(),
        };
        let mut process = Command::new(program);
        process.args(&command.args);
        if command.mode == Mode::TypeCheck {
            process.args(["--pretty", "false"]);
        }
        process.current_dir(&prepared.folder);
        self.clean(process, inherited)
    }

    /// Runs one preparation step (`npm ci`, the batch `tsc`) in the runner's
    /// folder, within what is left of `PREPARE_LIMIT`, and returns its exit
    /// code and output.
    fn step(
        &self,
        command: Command,
        name: &str,
        deadline: Instant,
    ) -> Result<(Option<i32>, String), RunError> {
        let inherited: Vec<String> = env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        let mut command = self.clean(command, &inherited);
        command.current_dir(&self.root);
        let left = deadline.saturating_duration_since(Instant::now());
        let outcome = run_with_timeout(
            command,
            &self.root.join(format!("{name}.out")),
            &self.root.join(format!("{name}.err")),
            left,
        )?;
        match outcome {
            Outcome::TimedOut => Err(RunError::JsTsPrepareTimedOut),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, format!("{stdout}{stderr}"))),
        }
    }

    /// The absolute path of the `node` program, from `process.execPath`.
    fn find_node(&self) -> Result<PathBuf, RunError> {
        let output = Command::new(&self.node)
            .args(["-p", "process.execPath"])
            .stdin(Stdio::null())
            .output()
            .map_err(|err| RunError::Spawn {
                program: self.node.display().to_string(),
                message: err.to_string(),
            })?;
        let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if output.status.success() && !path.is_empty() {
            Ok(PathBuf::from(path))
        } else {
            Err(RunError::Toolchain {
                track: Track::JsTs,
                message: format!("`{} -p process.execPath` failed", self.node.display()),
            })
        }
    }

    /// Writes `text` to `path`.
    fn write(path: &Path, text: &str) -> Result<(), RunError> {
        fs::write(path, text).map_err(|err| RunError::io(path, &err))
    }

    /// Writes one example's folder: its file under the heading's name, a
    /// `package.json` that makes it an ES module, and for TypeScript a
    /// `tsconfig.json` that extends the shared one and checks only it.
    fn write_folder(
        &self,
        index: usize,
        example: &Example,
        plan: &Plan,
    ) -> Result<PathBuf, RunError> {
        let folder = self.root.join(member_name(index));
        fs::create_dir_all(&folder).map_err(|err| RunError::io(&folder, &err))?;
        Self::write(&folder.join(&example.file_name), &example.code)?;
        Self::write(&folder.join("package.json"), "{ \"type\": \"module\" }\n")?;
        if plan.language == Language::TypeScript {
            let tsconfig = serde_json::json!({
                "extends": "../tsconfig.json",
                "files": [example.file_name],
            });
            Self::write(&folder.join("tsconfig.json"), &format!("{tsconfig}\n"))?;
        }
        Ok(folder)
    }

    /// Type-checks every TypeScript example that is not in type-check mode
    /// with one `tsc` over all of them, and keeps each one's diagnostics.
    fn check_types(&mut self, deadline: Instant) -> Result<(), RunError> {
        let mut files: Vec<String> = self
            .prepared
            .values()
            .filter(|prepared| {
                prepared.plan.language == Language::TypeScript
                    && prepared.plan.command.mode != Mode::TypeCheck
            })
            .filter_map(|prepared| {
                let folder = prepared.folder.file_name()?.to_string_lossy().into_owned();
                let file = prepared.plan.command.file.as_deref()?;
                Some(format!("{folder}/{file}"))
            })
            .collect();
        if files.is_empty() {
            return Ok(());
        }
        files.sort();
        let batch = serde_json::json!({ "extends": "./tsconfig.json", "files": files });
        Self::write(
            &self.root.join("tsconfig.batch.json"),
            &format!("{batch}\n"),
        )?;
        let mut tsc = Command::new(self.root.join("node_modules").join(".bin").join("tsc"));
        tsc.args(["-p", "tsconfig.batch.json", "--pretty", "false"]);
        let (code, output) = self.step(tsc, "tsc", deadline)?;
        if code == Some(0) {
            return Ok(());
        }
        let by_example = split_diagnostics(&output).map_err(RunError::Tsc)?;
        if by_example.is_empty() {
            return Err(RunError::Tsc(output.trim().to_string()));
        }
        for (index, diagnostics) in by_example {
            self.type_errors
                .insert(index, TypeErrors { code, diagnostics });
        }
        Ok(())
    }
}

impl Runner for JsTsRunner {
    // Book ch. 18 (trait objects): this is the same `Runner` trait as the
    // Java, Rust, Kotlin and Python runners, so `runners()` holds a
    // `Box<dyn Runner>` of this type next to theirs and the shared loop
    // calls it without knowing it is JavaScript.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::JsTs)
    }

    /// Runs `node --version` and `npm --version`: the releases of
    /// `node-version.toml`.
    fn check_toolchain(&self) -> Result<(), RunError> {
        check_node(&self.node, &self.npm, &pins()?)
    }

    /// Checks every example (file, command, pins, imports, database), then
    /// installs the pins with one `npm ci`, writes each example's folder and
    /// type-checks the TypeScript ones with one `tsc`, within
    /// `PREPARE_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, so a bad command, an unknown pin, an import outside
        // the pins or a missing `DATABASE_URL` stops the run before `npm ci`.
        let plans: Vec<(usize, &Example, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some())
                    .map(|plan| (*index, *example, plan))
            })
            .collect::<Result<_, _>>()?;
        fs::create_dir_all(&self.root).map_err(|err| RunError::io(&self.root, &err))?;
        for (name, text) in [
            ("package.json", PACKAGE_JSON),
            ("package-lock.json", PACKAGE_LOCK),
            ("tsconfig.json", TSCONFIG),
            ("eslint.config.js", ESLINT_CONFIG),
            (".prettierrc.json", PRETTIER_CONFIG),
        ] {
            Self::write(&self.root.join(name), text)?;
        }
        self.node_bin = self.find_node()?;
        let deadline = Instant::now() + PREPARE_LIMIT;
        let mut npm = Command::new(&self.npm);
        npm.args(["ci", "--ignore-scripts", "--no-audit", "--no-fund"]);
        let (code, output) = self.step(npm, "npm", deadline)?;
        if code != Some(0) {
            return Err(RunError::Npm(output.trim().to_string()));
        }
        for (index, example, plan) in plans {
            let folder = self.write_folder(index, example, &plan)?;
            self.prepared.insert(index, Prepared { plan, folder });
        }
        self.check_types(deadline)
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let Some(prepared) = self.prepared.get(&index) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::JsTs)));
        };
        // A run or test example with a type error fails without running:
        // only a type-check example may show `tsc` errors.
        if let Some(errors) = self.type_errors.get(&index) {
            return Ok(Verdict::Mismatch {
                code: errors.code,
                expected: normalize(&example.expected),
                actual: normalize(&errors.diagnostics),
                stderr: "tsc found type errors; only a `npx tsc --noEmit` example may show them"
                    .to_string(),
            });
        }
        let inherited: Vec<String> = env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .collect();
        let mut process = self.process(prepared, &inherited);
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
        // `timeout` is spent. `npm ci` and `tsc` ran in `prepare`, under
        // their own limit.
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
            dir: &prepared.folder,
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
                    &normalize_paths(stdout, &names),
                    &normalize_paths(stderr, &names),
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
        let lang = match Language::of_file(file_name) {
            Some(Language::TypeScript) => "typescript",
            _ => "javascript",
        };
        Example {
            kind: RunnerKind::Track(Track::JsTs),
            lang: lang.to_string(),
            path: PathBuf::from("pt.md"),
            master: "js-ts/js-basics/01-hello".to_string(),
            line: 7,
            file_name: file_name.to_string(),
            code: "console.log(1);\n".to_string(),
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
        allowed_packages(&deps, &table())
    }

    /// A fresh scratch folder of this test.
    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "lambdaria-js-ts-unit-{name}-{}",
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

    /// A runner with `example` prepared in `<root>/ex-0000`, as `prepare`
    /// leaves it, without installing anything.
    fn prepared_runner(root: &Path, node: &Path, example: &Example) -> JsTsRunner {
        let mut runner = JsTsRunner::new(node.to_path_buf(), PathBuf::from("npm"));
        runner.root = root.to_path_buf();
        runner.node_bin = node.to_path_buf();
        let plan = plan(example, &table(), true).unwrap();
        let folder = runner.write_folder(0, example, &plan).unwrap();
        runner.prepared.insert(0, Prepared { plan, folder });
        runner
    }

    fn names_of(examples: &[Example]) -> Vec<&str> {
        examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::JsTs))
            .map(|example| example.file_name.as_str())
            .collect()
    }

    #[test]
    fn js_ts_runner_takes_javascript_and_typescript_blocks() {
        let tree = lesson::load_tree(&fixture("js-ts-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::Pt, None);
        assert_eq!(
            names_of(&examples),
            [
                "soma.ts",
                "ola.js",
                "preco.ts",
                "erro.js",
                "sintaxe.js",
                "ordem.js",
                "tipos.ts",
                "preco.test.ts",
                "salvar.ts",
                "estilo.js",
                "soma.js",
                "api.ts",
                "servidor.ts",
                "banco.ts",
            ]
        );
        // The block's info string comes along: `js` and `javascript` are
        // both JavaScript.
        let langs: BTreeSet<&str> = examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::JsTs))
            .map(|example| example.lang.as_str())
            .collect();
        assert_eq!(langs, BTreeSet::from(["javascript", "js", "typescript"]));
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert!(kinds.contains(&RunnerKind::Track(Track::JsTs)), "{kinds:?}");
        assert_eq!(
            JsTsRunner::new(PathBuf::from("node"), PathBuf::from("npm")).kind(),
            RunnerKind::Track(Track::JsTs)
        );
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        for name in ["python-content", "kotlin-content", "rust-content"] {
            let tree = lesson::load_tree(&fixture(name)).expect("the fixture loads");
            let examples = collect(&tree, Lang::Pt, None);
            assert!(!examples.is_empty());
            assert!(
                examples
                    .iter()
                    .all(|example| example.kind != RunnerKind::Track(Track::JsTs)),
                "{name}"
            );
        }
        // The JS/TS fixture's Java file stays a Java example.
        let tree = lesson::load_tree(&fixture("js-ts-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::En, None);
        assert!(
            examples
                .iter()
                .any(|example| example.kind == RunnerKind::Track(Track::Java)
                    && example.file_name == "Total.java")
        );
    }

    #[test]
    fn blocks_without_output_are_not_examples() {
        // `config.js` is a `javascript` block without an `output`: shown,
        // never run.
        let tree = lesson::load_tree(&fixture("js-ts-content")).expect("the fixture loads");
        for lang in [Lang::Pt, Lang::En] {
            let examples = collect(&tree, lang, None);
            assert!(
                !names_of(&examples).contains(&"config.js"),
                "{:?}",
                names_of(&examples)
            );
            assert_eq!(names_of(&examples).len(), 14);
        }
    }

    #[test]
    fn extension_must_match_info_string() {
        assert_eq!(
            check_file("ola.js", "javascript").unwrap(),
            Language::JavaScript
        );
        assert_eq!(check_file("ola.mjs", "js").unwrap(), Language::JavaScript);
        assert_eq!(
            check_file("preco.ts", "typescript").unwrap(),
            Language::TypeScript
        );
        assert_eq!(
            check_file("preco.test.mts", "ts").unwrap(),
            Language::TypeScript
        );
        for (file, lang) in [
            ("preco.ts", "javascript"),
            ("ola.js", "typescript"),
            ("ola.mjs", "ts"),
            ("ola.js", "python"),
        ] {
            assert!(
                matches!(check_file(file, lang), Err(RunError::BadJsTsFile { .. })),
                "{file} as {lang}"
            );
        }
        for file in [
            "preço.ts",
            "app.tsx",
            "app.jsx",
            "-a.js",
            "a b.js",
            "a.cjs",
            "ts",
        ] {
            assert!(
                matches!(
                    check_file(file, "typescript"),
                    Err(RunError::BadJsTsFile { .. })
                ) && matches!(
                    check_file(file, "javascript"),
                    Err(RunError::BadJsTsFile { .. })
                ),
                "{file}"
            );
        }
        // The whole plan stops on a mismatch.
        let mut wrong = example("preco.ts", None, &[]);
        wrong.lang = "javascript".to_string();
        assert!(plan(&wrong, &table(), false).is_err());
    }

    #[test]
    fn js_ts_command_shapes_are_parsed() {
        let cases = [
            ("node ola.js", Mode::Run, Tool::Node, Some("ola.js")),
            ("node preco.ts", Mode::Run, Tool::Node, Some("preco.ts")),
            ("node --expose-gc a.js", Mode::Run, Tool::Node, Some("a.js")),
            (
                "node --allow-natives-syntax a.js",
                Mode::Run,
                Tool::Node,
                Some("a.js"),
            ),
            (
                "node --stack-trace-limit=3 a.js",
                Mode::Run,
                Tool::Node,
                Some("a.js"),
            ),
            (
                "node --expose-gc --allow-natives-syntax --stack-trace-limit=50 a.mjs",
                Mode::Run,
                Tool::Node,
                Some("a.mjs"),
            ),
            (
                "node --test --test-reporter=spec a.test.ts",
                Mode::Test,
                Tool::Node,
                Some("a.test.ts"),
            ),
            ("npx tsc --noEmit", Mode::TypeCheck, Tool::Tsc, None),
            (
                "npx tsc --noEmit --noUncheckedIndexedAccess --exactOptionalPropertyTypes",
                Mode::TypeCheck,
                Tool::Tsc,
                None,
            ),
            ("npx eslint a.ts", Mode::Lint, Tool::Eslint, Some("a.ts")),
            (
                "npx prettier --check a.js",
                Mode::Lint,
                Tool::Prettier,
                Some("a.js"),
            ),
            (
                "node --print-bytecode --print-bytecode-filter=total a.js",
                Mode::Bytecode,
                Tool::Node,
                Some("a.js"),
            ),
        ];
        for (command, mode, tool, file) in cases {
            let parsed = JsTsCommand::parse(command).unwrap();
            assert_eq!(
                (parsed.mode, parsed.tool, parsed.file.as_deref()),
                (mode, tool, file),
                "{command}"
            );
        }
        // `npx` and the tool's name are not passed to the tool.
        assert_eq!(
            JsTsCommand::parse("npx prettier --check a.js")
                .unwrap()
                .args,
            ["--check", "a.js"]
        );
        assert_eq!(
            JsTsCommand::parse("node --expose-gc a.js").unwrap().args,
            ["--expose-gc", "a.js"]
        );
        assert_eq!(default_command("ola.js"), "node ola.js");
        assert_eq!(Tool::Eslint.needs_pin(), Some("eslint"));
        assert_eq!(Tool::Prettier.needs_pin(), Some("prettier"));
        assert_eq!(Tool::Tsc.needs_pin(), None);
        assert_eq!(Tool::Node.needs_pin(), None);
    }

    #[test]
    fn unknown_js_ts_command_is_an_error() {
        for command in [
            "",
            "deno run a.ts",
            "bun a.ts",
            "tsx a.ts",
            "node",
            "node a.py",
            "node --inspect a.js",
            "node --experimental-transform-types a.ts",
            "node --expose-gc --expose-gc a.js",
            "node --stack-trace-limit= a.js",
            "node --test a.test.js",
            "node --test --test-reporter=tap a.test.js",
            "npx tsc",
            "npx tsc --noEmit a.ts",
            "npx tsc --noEmit --strict false",
            "npx tsc --noEmit --noUncheckedIndexedAccess --noUncheckedIndexedAccess",
            "npx eslint --fix a.ts",
            "npx prettier --write a.js",
            "npx vitest run",
            "npm test",
            "node --print-bytecode a.js",
            "node --print-bytecode --print-bytecode-filter=1x a.js",
            "node ola.js extra",
        ] {
            assert!(
                matches!(
                    JsTsCommand::parse(command),
                    Err(RunError::BadJsTsCommand { .. })
                ),
                "{command:?}"
            );
        }
    }

    #[test]
    fn command_file_must_match_heading() {
        let command = JsTsCommand::parse("node price.ts").unwrap();
        assert!(command.check_heading("node price.ts", "price.ts").is_ok());
        assert!(matches!(
            command.check_heading("node price.ts", "preco.ts"),
            Err(RunError::BadJsTsCommand { .. })
        ));
        // `tsc` names no file, but the heading must be TypeScript.
        let tsc = JsTsCommand::parse("npx tsc --noEmit").unwrap();
        assert!(tsc.check_heading("npx tsc --noEmit", "tipos.ts").is_ok());
        assert!(tsc.check_heading("npx tsc --noEmit", "tipos.js").is_err());
        // Through `plan`, with the command as `collect` shows it.
        let example = example("ola.js", Some("node hello.js"), &[]);
        assert!(matches!(
            plan(&example, &table(), false),
            Err(RunError::BadJsTsCommand { .. })
        ));
    }

    #[test]
    fn js_ts_deps_must_be_pin_names() {
        let table = table();
        let deps =
            |names: &[&str]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };
        assert!(check_deps(&deps(&["fastify", "pg"]), &table, "pt.md:7").is_ok());
        let result = check_deps(&deps(&["fastify@5"]), &table, "pt.md:7");
        assert!(
            matches!(&result, Err(RunError::UnknownJsTsPin { name, example }) if name == "fastify@5" && example == "pt.md:7"),
            "{result:?}"
        );
        // A package is not a pin name: `@fastify/rate-limit` comes with
        // `fastify-rate-limit`.
        assert!(check_deps(&deps(&["@fastify/rate-limit"]), &table, "x").is_err());
        assert_eq!(
            allowed(&["fastify-rate-limit"]),
            BTreeSet::from([
                "@fastify/rate-limit".to_string(),
                "@types/node".to_string(),
                "fastify".to_string(),
                "typescript".to_string(),
            ])
        );
        // Lint shapes need their tool's pin.
        let lint = example("a.js", Some("npx prettier --check a.js"), &[]);
        assert!(matches!(
            plan(&lint, &table, false),
            Err(RunError::BadJsTsCommand { .. })
        ));
        let lint = example("a.js", Some("npx prettier --check a.js"), &["prettier"]);
        assert!(plan(&lint, &table, false).is_ok());
        // The bundled table is the plan's, every library at an exact version.
        assert_eq!(
            table.keys().map(String::as_str).collect::<Vec<_>>(),
            [
                "eslint",
                "fastify",
                "fastify-rate-limit",
                "pg",
                "prettier",
                "ws",
                "zod"
            ]
        );
        let loose = PACKAGE_JSON.replace("\"zod\": \"4.6.7\"", "\"zod\": \"^4.6.7\"");
        assert_ne!(loose, PACKAGE_JSON);
        assert!(matches!(
            parse_pins(&loose, NODE_VERSION_TOML, DOT_NODE_VERSION),
            Err(RunError::JsTsPinFile(_))
        ));
        assert!(parse_pins(PACKAGE_JSON, NODE_VERSION_TOML, "22.16.0\n").is_err());
    }

    #[test]
    fn imports_outside_pins_are_rejected() {
        let fastify = "import Fastify from 'fastify';\nconst app = Fastify();\n";
        let result = check_imports(fastify, &allowed(&[]), "pt.md:7");
        assert!(
            matches!(&result, Err(RunError::JsTsImport { specifier, example, .. }) if specifier == "fastify" && example == "pt.md:7"),
            "{result:?}"
        );
        assert!(check_imports(fastify, &allowed(&["fastify"]), "x").is_ok());
        // A hoisted transitive package (pino comes with Fastify) is not
        // allowed by the `fastify` pin.
        for code in [
            "import pino from 'pino';\n",
            "import { z } from \"zod\";\n",
            "import 'ws';\n",
            "export { Pool } from 'pg';\n",
            "import {\n  type FastifyInstance,\n} from 'fastify/types/instance';\n",
            "const ws = await import('ws');\n",
            "const pg = require(\"pg\");\n",
            "import fs from 'fs';\n",
            "import x from '/etc/x.js';\n",
        ] {
            assert!(
                matches!(
                    check_imports(code, &allowed(&["fastify"]), "x"),
                    Err(RunError::JsTsImport { .. })
                ) || code.contains("fastify/types"),
                "{code:?}"
            );
        }
        // `fastify/types/...` is the `fastify` package.
        assert_eq!(package_name("fastify/types/instance"), "fastify");
        assert_eq!(package_name("@fastify/rate-limit"), "@fastify/rate-limit");
        assert_eq!(package_name("@types/node/fs"), "@types/node");
        assert!(
            check_imports(
                "import type { FastifyInstance } from 'fastify/types/instance';\n",
                &allowed(&["fastify"]),
                "x"
            )
            .is_ok()
        );
        // The plan checks imports before anything is installed.
        let mut api = example("api.ts", None, &[]);
        api.code = fastify.to_string();
        assert!(matches!(
            plan(&api, &table(), false),
            Err(RunError::JsTsImport { .. })
        ));
    }

    #[test]
    fn node_builtins_and_relative_imports_are_allowed() {
        let code = "import { readFile } from 'node:fs/promises';\n\
                    import assert from \"node:assert/strict\";\n\
                    import type { AddressInfo } from 'node:net';\n\
                    import { total } from './total.ts';\n\
                    export * from '../shared.js';\n\
                    import 'node:process';\n\
                    const os = await import('node:os');\n\
                    const ts = await import('typescript');\n\
                    console.log(import.meta.filename);\n";
        assert!(check_imports(code, &allowed(&[]), "x").is_ok());
        assert_eq!(
            specifiers(code).unwrap(),
            [
                "node:fs/promises",
                "node:assert/strict",
                "node:net",
                "./total.ts",
                "../shared.js",
                "node:process",
                "node:os",
                "typescript",
            ]
        );
    }

    #[test]
    fn non_literal_dynamic_import_is_rejected() {
        for code in [
            "const name = 'fastify';\nawait import(name);\n",
            "await import(`./${file}`);\n",
            "await import('fa' + 'stify');\n",
            "const m = require(process.env.MOD);\n",
        ] {
            let result = check_imports(code, &allowed(&["fastify"]), "pt.md:7");
            assert!(
                matches!(&result, Err(RunError::JsTsImport { reason, .. }) if reason.contains("string literal")),
                "{code:?}: {result:?}"
            );
        }
        // A literal with options is still a literal.
        assert!(
            check_imports(
                "await import('./data.json', { with: { type: 'json' } });\n",
                &allowed(&[]),
                "x"
            )
            .is_ok()
        );
    }

    #[test]
    fn type_errors_fail_run_mode() {
        // The batch output, mapped back to each example by its folder.
        let output = "ex-0002/preco.ts(4,9): error TS2322: Type 'string' is not assignable to type 'number'.\n\
                      ex-0005/api.ts(1,1): error TS2307: Cannot find module 'x'.\n\
                      \x20 The file is in the program because:\n\
                      ex-0002/preco.ts(5,1): error TS2554: Expected 1 arguments, but got 0.\n";
        let by_example = split_diagnostics(output).unwrap();
        assert_eq!(
            by_example[&2],
            "preco.ts(4,9): error TS2322: Type 'string' is not assignable to type 'number'.\n\
             preco.ts(5,1): error TS2554: Expected 1 arguments, but got 0.\n"
        );
        assert_eq!(
            by_example[&5],
            "api.ts(1,1): error TS2307: Cannot find module 'x'.\n  The file is in the program because:\n"
        );
        // A line that names no example is `tsc` failing on its own.
        assert!(split_diagnostics("error TS5058: The specified path does not exist.\n").is_err());
        // A run example with diagnostics fails without running: the `node`
        // here does not exist.
        let root = scratch("type-errors");
        let mut preco = example("preco.ts", None, &[]);
        preco.expected = "total = 360\n".to_string();
        let mut runner = prepared_runner(&root, Path::new("/nonexistent/node"), &preco);
        runner.type_errors.insert(
            0,
            TypeErrors {
                code: Some(2),
                diagnostics: by_example[&2].clone(),
            },
        );
        let dir = root.join("0000");
        fs::create_dir_all(&dir).unwrap();
        let verdict = runner.run(0, &preco, &dir, Duration::from_secs(5)).unwrap();
        match verdict {
            Verdict::Mismatch {
                code,
                expected,
                actual,
                stderr,
            } => {
                assert_eq!(code, Some(2));
                assert_eq!(expected, "total = 360");
                assert!(
                    actual.starts_with("preco.ts(4,9): error TS2322"),
                    "{actual}"
                );
                assert!(stderr.contains("tsc"), "{stderr}");
            }
            other => panic!("expected a mismatch, got {other:?}"),
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn type_check_mode_expects_recorded_diagnostics() {
        let diagnostics = "tipos.ts(4,19): error TS2345: Argument of type 'string' is not assignable to parameter of type 'number'.\n";
        // Errors recorded: a non-zero exit code and the same diagnostics.
        let reading = read(Mode::TypeCheck, Some(2), diagnostics, "", diagnostics);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, diagnostics.trim_end());
        assert!(!read(Mode::TypeCheck, Some(0), diagnostics, "", diagnostics).ends_as_recorded);
        // Nothing recorded (a clean check): exit code 0.
        assert!(read(Mode::TypeCheck, Some(0), "", "", "").ends_as_recorded);
        assert!(!read(Mode::TypeCheck, Some(2), diagnostics, "", "").ends_as_recorded);
        assert!(shows_type_errors(diagnostics));
        assert!(!shows_type_errors("total = 360\n"));
        // The process: `node_modules/.bin/tsc` in the example's folder, with
        // `--pretty false` added and the stricter options kept.
        let root = scratch("type-check");
        let mut tipos = example(
            "tipos.ts",
            Some("npx tsc --noEmit --noUncheckedIndexedAccess"),
            &[],
        );
        tipos.code = "const n: number = 1;\n".to_string();
        let runner = prepared_runner(&root, Path::new("/pinned/bin/node"), &tipos);
        let process = runner.process(&runner.prepared[&0], &[]);
        assert_eq!(process.get_program(), root.join("node_modules/.bin/tsc"));
        let args: Vec<&OsStr> = process.get_args().collect();
        assert_eq!(
            args,
            [
                "--noEmit",
                "--noUncheckedIndexedAccess",
                "--pretty",
                "false"
            ]
        );
        assert_eq!(
            process.get_current_dir(),
            Some(root.join("ex-0000").as_path())
        );
        // The example's own `tsconfig.json` checks only its file.
        let tsconfig = fs::read_to_string(root.join("ex-0000/tsconfig.json")).unwrap();
        assert!(tsconfig.contains("\"../tsconfig.json\""), "{tsconfig}");
        assert!(tsconfig.contains("[\"tipos.ts\"]"), "{tsconfig}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn uncaught_error_output_includes_stderr_and_exit_1() {
        let recorded = "antes\nerro.js:4\nconsole.log(escudo.preco.valor);\n                   ^\n\nTypeError: Cannot read properties of undefined (reading 'preco')\n    at erro.js:4:20\n\nNode.js v26.15.0\n";
        assert!(shows_uncaught_error(recorded));
        assert!(shows_uncaught_error(
            "sintaxe.js:5\n\nSyntaxError: missing ) after argument list\n"
        ));
        assert!(!shows_uncaught_error("Node.js v26.15.0 is here\nok\n"));
        let stderr = "erro.js:4\nconsole.log(escudo.preco.valor);\n                   ^\n\nTypeError: Cannot read properties of undefined (reading 'preco')\n    at erro.js:4:20\n\nNode.js v26.15.0\n";
        let reading = read(Mode::Run, Some(1), "antes\n", stderr, recorded);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(recorded));
        // Exit code 0 is not the recorded crash.
        assert!(!read(Mode::Run, Some(0), "antes\n", stderr, recorded).ends_as_recorded);
        // Without a recorded error, only stdout counts and the run must end
        // with 0.
        let clean = read(
            Mode::Run,
            Some(0),
            "total = 360\n",
            "warning\n",
            "total = 360\n",
        );
        assert!(clean.ends_as_recorded);
        assert_eq!(clean.actual, "total = 360");
        assert!(!read(Mode::Run, Some(1), "total = 360\n", "", "total = 360\n").ends_as_recorded);
    }

    #[test]
    fn lint_exit_code_follows_recorded_output() {
        let eslint = "salvar.ts\n  5:1  error  Promises must be awaited  @typescript-eslint/no-floating-promises\n\n✖ 1 problem (1 error, 0 warnings)\n";
        assert!(shows_lint_findings(eslint));
        assert!(read(Mode::Lint, Some(1), eslint, "", eslint).ends_as_recorded);
        assert!(!read(Mode::Lint, Some(0), eslint, "", eslint).ends_as_recorded);
        // Prettier: the check line on stdout, the findings on stderr.
        let prettier = "Checking formatting...\n[warn] estilo.js\n[warn] Code style issues found in the above file. Run Prettier with --write to fix.\n";
        let reading = read(
            Mode::Lint,
            Some(1),
            "Checking formatting...\n",
            "[warn] estilo.js\n[warn] Code style issues found in the above file. Run Prettier with --write to fix.\n",
            prettier,
        );
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(prettier));
        // Clean: exit code 0.
        let clean = "Checking formatting...\nAll matched files use Prettier code style!\n";
        assert!(!shows_lint_findings(clean));
        assert!(read(Mode::Lint, Some(0), clean, "", clean).ends_as_recorded);
        assert!(!read(Mode::Lint, Some(1), clean, "", clean).ends_as_recorded);
        assert!(read(Mode::Lint, Some(0), "", "", "").ends_as_recorded);
    }

    #[test]
    fn stack_paths_and_file_urls_are_normalized_to_heading_name() {
        let root = scratch("paths");
        let dir = root.join("ex-0007");
        fs::create_dir_all(&dir).unwrap();
        let real = dir.canonicalize().unwrap().display().to_string();
        let given = dir.display().to_string();
        let names = Names {
            dir: &dir,
            file_name: "preco.ts",
        };
        let text = format!(
            "file://{real}/preco.ts:4\n    at total (file://{real}/preco.ts:4:9)\n    at {given}/preco.ts:8:1\n    at node:internal/main/run_main_module:33:47\nwrote {real}/out.txt\n"
        );
        assert_eq!(
            normalize_paths(&text, &names),
            "preco.ts:4\n    at total (preco.ts:4:9)\n    at preco.ts:8:1\n    at node:internal/main/run_main_module:33:47\nwrote out.txt\n"
        );
        // ESLint's header is the bare absolute path.
        assert_eq!(
            normalize_paths(&format!("{real}/preco.ts\n  5:1  error"), &names),
            "preco.ts\n  5:1  error"
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn node_modules_paths_get_fixed_prefix() {
        let text = "    at Object.<anonymous> (file:///home/runner/work/x/js-ts/node_modules/fastify/lib/route.js:12:3)\n    at /private/var/folders/T/w/node_modules/pg/lib/client.js:5:1\n    at node:internal/process/task_queues:105:5\n";
        assert_eq!(
            node_modules_paths(text),
            "    at Object.<anonymous> (node_modules/fastify/lib/route.js:12:3)\n    at node_modules/pg/lib/client.js:5:1\n    at node:internal/process/task_queues:105:5\n"
        );
        // A nested `node_modules` keeps its real structure after the prefix.
        assert_eq!(
            node_modules_paths("/a/b/node_modules/x/node_modules/y/i.js"),
            "node_modules/x/node_modules/y/i.js"
        );
        // A recorded output with another machine's path compares the same.
        assert_eq!(
            recorded_for(
                Mode::Run,
                "at /Users/me/node_modules/pg/lib/client.js:5:1\n"
            ),
            "at node_modules/pg/lib/client.js:5:1\n"
        );
    }

    #[test]
    fn test_durations_are_normalized() {
        let text = "✔ soma o total (0.30525ms)\n✖ aplica o desconto (1.5ms)\nℹ tests 2\nℹ fail 1\nℹ duration_ms 59.919417\n";
        let expected = "✔ soma o total (0ms)\n✖ aplica o desconto (0ms)\nℹ tests 2\nℹ fail 1\nℹ duration_ms 0\n";
        assert_eq!(normalize_durations(text), expected);
        assert_eq!(recorded_for(Mode::Test, text), expected);
        // The reading compares normalized text both ways, with exit code 1
        // for a recorded failure.
        assert!(shows_failed_tests(text));
        assert!(shows_failed_tests("✖ failing tests:\n"));
        assert!(!shows_failed_tests("ℹ fail 0\n"));
        let reading = read(Mode::Test, Some(1), text, "", text);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(expected));
        let passing = "✔ a (2ms)\nℹ fail 0\nℹ duration_ms 3\n";
        assert!(read(Mode::Test, Some(0), passing, "", passing).ends_as_recorded);
        assert!(!read(Mode::Test, Some(1), passing, "", passing).ends_as_recorded);
        // Only test mode touches durations.
        assert_eq!(recorded_for(Mode::Run, "(1.5ms)\n"), "(1.5ms)\n");
    }

    #[test]
    fn bytecode_addresses_are_normalized_in_bytecode_mode_only() {
        let listing = "[generated bytecode for function: total (0x2a0c00259a49 <SharedFunctionInfo total>)]\n   25 S> 0x2a0c0008 @    0 : 0b 04             Ldar a1\n5\n";
        let normalized = "[generated bytecode for function: total (0x0 <SharedFunctionInfo total>)]\n   25 S> 0x0 @    0 : 0b 04             Ldar a1\n5\n";
        assert_eq!(normalize_addresses(listing), normalized);
        assert_eq!(recorded_for(Mode::Bytecode, listing), normalized);
        let reading = read(Mode::Bytecode, Some(0), listing, "", listing);
        assert!(reading.ends_as_recorded);
        assert_eq!(reading.actual, normalize(normalized));
        // Elsewhere an address is real output.
        let run = read(Mode::Run, Some(0), "0xff\n", "", "0xff\n");
        assert_eq!(run.actual, "0xff");
        assert_eq!(recorded_for(Mode::Run, "0xff\n"), "0xff\n");
    }

    #[test]
    fn inherited_node_variables_are_removed() {
        for name in [
            "NODE_OPTIONS",
            "NODE_PATH",
            "NODE_ENV",
            "NODE_DEBUG",
            "NODE_EXTRA_CA_CERTS",
            "NODE_NO_WARNINGS",
            "FORCE_COLOR",
            "CI",
            "BUILD_NUMBER",
            "DATABASE_URL",
            "LC_ALL",
            "ESLINT_USE_FLAT_CONFIG",
        ] {
            assert!(is_removed(name), "{name}");
        }
        for name in ["PATH", "HOME", "TMPDIR", "USER", "CIRCLE", "NODEJS"] {
            assert!(!is_removed(name), "{name}");
        }
        let root = scratch("env");
        let node = Path::new("/pinned/node/bin/node");
        let runner = prepared_runner(&root, node, &example("ola.js", None, &[]));
        let inherited: Vec<String> = ["NODE_OPTIONS", "NODE_PATH", "FORCE_COLOR", "HOME"]
            .iter()
            .map(|name| name.to_string())
            .collect();
        let process = runner.process(&runner.prepared[&0], &inherited);
        let envs: HashMap<&OsStr, Option<&OsStr>> = process.get_envs().collect();
        assert_eq!(envs[OsStr::new("NODE_OPTIONS")], None);
        assert_eq!(envs[OsStr::new("NODE_PATH")], None);
        assert_eq!(envs[OsStr::new("FORCE_COLOR")], None);
        assert!(!envs.contains_key(OsStr::new("HOME")));
        let set = |name: &str| envs[OsStr::new(name)].map(|value| value.to_owned());
        assert_eq!(set("NO_COLOR"), Some("1".into()));
        assert_eq!(set("NODE_DISABLE_COLORS"), Some("1".into()));
        assert_eq!(set("TZ"), Some("UTC".into()));
        assert_eq!(set("LANG"), Some("C.UTF-8".into()));
        let path = set("PATH").unwrap();
        assert_eq!(
            env::split_paths(&path).next(),
            Some(PathBuf::from("/pinned/node/bin")),
            "the pinned node's folder comes first"
        );
        assert_eq!(process.get_program(), node);
        assert_eq!(
            process.get_current_dir(),
            Some(root.join("ex-0000").as_path())
        );
        // The tools come from `node_modules/.bin/`, never through `npx`.
        let mut lint = example("a.js", Some("npx eslint a.js"), &["eslint"]);
        lint.code = "console.log(1);\n".to_string();
        let runner = prepared_runner(&root, node, &lint);
        let process = runner.process(&runner.prepared[&0], &[]);
        assert_eq!(process.get_program(), root.join("node_modules/.bin/eslint"));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn js_ts_variant_of_core_file_is_collected() {
        let tree = lesson::load_tree(&fixture("js-ts-content")).expect("the fixture loads");
        for (lang, name) in [(Lang::Pt, "soma.ts"), (Lang::En, "total.ts")] {
            let examples = collect(&tree, lang, None);
            let variant = examples
                .iter()
                .find(|example| {
                    example.master == "core/money/01-cents"
                        && example.kind == RunnerKind::Track(Track::JsTs)
                })
                .expect("the TypeScript variant is an example");
            assert_eq!(variant.file_name, name);
            assert_eq!(variant.lang, "typescript");
            assert_eq!(variant.command, None);
            assert_eq!(variant.expected, "425\n");
            assert!(plan(variant, &table(), false).is_ok());
        }
    }

    #[test]
    fn varies_entry_matches_js_ts_track() {
        let tree = lesson::load_tree(&fixture("js-ts-content")).expect("the fixture loads");
        let mut examples = collect(&tree, Lang::Pt, None);
        let list = VariesList::parse(
            Path::new("varies.toml"),
            "[[examples]]\nmaster = \"core/money/01-cents\"\nfile = \"soma.ts\"\ntrack = \"js-ts\"\nreason = \"timing\"\n",
        )
        .unwrap();
        list.mark(&mut examples);
        let marked: Vec<(&str, RunnerKind)> = examples
            .iter()
            .filter(|example| example.varies.is_some())
            .map(|example| (example.file_name.as_str(), example.kind))
            .collect();
        assert_eq!(marked, [("soma.ts", RunnerKind::Track(Track::JsTs))]);
    }

    #[cfg(unix)]
    #[test]
    fn timeout_applies_to_run_not_prepare() {
        assert_ne!(PREPARE_LIMIT, super::super::TIMEOUT);
        assert!(PREPARE_LIMIT > super::super::TIMEOUT);
        let root = scratch("timeout");
        let node = root.join("bin/node");
        script(&node, "sleep 5");
        let example = example("a.js", None, &[]);
        let runner = prepared_runner(&root, &node, &example);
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
    fn missing_node_or_wrong_release_is_an_error() {
        let runner = JsTsRunner::new(
            PathBuf::from("/nonexistent/bin/node"),
            PathBuf::from("/nonexistent/bin/npm"),
        );
        assert!(matches!(
            runner.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::JsTs,
                ..
            })
        ));
        let pins = pins().unwrap();
        assert_eq!(pins.node, DOT_NODE_VERSION.trim());
        #[cfg(unix)]
        {
            let root = scratch("node");
            let node = root.join("node");
            let npm = root.join("npm");
            script(&node, "echo v22.16.0");
            script(&npm, &format!("echo {}", pins.npm));
            let result = check_node(&node, &npm, &pins);
            assert!(
                matches!(&result, Err(RunError::Toolchain { message, .. }) if message.contains(&pins.node) && message.contains("v22.16.0")),
                "{result:?}"
            );
            script(&node, &format!("echo v{}", pins.node));
            assert!(check_node(&node, &npm, &pins).is_ok());
            script(&npm, "echo 10.9.2");
            let result = check_node(&node, &npm, &pins);
            assert!(
                matches!(&result, Err(RunError::Toolchain { message, .. }) if message.contains(&pins.npm) && message.contains("10.9.2")),
                "{result:?}"
            );
            fs::remove_dir_all(&root).unwrap();
        }
    }

    #[test]
    fn pg_pin_needs_database_url() {
        let table = table();
        let mut banco = example("banco.ts", None, &["pg"]);
        banco.code = "import pg from 'pg';\n".to_string();
        let result = plan(&banco, &table, false);
        assert!(
            matches!(&result, Err(RunError::NoDatabase { example, .. }) if example == "pt.md:7"),
            "{result:?}"
        );
        assert!(plan(&banco, &table, true).unwrap().database);
        let other = example("api.ts", None, &["fastify"]);
        assert!(!plan(&other, &table, false).unwrap().database);
        // `prepare` stops before `npm ci` (the `npm` here does not exist).
        let root = scratch("pg");
        let mut runner = JsTsRunner::new(PathBuf::from("node"), PathBuf::from("/nonexistent/npm"));
        // Only checked when `DATABASE_URL` is not set: tests run in
        // parallel threads, so this test does not change the environment.
        if env::var_os("DATABASE_URL").is_none() {
            let result = runner.prepare(&[(0, &banco)], &root);
            assert!(
                matches!(&result, Err(RunError::NoDatabase { .. })),
                "{result:?}"
            );
            assert!(!root.join("package.json").exists());
        }
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn type_stripping_needs_no_flag_or_warning() {
        // A `.ts` example runs as `node <file>.ts`: no `--experimental-*`
        // flag, no `--no-warnings`, and no inherited `NODE_OPTIONS` that
        // could hide or add one.
        let root = scratch("strip");
        let node = Path::new("/pinned/bin/node");
        let runner = prepared_runner(&root, node, &example("preco.ts", None, &[]));
        let process = runner.process(&runner.prepared[&0], &["NODE_OPTIONS".to_string()]);
        let args: Vec<&OsStr> = process.get_args().collect();
        assert_eq!(args, ["preco.ts"]);
        let envs: HashMap<&OsStr, Option<&OsStr>> = process.get_envs().collect();
        assert_eq!(envs[OsStr::new("NODE_OPTIONS")], None);
        // `--experimental-transform-types` is gone in Node 26; the runner
        // refuses it rather than pass it on.
        assert!(JsTsCommand::parse("node --experimental-strip-types preco.ts").is_err());
        assert!(JsTsCommand::parse("node --no-warnings preco.ts").is_err());
        // And a run whose stdout matches but which ends with a warning
        // still compares stdout only; the integration test
        // `js_ts_typescript_example_runs_and_matches` checks that the
        // pinned Node prints nothing on stderr.
        fs::remove_dir_all(&root).unwrap();
    }
}
