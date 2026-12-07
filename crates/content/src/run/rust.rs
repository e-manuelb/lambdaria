//! The Rust runner (ADR 034): every Rust example is built as a small
//! generated Cargo project and its binary is run, so the output it prints is
//! the output of `cargo run`.
//!
//! - **Pinned toolchain.** The project is built with `rustup run`
//!   `TOOLCHAIN` (an exact release), and it carries a `rust-toolchain.toml`
//!   naming the same release, so `cargo run` in that folder by hand gives
//!   the same result. The repository's own `rust-toolchain.toml` (the game's
//!   `stable`) is not involved.
//! - **Exact deps.** A `deps` entry is `name@=x.y.z`, optionally followed by
//!   `features=a,b`; anything but an exact version is rejected.
//! - **Shared target folder.** Every project builds into one
//!   `CARGO_TARGET_DIR`, so the crates the examples share are compiled once
//!   and kept between runs. Each project has its own package name
//!   (`example-0007`), so the binaries do not overwrite each other.
//! - **Build, then run.** The build has its own limit, `BUILD_TIMEOUT`; only
//!   the binary's run counts against the example's `TIMEOUT`, and cargo's
//!   own messages never mix with the program's output.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::error::RunError;

use super::{Example, Language, Outcome, Verdict, judge, normalize, run_with_timeout};

/// The Rust release the outputs are recorded with. Changing it is a content
/// change: every Rust output is re-checked with the new release (ADR 034).
pub const TOOLCHAIN: &str = "1.100.1";

/// The edition of every generated project.
pub const EDITION: &str = "2024";

/// How long one example's build may take. The first build of a dependency
/// tree is the slow one; after it the shared target folder makes builds
/// quick.
pub const BUILD_TIMEOUT: Duration = Duration::from_secs(300);

/// The environment variable that names the shared target folder; see
/// `target_dir`.
pub const TARGET_DIR_VAR: &str = "LAMBDARIA_EXAMPLES_TARGET_DIR";

/// The shared target folder: `$LAMBDARIA_EXAMPLES_TARGET_DIR` when set (the
/// `content` workflow sets it to the folder it caches), otherwise a folder
/// in the system's temporary folder. It is kept after a run, so the next run
/// reuses the compiled crates. Two runs at once must not share it: the
/// package names (`example-0000`, ...) only differ inside one run.
pub fn target_dir() -> PathBuf {
    match env::var_os(TARGET_DIR_VAR) {
        Some(dir) => PathBuf::from(dir),
        None => env::temp_dir().join("lambdaria-run-examples-target"),
    }
}

/// A crate dependency of a Rust example: `name@=x.y.z features=a,b`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateDep {
    pub name: String,
    /// The exact version, without the `=`.
    pub version: String,
    pub features: Vec<String>,
}

impl CrateDep {
    /// Parses `name@=x.y.z`, optionally followed by `features=a,b`. The
    /// version must be exact (`=` and three numbers, maybe a pre-release),
    /// so a new release of the crate cannot change an output.
    pub fn parse(spec: &str) -> Result<CrateDep, RunError> {
        let bad = |reason: &'static str| RunError::BadCrateDep {
            dep: spec.to_string(),
            reason,
        };
        let mut words = spec.split_whitespace();
        let first = words.next().ok_or_else(|| bad("it is empty"))?;
        let (name, version) = first
            .split_once('@')
            .ok_or_else(|| bad("it needs an `@` between the crate name and the version"))?;
        if !is_crate_name(name) {
            return Err(bad(
                "a crate name starts with a letter and uses only letters, digits, `-` and `_`",
            ));
        }
        let version = version
            .strip_prefix('=')
            .filter(|version| is_exact_version(version))
            .ok_or_else(|| bad("the version must be exact, such as `=1.2.3`"))?;
        let mut features = Vec::new();
        for word in words {
            let list = word
                .strip_prefix("features=")
                .ok_or_else(|| bad("only `features=a,b` may follow the version"))?;
            for feature in list.split(',') {
                if !is_feature(feature) {
                    return Err(bad("a feature uses only letters, digits, `-`, `_` and `/`"));
                }
                features.push(feature.to_string());
            }
        }
        Ok(CrateDep {
            name: name.to_string(),
            version: version.to_string(),
            features,
        })
    }

    /// This dependency's line in `[dependencies]`.
    pub fn toml_line(&self) -> String {
        let mut line = format!("{} = {{ version = \"={}\"", self.name, self.version);
        if !self.features.is_empty() {
            let quoted: Vec<String> = self
                .features
                .iter()
                .map(|feature| format!("\"{feature}\""))
                .collect();
            line.push_str(&format!(", features = [{}]", quoted.join(", ")));
        }
        line.push_str(" }");
        line
    }
}

fn is_crate_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

