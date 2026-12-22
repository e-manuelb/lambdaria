//! The Kotlin runner (ADR 034, "Kotlin"): every Kotlin example of a run is
//! compiled with the pinned compiler and the pinned libraries of
//! `crates/content/data/kotlin-examples/`, then run with the JDK of the Java
//! runner.
//!
//! - **The compiler** is `kotlin-compiler-embeddable` at the exact release
//!   of `kotlin-version.toml`, fetched from Maven Central like the libraries
//!   and run as `K2JVMCompiler`, which prints what `kotlinc` prints.
//! - **The libraries** are the pin table, `pins.toml`. An example's
//!   `files.deps` names pins only; Maven resolves each example's pins
//!   transitively, and every resolved jar must be in the committed
//!   `lock.txt` with the same SHA-256. An example's classpath is the stdlib
//!   plus its own pins, so an undeclared import does not compile.
//! - **The compile** happens once, in `prepare`: one JVM runs
//!   `CompileDriver.java`, which calls the compiler once per example and
//!   keeps each example's diagnostics apart. Results go into a compile cache
//!   (`cache_dir`), so an unchanged example is not compiled again. The whole
//!   compile shares `COMPILE_LIMIT`; only the program's run counts against
//!   the example's timeout.
//! - **The command** (`files.command`) decides the mode: run, compile-only,
//!   test (the JUnit console launcher) or bytecode (`javap`); see
//!   `KotlinCommand::parse` for the five shapes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use lambdaria_shared::content::Track;

use super::Exit;
use super::RunnerKind;
use super::child;
use regex::Regex;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::RunError;

use super::java::{DEPENDENCY_PLUGIN, Dep};
use super::{
    Example, Outcome, Reading, Runner, Verdict, database_name, judge, normalize, psql,
    run_with_timeout,
};

/// The pinned compiler and JDK.
const VERSION_FILE: &str = include_str!("../../data/kotlin-examples/kotlin-version.toml");

/// The pin table: one short name per library.
const PIN_FILE: &str = include_str!("../../data/kotlin-examples/pins.toml");

/// The committed lock: every jar the pin table resolves to, with its SHA-256.
pub const LOCK: &str = include_str!("../../data/kotlin-examples/lock.txt");

/// The batch compile driver, written into the work folder of each run.
const DRIVER: &str = include_str!("../../data/kotlin-examples/CompileDriver.java");

/// How long the compile of the whole set may take.
pub const COMPILE_LIMIT: Duration = Duration::from_secs(15 * 60);

/// The environment variable that names the compile cache; see `cache_dir`.
pub const CACHE_VAR: &str = "LAMBDARIA_KOTLIN_EXAMPLES_CACHE";

/// Changes whenever what the cache stores changes, so old entries are
/// never read with new rules.
const CACHE_FORMAT: &str = "lambdaria-kotlin-cache-1";

/// The pin whose examples get a fresh database.
pub const POSTGRES_PIN: &str = "postgresql";

/// The pin that brings the JUnit Platform console launcher.
pub const JUNIT_CONSOLE_PIN: &str = "junit-console";

/// The console launcher's artifact; the command shows it as
/// `libs/junit-platform-console-standalone.jar`.
const JUNIT_CONSOLE_ARTIFACT: &str = "junit-platform-console-standalone";

/// What the runner adds to the console launcher's `execute`: no banner, no
/// colors, and the tree of results the lesson records.
pub const TEST_FLAGS: [&str; 3] = [
    "--disable-banner",
    "--disable-ansi-colors",
    "--details=tree",
];

/// What the runner adds to `java`: the coroutines debug mode off (it would
/// add `@coroutine#1` to thread names) and UTF-8 output whatever the
/// machine's locale.
const JVM_PROPERTIES: [&str; 3] = [
    "-Dkotlinx.coroutines.debug=off",
    "-Dstdout.encoding=UTF-8",
    "-Dstderr.encoding=UTF-8",
];

/// What the runner adds to the driver's `java`: JDK 25 prints a notice when
/// the compiler uses `sun.misc.Unsafe` or a native method; these flags allow
/// both without changing what it compiles.
const DRIVER_JVM_FLAGS: [&str; 2] = [
    "--enable-native-access=ALL-UNNAMED",
    "--sun-misc-unsafe-memory-access=allow",
];

/// The JDK release the outputs are recorded with.
const JDK_RELEASE: u32 = 25;

/// The compile cache: `$LAMBDARIA_KOTLIN_EXAMPLES_CACHE` when set (the
/// `content` workflow sets it to the folder it caches), otherwise
/// `kotlin-examples` in the user's cache folder (`super::cache`). It is kept after a run, so the next
/// run compiles only what changed. Two runs at once must not share it.
pub fn cache_dir() -> PathBuf {
    super::cache::cache_dir(CACHE_VAR, "kotlin-examples")
}

/// The compiler pin of `kotlin-version.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct CompilerPin {
    pub version: String,
    pub coordinate: String,
    pub sha256: String,
}

/// The JDK of `kotlin-version.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct JdkPin {
    pub distribution: String,
    pub version: String,
}

/// `kotlin-version.toml`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct VersionFile {
    pub compiler: CompilerPin,
    pub jdk: JdkPin,
}

/// The bundled `kotlin-version.toml`.
pub fn version_file() -> Result<VersionFile, RunError> {
    let file: VersionFile =
        toml::from_str(VERSION_FILE).map_err(|err| RunError::KotlinPinFile(err.to_string()))?;
    let dep = Dep::parse(&file.compiler.coordinate)
        .map_err(|err| RunError::KotlinPinFile(err.to_string()))?;
    if dep.version != file.compiler.version {
        return Err(RunError::KotlinPinFile(format!(
            "the compiler coordinate `{}` is not version {}",
            file.compiler.coordinate, file.compiler.version
        )));
    }
    Ok(file)
}

/// The stdlib every example gets, at the compiler's version.
pub fn stdlib(compiler: &CompilerPin) -> String {
    format!("org.jetbrains.kotlin:kotlin-stdlib:{}", compiler.version)
}

/// One jar of a pin.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PinJar {
    /// Maven coordinates `group:artifact:version`.
    pub coordinate: String,
    /// A compiler plugin: given to the compiler as `-Xplugin`, not put on
    /// the classpath.
    #[serde(default)]
    pub plugin: bool,
}

#[derive(Deserialize)]
struct PinFile {
    pins: BTreeMap<String, Vec<PinJar>>,
}

/// The pin table: each pin name with its jars.
pub type PinTable = BTreeMap<String, Vec<PinJar>>;

/// The bundled pin table.
pub fn pin_table() -> Result<PinTable, RunError> {
    parse_pin_table(PIN_FILE)
}

/// Reads a pin table; every coordinate must be `group:artifact:version`.
pub fn parse_pin_table(text: &str) -> Result<PinTable, RunError> {
    let file: PinFile =
        toml::from_str(text).map_err(|err| RunError::KotlinPinFile(err.to_string()))?;
    for (name, jars) in &file.pins {
        if jars.is_empty() {
            return Err(RunError::KotlinPinFile(format!("pin `{name}` has no jar")));
        }
        for jar in jars {
            Dep::parse(&jar.coordinate)
                .map_err(|err| RunError::KotlinPinFile(format!("pin `{name}`: {err}")))?;
        }
    }
    Ok(file.pins)
}

/// Checks that every name of `deps` is a pin.
pub fn check_deps(deps: &[String], table: &PinTable, example: &str) -> Result<(), RunError> {
    match deps.iter().find(|dep| !table.contains_key(*dep)) {
        Some(name) => Err(RunError::UnknownPin {
            name: name.clone(),
            example: example.to_string(),
        }),
        None => Ok(()),
    }
}

/// The pins of `deps`, sorted and each once: examples with the same pins
/// share one resolved classpath.
pub fn combo(deps: &[String]) -> Vec<String> {
    let set: BTreeSet<&String> = deps.iter().collect();
    set.into_iter().cloned().collect()
}

/// What Maven resolves for a classpath of `combo`: the stdlib and the
/// library jars of those pins, and nothing of any other pin.
pub fn library_coordinates(combo: &[String], table: &PinTable, stdlib: &str) -> Vec<String> {
    let mut coordinates = vec![stdlib.to_string()];
    for name in combo {
        for jar in table.get(name).into_iter().flatten() {
            if !jar.plugin {
                coordinates.push(jar.coordinate.clone());
            }
        }
    }
    coordinates
}

/// The compiler plugins of `combo`.
pub fn plugin_coordinates(combo: &[String], table: &PinTable) -> Vec<String> {
    combo
        .iter()
        .flat_map(|name| table.get(name).into_iter().flatten())
        .filter(|jar| jar.plugin)
        .map(|jar| jar.coordinate.clone())
        .collect()
}

/// The name of a Kotlin example's file without `.kt` (`preco.kt` →
/// `preco`): ASCII letters, digits and `_`, not starting with a digit, so
/// it names the same class on every machine.
pub fn stem(file_name: &str) -> Result<&str, RunError> {
    file_name
        .strip_suffix(".kt")
        .filter(|stem| {
            stem.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                && stem.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
        .ok_or_else(|| RunError::BadKotlinFileName(file_name.to_string()))
}

/// The class the compiler generates for a file's top-level functions:
/// `preco` → `PrecoKt`.
pub fn facade_class(stem: &str) -> String {
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => format!("{}{}Kt", first.to_ascii_uppercase(), chars.as_str()),
        None => "Kt".to_string(),
    }
}

/// The command of an example without `files.command`: the run shape.
pub fn default_command(file_name: &str, stem: &str) -> String {
    format!("kotlinc {file_name} -include-runtime -d {stem}.jar && java -jar {stem}.jar")
}

/// What a Kotlin example's command does, and so what is compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `java`: stdout, plus stderr when an uncaught exception is recorded.
    Run,
    /// `kotlinc` alone: the compiler's diagnostics; the compile must fail.
    CompileOnly,
    /// The JUnit console launcher: its stdout.
    Test,
    /// `javap`: its stdout.
    Bytecode,
}

