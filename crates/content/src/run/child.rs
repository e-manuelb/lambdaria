//! The one place where a runner builds the command of another program.
//!
//! A child process normally inherits every variable of its parent, so an
//! example could print the CI's `GITHUB_TOKEN` or a developer's
//! `PGPASSWORD`. [`command`] starts from an empty environment and copies
//! only an allow-list.
//!
//! An empty environment is not enough on Linux, where `/proc/<pid>/environ`
//! shows the variables of another process of the same user: the tool's,
//! `cargo`'s, the CI agent's. So [`walled`] starts every example and every
//! timed preparation step behind a wall that closes those files.
//!
//! This is still not a sandbox: a program runs as the same user, reads that
//! user's files and the command lines in `/proc/<pid>/cmdline`, and uses the
//! network.

use std::env;
use std::ffi::OsStr;
use std::io;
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

/// Calls `start`, which starts a program, so that the program and everything
/// it starts cannot read the memory or the environment of any process that
/// was running before it. **One limit:** a program running as root with
/// `CAP_PERFMON` or `CAP_SYS_ADMIN` can still read their environment.
///
/// Two kernel rules do it. **Landlock** puts the thread that calls `start`
/// in a "domain"; the program inherits it, and a process in a domain may not
/// inspect (`ptrace`, `/proc/<pid>/environ`, `mem`) one outside it. The
/// domain also sets "no new privileges", so `sudo` cannot climb out. The
/// tool is also marked **not dumpable**: the walled thread is part of the
/// tool and shares its environment, so this covers the moment between the
/// program's start and the end of that thread.
///
/// It needs Linux 5.19 or later and fails without it, rather than running a
/// program that could read the job's secrets.
// Book ch. 16 (threads): a Landlock rule binds only the thread that asks
// for it, so a short-lived thread is walled and the tool itself stays free.
// `thread::scope` lets it borrow what `start` borrows.
#[cfg(target_os = "linux")]
pub(super) fn walled<T: Send>(start: impl FnOnce() -> io::Result<T> + Send) -> io::Result<T> {
    use rustix::process::{DumpableBehavior, set_dumpable_behavior};

    set_dumpable_behavior(DumpableBehavior::NotDumpable)?;
    std::thread::scope(|scope| {
        let thread = scope.spawn(|| {
            restrict_this_thread().map_err(|err| {
                io::Error::other(format!(
                    "cannot wall the program off (it needs Linux 5.19+ with Landlock): {err}"
                ))
            })?;
            start()
        });
        // Book ch. 9 (`panic!`): a panic in the thread goes on in this one.
        thread
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// Other systems have no `/proc/<pid>/environ`.
// Book ch. 14 (conditional compilation with `cfg`): one of the two `walled`
// is compiled, so callers need no `if`.
#[cfg(not(target_os = "linux"))]
pub(super) fn walled<T: Send>(start: impl FnOnce() -> io::Result<T> + Send) -> io::Result<T> {
    start()
}

/// Puts the calling thread in a Landlock domain.
// Landlock only makes a domain together with a file rule. `Refer` (moving or
// linking a file into another folder) allowed on `/` takes nothing away.
#[cfg(target_os = "linux")]
fn restrict_this_thread() -> Result<(), Box<dyn std::error::Error>> {
    use landlock::{
        AccessFs, CompatLevel, Compatible, PathBeneath, PathFd, Ruleset, RulesetAttr,
        RulesetCreatedAttr,
    };

    Ruleset::default()
        // Without this an old kernel would silently enforce nothing.
        .set_compatibility(CompatLevel::HardRequirement)
        .handle_access(AccessFs::Refer)?
        .create()?
        .add_rule(PathBeneath::new(PathFd::new("/")?, AccessFs::Refer))?
        .restrict_self()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    #[cfg(target_os = "linux")]
    use std::time::Duration;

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

    // `/proc` is Linux's. The secret is made up.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_program_cannot_read_the_environment_of_other_processes() {
        const MARKER: &str = "lambdaria-fake-secret";
        // Another process of the same user, outside the tool's process tree
        // as far as the program below is concerned.
        let mut other = Command::new("sleep")
            .arg("60")
            .env("FAKE_SECRET", MARKER)
            .spawn()
            .unwrap();
        // It reads every environment it can: parents (this test, cargo, the
        // shell) and `other`. Only the names of what it finds are printed.
        // `own` shows that `/proc` itself is readable.
        let script = format!(
            "echo own=$(cat /proc/self/environ | tr '\\0' '\\n' | grep -c '^PATH=')\n\
             cat /proc/[0-9]*/environ 2>/dev/null | tr '\\0' '\\n' \
             | grep -e '{MARKER}' -e '^CARGO_MANIFEST_DIR=' | cut -d= -f1 | sort -u"
        );
        let dir = env::temp_dir().join(format!("lambdaria-wall-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut program = command("sh", &[]);
        program.args(["-c", &script]);
        let outcome = crate::run::run_with_timeout(
            program,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_secs(30),
        );
        other.kill().unwrap();
        other.wait().unwrap();
        fs::remove_dir_all(&dir).unwrap();
        let crate::run::Outcome::Finished { stdout, .. } = outcome.unwrap() else {
            panic!("the script did not finish");
        };
        assert_eq!(stdout, "own=1\n");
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
