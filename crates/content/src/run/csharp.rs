//! The C# runner (ADR 034, "C#"): every C# example is a file-based app that
//! runs on the pinned .NET SDK, inside one copy of the pinned packages of
//! `crates/content/data/csharp-examples/`.
//!
//! - **The SDK.** `global.json` pins the exact SDK (`rollForward` is
//!   `disable`), so a different SDK on the machine is an error, never a
//!   silent difference in the output.
//! - **The pins.** `Directory.Packages.props` holds the exact version of
//!   every package (central package management) and `packages.lock.json`
//!   the hash of each one; `pins.toml` maps each pin name to the NuGet ids
//!   it allows. An example writes `#:package Npgsql` without a version and
//!   its `files.deps` lists the pin. `prepare` runs one locked restore per
//!   run; after it every build reads the packages from the local folder.
//! - **The checks.** Every file must pass `dotnet format whitespace`, and
//!   the examples outside `csharp/csharp-fundamentals` must build with no
//!   warning; both run in `prepare`.
//! - **The command** (`files.command`) decides the mode: `dotnet run` (or a
//!   `*Tests.cs` file, which is an xUnit v3 test run) and `dotnet build`
//!   (the compiler's diagnostics); see `CSharpCommand::parse`.
//!
//! - **Nothing left behind.** The SDK keeps the build markers of a file-based
//!   app in `dotnet/runfile` under the user's data folder, also with
//!   `--artifacts-path`. Every build and run gets a data folder inside the
//!   runner's own temporary one (`user_data`), removed with it.
//!
//! To run these examples on your machine, install the SDK of `global.json`
//! (`./dotnet-install.sh --jsonfile crates/content/data/csharp-examples/global.json`)
//! and run `lambdaria-content run-examples content --track csharp`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::Track;
use regex::Regex;
use serde::Deserialize;

use super::Exit;
use super::RunnerKind;
use super::child;
use crate::error::RunError;

use super::rust::member_name;
use super::{
    Example, Outcome, Reading, Runner, Verdict, database_name, database_url, judge, normalize,
    psql, run_with_timeout,
};

/// The SDK pin.
pub const GLOBAL_JSON: &str = include_str!("../../data/csharp-examples/global.json");
/// The exact version of every package.
pub const PACKAGES_PROPS: &str =
    include_str!("../../data/csharp-examples/Directory.Packages.props");
/// The hash of every package of the build list.
pub const PACKAGES_LOCK: &str = include_str!("../../data/csharp-examples/packages.lock.json");
/// The project that makes the restore (and the lock) cover every pin.
pub const PINS_CSPROJ: &str = include_str!("../../data/csharp-examples/pins.csproj");
/// The pin names and the package ids each one allows.
pub const PINS_TOML: &str = include_str!("../../data/csharp-examples/pins.toml");
/// The build settings every example shares.
pub const BUILD_PROPS: &str = include_str!("../../data/csharp-examples/Directory.Build.props");
/// The package source (nuget.org only) used by the locked restore.
pub const NUGET_CONFIG: &str = include_str!("../../data/csharp-examples/nuget.config");
/// The formatting rules `dotnet format whitespace` checks.
pub const EDITORCONFIG: &str = include_str!("../../data/csharp-examples/.editorconfig");

/// How long the locked restore, the format check and the builds of a run
/// may take together. Only the program's run counts against an example's
/// timeout.
pub const PREPARE_LIMIT: Duration = Duration::from_secs(15 * 60);

/// The pins whose examples get a fresh database.
pub const DATABASE_PINS: [&str; 3] = ["npgsql", "dapper", "efcore"];

/// The pin an xUnit test file needs.
pub const XUNIT_PIN: &str = "xunit";

/// The island whose examples may build with warnings (the first one, before
/// the lessons that teach nullable types and analyzers).
pub const NO_WARNINGS_ISLAND: &str = "csharp/csharp-fundamentals/";

/// The variable that names the cache folder.
pub const CACHE_VAR: &str = "LAMBDARIA_CSHARP_EXAMPLES_CACHE";

/// The file in the cache folder that `lock_cache` locks.
const LOCK_FILE: &str = "runner.lock";

/// The folder, inside the runner's own, that `dotnet` takes as the user's.
const USER_DATA: &str = "user-data";

/// How to move .NET's `LocalApplicationData` folder under `root`: the
/// variable, its value, and the folder that must already exist (.NET reads
/// a missing one as "no folder" and stops).
///
/// - macOS asks Foundation for `Library/Application Support`, which follows
///   `CFFIXED_USER_HOME` and ignores `HOME` and `XDG_DATA_HOME`;
/// - elsewhere .NET reads `XDG_DATA_HOME` (XDG Base Directory).
fn user_data(root: &Path) -> (&'static str, PathBuf, PathBuf) {
    let value = root.join(USER_DATA);
    // Book ch. 3 (control flow): `cfg!` is a `bool` known at compile time.
    if cfg!(target_os = "macos") {
        let folder = value.join("Library/Application Support");
        ("CFFIXED_USER_HOME", value, folder)
    } else {
        ("XDG_DATA_HOME", value.clone(), value)
    }
}

/// The exit code of a .NET program that dies of an unhandled exception
/// (`128 + SIGABRT`).
pub const UNHANDLED_EXIT: i32 = 134;

/// The environment variables a command may set (`-e NAME=VALUE`).
pub const ENV_NAMES: [&str; 8] = [
    "DOTNET_gcServer",
    "DOTNET_GCHeapHardLimit",
    "DOTNET_GCHeapHardLimitPercent",
    "DOTNET_TieredCompilation",
    "DOTNET_TieredPGO",
    "DOTNET_ReadyToRun",
    "ASPNETCORE_ENVIRONMENT",
    "DOTNET_ENVIRONMENT",
];

/// The MSBuild properties a `#:property` directive may set.
pub const PROPERTIES: [&str; 4] = [
    "ServerGarbageCollection",
    "InvariantGlobalization",
    "AllowUnsafeBlocks",
    "TieredPGO",
];

/// The cache folder: the NuGet packages and the SDK's home. It is
/// `LAMBDARIA_CSHARP_EXAMPLES_CACHE` when set (the `content` workflow sets
/// it to the folder it caches), otherwise `csharp-examples` in the user's
/// cache folder (`super::cache`).
pub fn cache_dir() -> PathBuf {
    super::cache::cache_dir(CACHE_VAR, "csharp-examples")
}

/// Waits for the exclusive use of the files that every run writes in the
/// cache folder (`pins/` and `toolchain-check/`). Without it, one run
/// truncates a file while another run's `dotnet` reads it. The lock lasts
/// until the returned file is dropped.
// Book ch. 4 (ownership) and ch. 15 (`Drop`): the returned `File` owns the
// lock, so it is released when the caller's variable goes out of scope, also
// when `?` returns early.
// Book ch. 16 (shared state): it works like a `Mutex`, but the operating
// system keeps it, so it also holds between two processes.
fn lock_cache(cache: &Path) -> io::Result<File> {
    fs::create_dir_all(cache)?;
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(cache.join(LOCK_FILE))?;
    file.lock()?;
    Ok(file)
}

/// The pin table: each pin name with the NuGet ids it allows.
// Book ch. 8 (hash maps): a `BTreeMap` keeps the pins sorted, so an error
// message lists them the same way every time.
pub type PinTable = BTreeMap<String, Vec<String>>;

/// The parts of `pins.toml` the runner reads.
#[derive(Deserialize)]
struct PinsFile {
    pins: PinTable,
}

/// What the bundled files pin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pins {
    /// The exact SDK, `11.0.101`.
    pub sdk: String,
    /// Every package with its exact version.
    pub packages: BTreeMap<String, String>,
    pub table: PinTable,
}

/// The bundled pins.
pub fn pins() -> Result<Pins, RunError> {
    parse_pins(
        GLOBAL_JSON,
        PACKAGES_PROPS,
        PACKAGES_LOCK,
        PINS_CSPROJ,
        PINS_TOML,
    )
}