/// Compiler flags that set paths, the stdlib or plugins: the runner sets
/// those itself, so a command may not.
const PATH_FLAGS: [&str; 12] = [
    "-cp",
    "-classpath",
    "-d",
    "-include-runtime",
    "-kotlin-home",
    "-no-stdlib",
    "-no-reflect",
    "-jdk-home",
    "-Xplugin",
    "-P",
    "-script",
    "-expression",
];

/// A Kotlin example's command, read by `parse`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KotlinCommand {
    pub mode: Mode,
    /// The `.kt` file `kotlinc` compiles.
    pub file: String,
    /// The class that runs (for `java -jar`, the file's facade class), the
    /// test class, or the class `javap` reads; `None` for compile-only.
    pub class: Option<String>,
    /// The `<name>.jar` of the `java -jar` shape.
    pub jar: Option<String>,
    /// Whether `kotlinc` gets `-cp "libs/*"`, the example's pins.
    pub libs: bool,
    /// The other compiler flags, as written (`-jvm-target 17`,
    /// `-Werror`), passed to the compiler as they are.
    pub flags: Vec<String>,
}

impl KotlinCommand {
    /// Reads `command`, which must have one of these shapes (`<file>` the
    /// heading's file, `<Class>` its facade class or a class it declares):
    ///
    /// - `kotlinc <file> -include-runtime -d <name>.jar && java -jar <name>.jar`
    /// - `kotlinc -cp "libs/*" <file> -d out && java -cp "out:libs/*" <Class>`
    ///   (`java -cp out <Class>` without `libs`)
    /// - `kotlinc <file>`, optionally with `-cp "libs/*"`: compile-only
    /// - `kotlinc -cp "libs/*" <file> -d out && java -jar
    ///   libs/junit-platform-console-standalone.jar execute -cp "out:libs/*"
    ///   --select-class <Class>`: test
    /// - `kotlinc <file> -d out && javap -c -p -cp out <Class>`, optionally
    ///   with `-cp "libs/*"` on `kotlinc`: bytecode
    ///
    /// `kotlinc` may also get flags that change meaning (`-jvm-target 17`,
    /// `-Werror`), which the compile then gets too. Anything else is an
    /// error: the run would not be the one the player sees.
    pub fn parse(command: &str) -> Result<KotlinCommand, RunError> {
        let bad = |reason: &str| RunError::BadKotlinCommand {
            command: command.to_string(),
            reason: reason.to_string(),
        };
        let (compile, after) = match command.split_once(" && ") {
            Some((compile, after)) => (compile, Some(after)),
            None => (command, None),
        };
        let mut words = compile.split_whitespace().peekable();
        if words.next() != Some("kotlinc") {
            return Err(bad("it does not start with `kotlinc`"));
        }
        let (mut file, mut out, mut libs, mut runtime) = (None, None, false, false);
        let mut flags = Vec::new();
        // Book ch. 19 (patterns): each arm's guard (`if !libs`) accepts a
        // word only once; a word given twice falls through to a later arm.
        while let Some(word) = words.next() {
            match word {
                "-cp" | "-classpath" if !libs => match words.next() {
                    Some("\"libs/*\"") => libs = true,
                    _ => return Err(bad("the only classpath `kotlinc` may get is `\"libs/*\"`")),
                },
                "-d" if out.is_none() => {
                    out = Some(words.next().ok_or_else(|| bad("`-d` needs a value"))?);
                }
                "-include-runtime" if !runtime => runtime = true,
                _ if word.ends_with(".kt") && !word.starts_with('-') && file.is_none() => {
                    file = Some(word.to_string());
                }
                _ if PATH_FLAGS
                    .iter()
                    .any(|flag| word == *flag || word.starts_with(&format!("{flag}="))) =>
                {
                    return Err(bad(&format!(
                        "`{word}` is not accepted here: the runner sets the paths, the stdlib and the plugins"
                    )));
                }
                _ if word.starts_with('-') => {
                    flags.push(word.to_string());
                    // `-flag value`: the value is the next word, unless it
                    // is another flag or the file.
                    if !word.contains('=')
                        && let Some(value) =
                            words.next_if(|next| !next.starts_with('-') && !next.ends_with(".kt"))
                    {
                        flags.push(value.to_string());
                    }
                }
                _ => return Err(bad(&format!("`{word}` is not accepted here"))),
            }
        }
        let file = file.ok_or_else(|| bad("it names no `.kt` file"))?;
        let after: Option<Vec<&str>> = after.map(|after| after.split_whitespace().collect());
        let classpath = if libs { "\"out:libs/*\"" } else { "out" };
        // Book ch. 6 (`match`) and ch. 19 (slice patterns): one arm per
        // shape. The tuple holds `-d`, `-include-runtime` and the words after
        // `&&`; a pattern such as `["java", "-jar", run]` matches exactly
        // three words and binds the last one, and the guard checks what the
        // pattern cannot (the jar names agree, the classpath fits `libs`).
        let (mode, class, jar) = match (out, runtime, after.as_deref()) {
            (None, false, None) => (Mode::CompileOnly, None, None),
            (Some(jar), true, Some(["java", "-jar", run])) if !libs && *run == jar => {
                let class = facade_class(file.strip_suffix(".kt").unwrap_or(&file));
                (Mode::Run, Some(class), Some(jar.to_string()))
            }
            (Some("out"), false, Some(["java", "-cp", cp, class])) if *cp == classpath => {
                (Mode::Run, Some(class.to_string()), None)
            }
            (
                Some("out"),
                false,
                Some(
                    [
                        "java",
                        "-jar",
                        "libs/junit-platform-console-standalone.jar",
                        "execute",
                        "-cp",
                        "\"out:libs/*\"",
                        "--select-class",
                        class,
                    ],
                ),
            ) if libs => (Mode::Test, Some(class.to_string()), None),
            (Some("out"), false, Some(["javap", "-c", "-p", "-cp", "out", class])) => {
                (Mode::Bytecode, Some(class.to_string()), None)
            }
            _ => return Err(bad("it is not one of the five Kotlin command shapes")),
        };
        Ok(KotlinCommand {
            mode,
            file,
            class,
            jar,
            libs,
            flags,
        })
    }

    /// Checks that the command's file is the heading's `file_name`, its
    /// `<name>.jar` is the file's stem, and its class is the file's facade
    /// class or the stem (a class the file declares under its own name).
    pub fn check_heading(&self, command: &str, file_name: &str) -> Result<(), RunError> {
        let bad = |reason: String| RunError::BadKotlinCommand {
            command: command.to_string(),
            reason,
        };
        let stem = stem(file_name)?;
        if self.file != file_name {
            return Err(bad(format!(
                "`{}` is not the heading's file `{file_name}`",
                self.file
            )));
        }
        if let Some(jar) = &self.jar
            && *jar != format!("{stem}.jar")
        {
            return Err(bad(format!("`{jar}` is not `{stem}.jar`")));
        }
        let facade = facade_class(stem);
        if let Some(class) = &self.class
            && *class != facade
            && class != stem
        {
            return Err(bad(format!(
                "class `{class}` is not the file's class `{facade}` or `{stem}`"
            )));
        }
        Ok(())
    }
}

/// What the runner needs to know about one example before compiling it.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub command: KotlinCommand,
    /// The command as checked (`files.command`, or the default).
    pub shown: String,
    /// The example's pins, sorted, each once.
    pub combo: Vec<String>,
    /// Whether it gets a fresh database (the `postgresql` pin).
    pub postgres: bool,
}

/// Checks one example (file name, command, pins, database) and says how to
/// compile and run it. `has_database` is whether `DATABASE_URL` is set.
pub fn plan(example: &Example, table: &PinTable, has_database: bool) -> Result<Plan, RunError> {
    let place = format!("{}:{}", example.path.display(), example.line);
    let stem = stem(&example.file_name)?;
    let shown = example
        .command
        .clone()
        .unwrap_or_else(|| default_command(&example.file_name, stem));
    let command = KotlinCommand::parse(&shown)?;
    command.check_heading(&shown, &example.file_name)?;
    check_deps(&example.deps, table, &place)?;
    let combo = combo(&example.deps);
    if command.mode == Mode::Test && !combo.iter().any(|pin| pin == JUNIT_CONSOLE_PIN) {
        return Err(RunError::BadKotlinCommand {
            command: shown,
            reason: format!("the test shape needs the `{JUNIT_CONSOLE_PIN}` pin in `deps`"),
        });
    }
    let postgres = combo.iter().any(|pin| pin == POSTGRES_PIN);
    if postgres && !has_database {
        return Err(RunError::NoDatabase {
            example: place,
            uses: format!("the `{POSTGRES_PIN}` pin"),
        });
    }
    Ok(Plan {
        command,
        shown,
        combo,
        postgres,
    })
}

/// `admin` (a `postgres://` URL) as the JDBC URL of database `name` on the
/// same server: `jdbc:postgresql://host:port/name?user=...&password=...`,
/// plus the URL's own query (such as `sslmode`).
pub fn jdbc_url(admin: &str, name: &str) -> Option<String> {
    let (scheme, rest) = admin.split_once("://")?;
    if scheme != "postgres" && scheme != "postgresql" {
        return None;
    }
    let (rest, query) = match rest.split_once('?') {
        Some((rest, query)) => (rest, Some(query)),
        None => (rest, None),
    };
    let authority = rest.split('/').next().filter(|part| !part.is_empty())?;
    let (credentials, host) = match authority.rsplit_once('@') {
        Some((credentials, host)) => (Some(credentials), host),
        None => (None, authority),
    };
    let mut params = Vec::new();
    if let Some(credentials) = credentials {
        let (user, password) = match credentials.split_once(':') {
            Some((user, password)) => (user, Some(password)),
            None => (credentials, None),
        };
        params.push(format!("user={user}"));
        if let Some(password) = password {
            params.push(format!("password={password}"));
        }
    }
    if let Some(query) = query {
        params.push(query.to_string());
    }
    let mut url = format!("jdbc:postgresql://{host}/{name}");
    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }
    Some(url)
}

/// The names one example's messages are rewritten with.
#[derive(Debug, Clone)]
pub struct Names<'a> {
    /// The example's compile folder, `ex-0007`.
    pub job: &'a str,
    /// The heading file name, `preco.kt`.
    pub file_name: &'a str,
    /// The runner's absolute work folder.
    pub root: &'a Path,
}