/// `x.y.z` with three numbers, maybe followed by a pre-release or build
/// part (`-rc.1`, `+build.5`).
fn is_exact_version(version: &str) -> bool {
    let (numbers, rest) = match version.find(['-', '+']) {
        Some(at) => version.split_at(at),
        None => (version, ""),
    };
    let parts: Vec<&str> = numbers.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()))
        && rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))
        && rest != "-"
        && rest != "+"
}

fn is_feature(feature: &str) -> bool {
    !feature.is_empty()
        && feature
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/'))
}

/// The shown command of a Rust example, read so the run matches it:
/// `cargo run [-q | --quiet] [--release] [-- <args>...]`. No command means
/// `cargo run`. The arguments are split on whitespace (no quoting).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CargoRun {
    /// `--release`: build and run the release profile.
    pub release: bool,
    /// The program's arguments, after `--`.
    pub args: Vec<String>,
}

impl CargoRun {
    /// Reads `command`; any other form is an error, because the run would
    /// not be the one the player sees.
    pub fn parse(command: Option<&str>) -> Result<CargoRun, RunError> {
        let Some(command) = command else {
            return Ok(CargoRun::default());
        };
        let bad = || RunError::BadCommand(command.to_string());
        let mut words = command.split_whitespace();
        if words.next() != Some("cargo") || words.next() != Some("run") {
            return Err(bad());
        }
        let mut run = CargoRun::default();
        while let Some(word) = words.next() {
            match word {
                "-q" | "--quiet" => {}
                "--release" => run.release = true,
                "--" => {
                    // Book ch. 13 (iterators): `by_ref` borrows the iterator,
                    // so `collect` takes the remaining words.
                    run.args = words.by_ref().map(str::to_string).collect();
                }
                _ => return Err(bad()),
            }
        }
        Ok(run)
    }

    /// The Cargo profile folder the binary lands in.
    pub fn profile(&self) -> &'static str {
        if self.release { "release" } else { "debug" }
    }
}

/// The package name of the example at `index` in a run. Unique inside the
/// run, so the binaries in the shared target folder do not overwrite each
/// other; the same in every run, so the target folder does not grow.
pub fn package_name(index: usize) -> String {
    format!("example-{index:04}")
}

/// The generated `Cargo.toml` of one example.
// Book ch. 14 (Cargo): the `[package]` table names the crate and its
// edition; `[dependencies]` pins each crate with `=` (an exact version
// requirement instead of Cargo's default `^`). The empty `[workspace]`
// makes the project a workspace of its own, even when its folder is inside
// another workspace (the tests build under this repository's `target/`).
pub fn cargo_toml(package: &str, deps: &[CrateDep]) -> String {
    let mut lines = String::new();
    for dep in deps {
        lines.push_str(&dep.toml_line());
        lines.push('\n');
    }
    format!(
        "# Generated by `lambdaria-content run-examples`; do not edit.
[package]
name = \"{package}\"
version = \"0.0.0\"
edition = \"{EDITION}\"
publish = false

[dependencies]
{lines}
[workspace]
"
    )
}

/// The generated `rust-toolchain.toml`: the same pinned release the runner
/// builds with, for anyone who runs the project by hand.
pub fn rust_toolchain_toml() -> String {
    format!(
        "# Generated by `lambdaria-content run-examples`; do not edit.
[toolchain]
channel = \"{TOOLCHAIN}\"
profile = \"minimal\"
"
    )
}

/// Writes the project of one example into `project`: `Cargo.toml`,
/// `rust-toolchain.toml` and the code as `src/main.rs`.
pub fn write_project(
    project: &Path,
    package: &str,
    deps: &[CrateDep],
    code: &str,
) -> Result<(), RunError> {
    let src = project.join("src");
    fs::create_dir_all(&src).map_err(|err| RunError::io(&src, &err))?;
    let files = [
        (project.join("Cargo.toml"), cargo_toml(package, deps)),
        (project.join("rust-toolchain.toml"), rust_toolchain_toml()),
        (src.join("main.rs"), code.to_string()),
    ];
    for (path, text) in files {
        fs::write(&path, text).map_err(|err| RunError::io(&path, &err))?;
    }
    Ok(())
}

/// Whether the recorded output shows a panic, in which case stderr is part
/// of the output.
pub fn shows_panic(expected: &str) -> bool {
    expected.contains("panicked at")
}

/// Whether a finished run ended cleanly: exit code 0 and no panic. When the
/// recorded output shows a panic (the panic is the point of the example),
/// the run must panic too.
pub fn finished_cleanly(code: Option<i32>, stderr: &str, recorded: &str) -> bool {
    if shows_panic(recorded) {
        shows_panic(stderr)
    } else {
        code == Some(0) && !shows_panic(stderr)
    }
}

/// What the Rust runner needs for every example: the shared target folder.
pub struct RustRunner {
    target: PathBuf,
}