/// Reads the pin files and checks that they agree: the SDK is exact and not
/// rolled forward, every package has an exact version that the lock
/// resolved with a hash, every pin names packages that exist, and every
/// package belongs to a pin and to `pins.csproj`.
// Book ch. 9 (error handling): each check returns its own message, so the
// error says which file disagrees.
pub fn parse_pins(
    global_json: &str,
    props: &str,
    lock: &str,
    csproj: &str,
    pins_toml: &str,
) -> Result<Pins, RunError> {
    let bad = |message: String| RunError::CSharpPinFile(message);
    let version = Regex::new(r#""version"\s*:\s*"(\d+\.\d+\.\d+)""#).expect("a valid pattern");
    let sdk = version
        .captures(global_json)
        .map(|found| found[1].to_string())
        .ok_or_else(|| bad("global.json has no exact `version`".to_string()))?;
    if !Regex::new(r#""rollForward"\s*:\s*"disable""#)
        .expect("a valid pattern")
        .is_match(global_json)
    {
        return Err(bad(
            "global.json must set rollForward to disable".to_string()
        ));
    }
    let entry = Regex::new(r#"<PackageVersion\s+Include="([^"]+)"\s+Version="([^"]+)""#)
        .expect("a valid pattern");
    let exact = Regex::new(r"^\d+\.\d+\.\d+(-[0-9A-Za-z.]+)?$").expect("a valid pattern");
    let mut packages = BTreeMap::new();
    for found in entry.captures_iter(props) {
        if !exact.is_match(&found[2]) {
            return Err(bad(format!(
                "{} must have an exact version, not `{}`",
                &found[1], &found[2]
            )));
        }
        packages.insert(found[1].to_string(), found[2].to_string());
    }
    if packages.is_empty() {
        return Err(bad(
            "Directory.Packages.props has no PackageVersion".to_string()
        ));
    }
    let table = toml::from_str::<PinsFile>(pins_toml)
        .map_err(|err| bad(format!("pins.toml: {err}")))?
        .pins;
    let json: serde_json::Value =
        serde_json::from_str(lock).map_err(|err| bad(format!("packages.lock.json: {err}")))?;
    // The lock keeps one section per framework; every id is compared
    // lowercase, as NuGet does.
    let mut resolved: HashMap<String, (String, bool)> = HashMap::new();
    if let Some(frameworks) = json["dependencies"].as_object() {
        for entries in frameworks.values().filter_map(|value| value.as_object()) {
            for (id, info) in entries {
                resolved.insert(
                    id.to_lowercase(),
                    (
                        info["resolved"].as_str().unwrap_or_default().to_string(),
                        info["contentHash"]
                            .as_str()
                            .is_some_and(|hash| !hash.is_empty()),
                    ),
                );
            }
        }
    }
    let csproj = csproj.to_lowercase();
    for (id, version) in &packages {
        match resolved.get(&id.to_lowercase()) {
            Some((locked, true)) if locked == version => {}
            _ => {
                return Err(bad(format!(
                    "{id} {version} is not in packages.lock.json with a hash"
                )));
            }
        }
        if !csproj.contains(&format!("include=\"{}\"", id.to_lowercase())) {
            return Err(bad(format!("pins.csproj does not reference {id}")));
        }
        let owned = table
            .values()
            .flatten()
            .any(|name| name.eq_ignore_ascii_case(id));
        if !owned {
            return Err(bad(format!("{id} belongs to no pin in pins.toml")));
        }
    }
    for (pin, ids) in &table {
        for id in ids {
            if !packages.keys().any(|known| known.eq_ignore_ascii_case(id)) {
                return Err(bad(format!(
                    "pin `{pin}` names {id}, which has no PackageVersion"
                )));
            }
        }
    }
    Ok(Pins {
        sdk,
        packages,
        table,
    })
}

/// Checks `deps`: every name must be a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownCSharpPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The NuGet ids (lowercase) an example with `deps` may use in `#:package`.
pub fn allowed_packages(deps: &[String], table: &PinTable) -> BTreeSet<String> {
    deps.iter()
        .filter_map(|dep| table.get(dep))
        .flatten()
        .map(|id| id.to_lowercase())
        .collect()
}

/// Checks a file name: a C# file whose stem is a valid assembly name (the
/// runner names the program after the file).
pub fn check_file(file_name: &str) -> Result<(), RunError> {
    let valid = Regex::new(r"^[A-Za-z][A-Za-z0-9_]*\.cs$").expect("a valid pattern");
    if valid.is_match(file_name) {
        Ok(())
    } else {
        Err(RunError::BadCSharpFile {
            file: file_name.to_string(),
            reason: "use letters, digits and `_` (starting with a letter) and the `.cs` extension"
                .to_string(),
        })
    }
}

/// Whether a file is an xUnit test file.
pub fn is_test_file(file_name: &str) -> bool {
    file_name.ends_with("Tests.cs")
}

/// The command of an example without `files.command`.
pub fn default_command(file_name: &str) -> String {
    format!("dotnet run {file_name}")
}

/// What a command does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `dotnet run File.cs`: the program's output.
    Run,
    /// `dotnet run FooTests.cs`: the xUnit v3 report.
    Test,
    /// `dotnet build File.cs`: the compiler's diagnostics.
    Build,
}

/// A parsed `files.command`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CSharpCommand {
    pub mode: Mode,
    pub file: String,
    /// `-c Release`.
    pub release: bool,
    /// The `-e NAME=VALUE` pairs.
    pub env: Vec<(String, String)>,
}

impl CSharpCommand {
    /// Parses the two shapes of command:
    ///
    /// - `dotnet run [-c Release] [-e NAME=VALUE]... <file>.cs`
    /// - `dotnet build <file>.cs`
    // Book ch. 6 (`match`) and ch. 19 (patterns): a slice pattern picks the
    // shape by its first words; `rest @ ..` binds the other words.
    pub fn parse(command: &str) -> Result<CSharpCommand, RunError> {
        let bad = |reason: &str| RunError::BadCSharpCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let words: Vec<&str> = command.split_whitespace().collect();
        match words.as_slice() {
            ["dotnet", "build", file] if !file.starts_with('-') => Ok(CSharpCommand {
                mode: Mode::Build,
                file: file.to_string(),
                release: false,
                env: Vec::new(),
            }),
            ["dotnet", "run", rest @ ..] => {
                let mut release = false;
                let mut env = Vec::new();
                let mut file = None;
                let mut words = rest.iter();
                while let Some(word) = words.next() {
                    match *word {
                        "-c" => match words.next() {
                            Some(&"Release") => release = true,
                            _ => return Err(bad("`-c` takes `Release`")),
                        },
                        "-e" => {
                            let pair = words.next().ok_or_else(|| bad("`-e` needs NAME=VALUE"))?;
                            env.push(env_option(pair).ok_or_else(|| {
                                bad("`-e` takes NAME=VALUE with a name from the list in docs/content-format.md")
                            })?);
                        }
                        other if other.starts_with('-') => return Err(bad("unknown option")),
                        other if file.is_none() => file = Some(other.to_string()),
                        _ => return Err(bad("more than one file")),
                    }
                }
                let file = file.ok_or_else(|| bad("no file"))?;
                let mode = if is_test_file(&file) {
                    Mode::Test
                } else {
                    Mode::Run
                };
                Ok(CSharpCommand {
                    mode,
                    file,
                    release,
                    env,
                })
            }
            _ => Err(bad(
                "not `dotnet run [options] <file>.cs` or `dotnet build <file>.cs`",
            )),
        }
    }

    /// The command's file must be the heading's.
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        if self.file == file_name {
            Ok(())
        } else {
            Err(RunError::BadCSharpCommand {
                command: command.to_string(),
                reason: format!(
                    "the file is `{}`, the heading's is `{file_name}`",
                    self.file
                ),
            })
        }
    }
}

/// `NAME=VALUE` with a name from `ENV_NAMES` and a plain value.
fn env_option(pair: &str) -> Option<(String, String)> {
    let (name, value) = pair.split_once('=')?;
    let plain = !value.is_empty()
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.');
    (ENV_NAMES.contains(&name) && plain).then(|| (name.to_string(), value.to_string()))
}

/// A `#:` directive at the top of a file-based app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// `#:package Id`, with no version.
    Package(String),
    /// `#:sdk Microsoft.NET.Sdk.Web`.
    Sdk(String),
    /// `#:property Name=value`.
    Property(String, String),
}

/// The lines of `code` that may hold a directive: the ones before the first
/// line of C# code, without comments.
///
/// The SDK reads `#:` lines after comments and after other `#` lines
/// (`#nullable`, `#region`, `#pragma`), so those do not end the region. It
/// rejects a `#:` line after `#if` by itself.
fn leading_lines(code: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut in_comment = false;
    // The line breaks of C#, which are more than the ones `str::lines` knows.
    let breaks = ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}'];
    for line in code.trim_start_matches('\u{feff}').split(breaks) {
        let mut rest = line.trim();
        // Book ch. 8 (strings): `split_once` cuts at the first `*/` and
        // borrows what follows, so nothing is copied.
        loop {
            if !in_comment {
                let Some(inside) = rest.strip_prefix("/*") else {
                    break;
                };
                in_comment = true;
                rest = inside;
            }
            let Some((_, after)) = rest.split_once("*/") else {
                rest = "";
                break;
            };
            in_comment = false;
            rest = after.trim_start();
        }
        if rest.is_empty() || rest.starts_with("//") {
            continue;
        }
        if !rest.starts_with('#') {
            break;
        }
        found.push(rest);
    }
    found
}

/// Reads the directives of the leading region of `code` (see
/// `leading_lines`). Anything outside the lists is an error naming the line.
// Book ch. 6 (enums) and ch. 9 (`Result`): every line becomes a `Directive`
// or the error that explains why not.
pub fn parse_directives(
    code: &str,
    allowed: &BTreeSet<String>,
    place: &str,
) -> Result<Vec<Directive>, RunError> {
    let fail = |line: &str, reason: &str| RunError::BadCSharpDirective {
        example: place.to_string(),
        line: line.to_string(),
        reason: reason.to_string(),
    };
    let mut found = Vec::new();
    for line in leading_lines(code) {
        let Some(directive) = line.strip_prefix("#:") else {
            continue;
        };
        let (kind, rest) = directive
            .split_once(char::is_whitespace)
            .unwrap_or((directive, ""));
        let rest = rest.trim();
        match kind {
            "package" if rest.contains('@') => {
                return Err(fail(
                    line,
                    "the version comes from Directory.Packages.props; write the id only",
                ));
            }
            "package" if allowed.contains(&rest.to_lowercase()) => {
                found.push(Directive::Package(rest.to_string()));
            }
            "package" => {
                return Err(fail(
                    line,
                    "this package is not allowed by the example's `deps` pins",
                ));
            }
            "sdk" if rest == "Microsoft.NET.Sdk.Web" => {
                found.push(Directive::Sdk(rest.to_string()))
            }
            "sdk" => return Err(fail(line, "only Microsoft.NET.Sdk.Web is allowed")),
            "property" => match rest.split_once('=') {
                Some((name, value))
                    if PROPERTIES.contains(&name) && matches!(value, "true" | "false") =>
                {
                    found.push(Directive::Property(name.to_string(), value.to_string()));
                }
                _ => {
                    return Err(fail(
                        line,
                        "only ServerGarbageCollection, InvariantGlobalization, AllowUnsafeBlocks and TieredPGO, set to true or false, are allowed",
                    ));
                }
            },
            _ => {
                return Err(fail(
                    line,
                    "this directive is not allowed (no include, project or ref)",
                ));
            }
        }
    }
    Ok(found)
}