/// The source of an example, relative to the work folder: what the compiler
/// prints in a diagnostic.
pub fn source_path(job: &str, file_name: &str) -> String {
    format!("{job}/src/{file_name}")
}

/// Rewrites what is particular to this run: the source's path (absolute or
/// from the work folder) becomes the heading file name, so a diagnostic
/// reads `preco.kt:4:9: error: ...` as `kotlinc preco.kt` prints it; any
/// other path into the work folder becomes relative to it.
pub fn normalize_paths(text: &str, names: &Names) -> String {
    let source = source_path(names.job, names.file_name);
    let mut roots = vec![names.root.display().to_string()];
    // macOS reaches the temporary folder through a symbolic link
    // (`/var` → `/private/var`); either form may be printed.
    if let Ok(real) = names.root.canonicalize() {
        roots.push(real.display().to_string());
    }
    let mut text = text.to_string();
    for root in &roots {
        text = text.replace(&format!("{root}/{source}"), names.file_name);
        text = text.replace(&format!("{root}/"), "");
    }
    text.replace(&source, names.file_name)
}

/// `text` without the lines that are not the program's or the code's: the
/// compiler's banner and `info:` lines, its notices about `JAVA_HOME` or a
/// daemon, and the JVM's own `WARNING:` and `Picked up ...` notices. A
/// `warning:` about the example's code (`preco.kt:3:9: warning: ...`)
/// stays.
pub fn drop_notices(text: &str) -> String {
    text.lines()
        .filter(|line| {
            let notice = line.starts_with("info: ")
                || line.starts_with("logging: ")
                || line.starts_with("WARNING: ")
                || line.starts_with("Picked up ")
                || line.starts_with("NOTE: Picked up ")
                || (line.starts_with("warning: ")
                    && (line.contains("JAVA_HOME") || line.contains("daemon")));
            !notice
        })
        .map(|line| format!("{line}\n"))
        .collect()
}

/// Whether the recorded output shows an uncaught exception, in which case
/// stderr is part of the output and the exit code must be 1.
pub fn shows_exception(recorded: &str) -> bool {
    recorded.contains("Exception in thread \"main\"")
}

/// Whether the recorded output of a test example shows failed tests, in
/// which case the console launcher's exit code must be 1.
pub fn shows_failed_tests(recorded: &str) -> bool {
    // The pattern is fixed, so `new` cannot fail on it.
    let failed = Regex::new(r"\[\s*[1-9]\d* tests failed\s*\]").expect("a valid pattern");
    failed.is_match(recorded)
}

/// The test run's duration (`Test run finished after 123 ms`) → `0 ms`.
pub fn normalize_test_duration(text: &str) -> String {
    let duration = Regex::new(r"Test run finished after \d+ ms").expect("a valid pattern");
    duration
        .replace_all(text, "Test run finished after 0 ms")
        .into_owned()
}

/// The identity hash code after a coroutine's state
/// (`StandaloneCoroutine{Cancelling}@6d06d69c`) → `@0`: the one value a
/// coroutine failure prints that changes on every run.
pub fn normalize_coroutine_hash(text: &str) -> String {
    let hash = Regex::new(r"\{(New|Active|Completing|Completed|Cancelling|Cancelled)\}@[0-9a-f]+")
        .expect("a valid pattern");
    hash.replace_all(text, "{$1}@0").into_owned()
}

/// The recorded output as it is compared: the same run-to-run values
/// normalized as in the actual output (`read`), so a lesson may show the
/// duration or hash code of the run it was recorded from.
pub fn recorded_for(mode: Mode, recorded: &str) -> String {
    match mode {
        Mode::Test => normalize_test_duration(recorded),
        Mode::Run => normalize_coroutine_hash(recorded),
        Mode::CompileOnly | Mode::Bytecode => recorded.to_string(),
    }
}

/// `normalize`, plus the blank lines at the start dropped.
fn compared(text: &str) -> String {
    normalize(text).trim_start_matches('\n').to_string()
}

/// What the Kotlin rules read from a finished run, by mode (ADR 034).
/// `stdout` and `stderr` are already normalized (`normalize_paths`,
/// `drop_notices`); for compile-only, `stderr` is the compiler's
/// diagnostics.
pub fn read(mode: Mode, code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    match mode {
        Mode::Run if shows_exception(recorded) => {
            let ends = code == Some(1) && shows_exception(stderr);
            Reading {
                actual: compared(&normalize_coroutine_hash(&format!("{stdout}{stderr}"))),
                ends_as_recorded: ends,
                expected_exit: Exit::Code(1),
                clean: ends,
            }
        }
        Mode::Run => Reading {
            actual: compared(stdout),
            ends_as_recorded: true,
            expected_exit: Exit::Any,
            clean: code == Some(0),
        },
        Mode::CompileOnly => {
            let failed = code.is_some_and(|code| code != 0);
            Reading {
                actual: compared(stderr),
                ends_as_recorded: failed,
                expected_exit: Exit::Failure,
                clean: failed,
            }
        }
        Mode::Test => {
            let expected = if shows_failed_tests(recorded) { 1 } else { 0 };
            Reading {
                actual: compared(&normalize_test_duration(stdout)),
                ends_as_recorded: code == Some(expected),
                expected_exit: Exit::Code(expected),
                clean: code == Some(expected),
            }
        }
        Mode::Bytecode => Reading {
            actual: compared(stdout),
            ends_as_recorded: code == Some(0),
            expected_exit: Exit::Code(0),
            clean: code == Some(0),
        },
    }
}

/// One line of the lock: a jar and its SHA-256.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LockedJar {
    /// `group:artifact:version`, or `group:artifact:version:classifier`.
    pub coordinate: String,
    pub sha256: String,
}

/// Reads a lock: one `coordinate sha256` per line; blank lines and `#`
/// comments are skipped.
pub fn parse_lock(text: &str) -> Result<BTreeSet<LockedJar>, RunError> {
    let mut jars = BTreeSet::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((coordinate, sha256)) = line.split_once(' ') else {
            return Err(RunError::KotlinPinFile(format!(
                "lock.txt: `{line}` is not `group:artifact:version sha256`"
            )));
        };
        jars.insert(LockedJar {
            coordinate: coordinate.to_string(),
            sha256: sha256.trim().to_string(),
        });
    }
    Ok(jars)
}

/// The text of `lock.txt` for `jars`: a header, then one line per jar,
/// sorted.
pub fn format_lock(jars: &BTreeSet<LockedJar>) -> String {
    let mut text = String::from(
        "# The lock of the Kotlin examples' pin table (ADR 034, \"Kotlin\"): every jar\n\
         # that kotlin-version.toml and pins.toml resolve to, with its SHA-256.\n\
         # Generated, never edited by hand: after changing the pins, run\n\
         # LAMBDARIA_KOTLIN_WRITE_LOCK=1 cargo test -p lambdaria-content --test it -- --ignored run::kotlin_lock\n",
    );
    for jar in jars {
        text.push_str(&format!("{} {}\n", jar.coordinate, jar.sha256));
    }
    text
}

/// The resolved jars that are not in the lock, each with its checksum: a
/// jar the lock does not have, or the same jar with another checksum.
// Book ch. 8 (collections): both sides are `BTreeSet`s, so `difference`
// walks them in order and yields what only the first one has, and the list
// it gives is sorted and the same on every machine.
pub fn lock_mismatches(resolved: &BTreeSet<LockedJar>, lock: &BTreeSet<LockedJar>) -> Vec<String> {
    resolved
        .difference(lock)
        .map(|jar| format!("{} (sha256 {})", jar.coordinate, jar.sha256))
        .collect()
}

/// One jar Maven resolved.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResolvedJar {
    /// `group:artifact:version`, or `group:artifact:version:classifier`.
    pub coordinate: String,
    pub group: String,
    pub artifact: String,
    pub path: PathBuf,
}

/// Reads the file `mvn dependency:list` writes with absolute file names:
/// lines `group:artifact:type[:classifier]:version:scope:/path`, optionally
/// followed by ` -- module ...`. Other lines are skipped.
pub fn parse_dependency_list(text: &str) -> Vec<ResolvedJar> {
    let mut jars = Vec::new();
    for line in text.lines().map(str::trim) {
        let line = line.split(" -- ").next().unwrap_or(line);
        let parts: Vec<&str> = line.splitn(7, ':').collect();
        // Book ch. 19 (slice patterns): a line with a classifier has one
        // part more; each arm binds the parts it needs by position.
        let (group, artifact, classifier, version, path) = match parts.as_slice() {
            [group, artifact, _kind, version, _scope, path] => {
                (*group, *artifact, None, *version, *path)
            }
            [group, artifact, _kind, classifier, version, _scope, path] => {
                (*group, *artifact, Some(*classifier), *version, *path)
            }
            _ => continue,
        };
        if !path.starts_with('/') && !path.contains('\\') {
            continue;
        }
        let coordinate = match classifier {
            Some(classifier) => format!("{group}:{artifact}:{version}:{classifier}"),
            None => format!("{group}:{artifact}:{version}"),
        };
        jars.push(ResolvedJar {
            coordinate,
            group: group.to_string(),
            artifact: artifact.to_string(),
            path: PathBuf::from(path),
        });
    }
    jars
}

/// One project of the generated Maven build: what it resolves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    pub coordinates: Vec<String>,
    /// Only the listed jars, without their dependencies (a compiler plugin,
    /// whose dependencies the compiler already has).
    pub only_listed: bool,
}