impl RustRunner {
    /// Gets ready for `examples`: checks every `deps` entry and shown
    /// command, so a mistake stops the run before the first build, and,
    /// when there is any Rust example, that the pinned toolchain is
    /// installed.
    pub fn prepare(examples: &[&Example], target: &Path) -> Result<RustRunner, RunError> {
        // The builds run in each project's folder, so a relative target
        // folder is made absolute first.
        let target = std::path::absolute(target).map_err(|err| RunError::io(target, &err))?;
        for example in examples {
            CargoRun::parse(example.command.as_deref())?;
            for dep in &example.deps {
                CrateDep::parse(dep)?;
            }
        }
        if !examples.is_empty() {
            check_toolchain()?;
            fs::create_dir_all(&target).map_err(|err| RunError::io(&target, &err))?;
        }
        Ok(RustRunner { target })
    }

    /// Builds one example in `dir` (a fresh folder) as the package
    /// `package_name(index)`, runs its binary and compares the output with
    /// the recorded one. A build that fails is a mismatch with the
    /// compiler's messages as stderr.
    pub fn run_example(
        &self,
        example: &Example,
        index: usize,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        let cargo_run = CargoRun::parse(example.command.as_deref())?;
        let deps = example
            .deps
            .iter()
            .map(|dep| CrateDep::parse(dep))
            .collect::<Result<Vec<_>, _>>()?;
        let package = package_name(index);
        // The output files sit next to `project/`, not in it, so an example
        // that lists its own folder does not see them.
        let project = dir.join("project");
        write_project(&project, &package, &deps, &example.code)?;

        let build = run_with_timeout(
            self.build_command(&project, cargo_run.release),
            &dir.join("build-stdout.txt"),
            &dir.join("build-stderr.txt"),
            BUILD_TIMEOUT,
        )?;
        match build {
            Outcome::TimedOut => return Ok(Verdict::TimedOut),
            Outcome::Finished { code, stderr, .. } if code != Some(0) => {
                return Ok(Verdict::Mismatch {
                    code,
                    expected: normalize(&example.expected),
                    actual: String::new(),
                    stderr,
                });
            }
            Outcome::Finished { .. } => {}
        }

        let binary = self
            .target
            .join(cargo_run.profile())
            .join(format!("{package}{}", env::consts::EXE_SUFFIX));
        let mut command = Command::new(&binary);
        command
            .args(&cargo_run.args)
            .current_dir(&project)
            // A backtrace setting from the caller's shell would change what
            // a panic prints.
            .env_remove("RUST_BACKTRACE")
            .env_remove("RUST_LIB_BACKTRACE");
        let outcome = run_with_timeout(
            command,
            &dir.join("stdout.txt"),
            &dir.join("stderr.txt"),
            timeout,
        )?;
        Ok(judge(
            Language::Rust,
            outcome,
            &example.expected,
            example.varies.as_deref(),
        ))
    }

    /// `rustup run <TOOLCHAIN> cargo build --quiet [--release]` in
    /// `project`, into the shared target folder.
    fn build_command(&self, project: &Path, release: bool) -> Command {
        // Book ch. 12 (an I/O project): `Command` is a builder; each call
        // adds an argument or an environment variable, and nothing runs
        // until `spawn`. `rustup run` names the toolchain explicitly, so a
        // `RUSTUP_TOOLCHAIN` set by an outer `cargo` cannot override it.
        let mut command = Command::new("rustup");
        command.args(["run", TOOLCHAIN, "cargo", "build", "--quiet"]);
        if release {
            command.arg("--release");
        }
        command
            .current_dir(project)
            .env("CARGO_TARGET_DIR", &self.target)
            .env("CARGO_TERM_COLOR", "never");
        command
    }
}