/// Whether a test class has the same name as its file: xUnit v3 generates a
/// type named after the assembly, so the two would clash (CS0101).
fn declares_stem(code: &str, file_name: &str) -> bool {
    let stem = file_name.trim_end_matches(".cs");
    Regex::new(&format!(
        r"\b(?:class|record|struct)\s+{}\b",
        regex::escape(stem)
    ))
    .expect("a valid pattern")
    .is_match(code)
}

/// What the runner needs to know about one example before running it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: CSharpCommand,
    /// The command as checked (`files.command`, or the default).
    pub shown: String,
    /// Whether it gets a fresh database.
    pub database: bool,
    /// Whether `dotnet format whitespace` checks it (all but a build
    /// example whose recorded output is a syntax error).
    pub format: bool,
    /// Whether a warning fails it (outside `csharp/csharp-fundamentals`,
    /// and not in build mode, which shows the warnings).
    pub no_warnings: bool,
}

/// The compiler codes of a syntax error: the file is not valid C#, so it
/// cannot be formatted either.
fn shows_syntax_error(recorded: &str) -> bool {
    Regex::new(r"error CS(1002|1003|1026|1513|1514|1519|1525|1733):")
        .expect("a valid pattern")
        .is_match(recorded)
}

/// Checks one example (file name, command, pins, directives, database) and
/// says how to run it. `has_database` is whether `DATABASE_URL` is set.
// Book ch. 9 (error handling): each `?` returns the first problem, so the
// caller learns which example is wrong and why before anything is built.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    check_file(&example.file_name)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| default_command(&example.file_name));
    let command = CSharpCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    if command.mode == Mode::Test {
        if !example.deps.iter().any(|dep| dep == XUNIT_PIN) {
            return Err(RunError::BadCSharpFile {
                file: example.file_name.clone(),
                reason: format!("a `*Tests.cs` file needs the `{XUNIT_PIN}` pin in `deps`"),
            });
        }
        if declares_stem(&example.code, &example.file_name) {
            return Err(RunError::BadCSharpFile {
                file: example.file_name.clone(),
                reason: "a test type must not be named like its file (xUnit generates one, CS0101)"
                    .to_string(),
            });
        }
    } else if is_test_file(&example.file_name) {
        return Err(RunError::BadCSharpFile {
            file: example.file_name.clone(),
            reason: "a `*Tests.cs` file runs with `dotnet run` as an xUnit test file".to_string(),
        });
    }
    parse_directives(
        &example.code,
        &allowed_packages(&example.deps, table),
        &place,
    )?;
    let database = example
        .deps
        .iter()
        .any(|dep| DATABASE_PINS.contains(&dep.as_str()));
    if database && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: "a database pin".to_string(),
        });
    }
    let mode = command.mode;
    let syntax_error = mode == Mode::Build && shows_syntax_error(&example.expected);
    Ok(Plan {
        format: !syntax_error,
        no_warnings: !example.master.starts_with(NO_WARNINGS_ISLAND) && mode != Mode::Build,
        command,
        shown,
        database,
    })
}

/// The places one example's output is rewritten with.
#[derive(Debug, Clone)]
pub struct Places<'a> {
    /// The folder the example ran in, `.../csharp/ex-0007`.
    pub dir: &'a Path,
    /// The heading file name, `Preco.cs`.
    pub file_name: &'a str,
    /// The SDK's root (`DOTNET_ROOT`).
    pub dotnet_root: &'a Path,
    /// The NuGet packages folder.
    pub packages: &'a Path,
}

/// The spellings of a folder in output: as given and, when it differs, as
/// the real path (macOS reaches the temporary folder through `/var` →
/// `/private/var`). The real path goes first: the other is a part of it.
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

/// Rewrites the paths of this run: the example's folder is removed, paths
/// into this SDK become `$DOTNET_ROOT/...` and into this package folder
/// `$NUGET_PACKAGES/...`; then `generic_paths` handles what is left.
pub fn normalize_paths(text: &str, places: &Places) -> String {
    let mut text = text.to_string();
    for (dir, replacement) in [
        (places.packages, "$NUGET_PACKAGES/"),
        (places.dotnet_root, "$DOTNET_ROOT/"),
        (places.dir, ""),
    ] {
        for root in spellings(dir) {
            text = text.replace(&format!("{root}/"), replacement);
        }
    }
    generic_paths(&text, places.file_name)
}

/// Rewrites the paths any machine prints, so a recorded output pasted from
/// another machine compares the same: an SDK install (`.../dotnet/sdk/`,
/// `shared/`, `packs/`) → `$DOTNET_ROOT/`, a NuGet cache
/// (`.../.nuget/packages/`) → `$NUGET_PACKAGES/`, and any other absolute
/// path to the heading's file → the file name.
// Book ch. 13 (iterators) and ch. 8 (strings): `replace_all` returns a
// `Cow<str>`, borrowed when nothing matched; each step takes the previous
// step's text, so the rewrites chain.
pub fn generic_paths(text: &str, file_name: &str) -> String {
    let root = Regex::new(r"(^|[\s(])(?:/[^/\s:()]+)*?/\.?dotnet/(sdk|shared|packs)/")
        .expect("a valid pattern");
    let packages =
        Regex::new(r"(^|[\s(])(?:/[^/\s:()]+)+?/\.nuget/packages/").expect("a valid pattern");
    let file = Regex::new(&format!(
        r"(^|[\s(])(?:/[^/\s:()]+)+/({})\b",
        regex::escape(file_name)
    ))
    .expect("a valid pattern");
    let text = root.replace_all(text, "${1}$$DOTNET_ROOT/${2}/");
    let text = packages.replace_all(&text, "${1}$$NUGET_PACKAGES/");
    file.replace_all(&text, "${1}${2}").into_owned()
}

/// Drops the color codes (xUnit v3 writes them even into a file).
fn strip_ansi(text: &str) -> String {
    let codes = Regex::new("\u{1b}\\[[0-9;]*[A-Za-z]").expect("a valid pattern");
    codes.replace_all(text, "").into_owned()
}