/// The `pom.xml` of one module: its coordinates as dependencies, and the
/// pinned `maven-dependency-plugin` set to list the resolved jars with
/// their absolute paths in `deps.txt`.
// Book ch. 8 (strings): `push_str` appends each dependency to one growing
// `String`; `format!` with `{{` and `}}` writes the literal braces of
// `${project.basedir}`.
pub fn module_pom(module: &Module) -> Result<String, RunError> {
    let exclusions = if module.only_listed {
        "
      <exclusions>
        <exclusion><groupId>*</groupId><artifactId>*</artifactId></exclusion>
      </exclusions>"
    } else {
        ""
    };
    let mut dependencies = String::new();
    for coordinate in &module.coordinates {
        let dep = Dep::parse(coordinate)?;
        dependencies.push_str(&format!(
            "    <dependency>
      <groupId>{}</groupId>
      <artifactId>{}</artifactId>
      <version>{}</version>{exclusions}
    </dependency>
",
            dep.group, dep.artifact, dep.version
        ));
    }
    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by `lambdaria-content run-examples`; do not edit. -->
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>lambdaria</groupId>
  <artifactId>{name}</artifactId>
  <version>0</version>
  <packaging>pom</packaging>
  <dependencies>
{dependencies}  </dependencies>
  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-dependency-plugin</artifactId>
        <version>{DEPENDENCY_PLUGIN}</version>
        <configuration>
          <outputFile>${{project.basedir}}/deps.txt</outputFile>
          <outputAbsoluteArtifactFilename>true</outputAbsoluteArtifactFilename>
          <includeScope>runtime</includeScope>
        </configuration>
      </plugin>
    </plugins>
  </build>
</project>
"#,
        name = module.name
    ))
}

/// The `pom.xml` that builds every module in one Maven run.
pub fn aggregator_pom(modules: &[Module]) -> String {
    let mut list = String::new();
    for module in modules {
        list.push_str(&format!("    <module>{}</module>\n", module.name));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by `lambdaria-content run-examples`; do not edit. -->
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>lambdaria</groupId>
  <artifactId>kotlin-examples</artifactId>
  <version>0</version>
  <packaging>pom</packaging>
  <modules>
{list}  </modules>
</project>
"#
    )
}

/// Resolves every module with one Maven run in `work` and returns each
/// module's jars, by module name.
pub fn resolve(
    modules: &[Module],
    work: &Path,
) -> Result<BTreeMap<String, Vec<ResolvedJar>>, RunError> {
    fs::create_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    let pom_path = work.join("pom.xml");
    fs::write(&pom_path, aggregator_pom(modules)).map_err(|err| RunError::io(&pom_path, &err))?;
    for module in modules {
        let dir = work.join(&module.name);
        fs::create_dir_all(&dir).map_err(|err| RunError::io(&dir, &err))?;
        let path = dir.join("pom.xml");
        fs::write(&path, module_pom(module)?).map_err(|err| RunError::io(&path, &err))?;
    }
    let output = child::command("mvn", child::JVM)
        .args(["-q", "-B", "-f"])
        .arg(&pom_path)
        .arg("dependency:list")
        .stdin(Stdio::null())
        .output()
        .map_err(|err| RunError::Spawn {
            program: "mvn".to_string(),
            message: err.to_string(),
        })?;
    if !output.status.success() {
        // Maven prints its errors to stdout; keep the end of both.
        let log = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let tail: Vec<&str> = log.lines().rev().take(20).collect();
        let tail: Vec<&str> = tail.into_iter().rev().collect();
        return Err(RunError::Maven(format!(
            "{} failed:\n{}",
            output.status,
            tail.join("\n")
        )));
    }
    let mut resolved = BTreeMap::new();
    for module in modules {
        let path = work.join(&module.name).join("deps.txt");
        let text = fs::read_to_string(&path).map_err(|err| RunError::io(&path, &err))?;
        resolved.insert(module.name.clone(), parse_dependency_list(&text));
    }
    Ok(resolved)
}

/// The modules whose jars make up the lock: the compiler, every compiler
/// plugin, each pin alone (with the stdlib) and all pins together.
pub fn lock_modules(compiler: &CompilerPin, table: &PinTable) -> Vec<Module> {
    let stdlib = stdlib(compiler);
    let all: Vec<String> = table.keys().cloned().collect();
    let mut modules = vec![
        Module {
            name: "compiler".to_string(),
            coordinates: vec![compiler.coordinate.clone()],
            only_listed: false,
        },
        Module {
            name: "plugins".to_string(),
            coordinates: plugin_coordinates(&all, table),
            only_listed: true,
        },
        Module {
            name: "all-pins".to_string(),
            coordinates: library_coordinates(&all, table, &stdlib),
            only_listed: false,
        },
    ];
    for name in &all {
        modules.push(Module {
            name: format!("pin-{name}"),
            coordinates: library_coordinates(std::slice::from_ref(name), table, &stdlib),
            only_listed: false,
        });
    }
    modules
}

/// The lowercase hex SHA-256 of `bytes`.
fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The lock entries of `jars`, each jar's file hashed.
pub fn lock_entries<'a>(
    jars: impl IntoIterator<Item = &'a ResolvedJar>,
) -> Result<BTreeSet<LockedJar>, RunError> {
    let mut entries = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for jar in jars {
        if !seen.insert(&jar.path) {
            continue;
        }
        let bytes = fs::read(&jar.path).map_err(|err| RunError::io(&jar.path, &err))?;
        entries.insert(LockedJar {
            coordinate: jar.coordinate.clone(),
            sha256: hex_sha256(&bytes),
        });
    }
    Ok(entries)
}

/// The digest of the pin table and the lock, part of every cache key.
pub fn pins_digest() -> String {
    hex_sha256(format!("{PIN_FILE}\0{LOCK}").as_bytes())
}

/// The compile cache key of one example: everything its compile depends on.
// Book ch. 8 (collections) and ch. 13 (closures): `add` is a closure that
// borrows the hasher mutably; each part goes in with its length first, so
// "ab" + "c" and "a" + "bc" give different keys.
pub fn cache_key(
    compiler_version: &str,
    pins_digest: &str,
    file_name: &str,
    code: &str,
    deps: &[String],
    command: &str,
) -> String {
    let mut hasher = Sha256::new();
    let mut add = |part: &str| {
        hasher.update((part.len() as u64).to_le_bytes());
        hasher.update(part.as_bytes());
    };
    add(CACHE_FORMAT);
    add(compiler_version);
    add(pins_digest);
    add(file_name);
    add(code);
    add(command);
    for dep in deps {
        add(dep);
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The compiler's arguments for one example: only paths, the stdlib and the
/// plugins of its pins, then the command's own flags and the source.
pub fn compiler_args(
    classpath: &[PathBuf],
    plugins: &[PathBuf],
    classes: &str,
    flags: &[String],
    source: &str,
) -> Vec<String> {
    let mut args = vec![
        "-no-stdlib".to_string(),
        "-no-reflect".to_string(),
        "-cp".to_string(),
        join_classpath(classpath),
        "-d".to_string(),
        classes.to_string(),
    ];
    for plugin in plugins {
        args.push(format!("-Xplugin={}", plugin.display()));
    }
    args.extend(flags.iter().cloned());
    args.push(source.to_string());
    args
}

/// `paths` as one classpath string, with the platform's separator.
// Book ch. 8 (strings): `join` builds one `String` from the borrowed
// pieces; `display` gives each path's text without taking ownership.
fn join_classpath(paths: &[PathBuf]) -> String {
    let separator = if cfg!(windows) { ";" } else { ":" };
    paths
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<String>>()
        .join(separator)
}

/// What compiling one example gave.
#[derive(Debug, Clone, PartialEq)]
pub struct Compiled {
    /// The compiler's exit code: 0 compiled, 1 compile error.
    pub exit: i32,
    /// The compiler's messages, normalized (`normalize_paths`,
    /// `drop_notices`).
    pub diagnostics: String,
    /// The classes, in the compile cache.
    pub classes: PathBuf,
}

/// The cached compile of `key`, if there is one.
fn read_cache(cache: &Path, key: &str) -> Option<Compiled> {
    let entry = cache.join(key);
    let exit = fs::read_to_string(entry.join("exit.txt")).ok()?;
    let diagnostics = fs::read_to_string(entry.join("diagnostics.txt")).ok()?;
    Some(Compiled {
        exit: exit.trim().parse().ok()?,
        diagnostics,
        classes: entry.join("classes"),
    })
}

/// Copies the folder `from` to `to`, recursively.
fn copy_dir(from: &Path, to: &Path) -> Result<(), RunError> {
    fs::create_dir_all(to).map_err(|err| RunError::io(to, &err))?;
    let entries = fs::read_dir(from).map_err(|err| RunError::io(from, &err))?;
    for entry in entries {
        let entry = entry.map_err(|err| RunError::io(from, &err))?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|err| RunError::io(from, &err))?;
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|err| RunError::io(&target, &err))?;
        }
    }
    Ok(())
}

/// The folder one example's classes run from: `own`, a copy in the run's
/// work folder, or `cached` itself. A program can ask where its class came
/// from, and the JVM answers URL-encoded, so the copy is used only when its
/// path reads the same encoded: the cache's path may have a space or an
/// accent (the user's home), and so may `TMPDIR`.
fn run_classes(cached: &Path, own: PathBuf) -> Result<PathBuf, RunError> {
    copy_dir(cached, &own)?;
    // The JVM follows symbolic links before it builds the URL.
    let real = own.canonicalize().map_err(|err| RunError::io(&own, &err))?;
    Ok(if url_safe(&real) {
        own
    } else {
        cached.to_path_buf()
    })
}

/// Whether `path` has no character the JVM escapes in a `file:` URL.
fn url_safe(path: &Path) -> bool {
    // Book ch. 8 (strings): a path need not be UTF-8, so `to_str` returns
    // an `Option`, and `bytes` walks the text one byte at a time.
    path.to_str().is_some_and(|text| {
        text.bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"\"#%;<=>?[\\]^`{|}".contains(&byte))
    })
}

/// Stores one example's compile in the cache under `key`: written into a
/// folder of this process first, then renamed, so a cut-off run never
/// leaves half an entry.
fn store_cache(
    cache: &Path,
    key: &str,
    classes: &Path,
    exit: i32,
    diagnostics: &str,
) -> Result<Compiled, RunError> {
    let entry = cache.join(key);
    let partial = cache.join(format!("{key}.partial-{}", std::process::id()));
    if partial.exists() {
        fs::remove_dir_all(&partial).map_err(|err| RunError::io(&partial, &err))?;
    }
    fs::create_dir_all(&partial).map_err(|err| RunError::io(&partial, &err))?;
    if classes.is_dir() {
        copy_dir(classes, &partial.join("classes"))?;
    } else {
        let empty = partial.join("classes");
        fs::create_dir_all(&empty).map_err(|err| RunError::io(&empty, &err))?;
    }
    for (name, text) in [
        ("diagnostics.txt", diagnostics.to_string()),
        ("exit.txt", format!("{exit}\n")),
    ] {
        let path = partial.join(name);
        fs::write(&path, text).map_err(|err| RunError::io(&path, &err))?;
    }
    if entry.exists() {
        fs::remove_dir_all(&entry).map_err(|err| RunError::io(&entry, &err))?;
    }
    fs::rename(&partial, &entry).map_err(|err| RunError::io(&entry, &err))?;
    Ok(Compiled {
        exit,
        diagnostics: diagnostics.to_string(),
        classes: entry.join("classes"),
    })
}

