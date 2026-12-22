//! The one place where a runner builds the command of another program.
//!
//! A child process normally inherits every variable of its parent, so an
//! example could print the CI's `GITHUB_TOKEN` or a developer's
//! `PGPASSWORD`. [`command`] starts from an empty environment and copies
//! only an allow-list. This is not a sandbox: a program can still read
//! files, and on Linux `/proc` of other processes of the same user.

use std::env;
use std::ffi::OsStr;
use std::process::Command;

/// What every toolchain needs: where programs, the home folder, temporary
/// files and certificates are.
const BASE: &[&str] = &[
    "PATH",
    "HOME",
    "TMPDIR",
    "LANG",
    "TZ",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
];

/// Java, Kotlin and Maven. The JVM picks its output charset from the locale.
pub(super) const JVM: &[&str] = &[
    "LC_ALL",
    "LC_CTYPE",
    "JAVA_HOME",
    "MAVEN_HOME",
    "M2_HOME",
    "MAVEN_OPTS",
];

/// Cargo and rustup.
pub(super) const RUST: &[&str] = &["LC_ALL", "LC_CTYPE", "CARGO_HOME", "RUSTUP_HOME"];

/// uv and the pinned CPython.
pub(super) const PYTHON: &[&str] = &[
    "LC_ALL",
    "LC_CTYPE",
    "UV_CACHE_DIR",
    "UV_PYTHON_INSTALL_DIR",
    "XDG_CACHE_HOME",
    "XDG_DATA_HOME",
];

/// `program` with only the variables of [`BASE`] and `extra`. The caller
/// adds its own with `env`, which also overrides a copied value.
// Book ch. 10 (generics and trait bounds): `impl AsRef<OsStr>` accepts a
// `&str`, a `String` or a `PathBuf`, as `Command::new` itself does.
pub(super) fn command(program: impl AsRef<OsStr>, extra: &[&str]) -> Command {
    let mut command = Command::new(program);
    command.env_clear();
    for name in BASE.iter().chain(extra) {
        if let Some(value) = env::var_os(name) {
            command.env(name, value);
        }
    }
    command
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::*;

    // `env` is a Unix program; CI runs on Linux.
    #[cfg(unix)]
    #[test]
    fn only_allowed_variables_reach_a_child() {
        // Cargo sets `CARGO_MANIFEST_DIR` for this test process: a variable
        // that stands for a secret, which the child must not see.
        assert!(env::var_os("CARGO_MANIFEST_DIR").is_some());
        let output = command("env", &[]).output().unwrap();
        let text = String::from_utf8_lossy(&output.stdout);
        let names: Vec<&str> = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, _)| name)
            .collect();
        assert!(names.contains(&"PATH"), "{names:?}");
        for name in &names {
            assert!(BASE.contains(name), "{name}");
        }
    }

    /// Every program a runner starts goes through [`command`]. Only `psql`,
    /// which runs SQL written by the runners themselves, inherits.
    #[test]
    fn no_runner_builds_a_command_on_its_own() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/run");
        let mut found = Vec::new();
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if name == "child.rs" {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
            for line in code.lines().filter(|line| line.contains("Command::new(")) {
                found.push(format!("{name}: {}", line.trim()));
            }
        }
        assert_eq!(
            found,
            [r#"mod.rs: let mut command = Command::new("psql");"#]
        );
    }
}