/// Checks that the pinned toolchain is installed: `rustup run` does not
/// install a missing one, so a missing toolchain is one clear error instead
/// of a failed build per example.
fn check_toolchain() -> Result<(), RunError> {
    let output = Command::new("rustup")
        .args(["run", TOOLCHAIN, "cargo", "--version"])
        .stdin(Stdio::null())
        .output()
        .map_err(|err| RunError::Spawn {
            program: "rustup".to_string(),
            message: err.to_string(),
        })?;
    if output.status.success() {
        Ok(())
    } else {
        Err(RunError::Toolchain(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_exact_crate_deps() {
        assert_eq!(
            CrateDep::parse("itoa@=1.0.19"),
            Ok(CrateDep {
                name: "itoa".to_string(),
                version: "1.0.19".to_string(),
                features: vec![],
            })
        );
        let tokio = CrateDep::parse("tokio@=1.43.0 features=rt,macros").unwrap();
        assert_eq!(tokio.features, ["rt", "macros"]);
        assert_eq!(
            tokio.toml_line(),
            "tokio = { version = \"=1.43.0\", features = [\"rt\", \"macros\"] }"
        );
        assert_eq!(
            CrateDep::parse("serde_json@=1.0.0-rc.1").unwrap().version,
            "1.0.0-rc.1"
        );
    }

    #[test]
    fn rejects_loose_or_malformed_crate_deps() {
        for bad in [
            "",
            "itoa",
            "itoa=1.0.19",
            "itoa@1.0.19",
            "itoa@^1.0.19",
            "itoa@=1.0",
            "itoa@=1.0.*",
            "itoa@=1.0.x",
            "itoa@=1.0.19-",
            "@=1.0.0",
            "1toa@=1.0.0",
            "it\"oa@=1.0.0",
            "itoa@=1.0.19 default-features=false",
            "itoa@=1.0.19 features=",
            "itoa@=1.0.19 features=a,,b",
            "itoa@=1.0.19 features=a\"",
        ] {
            assert!(
                matches!(CrateDep::parse(bad), Err(RunError::BadCrateDep { .. })),
                "{bad:?} should be rejected"
            );
        }
        let message = CrateDep::parse("itoa@1.0.19").unwrap_err().to_string();
        assert!(message.contains("exact"), "{message}");
    }

    #[test]
    fn generates_the_project_files() {
        let deps = [CrateDep::parse("itoa@=1.0.19").unwrap()];
        let cargo = cargo_toml("example-0007", &deps);
        assert!(cargo.contains("name = \"example-0007\"\n"), "{cargo}");
        assert!(cargo.contains("edition = \"2024\"\n"), "{cargo}");
        assert!(
            cargo.contains("[dependencies]\nitoa = { version = \"=1.0.19\" }\n"),
            "{cargo}"
        );
        assert!(cargo.ends_with("[workspace]\n"), "{cargo}");
        // Both files are valid TOML.
        let parsed: toml::Table = toml::from_str(&cargo).unwrap();
        assert_eq!(parsed["package"]["edition"].as_str(), Some(EDITION));
        let toolchain: toml::Table = toml::from_str(&rust_toolchain_toml()).unwrap();
        assert_eq!(toolchain["toolchain"]["channel"].as_str(), Some(TOOLCHAIN));
        // No deps: an empty table.
        let parsed: toml::Table = toml::from_str(&cargo_toml("example-0000", &[])).unwrap();
        assert!(parsed["dependencies"].as_table().unwrap().is_empty());
        assert_eq!(package_name(7), "example-0007");
    }

    #[test]
    fn the_pin_is_an_exact_release() {
        assert!(is_exact_version(TOOLCHAIN), "{TOOLCHAIN}");
    }

    #[test]
    fn reads_the_cargo_run_command() {
        assert_eq!(CargoRun::parse(None), Ok(CargoRun::default()));
        assert_eq!(CargoRun::parse(Some("cargo run")), Ok(CargoRun::default()));
        assert_eq!(
            CargoRun::parse(Some("cargo run -q --release -- 7 abc")),
            Ok(CargoRun {
                release: true,
                args: vec!["7".to_string(), "abc".to_string()],
            })
        );
        assert_eq!(
            CargoRun::parse(Some("cargo run --release"))
                .unwrap()
                .profile(),
            "release"
        );
        assert_eq!(CargoRun::parse(None).unwrap().profile(), "debug");
        for bad in [
            "cargo build",
            "cargo run --bin x",
            "rustc main.rs",
            "cargo",
            "",
        ] {
            assert_eq!(
                CargoRun::parse(Some(bad)),
                Err(RunError::BadCommand(bad.to_string()))
            );
        }
    }

    #[test]
    fn a_panic_is_clean_only_when_recorded() {
        let panic = "thread 'main' panicked at src/main.rs:4:5:\nboom\n";
        assert!(finished_cleanly(Some(0), "", "done"));
        assert!(!finished_cleanly(Some(101), panic, "done"));
        assert!(!finished_cleanly(Some(1), "", "done"));
        // The recorded output shows a panic: the run must panic too.
        let recorded = "start\nthread 'main' panicked at src/main.rs:4:5:\nboom";
        assert!(finished_cleanly(Some(101), panic, recorded));
        assert!(!finished_cleanly(Some(0), "", recorded));
        // So a listed example still fails when it does not end as recorded.
        let listed = |outcome| judge(Language::Rust, outcome, "took 3 ms", Some("timing"));
        assert!(
            !listed(Outcome::Finished {
                code: Some(0),
                stdout: "took 5 ms\n".to_string(),
                stderr: String::new(),
            })
            .fails()
        );
        assert!(
            listed(Outcome::Finished {
                code: Some(101),
                stdout: "took 5 ms\n".to_string(),
                stderr: panic.to_string(),
            })
            .fails()
        );
    }
}