/// Normalizes an xUnit v3 report: no colors, every duration `0.000s` (the
/// decimal separator follows the machine's culture), the run id, the build
/// hash and the runtime patch version removed, and the reflection frames of
/// a failure's stack trace dropped (they differ by platform).
pub fn normalize_test(text: &str) -> String {
    let text = strip_ansi(text);
    let duration = Regex::new(r"\b\d+[.,]\d+s\b").expect("a valid pattern");
    let id = Regex::new(r"\(ID = '[^']*'\)").expect("a valid pattern");
    let hash = Regex::new(r"\+[0-9a-f]{8,}").expect("a valid pattern");
    let runtime = Regex::new(r"\(64-bit \.NET [0-9.]+\)").expect("a valid pattern");
    text.lines()
        .filter(|line| !line.trim_start().starts_with("at System.Reflection."))
        .map(|line| {
            let line = duration.replace_all(line, "0.000s");
            let line = id.replace_all(&line, "(ID = 'id')");
            let line = hash.replace_all(&line, "");
            runtime.replace_all(&line, "(64-bit .NET)").into_owned()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The compiler diagnostics in `text` (`File.cs(3,9): error CS0103: ...`),
/// each once and in order, without the project suffix. The rest of the build
/// output (restore lines, the success line) is dropped.
pub fn diagnostics(text: &str) -> String {
    let line =
        Regex::new(r"^\S.*\(\d+,\d+\): (?:error|warning) [A-Z]+\d+: ").expect("a valid pattern");
    let suffix = Regex::new(r" \[[^\]]*\.csproj\]$").expect("a valid pattern");
    let mut seen = BTreeSet::new();
    let mut kept = Vec::new();
    for found in text.lines().map(str::trim_end).filter(|l| line.is_match(l)) {
        let found = suffix.replace(found, "").into_owned();
        if seen.insert(found.clone()) {
            kept.push(found);
        }
    }
    kept.join("\n")
}

/// Whether the recorded output shows an unhandled exception: stderr is part
/// of the output and the exit code is `UNHANDLED_EXIT`.
pub fn shows_unhandled(recorded: &str) -> bool {
    recorded
        .lines()
        .any(|line| line.starts_with("Unhandled exception."))
}

/// Whether the recorded output of a test shows a failure (a `[FAIL]` line,
/// or a summary with failed tests), in which case the exit code is not 0.
pub fn shows_failed_tests(recorded: &str) -> bool {
    Regex::new(r"\[FAIL\]|Failed: [1-9]")
        .expect("a valid pattern")
        .is_match(recorded)
}

/// The recorded output as it is compared: the same run-to-run values
/// normalized as in the actual output, so a lesson may paste the text the
/// reader's terminal shows.
pub fn recorded_for(mode: Mode, recorded: &str, file_name: &str) -> String {
    let recorded = generic_paths(recorded, file_name);
    match mode {
        Mode::Run => recorded,
        Mode::Test => normalize_test(&recorded),
        Mode::Build => diagnostics(&recorded),
    }
}

/// `normalize`, plus the blank lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the C# rules read from a finished run, by mode (ADR 034).
/// `stdout` and `stderr` already have their paths normalized.
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    // Book ch. 6 (`match`): each mode says which exit code it must end with
    // and which text it compares; a guard picks the run arm that shows a
    // failure.
    let (expected_exit, has_evidence, actual) = match mode {
        Mode::Run if shows_unhandled(recorded) => (
            Exit::Code(UNHANDLED_EXIT),
            true,
            format!("{stdout}{stderr}"),
        ),
        Mode::Run => (Exit::Code(0), true, stdout.to_string()),
        Mode::Test => (
            Exit::Code(i32::from(shows_failed_tests(recorded))),
            true,
            normalize_test(stdout),
        ),
        Mode::Build => {
            let shown = diagnostics(&format!("{stdout}{stderr}"));
            let errors = diagnostics(recorded).contains(": error ");
            let has_any = !diagnostics(recorded).is_empty();
            (Exit::Code(i32::from(errors)), has_any, shown)
        }
    };
    let ends = expected_exit.allows(code) && has_evidence;
    Reading {
        actual: compared(&actual),
        ends_as_recorded: ends,
        expected_exit,
        clean: ends,
    }
}

/// What `dotnet` says about itself in `dir` (where `global.json` is).
struct Info {
    sdk: String,
    root: PathBuf,
}

/// `dotnet` with the cleaned environment: no variable of `is_removed`, and
/// the settings that make its output the same everywhere.
fn clean(mut command: Command, cache: &Path, root: Option<&Path>) -> Command {
    command
        .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
        .env("DOTNET_NOLOGO", "1")
        .env("DOTNET_SKIP_FIRST_TIME_EXPERIENCE", "1")
        .env("DOTNET_GENERATE_ASPNET_CERTIFICATE", "false")
        // Otherwise `dotnet` may start a background process that cleans the
        // `runfile` folder and outlives the run.
        .env(
            "DOTNET_CLI_DISABLE_FILE_BASED_APP_ARTIFACTS_AUTOMATIC_CLEANUP",
            "true",
        )
        .env("DOTNET_CLI_UI_LANGUAGE", "en")
        .env("DOTNET_CLI_HOME", cache.join("home"))
        .env("NUGET_PACKAGES", cache.join("packages"))
        .env("MSBUILDTERMINALLOGGER", "off")
        // No MSBuild node or compiler server that lives on after a run: the
        // group of each command is killed when it ends, and another build
        // running alongside must not be connected to one of them.
        .env("MSBUILDDISABLENODEREUSE", "1")
        .env("DOTNET_CLI_USE_MSBUILD_SERVER", "0")
        .env("UseSharedCompilation", "false")
        .env("TZ", "UTC")
        .env("LC_ALL", "C.UTF-8");
    if let Some(root) = root {
        command.env("DOTNET_ROOT", root);
    }
    command
}

/// Runs a short `dotnet` command to completion and returns its stdout, or
/// its output as the error.
fn query(dotnet: &Path, cache: &Path, dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = clean(child::command(dotnet, &[]), cache, None);
    command.args(args).current_dir(dir);
    let output = command.output().map_err(|err| format!("`dotnet`: {err}"))?;
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    if output.status.success() {
        Ok(text)
    } else {
        Err(format!(
            "dotnet {}: {}{}",
            args.join(" "),
            text.trim(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// Checks the SDK of `global.json` and the runtimes the examples need, and
/// finds the SDK's root.
fn check_dotnet(dotnet: &Path, cache: &Path, pins: &Pins) -> Result<Info, String> {
    // The name keeps the file, and so the lock, until the function returns.
    let _lock = lock_cache(cache).map_err(|err| format!("{}: {err}", cache.display()))?;
    let dir = cache.join("toolchain-check");
    fs::create_dir_all(&dir).map_err(|err| format!("{}: {err}", dir.display()))?;
    fs::write(dir.join("global.json"), GLOBAL_JSON).map_err(|err| err.to_string())?;
    let sdk = query(dotnet, cache, &dir, &["--version"])
        .map_err(|message| format!("the pinned SDK {} is not installed ({message})", pins.sdk))?;
    if sdk.trim() != pins.sdk {
        return Err(format!(
            "the SDK is {}, the pinned one is {}",
            sdk.trim(),
            pins.sdk
        ));
    }
    let runtimes = query(dotnet, cache, &dir, &["--list-runtimes"])?;
    for runtime in [
        "Microsoft.NETCore.App 11.0.",
        "Microsoft.AspNetCore.App 11.0.",
    ] {
        if !runtimes.contains(runtime) {
            return Err(format!("the runtime `{runtime}x` is not installed"));
        }
    }
    let sdks = query(dotnet, cache, &dir, &["--list-sdks"])?;
    let root = sdks
        .lines()
        .find(|line| line.starts_with(&pins.sdk))
        .and_then(|line| line.split_once('['))
        .and_then(|(_, path)| path.strip_suffix(']'))
        .and_then(|path| Path::new(path).parent())
        .ok_or_else(|| "cannot find the SDK's root in `dotnet --list-sdks`".to_string())?;
    Ok(Info {
        sdk: sdk.trim().to_string(),
        root: root.to_path_buf(),
    })
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// Its folder, `<root>/ex-<index>`, with its file in it.
    folder: PathBuf,
    /// Where its build output goes.
    artifacts: PathBuf,
}

// One build's outcome, tagged with the example index.
type BuildResult = (usize, Result<Option<Finding>, RunError>);

/// What the format check or the build found in one example in `prepare`.
#[derive(Debug, Clone, PartialEq)]
struct Finding {
    /// The tool, `dotnet format` or `dotnet build`.
    tool: &'static str,
    /// Its lines about the example, named by the heading's file.
    output: String,
}

/// The C# runner: the `dotnet` program and the cache folder, and after
/// `prepare` the work folder, the SDK's root, each example's plan and what
/// the format check and the builds found.
pub struct CSharpRunner {
    dotnet: PathBuf,
    cache: PathBuf,
    /// The runner's folder: the copy of the pin files and one folder per
    /// example.
    root: PathBuf,
    dotnet_root: PathBuf,
    /// `DATABASE_URL`, for the examples with a database pin.
    database: Option<String>,
    prepared: HashMap<usize, Prepared>,
    findings: HashMap<usize, Finding>,
}

impl CSharpRunner {
    /// A runner with the program `dotnet` and the cache folder `cache`.
    pub fn new(dotnet: PathBuf, cache: PathBuf) -> CSharpRunner {
        CSharpRunner {
            dotnet,
            cache,
            root: PathBuf::new(),
            dotnet_root: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
            findings: HashMap::new(),
        }
    }

    fn packages(&self) -> PathBuf {
        self.cache.join("packages")
    }

    /// A `dotnet` command with the cleaned environment.
    // Book ch. 8 (collections) and ch. 5 (methods): the command is built
    // from the cleaned environment, then each caller adds its arguments.
    fn command(&self) -> Command {
        clean(
            child::command(&self.dotnet, &[]),
            &self.cache,
            Some(&self.dotnet_root),
        )
    }

    /// A command for a file-based app (`build` or `run` of a `.cs` file):
    /// what the SDK keeps about it stays in the runner's folder.
    fn app_command(&self) -> Command {
        let mut command = self.command();
        let (name, value, _) = user_data(&self.root);
        command.env(name, value);
        command
    }

    /// `dotnet build <file>` in `folder`, with its output in `artifacts`.
    fn build_command(&self, command: &CSharpCommand, folder: &Path, artifacts: &Path) -> Command {
        let mut build = self.app_command();
        build.arg("build").arg(&command.file);
        if command.release {
            build.args(["-c", "Release"]);
        }
        build
            .arg("--artifacts-path")
            .arg(artifacts)
            .current_dir(folder);
        build
    }

    fn write(path: &Path, text: &str) -> Result<(), RunError> {
        fs::write(path, text).map_err(|err| RunError::io(path, &err))
    }

    /// Runs one preparation step, within what is left of the limit.
    fn step(
        &self,
        command: Command,
        name: &str,
        deadline: Instant,
    ) -> Result<(Option<i32>, String, String), RunError> {
        let logs = self.root.join("logs");
        fs::create_dir_all(&logs).map_err(|err| RunError::io(&logs, &err))?;
        let left = deadline.saturating_duration_since(Instant::now());
        match run_with_timeout(
            command,
            &logs.join(format!("{name}.out")),
            &logs.join(format!("{name}.err")),
            left,
        )? {
            Outcome::TimedOut => Err(RunError::CSharpPrepareTimedOut),
            Outcome::TooMuchOutput => Err(RunError::PrepareTooMuchOutput),
            Outcome::Finished {
                code,
                stdout,
                stderr,
            } => Ok((code, stdout, stderr)),
        }
    }

    /// The pin files in `dir`, which the locked restore and the examples
    /// read (the examples read the root's copy through their parents).
    fn write_pin_files(dir: &Path, nuget: &str) -> Result<(), RunError> {
        fs::create_dir_all(dir).map_err(|err| RunError::io(dir, &err))?;
        for (name, text) in [
            ("global.json", GLOBAL_JSON),
            ("Directory.Packages.props", PACKAGES_PROPS),
            ("Directory.Build.props", BUILD_PROPS),
            // MSBuild takes the nearest of these walking up from a project,
            // so empty ones here keep a file of the home folder out.
            ("Directory.Build.targets", "<Project />\n"),
            ("Directory.Build.rsp", ""),
            ("nuget.config", nuget),
            (".editorconfig", EDITORCONFIG),
        ] {
            Self::write(&dir.join(name), text)?;
        }
        Ok(())
    }

    /// One locked restore of `pins.csproj` from nuget.org into the packages
    /// folder; fails when the lock does not match.
    fn restore(&self, deadline: Instant) -> Result<(), RunError> {
        // Held through the restore, which reads these files and writes
        // `pins/obj/`.
        let _lock = lock_cache(&self.cache).map_err(|err| RunError::io(&self.cache, &err))?;
        let dir = self.cache.join("pins");
        Self::write_pin_files(&dir, NUGET_CONFIG)?;
        Self::write(&dir.join("pins.csproj"), PINS_CSPROJ)?;
        Self::write(&dir.join("packages.lock.json"), PACKAGES_LOCK)?;
        let mut restore = self.command();
        restore
            .args(["restore", "pins.csproj", "--locked-mode"])
            .current_dir(&dir);
        let (code, stdout, stderr) = self.step(restore, "restore", deadline)?;
        if code == Some(0) {
            Ok(())
        } else {
            Err(RunError::CSharp(format!(
                "restore: {}",
                format!("{stdout}{stderr}").trim()
            )))
        }
    }

    /// One `dotnet format whitespace` over every example that needs it. It
    /// prints `<folder>/ex-NNNN/File.cs(3,3): error WHITESPACE: ...`.
    fn check_format(&mut self, deadline: Instant) -> Result<(), RunError> {
        let mut folders: Vec<String> = self
            .prepared
            .iter()
            .filter(|(_, prepared)| prepared.plan.format)
            // The trailing slash matters: `--include ex-0001` matches no file
            // at all and the check would pass without looking at anything.
            .map(|(index, _)| format!("{}/", member_name(*index)))
            .collect();
        if folders.is_empty() {
            return Ok(());
        }
        folders.sort();
        let mut format = self.command();
        format
            .args([
                "format",
                "whitespace",
                "--folder",
                ".",
                "--verify-no-changes",
                "--include",
            ])
            .args(&folders)
            .current_dir(&self.root);
        let (code, stdout, stderr) = self.step(format, "format", deadline)?;
        if code == Some(0) {
            return Ok(());
        }
        let line = Regex::new(r"/ex-(\d+)/(.*?)(?: \[[^\]]*\])?$").expect("a valid pattern");
        let mut found = false;
        for text in format!("{stdout}{stderr}").lines() {
            if let Some(parts) = line.captures(text) {
                let index: usize = parts[1].parse().unwrap_or(usize::MAX);
                let entry = self.findings.entry(index).or_insert(Finding {
                    tool: "dotnet format",
                    output: String::new(),
                });
                entry.output.push_str(&parts[2]);
                entry.output.push('\n');
                found = true;
            }
        }
        if found {
            Ok(())
        } else {
            Err(RunError::CSharp(format!(
                "format: {}",
                format!("{stdout}{stderr}").trim()
            )))
        }
    }

    /// Builds every run or test example, in parallel (one build per CPU), and
    /// keeps the errors and, where warnings are not allowed, the warnings.
    // Book ch. 16 (threads): `thread::scope` lets the workers borrow `self`
    // for as long as the scope lasts; an atomic counter hands out the next
    // example and a `Mutex` collects the results.
    fn build_all(&mut self, deadline: Instant) -> Result<(), RunError> {
        let mut todo: Vec<usize> = self
            .prepared
            .iter()
            .filter(|(index, prepared)| {
                prepared.plan.command.mode != Mode::Build && !self.findings.contains_key(index)
            })
            .map(|(index, _)| *index)
            .collect();
        todo.sort_unstable();
        let next = AtomicUsize::new(0);
        let results: Mutex<Vec<BuildResult>> = Mutex::new(Vec::new());
        let workers = thread::available_parallelism().map_or(2, |n| n.get());
        let runner = &*self;
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    loop {
                        let at = next.fetch_add(1, Ordering::SeqCst);
                        let Some(&index) = todo.get(at) else { break };
                        let outcome = runner.build_one(index, deadline);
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

    /// Builds one example; `Some` is what the build found.
    fn build_one(&self, index: usize, deadline: Instant) -> Result<Option<Finding>, RunError> {
        let prepared = &self.prepared[&index];
        let build = self.build_command(
            &prepared.plan.command,
            &prepared.folder,
            &prepared.artifacts,
        );
        let (code, stdout, stderr) = self.step(build, &member_name(index), deadline)?;
        let output = self.places_text(prepared, &format!("{stdout}{stderr}"));
        let shown = diagnostics(&output);
        let failed = code != Some(0);
        let warned = prepared.plan.no_warnings && shown.contains(": warning ");
        if failed && shown.is_empty() {
            return Err(RunError::CSharp(format!(
                "build of {}: {}",
                member_name(index),
                output.trim()
            )));
        }
        Ok((failed || warned).then_some(Finding {
            tool: "dotnet build",
            output: shown,
        }))
    }

    /// `text` with this example's paths normalized.
    fn places_text(&self, prepared: &Prepared, text: &str) -> String {
        let packages = self.packages();
        normalize_paths(
            text,
            &Places {
                dir: &prepared.folder,
                file_name: &prepared.plan.command.file,
                dotnet_root: &self.dotnet_root,
                packages: &packages,
            },
        )
    }

    /// The process that runs one prepared example, in its folder.
    fn process(&self, prepared: &Prepared, fresh_artifacts: &Path) -> Command {
        let command = &prepared.plan.command;
        let mut process = self.app_command();
        match command.mode {
            Mode::Build => {
                process.arg("build").arg(&command.file);
                process.arg("--artifacts-path").arg(fresh_artifacts);
            }
            Mode::Run | Mode::Test => {
                process
                    .args(["run", "--no-build", "--artifacts-path"])
                    .arg(&prepared.artifacts);
                if command.release {
                    process.args(["-c", "Release"]);
                }
                process.arg(&command.file);
            }
        }
        process.current_dir(&prepared.folder);
        for (name, value) in &command.env {
            process.env(name, value);
        }
        process
    }
}

/// `Host=..;Port=..;Username=..;Password=..;Database=<name>` for a
/// `postgres://` URL.
pub fn connection_string(admin: &str, name: &str) -> Option<String> {
    let rest = admin.split_once("://")?.1;
    let authority = rest.split(['/', '?']).next().filter(|a| !a.is_empty())?;
    let (user, host) = match authority.rsplit_once('@') {
        Some((user, host)) => (Some(user), host),
        None => (None, authority),
    };
    let (host, port) = host.split_once(':').unwrap_or((host, "5432"));
    let mut text = format!("Host={host};Port={port}");
    if let Some(user) = user {
        let (user, password) = user.split_once(':').unwrap_or((user, ""));
        text.push_str(&format!(";Username={user}"));
        if !password.is_empty() {
            text.push_str(&format!(";Password={password}"));
        }
    }
    text.push_str(&format!(";Database={name}"));
    Some(text)
}

impl Runner for CSharpRunner {
    // Book ch. 10 (traits) and ch. 18 (trait objects): this is the same
    // `Runner` trait as the other runners, so `runners()` holds a
    // `Box<dyn Runner>` of this type next to theirs and the shared loop
    // calls it without knowing it is C#.
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::CSharp)
    }

    /// Checks the pinned SDK of `global.json` and the 11.0 runtimes.
    fn check_toolchain(&self) -> Result<(), RunError> {
        let pins = pins()?;
        check_dotnet(&self.dotnet, &self.cache, &pins)
            .map(|_| ())
            .map_err(|message| RunError::Toolchain {
                track: Track::CSharp,
                message,
            })
    }

    /// Checks every example, restores the pins once (locked), writes each
    /// example's folder, checks the format with one `dotnet format` and
    /// builds the examples in parallel, within `PREPARE_LIMIT`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let pins = pins()?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        // Book ch. 9 (error handling): `collect` into a `Result` stops at the
        // first `Err`, so a bad command, an unknown pin, a directive outside
        // the lists or a missing `DATABASE_URL` stops the run before
        // anything is restored or built.
        let plans: Vec<(usize, &Example, Plan)> = examples
            .iter()
            .map(|(index, example)| {
                plan(example, &pins.table, self.database.is_some())
                    .map(|plan| (*index, *example, plan))
            })
            .collect::<Result<_, _>>()?;
        fs::create_dir_all(&self.cache).map_err(|err| RunError::io(&self.cache, &err))?;
        let info = check_dotnet(&self.dotnet, &self.cache, &pins).map_err(|message| {
            RunError::Toolchain {
                track: Track::CSharp,
                message,
            }
        })?;
        debug_assert_eq!(info.sdk, pins.sdk);
        self.dotnet_root = info.root;
        // The examples restore from the local packages folder only.
        let local = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<configuration>\n  <packageSources>\n    <clear />\n    <add key=\"local\" value=\"{}\" />\n  </packageSources>\n  <packageSourceMapping>\n    <packageSource key=\"local\">\n      <package pattern=\"*\" />\n    </packageSource>\n  </packageSourceMapping>\n</configuration>\n",
            self.packages().display()
        );
        fs::create_dir_all(&self.root).map_err(|err| RunError::io(&self.root, &err))?;
        Self::write_pin_files(&self.root, &local)?;
        let (_, _, data) = user_data(&self.root);
        fs::create_dir_all(&data).map_err(|err| RunError::io(&data, &err))?;
        let deadline = Instant::now() + PREPARE_LIMIT;
        self.restore(deadline)?;
        for (index, example, plan) in plans {
            let folder = self.root.join(member_name(index));
            fs::create_dir_all(&folder).map_err(|err| RunError::io(&folder, &err))?;
            let mut code = example.code.clone();
            if !code.ends_with('\n') {
                code.push('\n');
            }
            Self::write(&folder.join(&example.file_name), &code)?;
            let artifacts = self.root.join("artifacts").join(member_name(index));
            self.prepared.insert(
                index,
                Prepared {
                    plan,
                    folder,
                    artifacts,
                },
            );
        }
        self.check_format(deadline)?;
        self.build_all(deadline)
    }

    fn run(
        &self,
        index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let Some(prepared) = self.prepared.get(&index) else {
            return Err(RunError::NoRunner(RunnerKind::Track(Track::CSharp)));
        };
        let mode = prepared.plan.command.mode;
        let recorded = recorded_for(mode, &example.expected, &example.file_name);
        // A file the format check or the build rejected fails without running.
        if let Some(finding) = self.findings.get(&index) {
            let why = match finding.tool {
                "dotnet format" => {
                    "dotnet format rejected the file; every C# example passes `dotnet format whitespace`"
                }
                _ => {
                    "the build failed, or warned outside csharp/csharp-fundamentals; every other C# example builds with no warning"
                }
            };
            return Ok(Verdict::Mismatch {
                code: None,
                expected_exit: Exit::Any,
                expected: normalize(&recorded),
                actual: normalize(&finding.output),
                stderr: why.to_string(),
            });
        }
        let fresh = dir.join("artifacts");
        let mut process = self.process(prepared, &fresh);
        let database = match (prepared.plan.database, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let url = connection_string(admin, &name)
                    .filter(|_| database_url(admin, &name).is_some())
                    .ok_or_else(|| {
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
                process.env("ConnectionStrings__Default", url);
                Some((admin, name))
            }
            _ => None,
        };
        // Book ch. 16 (concurrency): the example is a separate process that
        // runs alongside this one; `run_with_timeout` waits for it and,
        // once `timeout` is spent, stops it and the program it started. The restore, the checks and the builds
        // ran in `prepare`, under their own limit.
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
        Ok(judge(
            outcome,
            &recorded,
            example.varies.as_deref(),
            |code, stdout, stderr| {
                read(
                    mode,
                    code,
                    &self.places_text(prepared, stdout),
                    &self.places_text(prepared, stderr),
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

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/csharp-content")
    }

    fn example(file_name: &str, command: Option<&str>, deps: &[&str], code: &str) -> Example {
        Example {
            kind: RunnerKind::Track(Track::CSharp),
            lang: "csharp".to_string(),
            path: PathBuf::from("pt.md"),
            master: "csharp/csharp-tooling/01-checks".to_string(),
            line: 7,
            file_name: file_name.to_string(),
            code: code.to_string(),
            expected: String::new(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn table() -> PinTable {
        pins().unwrap().table
    }

    fn planned(
        file: &str,
        command: Option<&str>,
        deps: &[&str],
        code: &str,
    ) -> Result<Plan, RunError> {
        plan(&example(file, command, deps, code), &table(), true)
    }

    fn message(result: Result<Plan, RunError>) -> String {
        result.expect_err("an error").to_string()
    }

    #[test]
    fn the_pin_folder_stops_the_search_for_build_files() {
        let dir = scratch("pins-stop");
        CSharpRunner::write_pin_files(&dir, NUGET_CONFIG).unwrap();
        // MSBuild takes the nearest of each of these, walking up.
        for name in [
            "Directory.Build.props",
            "Directory.Build.targets",
            "Directory.Build.rsp",
            "Directory.Packages.props",
        ] {
            assert!(dir.join(name).is_file(), "{name}");
        }
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn bundled_pins_agree() {
        let pins = pins().unwrap();
        assert_eq!(pins.sdk, "11.0.101");
        assert_eq!(pins.packages["xunit.v3"], "4.0.4");
        assert!(pins.table.contains_key("npgsql"));
        // A package without a pin, or a version that is a range, is refused.
        let props = PACKAGES_PROPS.replace("Version=\"2.1.100\"", "Version=\"[2.1.100,)\"");
        assert!(parse_pins(GLOBAL_JSON, &props, PACKAGES_LOCK, PINS_CSPROJ, PINS_TOML).is_err());
        let rolled = GLOBAL_JSON.replace("disable", "latestPatch");
        assert!(
            parse_pins(
                &rolled,
                PACKAGES_PROPS,
                PACKAGES_LOCK,
                PINS_CSPROJ,
                PINS_TOML
            )
            .is_err()
        );
    }

    #[test]
    fn csharp_runner_takes_csharp_blocks() {
        let tree = lesson::load_tree(&fixture()).unwrap();
        let examples = collect(&tree, Lang::Pt, None);
        let csharp: Vec<&str> = examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::CSharp))
            .map(|example| example.file_name.as_str())
            .collect();
        assert_eq!(csharp.len(), 9, "{csharp:?}");
        assert!(csharp.contains(&"Ola.cs") && csharp.contains(&"PrecoTests.cs"));
    }

    #[test]
    fn csharp_variant_of_core_file_is_collected() {
        let tree = lesson::load_tree(&fixture()).unwrap();
        let core: Vec<Example> = collect(&tree, Lang::Pt, None)
            .into_iter()
            .filter(|example| example.master.starts_with("core/"))
            .collect();
        // The Java file and its C# variant.
        let variant = core
            .iter()
            .find(|example| example.kind == RunnerKind::Track(Track::CSharp))
            .expect("the C# variant");
        assert_eq!(variant.file_name, "Soma.cs");
        assert_eq!(core.len(), 2);
    }

    #[test]
    fn other_tracks_are_collected_as_before() {
        let tree = lesson::load_tree(&fixture()).unwrap();
        let java: Vec<Example> = collect(&tree, Lang::Pt, None)
            .into_iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Java))
            .collect();
        assert_eq!(java.len(), 1);
        assert_eq!(java[0].file_name, "Total.java");
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert!(kinds.contains(&RunnerKind::Track(Track::CSharp)));
    }

    #[test]
    fn dotnet_command_shapes_are_parsed() {
        let run = CSharpCommand::parse("dotnet run Hello.cs").unwrap();
        assert_eq!(
            (run.mode, run.release, run.env.len()),
            (Mode::Run, false, 0)
        );
        let tuned = CSharpCommand::parse(
            "dotnet run -c Release -e DOTNET_gcServer=1 -e DOTNET_TieredPGO=0 Bench.cs",
        )
        .unwrap();
        assert!(tuned.release);
        assert_eq!(
            tuned.env[0],
            ("DOTNET_gcServer".to_string(), "1".to_string())
        );
        assert_eq!(
            CSharpCommand::parse("dotnet run CalcTests.cs")
                .unwrap()
                .mode,
            Mode::Test
        );
        let build = CSharpCommand::parse("dotnet build Oops.cs").unwrap();
        assert_eq!((build.mode, build.file.as_str()), (Mode::Build, "Oops.cs"));
    }

    #[test]
    fn unknown_dotnet_command_is_an_error() {
        for command in [
            "dotnet test Hello.cs",
            "dotnet run",
            "dotnet run A.cs B.cs",
            "dotnet run --project x.csproj",
            "dotnet run -c Debug A.cs",
            "dotnet build -c Release A.cs",
            "bash run.sh",
            "dotnet run && rm -rf x A.cs",
        ] {
            assert!(
                matches!(
                    CSharpCommand::parse(command),
                    Err(RunError::BadCSharpCommand { .. })
                ),
                "{command}"
            );
        }
    }

    #[test]
    fn env_option_must_be_on_the_list() {
        assert!(CSharpCommand::parse("dotnet run -e PATH=/bin A.cs").is_err());
        assert!(CSharpCommand::parse("dotnet run -e DOTNET_gcServer=$X A.cs").is_err());
        assert!(CSharpCommand::parse("dotnet run -e DOTNET_gcServer A.cs").is_err());
        assert!(CSharpCommand::parse("dotnet run -e DOTNET_gcServer=1 A.cs").is_ok());
    }

    #[test]
    fn command_file_must_match_heading() {
        let message = message(planned(
            "Hello.cs",
            Some("dotnet run Other.cs"),
            &[],
            "// x\n",
        ));
        assert!(message.contains("heading's is `Hello.cs`"), "{message}");
    }

    #[test]
    fn test_mode_needs_a_tests_file_and_the_xunit_pin() {
        let code = "#:package xunit.v3\n\npublic class Math2 { }\n";
        let missing = message(planned("MathTests.cs", None, &[], code));
        assert!(missing.contains("`xunit` pin"), "{missing}");
        let ok = planned("MathTests.cs", None, &["xunit"], code).unwrap();
        assert_eq!(ok.command.mode, Mode::Test);
        assert!(ok.no_warnings);
        // A Tests file in build mode is not a test run.
        let build = message(planned(
            "MathTests.cs",
            Some("dotnet build MathTests.cs"),
            &["xunit"],
            code,
        ));
        assert!(build.contains("xUnit test file"), "{build}");
        // A test type named like the file clashes with the generated one.
        let clash = message(planned(
            "MathTests.cs",
            None,
            &["xunit"],
            "#:package xunit.v3\n\npublic class MathTests { }\n",
        ));
        assert!(clash.contains("CS0101"), "{clash}");
    }

    #[test]
    fn file_name_must_be_a_valid_assembly_name() {
        for name in [
            "1Hello.cs",
            "Hello-World.cs",
            "hello.txt",
            "Hello.CS",
            "a b.cs",
            "Olá.cs",
        ] {
            assert!(
                matches!(check_file(name), Err(RunError::BadCSharpFile { .. })),
                "{name}"
            );
        }
        assert!(check_file("Hello_World2.cs").is_ok());
    }

    #[test]
    fn deps_must_be_pin_names() {
        let error = planned("Hello.cs", None, &["Npgsql"], "// x\n").unwrap_err();
        assert!(matches!(error, RunError::UnknownCSharpPin { ref name, .. } if name == "Npgsql"));
    }

    #[test]
    fn package_directive_must_not_carry_a_version() {
        let message = message(planned(
            "Db.cs",
            None,
            &["npgsql"],
            "#:package Npgsql@11.0.0\n",
        ));
        assert!(message.contains("write the id only"), "{message}");
        assert!(planned("Db.cs", None, &["npgsql"], "#:package Npgsql\n").is_ok());
        // Ids compare in any case, as NuGet does.
        assert!(planned("Db.cs", None, &["xunit"], "#:package XUnit.V3\n").is_ok());
    }

    #[test]
    fn undeclared_package_directive_is_an_error() {
        let message = message(planned("Db.cs", None, &[], "#:package Npgsql\n"));
        assert!(
            message.contains("not allowed by the example's `deps`"),
            "{message}"
        );
        let other = message_for("#:package Newtonsoft.Json\n", &["npgsql"]);
        assert!(other.contains("not allowed"), "{other}");
    }

    fn message_for(code: &str, deps: &[&str]) -> String {
        message(planned("Db.cs", None, deps, code))
    }

    #[test]
    fn include_project_and_ref_directives_are_errors() {
        for line in [
            "#:include Other.cs",
            "#:project ../x/x.csproj",
            "#:ref Lib.dll",
            "#:sdk Microsoft.NET.Sdk.Worker",
        ] {
            let text = message_for(&format!("{line}\nConsole.WriteLine(1);\n"), &[]);
            assert!(text.contains(line), "{text}");
        }
        // Directives after the first statement are plain text to the plan.
        assert!(
            planned(
                "Db.cs",
                None,
                &[],
                "Console.WriteLine(1);\n#:include X.cs\n"
            )
            .is_ok()
        );
        assert!(planned("Web.cs", None, &[], "#:sdk Microsoft.NET.Sdk.Web\n").is_ok());
    }

    #[test]
    fn directives_after_comments_are_still_checked() {
        // What the SDK still reads `#:` lines after.
        let prefixes = [
            "/* c */\n",
            "/* one\n   two */\n",
            "/* one\n*/ /* two */\n\n// three\n",
            "/*\n#:sdk in a comment\n*/\n",
            "#nullable enable\n",
            "#region a\n#endregion\n",
            "#pragma warning disable\n",
            "// c\r",
            "\u{feff}",
        ];
        let lines = [
            "#:property DefineConstants=QA",
            "#:package Dapper",
            "#:include Other.cs",
            "#:project ../x/x.csproj",
            "#:sdk Microsoft.NET.Sdk.Worker",
        ];
        for prefix in prefixes {
            for line in lines {
                let code = format!("{prefix}{line}\nConsole.WriteLine(1);\n");
                let result = planned("Db.cs", None, &[], &code);
                assert!(
                    matches!(&result, Err(RunError::BadCSharpDirective { .. })),
                    "{code:?}: {result:?}"
                );
            }
        }
        // A `#:` line inside a comment is only text.
        assert!(planned("Db.cs", None, &[], "/*\n#:include X.cs\n*/\n").is_ok());
    }

    #[test]
    fn property_directive_must_be_on_the_list() {
        assert!(
            planned(
                "P.cs",
                None,
                &[],
                "#:property ServerGarbageCollection=true\n"
            )
            .is_ok()
        );
        assert!(planned("P.cs", None, &[], "#:property TieredPGO=false\n").is_ok());
        for line in [
            "#:property PublishAot=true",
            "#:property ServerGarbageCollection=maybe",
            "#:property AllowUnsafeBlocks",
        ] {
            let text = message_for(&format!("{line}\n"), &[]);
            assert!(text.contains("only ServerGarbageCollection"), "{text}");
        }
    }

    #[test]
    fn unhandled_exception_output_includes_stderr_and_exit_code() {
        let recorded = "before\nUnhandled exception. System.Exception: boom\n   at Program.<Main>$(String[] args) in Boom.cs:line 7";
        let stderr = "Unhandled exception. System.Exception: boom\n   at Program.<Main>$(String[] args) in Boom.cs:line 7\n";
        let read_ = read(Mode::Run, Some(134), "before\n", stderr, recorded);
        assert!(read_.ends_as_recorded);
        assert_eq!(read_.actual, normalize(recorded));
        // Exit code 0 does not end as recorded, and a plain recorded output
        // compares stdout only.
        assert!(!read(Mode::Run, Some(0), "before\n", stderr, recorded).ends_as_recorded);
        let plain = read(Mode::Run, Some(0), "hi\n", "warn\n", "hi");
        assert_eq!(
            (plain.actual.as_str(), plain.ends_as_recorded),
            ("hi", true)
        );
    }

    #[test]
    fn build_mode_needs_a_diagnostic_and_follows_errors_for_exit_code() {
        let error = "A.cs(1,13): error CS0103: The name 'X' does not exist in the current context";
        let warning = "A.cs(2,5): warning CS8602: Dereference of a possibly null reference.";
        assert!(read(Mode::Build, Some(1), error, "", error).ends_as_recorded);
        assert!(read(Mode::Build, Some(0), warning, "", warning).ends_as_recorded);
        // A recorded error that compiled, a recorded warning that failed to
        // build, and a recorded output with no diagnostic at all.
        assert!(!read(Mode::Build, Some(0), "", "", error).ends_as_recorded);
        assert!(!read(Mode::Build, Some(1), error, "", warning).ends_as_recorded);
        assert!(!read(Mode::Build, Some(0), "", "", "Build succeeded.").ends_as_recorded);
    }

    #[test]
    fn diagnostic_paths_and_project_suffix_are_normalized() {
        let dir = Path::new("/tmp/work/ex-0001");
        let places = Places {
            dir,
            file_name: "Oops.cs",
            dotnet_root: Path::new("/opt/dotnet"),
            packages: Path::new("/cache/packages"),
        };
        let text = "/tmp/work/ex-0001/Oops.cs(1,13): error CS0103: The name 'X' does not exist [/tmp/work/ex-0001/Oops.csproj]";
        assert_eq!(
            diagnostics(&normalize_paths(text, &places)),
            "Oops.cs(1,13): error CS0103: The name 'X' does not exist"
        );
        // A recorded output from another machine, in the same shape.
        assert_eq!(
            diagnostics(&generic_paths(
                "/home/ana/proj/Oops.cs(1,13): error CS0103: x",
                "Oops.cs"
            )),
            "Oops.cs(1,13): error CS0103: x"
        );
        assert_eq!(
            normalize_paths(
                "see /opt/dotnet/sdk/11.0.101/x and /cache/packages/npgsql",
                &places
            ),
            "see $DOTNET_ROOT/sdk/11.0.101/x and $NUGET_PACKAGES/npgsql"
        );
        assert_eq!(
            generic_paths(
                "at /usr/share/dotnet/shared/Microsoft.NETCore.App/11.0.1/x.dll",
                "A.cs"
            ),
            "at $DOTNET_ROOT/shared/Microsoft.NETCore.App/11.0.1/x.dll"
        );
    }

    #[test]
    fn build_chatter_is_dropped() {
        let output = "  Determining projects to restore...\n  Restored /x/A.cs.csproj (in 80 ms).\n/x/ex/A.cs(1,13): error CS0103: no\n/x/ex/A.cs(1,13): error CS0103: no\n/x/ex/A.cs(3,1): warning CS8602: maybe\n  A.cs -> /x/A.dll\n";
        assert_eq!(
            diagnostics(output),
            "/x/ex/A.cs(1,13): error CS0103: no\n/x/ex/A.cs(3,1): warning CS8602: maybe"
        );
        assert_eq!(diagnostics("  A.cs -> /x/A.dll\n"), "");
    }

    #[test]
    fn stack_trace_paths_are_normalized() {
        let places = Places {
            dir: Path::new("/tmp/w/ex-0002"),
            file_name: "Boom.cs",
            dotnet_root: Path::new("/opt/dotnet"),
            packages: Path::new("/c/p"),
        };
        let trace = "   at Program.<Main>$(String[] args) in /tmp/w/ex-0002/Boom.cs:line 7";
        assert_eq!(
            normalize_paths(trace, &places),
            "   at Program.<Main>$(String[] args) in Boom.cs:line 7"
        );
        // The compile-time path comes from the PDB: any folder goes.
        let other = "   at Program.<Main>$(String[] args) in /Users/x/y/Boom.cs:line 7";
        assert_eq!(
            normalize_paths(other, &places),
            "   at Program.<Main>$(String[] args) in Boom.cs:line 7"
        );
    }

    #[test]
    fn test_durations_are_normalized() {
        let report = "\u{1b}[32mxUnit.net v3 In-Process Runner v4.0.4+bc682a7565 (64-bit .NET 11.0.1)\u{1b}[0m\n  Finished:    ATests (ID = 'abc')\n   ATests  Total: 2, Errors: 0, Failed: 1, Skipped: 0, Not Run: 0, Time: 0,074s\n        at System.Reflection.MethodBaseInvoker.InvokeWithNoArgs(Object obj)\n    ATests.X [FAIL] [12 ms]";
        let other = report.replace("0,074s", "1.250s").replace("abc", "def");
        assert_eq!(normalize_test(report), normalize_test(&other));
        let text = normalize_test(report);
        assert!(
            text.contains("Time: 0.000s") && !text.contains("MethodBaseInvoker"),
            "{text}"
        );
        assert!(
            text.starts_with("xUnit.net v3 In-Process Runner v4.0.4 (64-bit .NET)"),
            "{text}"
        );
        assert!(shows_failed_tests(report));
        assert!(!shows_failed_tests("Failed: 0"));
    }

    #[test]
    fn sdk_messages_are_forced_to_english() {
        let command = clean(
            Command::new("dotnet"),
            Path::new("/cache"),
            Some(Path::new("/root")),
        );
        let envs: HashMap<String, Option<String>> = command
            .get_envs()
            .map(|(name, value)| {
                (
                    name.to_string_lossy().into_owned(),
                    value.map(|v| v.to_string_lossy().into_owned()),
                )
            })
            .collect();
        assert_eq!(envs["DOTNET_CLI_UI_LANGUAGE"].as_deref(), Some("en"));
        assert_eq!(envs["MSBUILDTERMINALLOGGER"].as_deref(), Some("off"));
        assert_eq!(envs["DOTNET_CLI_TELEMETRY_OPTOUT"].as_deref(), Some("1"));
        assert_eq!(envs["NUGET_PACKAGES"].as_deref(), Some("/cache/packages"));
        assert_eq!(envs["DOTNET_ROOT"].as_deref(), Some("/root"));
    }

    #[test]
    fn build_servers_are_turned_off() {
        let runner = CSharpRunner::new(PathBuf::from("dotnet"), PathBuf::from("/cache"));
        let build = runner.build_command(
            &CSharpCommand {
                mode: Mode::Run,
                file: "Ola.cs".to_string(),
                release: false,
                env: Vec::new(),
            },
            Path::new("/folder"),
            Path::new("/artifacts"),
        );
        // Without these, MSBuild nodes and the compiler server outlive the
        // build, holding the cache open.
        for (name, value) in [
            ("MSBUILDDISABLENODEREUSE", "1"),
            ("DOTNET_CLI_USE_MSBUILD_SERVER", "0"),
            ("UseSharedCompilation", "false"),
        ] {
            assert!(
                build
                    .get_envs()
                    .any(|(set, to)| set == name && to.is_some_and(|to| to == value)),
                "{name}={value}"
            );
        }
    }

    #[test]
    fn varies_entry_matches_csharp_track() {
        let list = VariesList::parse(
            Path::new("run-examples-varies.toml"),
            "[[examples]]\nmaster = \"csharp/csharp-tooling/01-checks\"\nfile = \"SumTests.cs\"\ntrack = \"csharp\"\nreason = \"timing\"\n",
        )
        .unwrap();
        let mut sum = example("SumTests.cs", None, &["xunit"], "");
        sum.kind = RunnerKind::Track(Track::CSharp);
        assert_eq!(list.reason(&sum), Some("timing"));
        let mut java = sum.clone();
        java.kind = RunnerKind::Track(Track::Java);
        assert_eq!(list.reason(&java), None);
    }

    #[test]
    fn database_pins_need_database_url() {
        let code = "#:package Npgsql\n";
        let without =
            plan(&example("Db.cs", None, &["npgsql"], code), &table(), false).unwrap_err();
        assert!(matches!(without, RunError::NoDatabase { .. }));
        let with = plan(&example("Db.cs", None, &["npgsql"], code), &table(), true).unwrap();
        assert!(with.database);
        assert_eq!(
            connection_string("postgres://u:p@db:5433/postgres?sslmode=disable", "ex_3").as_deref(),
            Some("Host=db;Port=5433;Username=u;Password=p;Database=ex_3")
        );
        assert_eq!(
            connection_string("postgres://localhost/x", "ex_1").as_deref(),
            Some("Host=localhost;Port=5432;Database=ex_1")
        );
    }

    #[cfg(unix)]
    fn script(path: &Path, body: &str) {
        use std::os::unix::fs::PermissionsExt;
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, format!("#!/bin/sh\n{body}\n")).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!(
            "lambdaria-csharp-unit-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A runner whose `dotnet` is a script, with one example prepared in
    /// `<root>/ex-0000` as `prepare` leaves it.
    #[cfg(unix)]
    fn scripted(name: &str, body: &str) -> (CSharpRunner, Example, PathBuf) {
        let root = scratch(name);
        let dotnet = root.join("bin/dotnet");
        script(&dotnet, body);
        let example = example("Hello.cs", None, &[], "Console.WriteLine(1);\n");
        let mut runner = CSharpRunner::new(dotnet, root.join("cache"));
        runner.root = root.clone();
        runner.dotnet_root = root.join("dotnetroot");
        let folder = root.join("ex-0000");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("Hello.cs"), &example.code).unwrap();
        runner.prepared.insert(
            0,
            Prepared {
                plan: plan(&example, &table(), true).unwrap(),
                folder,
                artifacts: root.join("artifacts"),
            },
        );
        (runner, example, root)
    }

    #[test]
    #[cfg(unix)]
    fn timeout_applies_to_run_not_prepare() {
        let (runner, mut example, root) = scripted("timeout", "sleep 5");
        example.expected = "1".to_string();
        let dir = root.join("out");
        fs::create_dir_all(&dir).unwrap();
        let verdict = runner
            .run(0, &example, &dir, Duration::from_millis(200))
            .unwrap();
        assert_eq!(verdict, Verdict::TimedOut);
        // The preparation limit is separate and much longer.
        assert!(PREPARE_LIMIT > Duration::from_secs(60));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn timeout_kills_the_grandchild_too() {
        // Like `dotnet run`, the script starts the program as its own child.
        // `$0.pid` is a file beside the script that keeps the child's id.
        let (runner, example, root) = scripted("orphan", "sleep 30 &\necho $! > \"$0.pid\"\nwait");
        let dir = root.join("out");
        fs::create_dir_all(&dir).unwrap();
        let verdict = runner
            .run(0, &example, &dir, Duration::from_secs(1))
            .unwrap();
        assert_eq!(verdict, Verdict::TimedOut);
        let pid = fs::read_to_string(root.join("bin/dotnet.pid")).unwrap();
        // A killed process stays listed, as a zombie, until its new parent
        // collects it (in a container that may be never): that is not alive.
        let pid_number = pid.trim().parse().expect("a process id");
        let alive = || match fs::read_to_string(format!("/proc/{pid_number}/stat")) {
            Ok(stat) => !stat.contains(") Z "),
            Err(_) if Path::new("/proc").is_dir() => false,
            // No `/proc` (macOS): ask the system.
            Err(_) => rustix::process::Pid::from_raw(pid_number)
                .is_some_and(|pid| rustix::process::test_kill_process(pid).is_ok()),
        };
        let started = Instant::now();
        while alive() && started.elapsed() < Duration::from_secs(5) {
            thread::sleep(Duration::from_millis(20));
        }
        assert!(!alive(), "process {} survived the timeout", pid.trim());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn run_compares_the_scripted_program_output() {
        let (runner, mut example, root) = scripted("compare", "echo 1");
        example.expected = "1".to_string();
        let dir = root.join("out");
        fs::create_dir_all(&dir).unwrap();
        assert_eq!(
            runner
                .run(0, &example, &dir, Duration::from_secs(5))
                .unwrap(),
            Verdict::Match
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn builds_and_runs_keep_the_user_data_in_the_runner_folder() {
        let (runner, _, root) = scripted("user-data", "echo 1");
        let prepared = &runner.prepared[&0];
        let (name, value, folder) = user_data(&root);
        assert!(value.starts_with(&root) && folder.starts_with(&value));
        let build = runner.build_command(&prepared.plan.command, &prepared.folder, &root);
        for command in [build, runner.process(prepared, &root)] {
            assert!(
                command
                    .get_envs()
                    .any(|(key, set)| key == name && set == Some(value.as_os_str())),
                "{command:?}"
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn missing_dotnet_or_wrong_sdk_is_an_error() {
        let root = scratch("toolchain");
        let missing = CSharpRunner::new(root.join("none"), root.join("cache"));
        assert!(matches!(
            missing.check_toolchain(),
            Err(RunError::Toolchain {
                track: Track::CSharp,
                ..
            })
        ));
        // An SDK that is not the pinned one.
        script(&root.join("bin/dotnet"), "echo 9.0.100");
        let wrong = CSharpRunner::new(root.join("bin/dotnet"), root.join("cache"));
        let message = wrong.check_toolchain().unwrap_err().to_string();
        assert!(
            message.contains("9.0.100") && message.contains("11.0.101"),
            "{message}"
        );
        // The pinned SDK without the runtimes.
        script(
            &root.join("ok/dotnet"),
            "case \"$1\" in --version) echo 11.0.101;; *) echo;; esac",
        );
        let bare = CSharpRunner::new(root.join("ok/dotnet"), root.join("cache"));
        let message = bare.check_toolchain().unwrap_err().to_string();
        assert!(message.contains("Microsoft.NETCore.App"), "{message}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_cache_lock_has_one_holder_at_a_time() {
        let cache = env::temp_dir().join(format!("lambdaria-cs-lock-{}", std::process::id()));
        let held = lock_cache(&cache).expect("the lock is taken");
        let other = File::open(cache.join(LOCK_FILE)).expect("the lock file exists");
        assert!(other.try_lock().is_err(), "a second holder must wait");
        drop(held);
        // Another test may be starting a process right now: until it calls
        // `exec`, the child holds a copy of `held`, and so the lock.
        let deadline = Instant::now() + Duration::from_secs(10);
        while other.try_lock().is_err() {
            assert!(
                Instant::now() < deadline,
                "dropping the file releases the lock"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::remove_dir_all(&cache).expect("the folder is removed");
    }
}