/// The release number `java -version` prints (`openjdk version "25.0.2"`
/// → 25).
pub fn java_release(version_output: &str) -> Option<u32> {
    let release = Regex::new(r#"version "(\d+)"#).expect("a valid pattern");
    release
        .captures(version_output)?
        .get(1)?
        .as_str()
        .parse()
        .ok()
}

/// One prepared example.
#[derive(Debug, Clone)]
struct Prepared {
    plan: Plan,
    /// The resolved jars of its pins (and the stdlib).
    jars: Vec<ResolvedJar>,
    compiled: Compiled,
}

/// The Kotlin runner: the `java` program, the compile cache, and after
/// `prepare` each example's compile.
pub struct KotlinRunner {
    java: PathBuf,
    cache: PathBuf,
    root: PathBuf,
    /// `DATABASE_URL`, for the examples with the `postgresql` pin.
    database: Option<String>,
    // Book ch. 8 (hash maps): each example's compile result, looked up by
    // its index in the run when `run` judges it.
    prepared: HashMap<usize, Prepared>,
}

impl KotlinRunner {
    /// A runner with `java` (whose folder also has `javap`) and the compile
    /// cache `cache`.
    pub fn new(java: PathBuf, cache: PathBuf) -> KotlinRunner {
        KotlinRunner {
            java,
            cache,
            root: PathBuf::new(),
            database: None,
            prepared: HashMap::new(),
        }
    }

    /// `javap`, next to `java`.
    fn javap(&self) -> PathBuf {
        self.java.with_file_name("javap")
    }

    /// Compiles `jobs` (each an example's folder under the work folder,
    /// with its `args.txt`) in one JVM with the batch driver, within
    /// `COMPILE_LIMIT`.
    fn compile_batch(&self, compiler_jars: &[PathBuf], jobs: &[String]) -> Result<(), RunError> {
        let driver = self.root.join("CompileDriver.java");
        fs::write(&driver, DRIVER).map_err(|err| RunError::io(&driver, &err))?;
        let list = self.root.join("jobs.txt");
        fs::write(&list, jobs.join("\n")).map_err(|err| RunError::io(&list, &err))?;
        let mut command = child::command(&self.java, child::JVM);
        command
            .args(DRIVER_JVM_FLAGS)
            .arg("-cp")
            .arg(join_classpath(compiler_jars))
            .arg("CompileDriver.java")
            .arg("jobs.txt")
            .current_dir(&self.root);
        // Book ch. 16 (concurrency): the driver is a separate process that
        // runs alongside this one; the two share nothing in memory and pass
        // their messages through files (`jobs.txt` in, `compile.err` and
        // `compile.exit` out). `run_with_timeout` waits for it and stops it
        // once the compile's limit is spent.
        let outcome = run_with_timeout(
            command,
            &self.root.join("driver.out"),
            &self.root.join("driver.err"),
            COMPILE_LIMIT,
        )?;
        match outcome {
            Outcome::TimedOut => Err(RunError::CompileTimedOut),
            Outcome::TooMuchOutput => Err(RunError::PrepareTooMuchOutput),
            Outcome::Finished { code: Some(0), .. } => Ok(()),
            Outcome::Finished { stdout, stderr, .. } => Err(RunError::KotlinCompiler(
                drop_notices(&format!("{stdout}{stderr}")),
            )),
        }
    }

    /// The process that runs one compiled example, by mode.
    fn process(&self, prepared: &Prepared, class: &str) -> Command {
        let classes = prepared.compiled.classes.clone();
        let jar_paths = |keep: &dyn Fn(&ResolvedJar) -> bool| -> Vec<PathBuf> {
            let mut paths = vec![classes.clone()];
            paths.extend(
                prepared
                    .jars
                    .iter()
                    .filter(|jar| keep(jar))
                    .map(|jar| jar.path.clone()),
            );
            paths
        };
        match prepared.plan.command.mode {
            Mode::Run | Mode::CompileOnly => {
                let mut command = child::command(&self.java, child::JVM);
                command
                    .args(JVM_PROPERTIES)
                    .arg("-cp")
                    .arg(join_classpath(&jar_paths(&|_| true)))
                    .arg(class);
                command
            }
            Mode::Test => {
                // The console launcher carries the JUnit Platform and
                // Jupiter itself; the same jars again on the classpath
                // would register the engine twice.
                let launcher = prepared
                    .jars
                    .iter()
                    .find(|jar| jar.artifact == JUNIT_CONSOLE_ARTIFACT)
                    .map(|jar| jar.path.clone())
                    .unwrap_or_default();
                let classpath = jar_paths(&|jar| !jar.group.starts_with("org.junit"));
                let mut command = child::command(&self.java, child::JVM);
                command
                    .args(JVM_PROPERTIES)
                    .arg("-jar")
                    .arg(launcher)
                    .arg("execute")
                    .args(TEST_FLAGS)
                    .arg("-cp")
                    .arg(join_classpath(&classpath))
                    .arg("--select-class")
                    .arg(class);
                command
            }
            Mode::Bytecode => {
                let mut command = child::command(self.javap(), child::JVM);
                command
                    .args(["-c", "-p", "-cp"])
                    .arg(&prepared.compiled.classes)
                    .arg(class);
                command
            }
        }
    }
}

impl Runner for KotlinRunner {
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Kotlin)
    }

    /// Runs `java -version` (a JDK 25) and `mvn -v`.
    fn check_toolchain(&self) -> Result<(), RunError> {
        let missing = |message: String| RunError::Toolchain {
            track: Track::Kotlin,
            message,
        };
        let output = child::command(&self.java, child::JVM)
            .arg("-version")
            .stdin(Stdio::null())
            .output()
            .map_err(|err| {
                missing(format!(
                    "cannot start `{}` ({err}); set JAVA_HOME to a JDK {JDK_RELEASE}",
                    self.java.display()
                ))
            })?;
        let version = String::from_utf8_lossy(&output.stderr).into_owned();
        if !output.status.success() {
            return Err(missing(version.trim().to_string()));
        }
        match java_release(&version) {
            Some(release) if release >= JDK_RELEASE => {}
            _ => {
                return Err(missing(format!(
                    "the Kotlin examples are recorded with JDK {JDK_RELEASE}; `{}` is {}",
                    self.java.display(),
                    version.lines().next().unwrap_or_default()
                )));
            }
        }
        let maven = child::command("mvn", child::JVM)
            .args(["-q", "-v"])
            .stdin(Stdio::null())
            .output();
        match maven {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(missing(format!(
                "mvn: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ))),
            Err(err) => Err(missing(format!(
                "cannot start `mvn` ({err}); the Kotlin examples' compiler and libraries come from Maven Central"
            ))),
        }
    }

    /// Checks every example (file name, command, pins, database), resolves
    /// the compiler and the pins and checks them against the lock, then
    /// compiles every example the cache does not have, in one batch.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        // Book ch. 9 (error handling): each `?` below hands the first error
        // to the caller, so an unknown pin or a jar outside the lock stops
        // the run before anything is compiled.
        let version = version_file()?;
        let table = pin_table()?;
        let lock = parse_lock(LOCK)?;
        self.database = env::var("DATABASE_URL").ok().filter(|url| !url.is_empty());
        self.root = std::path::absolute(work).map_err(|err| RunError::io(work, &err))?;
        self.cache =
            std::path::absolute(&self.cache).map_err(|err| RunError::io(&self.cache, &err))?;
        fs::create_dir_all(&self.cache).map_err(|err| RunError::io(&self.cache, &err))?;

        let mut plans = Vec::new();
        for (index, example) in examples {
            plans.push((
                *index,
                *example,
                plan(example, &table, self.database.is_some())?,
            ));
        }

        // One module per distinct set of pins, plus the compiler and the
        // plugins.
        let stdlib = stdlib(&version.compiler);
        let mut combos: BTreeMap<Vec<String>, String> = BTreeMap::new();
        for (_, _, plan) in &plans {
            let next = format!("classpath-{}", combos.len());
            combos.entry(plan.combo.clone()).or_insert(next);
        }
        let all_plugins: BTreeSet<String> = combos
            .keys()
            .flat_map(|combo| plugin_coordinates(combo, &table))
            .collect();
        let mut modules = vec![Module {
            name: "compiler".to_string(),
            coordinates: vec![version.compiler.coordinate.clone()],
            only_listed: false,
        }];
        if !all_plugins.is_empty() {
            modules.push(Module {
                name: "plugins".to_string(),
                coordinates: all_plugins.into_iter().collect(),
                only_listed: true,
            });
        }
        for (combo, name) in &combos {
            modules.push(Module {
                name: name.clone(),
                coordinates: library_coordinates(combo, &table, &stdlib),
                only_listed: false,
            });
        }
        let resolved = resolve(&modules, &self.root.join("maven"))?;
        let entries = lock_entries(resolved.values().flatten())?;
        let mismatches = lock_mismatches(&entries, &lock);
        if !mismatches.is_empty() {
            return Err(RunError::LockMismatch(mismatches));
        }
        let compiler_entry = entries
            .iter()
            .find(|entry| entry.coordinate == version.compiler.coordinate);
        if compiler_entry.map(|entry| entry.sha256.as_str())
            != Some(version.compiler.sha256.as_str())
        {
            return Err(RunError::KotlinPinFile(format!(
                "the compiler jar's SHA-256 is not the one in kotlin-version.toml ({})",
                version.compiler.sha256
            )));
        }
        let jars_of = |module: &str| resolved.get(module).cloned().unwrap_or_default();
        let compiler_jars: Vec<PathBuf> = jars_of("compiler")
            .into_iter()
            .map(|jar| jar.path)
            .collect();
        let plugin_jars = jars_of("plugins");

        // Each example's cache key; the ones the cache lacks become jobs.
        let digest = pins_digest();
        let mut jobs = Vec::new();
        let mut pending = Vec::new();
        for (index, example, plan) in plans {
            let jars = jars_of(&combos[&plan.combo]);
            let key = cache_key(
                &version.compiler.version,
                &digest,
                &example.file_name,
                &example.code,
                &plan.combo,
                &plan.shown,
            );
            if let Some(compiled) = read_cache(&self.cache, &key) {
                self.prepared.insert(
                    index,
                    Prepared {
                        plan,
                        jars,
                        compiled,
                    },
                );
                continue;
            }
            let job = super::rust::member_name(index);
            let src = self.root.join(&job).join("src");
            fs::create_dir_all(&src).map_err(|err| RunError::io(&src, &err))?;
            let source = src.join(&example.file_name);
            fs::write(&source, &example.code).map_err(|err| RunError::io(&source, &err))?;
            let classpath: Vec<PathBuf> = jars.iter().map(|jar| jar.path.clone()).collect();
            let plugins: Vec<PathBuf> = plugin_coordinates(&plan.combo, &table)
                .iter()
                .filter_map(|coordinate| {
                    plugin_jars
                        .iter()
                        .find(|jar| jar.coordinate == *coordinate)
                        .map(|jar| jar.path.clone())
                })
                .collect();
            let args = compiler_args(
                &classpath,
                &plugins,
                &format!("{job}/classes"),
                &plan.command.flags,
                &source_path(&job, &example.file_name),
            );
            let args_path = self.root.join(&job).join("args.txt");
            fs::write(&args_path, args.join("\n")).map_err(|err| RunError::io(&args_path, &err))?;
            jobs.push(job.clone());
            pending.push((index, example, plan, jars, job, key));
        }
        if !jobs.is_empty() {
            self.compile_batch(&compiler_jars, &jobs)?;
        }
        for (index, example, plan, jars, job, key) in pending {
            let dir = self.root.join(&job);
            let exit_path = dir.join("compile.exit");
            let exit = fs::read_to_string(&exit_path)
                .map_err(|err| RunError::io(&exit_path, &err))?
                .trim()
                .parse::<i32>()
                .map_err(|err| RunError::KotlinCompiler(format!("{job}: {err}")))?;
            let err_path = dir.join("compile.err");
            let raw = fs::read_to_string(&err_path).map_err(|err| RunError::io(&err_path, &err))?;
            let names = Names {
                job: &job,
                file_name: &example.file_name,
                root: &self.root,
            };
            let diagnostics = drop_notices(&normalize_paths(&raw, &names));
            let compiled =
                store_cache(&self.cache, &key, &dir.join("classes"), exit, &diagnostics)?;
            self.prepared.insert(
                index,
                Prepared {
                    plan,
                    jars,
                    compiled,
                },
            );
        }
        // Book ch. 8 (hash maps): `iter_mut` lends each value to be changed.
        for (index, prepared) in self.prepared.iter_mut() {
            if prepared.compiled.exit == 0 {
                let own = self
                    .root
                    .join(super::rust::member_name(*index))
                    .join("run-classes");
                prepared.compiled.classes = run_classes(&prepared.compiled.classes, own)?;
            }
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
            return Err(RunError::NoRunner(RunnerKind::Track(Track::Kotlin)));
        };
        let compiled = &prepared.compiled;
        let mode = prepared.plan.command.mode;
        // Compile-only: the compile in `prepare` is the whole example, so
        // nothing runs here and the timeout does not apply.
        if mode == Mode::CompileOnly {
            let outcome = Outcome::Finished {
                code: Some(compiled.exit),
                stdout: String::new(),
                stderr: compiled.diagnostics.clone(),
            };
            return Ok(judge(
                outcome,
                &example.expected,
                example.varies.as_deref(),
                |code, stdout, stderr| read(mode, code, stdout, stderr, &example.expected),
            ));
        }
        // An example that does not compile, although its mode runs it.
        if compiled.exit != 0 {
            return Ok(Verdict::Mismatch {
                code: Some(compiled.exit),
                expected_exit: Exit::Code(0),
                expected: normalize(&example.expected),
                actual: String::new(),
                stderr: compiled.diagnostics.clone(),
            });
        }
        let class = prepared.plan.command.class.clone().unwrap_or_default();
        let mut process = self.process(prepared, &class);
        process.current_dir(dir);
        let database = match (prepared.plan.postgres, &self.database) {
            (true, Some(admin)) => {
                let name = database_name(index);
                let url = jdbc_url(admin, &name).ok_or_else(|| {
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
                process.env("JDBC_DATABASE_URL", url);
                Some((admin, name))
            }
            _ => None,
        };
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
        let job = super::rust::member_name(index);
        let names = Names {
            job: &job,
            file_name: &example.file_name,
            root: &self.root,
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
                    &drop_notices(&normalize_paths(stderr, &names)),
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

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    fn example(file_name: &str, command: Option<&str>, deps: &[&str]) -> Example {
        Example {
            kind: RunnerKind::Track(Track::Kotlin),
            lang: "kotlin".to_string(),
            path: PathBuf::from("pt.md"),
            master: "kotlin/basics/01-hello".to_string(),
            line: 7,
            file_name: file_name.to_string(),
            code: "fun main() {}\n".to_string(),
            expected: String::new(),
            deps: deps.iter().map(|dep| dep.to_string()).collect(),
            command: command.map(str::to_string),
            varies: None,
        }
    }

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    fn names(root: &Path) -> Names<'_> {
        Names {
            job: "ex-0007",
            file_name: "preco.kt",
            root,
        }
    }

    #[test]
    fn classes_do_not_move_to_a_folder_the_jvm_would_encode() {
        let base =
            std::env::temp_dir().join(format!("lambdaria-kt-classes-{}", std::process::id()));
        let cached = base.join("cached");
        fs::create_dir_all(&cached).expect("cache entry");
        fs::write(cached.join("Door.class"), "x").expect("class");

        for name in ["k tmp", "ktmp\u{e9}", "a%b", "a#b", "a;b", "a=b"] {
            let ran_from = run_classes(&cached, base.join(name).join("run-classes"));
            assert_eq!(ran_from.expect("folder"), cached, "{name}");
        }

        // A relative name keeps this half independent of `TMPDIR`; `+` is
        // common in macOS temporary folders and is not encoded.
        assert!(url_safe(Path::new("/var/folders/a+b_c/T/run-classes")));
        fs::remove_dir_all(&base).expect("cleanup");
    }

    #[test]
    fn kotlin_runner_takes_kotlin_blocks() {
        let tree = lesson::load_tree(&fixture("kotlin-content")).expect("the fixture loads");
        let examples = collect(&tree, Lang::Pt, None);
        let kotlin: Vec<&str> = examples
            .iter()
            .filter(|example| example.kind == RunnerKind::Track(Track::Kotlin))
            .map(|example| example.file_name.as_str())
            .collect();
        assert_eq!(
            kotlin,
            [
                "soma.kt",
                "ola.kt",
                "estoque.kt",
                "preco.kt",
                "tarefas.kt",
                "CalculadoraTest.kt",
                "dobro.kt",
                "json.kt",
                "rota.kt",
                "banco.kt",
            ]
        );
        // The registered runners include one for Kotlin.
        let kinds: Vec<RunnerKind> = runners().iter().map(|runner| runner.kind()).collect();
        assert!(
            kinds.contains(&RunnerKind::Track(Track::Kotlin)),
            "{kinds:?}"
        );
        assert_eq!(
            KotlinRunner::new(PathBuf::from("java"), PathBuf::from("cache")).kind(),
            RunnerKind::Track(Track::Kotlin)
        );
    }

    #[test]
    fn java_and_rust_examples_are_collected_as_before() {
        let count = |name: &str, track: Track| {
            let tree = lesson::load_tree(&fixture(name)).expect("the fixture loads");
            collect(&tree, Lang::Pt, None)
                .iter()
                .filter(|example| example.kind == RunnerKind::Track(track))
                .count()
        };
        assert_eq!(count("content", Track::Java), 2);
        assert_eq!(count("rust-content", Track::Rust), 7);
        assert_eq!(count("content", Track::Kotlin), 0);
        assert_eq!(count("rust-content", Track::Kotlin), 0);
    }

    #[test]
    fn kotlin_command_shapes_are_parsed() {
        let run = KotlinCommand::parse(
            "kotlinc preco.kt -include-runtime -d preco.jar && java -jar preco.jar",
        )
        .unwrap();
        assert_eq!(run.mode, Mode::Run);
        assert_eq!(run.class.as_deref(), Some("PrecoKt"));
        assert_eq!(run.jar.as_deref(), Some("preco.jar"));
        assert!(!run.libs);

        let pins = KotlinCommand::parse(
            "kotlinc -cp \"libs/*\" tarefas.kt -d out && java -cp \"out:libs/*\" TarefasKt",
        )
        .unwrap();
        assert_eq!((pins.mode, pins.libs), (Mode::Run, true));
        assert_eq!(pins.class.as_deref(), Some("TarefasKt"));

        let plain = KotlinCommand::parse("kotlinc ola.kt -d out && java -cp out OlaKt").unwrap();
        assert_eq!((plain.mode, plain.libs), (Mode::Run, false));

        let compile = KotlinCommand::parse("kotlinc preco.kt").unwrap();
        assert_eq!((compile.mode, compile.class), (Mode::CompileOnly, None));
        let compile = KotlinCommand::parse("kotlinc -cp \"libs/*\" preco.kt -Werror").unwrap();
        assert_eq!(compile.mode, Mode::CompileOnly);
        assert_eq!(compile.flags, strings(&["-Werror"]));

        let test = KotlinCommand::parse(
            "kotlinc -cp \"libs/*\" CalcTest.kt -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp \"out:libs/*\" --select-class CalcTest",
        )
        .unwrap();
        assert_eq!(test.mode, Mode::Test);
        assert_eq!(test.class.as_deref(), Some("CalcTest"));

        let javap = KotlinCommand::parse(
            "kotlinc -jvm-target 17 dobro.kt -d out && javap -c -p -cp out DobroKt",
        )
        .unwrap();
        assert_eq!(javap.mode, Mode::Bytecode);
        assert_eq!(javap.flags, strings(&["-jvm-target", "17"]));
        assert_eq!(javap.file, "dobro.kt");

        // An example without `files.command` gets the run shape.
        assert_eq!(
            KotlinCommand::parse(&default_command("ola.kt", "ola"))
                .unwrap()
                .mode,
            Mode::Run
        );
    }

    #[test]
    fn unknown_kotlin_command_is_an_error() {
        for command in [
            "gradle run",
            "kotlin ola.kt",
            "kotlinc",
            "kotlinc ola.kt && java OlaKt",
            "kotlinc ola.kt -d out && java -cp \"out:libs/*\" OlaKt",
            "kotlinc -cp \"libs/*\" ola.kt -d out && java -cp out OlaKt",
            "kotlinc -cp lib ola.kt",
            "kotlinc -cp \"libs/*\" -cp \"libs/*\" ola.kt",
            "kotlinc -no-stdlib ola.kt",
            "kotlinc -Xplugin=evil.jar ola.kt",
            "kotlinc ola.kt -d out && java -cp out OlaKt && rm -rf out",
            "kotlinc ola.kt -include-runtime -d ola.jar && java -jar outro.jar",
            "kotlinc ola.kt -d build && javap -c -p -cp build OlaKt",
            "kotlinc ola.kt -d out && java -jar libs/junit-platform-console-standalone.jar execute -cp \"out:libs/*\" --select-class OlaTest",
            "kotlinc ola.kt outro.kt",
        ] {
            let result = KotlinCommand::parse(command);
            assert!(
                matches!(result, Err(RunError::BadKotlinCommand { .. })),
                "{command}: {result:?}"
            );
        }
    }

    #[test]
    fn command_file_and_class_must_match_heading() {
        let check = |command: &str, file_name: &str| {
            KotlinCommand::parse(command)
                .unwrap()
                .check_heading(command, file_name)
        };
        assert!(check("kotlinc preco.kt", "preco.kt").is_ok());
        assert!(check("kotlinc preco.kt", "price.kt").is_err());
        assert!(
            check(
                "kotlinc preco.kt -include-runtime -d price.jar && java -jar price.jar",
                "preco.kt"
            )
            .is_err()
        );
        assert!(
            check(
                "kotlinc preco.kt -d out && java -cp out PriceKt",
                "preco.kt"
            )
            .is_err()
        );
        // The file's class, or a class named like the file.
        assert!(
            check(
                "kotlinc preco.kt -d out && java -cp out PrecoKt",
                "preco.kt"
            )
            .is_ok()
        );
        assert!(
            check(
                "kotlinc Loja.kt -d out && javap -c -p -cp out Loja",
                "Loja.kt"
            )
            .is_ok()
        );
        // A file name that is not a Kotlin class name is an error.
        for name in ["preço.kt", "9vidas.kt", "ola.java", "my-file.kt"] {
            assert!(
                matches!(stem(name), Err(RunError::BadKotlinFileName(_))),
                "{name}"
            );
        }
        assert_eq!(facade_class("preco"), "PrecoKt");
        assert_eq!(facade_class("minhaLoja"), "MinhaLojaKt");
    }

    #[test]
    fn kotlin_deps_must_be_pin_names() {
        let table = pin_table().unwrap();
        assert!(check_deps(&strings(&["coroutines", "ktor-server"]), &table, "x").is_ok());
        let unknown = check_deps(
            &strings(&["org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0"]),
            &table,
            "pt.md:7",
        );
        assert!(
            matches!(&unknown, Err(RunError::UnknownPin { example, .. }) if example == "pt.md:7"),
            "{unknown:?}"
        );
        let example = example("tarefas.kt", None, &["guava"]);
        assert!(matches!(
            plan(&example, &table, false),
            Err(RunError::UnknownPin { .. })
        ));
    }

    #[test]
    fn example_classpath_has_only_its_own_pins() {
        let table = pin_table().unwrap();
        let version = version_file().unwrap();
        let stdlib = stdlib(&version.compiler);
        assert_eq!(stdlib, "org.jetbrains.kotlin:kotlin-stdlib:2.5.0");
        let combo = combo(&strings(&["postgresql", "coroutines", "postgresql"]));
        assert_eq!(combo, strings(&["coroutines", "postgresql"]));
        let coordinates = library_coordinates(&combo, &table, &stdlib);
        assert_eq!(
            coordinates,
            strings(&[
                "org.jetbrains.kotlin:kotlin-stdlib:2.5.0",
                "org.jetbrains.kotlinx:kotlinx-coroutines-core-jvm:1.11.0",
                "org.postgresql:postgresql:42.7.15",
            ])
        );
        // Without deps, only the stdlib.
        assert_eq!(
            library_coordinates(&[], &table, &stdlib),
            strings(&[&stdlib])
        );
        // The compiler gets no classpath of its own: no stdlib from its home.
        let args = compiler_args(
            &[PathBuf::from("/m2/stdlib.jar")],
            &[],
            "ex-0001/classes",
            &[],
            "ex-0001/src/ola.kt",
        );
        assert_eq!(
            args,
            strings(&[
                "-no-stdlib",
                "-no-reflect",
                "-cp",
                "/m2/stdlib.jar",
                "-d",
                "ex-0001/classes",
                "ex-0001/src/ola.kt",
            ])
        );
        // The Maven module of a classpath resolves the pins' dependencies.
        let pom = module_pom(&Module {
            name: "classpath-0".to_string(),
            coordinates: coordinates.clone(),
            only_listed: false,
        })
        .unwrap();
        assert!(pom.contains("<artifactId>postgresql</artifactId>"), "{pom}");
        assert!(!pom.contains("<exclusions>"), "{pom}");
        assert!(pom.contains(DEPENDENCY_PLUGIN), "{pom}");
    }

    #[test]
    fn resolved_jars_must_match_the_lock() {
        let lock = parse_lock("# comment\n\na:b:1 aaaa\nc:d:2 bbbb\n").unwrap();
        let jar = |coordinate: &str, sha256: &str| LockedJar {
            coordinate: coordinate.to_string(),
            sha256: sha256.to_string(),
        };
        let same: BTreeSet<LockedJar> = [jar("a:b:1", "aaaa")].into();
        assert!(lock_mismatches(&same, &lock).is_empty());
        let changed: BTreeSet<LockedJar> = [
            jar("a:b:1", "ffff"),
            jar("e:f:3", "cccc"),
            jar("c:d:2", "bbbb"),
        ]
        .into();
        assert_eq!(
            lock_mismatches(&changed, &lock),
            strings(&["a:b:1 (sha256 ffff)", "e:f:3 (sha256 cccc)"])
        );
        // The text round-trips, and the bundled lock has the compiler with
        // the checksum of kotlin-version.toml.
        assert_eq!(parse_lock(&format_lock(&lock)).unwrap(), lock);
        let bundled = parse_lock(LOCK).unwrap();
        let compiler = version_file().unwrap().compiler;
        assert!(bundled.contains(&jar(&compiler.coordinate, &compiler.sha256)));
        // `mvn dependency:list` lines, with and without a classifier.
        let list = "\nThe following files have been resolved:\n   org.jetbrains.kotlin:kotlin-stdlib:jar:2.5.0:compile:/m2/kotlin-stdlib-2.5.0.jar -- module kotlin.stdlib\n   io.netty:netty-transport-native-epoll:jar:linux-x86_64:4.2.1:runtime:/m2/epoll.jar\n";
        let jars = parse_dependency_list(list);
        let coordinates: Vec<&str> = jars.iter().map(|jar| jar.coordinate.as_str()).collect();
        assert_eq!(
            coordinates,
            [
                "org.jetbrains.kotlin:kotlin-stdlib:2.5.0",
                "io.netty:netty-transport-native-epoll:4.2.1:linux-x86_64",
            ]
        );
        assert_eq!(jars[0].path, PathBuf::from("/m2/kotlin-stdlib-2.5.0.jar"));
    }

    #[test]
    fn plugin_pins_become_compiler_plugins() {
        let table = pin_table().unwrap();
        let combo = strings(&["serialization-json"]);
        let plugins = plugin_coordinates(&combo, &table);
        assert_eq!(
            plugins,
            strings(&[
                "org.jetbrains.kotlin:kotlin-serialization-compiler-plugin-embeddable:2.5.0"
            ])
        );
        // Not on the classpath.
        let stdlib = stdlib(&version_file().unwrap().compiler);
        let classpath = library_coordinates(&combo, &table, &stdlib);
        assert!(
            !classpath
                .iter()
                .any(|coordinate| plugins.contains(coordinate))
        );
        // Given to the compiler as `-Xplugin`, before the source.
        let args = compiler_args(
            &[],
            &[PathBuf::from("/m2/plugin.jar")],
            "ex-0002/classes",
            &[],
            "ex-0002/src/json.kt",
        );
        assert_eq!(args[args.len() - 2], "-Xplugin=/m2/plugin.jar");
        // A plugin module takes only the listed jar.
        let pom = module_pom(&Module {
            name: "plugins".to_string(),
            coordinates: plugins,
            only_listed: true,
        })
        .unwrap();
        assert!(pom.contains("<exclusions>"), "{pom}");
        // Pins without plugins have none.
        assert!(plugin_coordinates(&strings(&["coroutines"]), &table).is_empty());
    }

    #[test]
    fn exception_output_includes_stderr_and_exit_1() {
        let recorded = "estoque = 2\nException in thread \"main\" java.lang.IllegalStateException: acabou\n\tat EstoqueKt.main(estoque.kt:9)\n";
        let stderr = "Exception in thread \"main\" java.lang.IllegalStateException: acabou\n\tat EstoqueKt.main(estoque.kt:9)\n";
        let reading = read(Mode::Run, Some(1), "estoque = 2\n", stderr, recorded);
        assert_eq!(reading.actual, normalize(recorded));
        assert!(reading.ends_as_recorded && reading.clean);
        // Exit code 0 with the same text does not end as recorded.
        let reading = read(Mode::Run, Some(0), "estoque = 2\n", stderr, recorded);
        assert!(!reading.ends_as_recorded);
        // Without an exception recorded, only stdout counts and stderr is
        // ignored (a library's log line).
        let reading = read(
            Mode::Run,
            Some(0),
            "200 OK\n",
            "SLF4J(W): no providers\n",
            "200 OK\n",
        );
        assert_eq!(reading.actual, "200 OK");
        assert!(reading.ends_as_recorded && reading.clean);
        assert!(!read(Mode::Run, Some(1), "", "", "x\n").clean);
    }

    #[test]
    fn compile_only_requires_a_failed_compile() {
        let diagnostics = "preco.kt:3:5: error: 'val' cannot be reassigned.\n";
        let failed = read(Mode::CompileOnly, Some(1), "", diagnostics, diagnostics);
        assert!(failed.ends_as_recorded && failed.clean);
        assert_eq!(failed.actual, normalize(diagnostics));
        let compiled = read(Mode::CompileOnly, Some(0), "", "", diagnostics);
        assert!(!compiled.ends_as_recorded && !compiled.clean);
    }

    #[test]
    fn diagnostic_paths_are_normalized_to_heading_name() {
        let root = Path::new("/tmp/lambdaria-run/work/kotlin");
        let text = "ex-0007/src/preco.kt:3:5: error: 'val' cannot be reassigned.\n\
                    /tmp/lambdaria-run/work/kotlin/ex-0007/src/preco.kt:5:18: error: unsafe call\n\
                    see /tmp/lambdaria-run/work/kotlin/ex-0007/classes\n";
        assert_eq!(
            normalize_paths(text, &names(root)),
            "preco.kt:3:5: error: 'val' cannot be reassigned.\n\
             preco.kt:5:18: error: unsafe call\n\
             see ex-0007/classes\n"
        );
        assert_eq!(source_path("ex-0007", "preco.kt"), "ex-0007/src/preco.kt");
    }

    #[test]
    fn banner_and_info_lines_are_dropped() {
        let text = "info: kotlinc-jvm 2.5.0 (JRE 25.0.2)\n\
                    warning: JAVA_HOME is not set\n\
                    WARNING: A terminally deprecated method in sun.misc.Unsafe has been called\n\
                    Picked up JAVA_TOOL_OPTIONS: -Xmx1g\n\
                    preco.kt:3:9: warning: variable 'x' is never used\n\
                    preco.kt:4:5: error: 'val' cannot be reassigned.\n";
        let kept = drop_notices(text);
        assert_eq!(
            kept,
            "preco.kt:3:9: warning: variable 'x' is never used\n\
             preco.kt:4:5: error: 'val' cannot be reassigned.\n"
        );
    }

    #[test]
    fn test_mode_normalizes_duration() {
        let recorded = "└─ JUnit Jupiter ✔\nTest run finished after 87 ms\n[         1 tests failed          ]\n";
        let stdout = "└─ JUnit Jupiter ✔\nTest run finished after 1203 ms\n[         1 tests failed          ]\n";
        let reading = read(Mode::Test, Some(1), stdout, "", recorded);
        assert_eq!(
            reading.actual,
            normalize(&recorded_for(Mode::Test, recorded))
        );
        assert!(reading.ends_as_recorded);
        // One test failed, so the launcher must exit 1, not 0.
        assert!(!read(Mode::Test, Some(0), stdout, "", recorded).ends_as_recorded);
        // All passed: exit 0.
        let passed = "[         0 tests failed          ]\n";
        assert!(!shows_failed_tests(passed));
        assert!(read(Mode::Test, Some(0), passed, "", passed).ends_as_recorded);
    }

    #[test]
    fn coroutine_hash_in_exception_is_normalized() {
        let first = "Exception in thread \"main\" kotlinx.coroutines.JobCancellationException: Parent job is Cancelling; job=BlockingCoroutine{Cancelling}@6d06d69c\n";
        let second = "Exception in thread \"main\" kotlinx.coroutines.JobCancellationException: Parent job is Cancelling; job=BlockingCoroutine{Cancelling}@1b2c3d4e\n";
        let reading = read(Mode::Run, Some(1), "", second, first);
        assert_eq!(reading.actual, normalize(&recorded_for(Mode::Run, first)));
        assert!(reading.actual.ends_with("BlockingCoroutine{Cancelling}@0"));
        // Other hex numbers are left alone.
        assert_eq!(normalize_coroutine_hash("id@6d06d69c"), "id@6d06d69c");
    }

    #[test]
    fn compile_cache_key_covers_code_pins_command_and_compiler() {
        let deps = strings(&["coroutines"]);
        let base = cache_key("2.5.0", "pins", "ola.kt", "code", &deps, "kotlinc ola.kt");
        assert_eq!(base.len(), 64);
        assert_eq!(
            base,
            cache_key("2.5.0", "pins", "ola.kt", "code", &deps, "kotlinc ola.kt")
        );
        for other in [
            cache_key("2.5.1", "pins", "ola.kt", "code", &deps, "kotlinc ola.kt"),
            cache_key("2.5.0", "pins2", "ola.kt", "code", &deps, "kotlinc ola.kt"),
            cache_key(
                "2.5.0",
                "pins",
                "hello.kt",
                "code",
                &deps,
                "kotlinc hello.kt",
            ),
            cache_key("2.5.0", "pins", "ola.kt", "code2", &deps, "kotlinc ola.kt"),
            cache_key("2.5.0", "pins", "ola.kt", "code", &[], "kotlinc ola.kt"),
            cache_key(
                "2.5.0",
                "pins",
                "ola.kt",
                "code",
                &deps,
                "kotlinc ola.kt -Werror",
            ),
        ] {
            assert_ne!(base, other);
        }
        // The pins digest changes with the pin table or the lock.
        assert_eq!(pins_digest().len(), 64);
    }

    #[test]
    fn kotlin_variant_of_core_file_is_collected() {
        let tree = lesson::load_tree(&fixture("kotlin-content")).expect("the fixture loads");
        for (lang, name) in [(Lang::Pt, "soma.kt"), (Lang::En, "total.kt")] {
            let examples = collect(&tree, lang, None);
            let variant = examples
                .iter()
                .find(|example| {
                    example.master == "core/money/01-cents"
                        && example.kind == RunnerKind::Track(Track::Kotlin)
                })
                .expect("the Kotlin variant is an example");
            assert_eq!(variant.file_name, name);
            assert_eq!(variant.command, None);
            assert_eq!(variant.expected, "425\n");
            // The Java file of the same master stays a Java example.
            assert!(
                examples
                    .iter()
                    .any(|example| example.master == "core/money/01-cents"
                        && example.kind == RunnerKind::Track(Track::Java)
                        && example.file_name == "Total.java")
            );
        }
    }

    #[test]
    fn varies_entry_matches_kotlin_track() {
        let tree = lesson::load_tree(&fixture("kotlin-content")).expect("the fixture loads");
        let mut examples = collect(&tree, Lang::Pt, None);
        let list = VariesList::parse(
            Path::new("varies.toml"),
            "[[examples]]\nmaster = \"core/money/01-cents\"\nfile = \"soma.kt\"\ntrack = \"kotlin\"\nreason = \"timing\"\n",
        )
        .unwrap();
        list.mark(&mut examples);
        let marked: Vec<(&str, RunnerKind)> = examples
            .iter()
            .filter(|example| example.varies.is_some())
            .map(|example| (example.file_name.as_str(), example.kind))
            .collect();
        assert_eq!(marked, [("soma.kt", RunnerKind::Track(Track::Kotlin))]);
        assert!(list.check(&tree).is_empty());
    }

    #[test]
    fn timeout_applies_to_run_not_compile() {
        let diagnostics = "preco.kt:3:5: error: 'val' cannot be reassigned.\n";
        let mut example = example("preco.kt", Some("kotlinc preco.kt"), &[]);
        example.expected = diagnostics.to_string();
        let table = pin_table().unwrap();
        let mut runner = KotlinRunner::new(PathBuf::from("java"), PathBuf::from("cache"));
        runner.prepared.insert(
            0,
            Prepared {
                plan: plan(&example, &table, false).unwrap(),
                jars: vec![],
                compiled: Compiled {
                    exit: 1,
                    diagnostics: diagnostics.to_string(),
                    classes: PathBuf::from("classes"),
                },
            },
        );
        // A zero timeout: the compile happened in `prepare`, so a
        // compile-only example is judged without running anything.
        let verdict = runner
            .run(0, &example, Path::new("."), Duration::ZERO)
            .unwrap();
        assert_eq!(verdict, Verdict::Match);
    }

    #[test]
    fn missing_kotlin_toolchain_is_an_error() {
        let runner = KotlinRunner::new(PathBuf::from("/nonexistent/bin/java"), PathBuf::from("c"));
        let result = runner.check_toolchain();
        assert!(
            matches!(
                &result,
                Err(RunError::Toolchain {
                    track: Track::Kotlin,
                    ..
                })
            ),
            "{result:?}"
        );
        assert_eq!(
            java_release("openjdk version \"25.0.2\" 2026-01-20"),
            Some(25)
        );
        assert_eq!(java_release("java version \"1.8.0_402\""), Some(1));
        assert_eq!(java_release("openjdk version \"21.0.5\""), Some(21));
    }

    #[test]
    fn postgresql_pin_needs_database_url() {
        let table = pin_table().unwrap();
        let example = example("banco.kt", None, &["postgresql"]);
        let missing = plan(&example, &table, false);
        assert!(
            matches!(&missing, Err(RunError::NoDatabase { uses, .. }) if uses.contains("postgresql")),
            "{missing:?}"
        );
        assert!(plan(&example, &table, true).unwrap().postgres);
        assert!(
            !plan(&super::tests::example("ola.kt", None, &[]), &table, false)
                .unwrap()
                .postgres
        );
        assert_eq!(
            jdbc_url(
                "postgres://lambdaria:lambdaria-ci@localhost:5432/lambdaria",
                "ex_3"
            )
            .as_deref(),
            Some("jdbc:postgresql://localhost:5432/ex_3?user=lambdaria&password=lambdaria-ci")
        );
        assert_eq!(
            jdbc_url(
                "postgres://me@localhost:5432/postgres?sslmode=disable",
                "ex_0"
            )
            .as_deref(),
            Some("jdbc:postgresql://localhost:5432/ex_0?user=me&sslmode=disable")
        );
        assert_eq!(jdbc_url("mysql://x@y/z", "ex_0"), None);
    }
}
