//! The shell runner (ADR 034, "Shell"): every `bash` example with an output
//! runs as `bash <file>` on the pinned bash 5.2, in a throwaway folder, and
//! must print its recorded output.
//!
//! How it runs depends on where (see `Sandbox`):
//!
//! - **CI** (`shell-examples` job): the tool is started as root with
//!   `LAMBDARIA_SHELL_USER=dev`. Each example runs under `unshare --net`
//!   (only loopback exists), and `setpriv` drops to the unprivileged user
//!   before `bash` starts. Root is used only to set that up.
//! - **Locally:** never as root. As the current user, with the network
//!   namespace if `unshare --net --map-current-user` is allowed, and
//!   otherwise with a warning that the run is not sandboxed.
//!
//! Either way the example runs in a fresh `mktemp -d` folder that is its
//! `HOME` and working folder, with an empty environment except for a fixed
//! few variables, `umask 022`, in its own process group (killed after the
//! run or at the timeout), and the folder is removed afterwards. Before the
//! output is compared, the folder's path, the user and group names, their
//! numeric ids and the host name are replaced by fixed values (`Identity`).
//!
//! The pure helpers are unit-tested below; the runs are covered by the
//! `shell_...` tests of `tests/run.rs`, which need Linux, bash 5.2 and
//! `unshare`.

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::os::unix::fs::chown;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use crate::error::RunError;

use super::{Example, Outcome, POLL, Reading, Runner, RunnerKind, Verdict, judge, normalize};

/// The bash release the outputs are recorded with (Ubuntu 24.04's).
pub const BASH_RELEASE: &str = "5.2";

/// The environment variable that lets the tool run as root, only to drop to
/// the unprivileged user it names. Set only by the `shell-examples` job.
pub const SANDBOX_USER_VAR: &str = "LAMBDARIA_SHELL_USER";

/// What the example's folder is shown as in a recorded output.
pub const LAB: &str = "/home/dev/lab";
/// What the user and group names are shown as.
pub const USER: &str = "dev";
/// What the numeric user and group ids are shown as.
pub const ID: &str = "1000";
/// What the host name is shown as.
pub const HOST: &str = "server";

/// The `PATH` an example sees: the system's programs only.
const PATH: &str = "/usr/local/bin:/usr/bin:/bin";

/// Sets the file-creation mask, then becomes `bash <file>` (`$0` is the
/// file name), so the example runs as exactly `bash <file>`.
const UMASK_THEN_RUN: &str = "umask 022 && exec bash --noprofile --norc \"$0\"";

/// How the shell examples run on this machine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sandbox {
    /// Started as root with the CI opt-in: `unshare --net`, then `setpriv`
    /// drops to `user`.
    Isolated { user: String },
    /// As the current, unprivileged user. `no_network` says whether
    /// `unshare --net --map-current-user` works here.
    Local { no_network: bool },
}

impl Sandbox {
    /// Decides how to run here, or refuses: as root without the opt-in, or
    /// with the opt-in but not as root, or when the opt-in's user is root
    /// or its network namespace cannot be made.
    pub fn detect() -> Result<Sandbox, RunError> {
        let opt_in = env::var(SANDBOX_USER_VAR).ok();
        let root = text_of("id", &["-u"])? == "0";
        // Book ch. 9 (error handling): `?` hands each failure back to the
        // caller as it is; the `match` below only adds the checks that need
        // the machine.
        match choose(root, opt_in.as_deref())? {
            Choice::Isolated(user) => {
                if text_of("id", &["-u", &user])? == "0" {
                    return Err(RunError::ShellSandbox(format!(
                        "{SANDBOX_USER_VAR}={user} names root; it must name an unprivileged user"
                    )));
                }
                if !succeeds("unshare", &["--net", "true"]) {
                    return Err(RunError::ShellSandbox(
                        "`unshare --net` failed as root, so the examples would reach the network"
                            .to_string(),
                    ));
                }
                Ok(Sandbox::Isolated { user })
            }
            Choice::Local => Ok(Sandbox::Local {
                no_network: succeeds("unshare", &["--net", "--map-current-user", "true"]),
            }),
        }
    }

    /// The warning a run prints when it is not sandboxed.
    pub fn warning(&self) -> Option<String> {
        match self {
            Sandbox::Local { no_network: false } => Some(
                "shell examples are not sandboxed: `unshare --net` is not allowed here, so they can reach the network (they still run as you, in a throwaway folder)".to_string(),
            ),
            _ => None,
        }
    }
}

/// What `choose` decided, before the checks that need the machine.
#[derive(Debug, PartialEq, Eq)]
enum Choice {
    Isolated(String),
    Local,
}

/// Root runs only with the opt-in (to drop to its user), and the opt-in
/// works only as root (nobody else can switch user).
fn choose(root: bool, opt_in: Option<&str>) -> Result<Choice, RunError> {
    let opt_in = opt_in.filter(|user| !user.is_empty());
    match (root, opt_in) {
        (true, Some(user)) => Ok(Choice::Isolated(user.to_string())),
        (true, None) => Err(RunError::ShellSandbox(format!(
            "refusing to run shell examples as root; run as a normal user (only a throwaway CI machine sets {SANDBOX_USER_VAR} to drop to an unprivileged user)"
        ))),
        (false, Some(_)) => Err(RunError::ShellSandbox(format!(
            "{SANDBOX_USER_VAR} is set, but switching to that user needs root; unset it to run as yourself"
        ))),
        (false, None) => Ok(Choice::Local),
    }
}

/// Who runs the examples and where, as the output shows it, for
/// `normalize_output`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Identity {
    pub user: String,
    pub group: String,
    pub uid: String,
    pub gid: String,
    pub host: String,
}

impl Identity {
    /// The identity of the user the examples run as under `sandbox`.
    fn of(sandbox: &Sandbox) -> Result<Identity, RunError> {
        // `id -un dev` names the given user; `id -un` the current one.
        let user: Vec<&str> = match sandbox {
            Sandbox::Isolated { user } => vec![user.as_str()],
            Sandbox::Local { .. } => vec![],
        };
        let id = |flag: &str| {
            let mut args = vec![flag];
            args.extend(&user);
            text_of("id", &args)
        };
        Ok(Identity {
            user: id("-un")?,
            group: id("-gn")?,
            uid: id("-u")?,
            gid: id("-g")?,
            host: text_of("hostname", &[])?,
        })
    }

    /// `text` with the example's folder (any of `folders`) shown as `LAB`,
    /// and the user, group, ids and host as `USER`, `ID` and `HOST`. Names
    /// and ids are replaced only as whole words, so `10010` keeps its
    /// digits when the uid is `1001`.
    pub fn normalize_output(&self, text: &str, folders: &[&str]) -> String {
        // Book ch. 13 (iterators): `fold` threads the text through each
        // replacement in turn. The folders go first (they may contain the
        // user name); `filter` drops what is empty or already the shown
        // value, so nothing is replaced for nothing.
        let text = folders
            .iter()
            .filter(|folder| !folder.is_empty())
            .fold(text.to_string(), |text, folder| text.replace(folder, LAB));
        [
            (&self.user, USER),
            (&self.group, USER),
            (&self.uid, ID),
            (&self.gid, ID),
            (&self.host, HOST),
        ]
        .into_iter()
        .filter(|(from, to)| !from.is_empty() && from.as_str() != *to)
        .fold(text, |text, (from, to)| replace_word(&text, from, to))
    }
}

/// `text` with every whole-word `word` replaced by `with`: a match next to
/// a letter, a digit or `_` is part of a longer word and stays.
pub fn replace_word(text: &str, word: &str, with: &str) -> String {
    let in_word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut copied = 0;
    for (start, _) in text.match_indices(word) {
        let end = start + word.len();
        let before = text[..start].chars().next_back();
        let after = text[end..].chars().next();
        if before.is_some_and(in_word) || after.is_some_and(in_word) {
            continue;
        }
        out.push_str(&text[copied..start]);
        out.push_str(with);
        copied = end;
    }
    out.push_str(&text[copied..]);
    out
}

/// Checks that an example's `command` is `bash <file>`, the only command
/// the runner runs, and that its file name stays in its folder.
pub fn check_command(command: Option<&str>, file_name: &str) -> Result<(), RunError> {
    let plain = !file_name.is_empty()
        && file_name != "."
        && file_name != ".."
        && !file_name.contains(['/', '\0']);
    if !plain {
        return Err(RunError::BadShellFileName(file_name.to_string()));
    }
    match command {
        None => Ok(()),
        Some(command) if command.strip_prefix("bash ") == Some(file_name) => Ok(()),
        Some(command) => Err(RunError::BadShellCommand {
            command: command.to_string(),
            file: file_name.to_string(),
        }),
    }
}

/// The `major.minor` of `bash --version`'s first line
/// (`GNU bash, version 5.2.21(1)-release (x86_64-pc-linux-gnu)`).
pub fn bash_release(version: &str) -> Option<String> {
    let rest = version.lines().next()?.split("version ").nth(1)?;
    let mut parts = rest.split('.');
    let major = parts.next()?;
    let minor: String = parts
        .next()?
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    (!major.is_empty() && !minor.is_empty()).then(|| format!("{major}.{minor}"))
}

/// The environment an example sees, and nothing else (`env -i`).
// Book ch. 8 (collections, strings): a `BTreeMap` from variable name to
// value; the names are fixed `&'static str`s, the values owned `String`s
// built for this run (the folder, the user).
pub fn environment(home: &Path, user: &str) -> BTreeMap<&'static str, String> {
    BTreeMap::from([
        ("HOME", home.display().to_string()),
        ("USER", user.to_string()),
        ("LOGNAME", user.to_string()),
        ("LC_ALL", "C.UTF-8".to_string()),
        ("TZ", "UTC".to_string()),
        ("PATH", PATH.to_string()),
    ])
}

/// The command that runs `file` in `lab` under `sandbox`, as `user`.
pub fn command(sandbox: &Sandbox, lab: &Path, file: &str, user: &str) -> Command {
    // Book ch. 8 (strings): the wrapper's arguments are `String`s built
    // here, borrowed as `&str` for `args`, so one list serves every mode.
    let bash = ["bash", "--noprofile", "--norc", "-c", UMASK_THEN_RUN, file];
    let mut command = match sandbox {
        Sandbox::Isolated { user } => {
            let mut command = Command::new("unshare");
            command.args(["--net", "--", "setpriv", "--reuid", user, "--regid", user]);
            command.args(["--init-groups", "--"]);
            command
        }
        Sandbox::Local { no_network: true } => {
            let mut command = Command::new("unshare");
            command.args(["--net", "--map-current-user", "--"]);
            command
        }
        Sandbox::Local { no_network: false } => Command::new(bash[0]),
    };
    let rest = match sandbox {
        Sandbox::Local { no_network: false } => &bash[1..],
        _ => &bash[..],
    };
    command
        .args(rest)
        .env_clear()
        .envs(environment(lab, user))
        .current_dir(lab);
    command
}

/// Runs `command` in a process group of its own, with stdout and stderr
/// both going to `output` (in the order they were written, as a terminal
/// shows them), and stops the whole group after `timeout`. Whatever is
/// still running when the command ends (a background job) is killed too.
pub fn run_in_group(
    mut command: Command,
    output: &Path,
    timeout: Duration,
) -> Result<Outcome, RunError> {
    let out = File::create(output).map_err(|err| RunError::io(output, &err))?;
    let err = out.try_clone().map_err(|err| RunError::io(output, &err))?;
    let program = command.get_program().to_string_lossy().into_owned();
    let spawn_error = |err: std::io::Error| RunError::Spawn {
        program: program.clone(),
        message: err.to_string(),
    };
    // Book ch. 16 (processes and threads): the example is another process,
    // not a thread of ours. `process_group(0)` makes it the leader of a new
    // process group, and everything it starts joins that group, so one
    // `kill` of the group reaches the background jobs too. The timeout is
    // this thread's own clock, polled with `try_wait`, as in
    // `run_with_timeout`.
    let mut child = command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(out)
        .stderr(err)
        .spawn()
        .map_err(spawn_error)?;
    let group = child.id();
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(spawn_error)? {
            break Some(status);
        }
        if started.elapsed() >= timeout {
            break None;
        }
        thread::sleep(POLL);
    };
    kill_group(group);
    let Some(status) = status else {
        // Ignored on purpose: the group was just killed.
        let _ = child.wait();
        return Ok(Outcome::TimedOut);
    };
    let text = fs::read(output)
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .map_err(|err| RunError::io(output, &err))?;
    Ok(Outcome::Finished {
        code: status.code(),
        stdout: text,
        stderr: String::new(),
    })
}

/// Kills every process of the group `group` with `SIGKILL`. A group with
/// nobody left is fine: `kill` then fails, and that is ignored.
fn kill_group(group: u32) {
    let _ = Command::new("kill")
        .args(["-s", "KILL", "--", &format!("-{group}")])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// The trimmed stdout of `program args`, or why it failed.
fn text_of(program: &str, args: &[&str]) -> Result<String, RunError> {
    let output = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|err| RunError::Spawn {
            program: program.to_string(),
            message: err.to_string(),
        })?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        Err(RunError::ShellSandbox(format!(
            "`{program} {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        )))
    }
}

/// Whether `program args` runs and exits 0, its output thrown away.
fn succeeds(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

/// A fresh `mktemp -d` folder under the system's temporary folder, owned by
/// the user the examples run as. Returns the folder as created and its
/// canonical path (on macOS `/var` is a link to `/private/var`, and `pwd`
/// prints the latter).
fn make_lab(setup: &Setup) -> Result<(PathBuf, PathBuf), RunError> {
    let template = env::temp_dir().join("lambdaria-shell.XXXXXXXX");
    let made = PathBuf::from(text_of("mktemp", &["-d", &template.to_string_lossy()])?);
    let lab = made
        .canonicalize()
        .map_err(|err| RunError::io(&made, &err))?;
    if let Sandbox::Isolated { .. } = setup.sandbox {
        hand_over(&lab, &setup.identity)?;
    }
    Ok((made, lab))
}

/// Gives `path` to the user the examples run as (the tool runs as root).
fn hand_over(path: &Path, identity: &Identity) -> Result<(), RunError> {
    let number = |id: &str| {
        id.parse::<u32>()
            .map_err(|_| RunError::ShellSandbox(format!("`{id}` is not a numeric id")))
    };
    chown(
        path,
        Some(number(&identity.uid)?),
        Some(number(&identity.gid)?),
    )
    .map_err(|err| RunError::io(path, &err))
}

/// Removes the example's folder, even if the example took its own
/// permissions away (`chmod 000 sub`).
fn remove_lab(lab: &Path) -> Result<(), RunError> {
    if fs::remove_dir_all(lab).is_ok() {
        return Ok(());
    }
    let _ = Command::new("chmod")
        .arg("-R")
        .arg("u+rwx")
        .arg(lab)
        .status();
    fs::remove_dir_all(lab).map_err(|err| RunError::io(lab, &err))
}

/// What `prepare` found out about this machine.
#[derive(Debug, Clone)]
struct Setup {
    sandbox: Sandbox,
    identity: Identity,
}

/// The runner of the `bash` examples. `prepare` decides the sandbox.
#[derive(Debug, Default)]
pub struct ShellRunner {
    setup: Option<Setup>,
}

impl ShellRunner {
    /// Runs one example in a fresh folder and returns how it ended.
    fn run_one(
        &self,
        setup: &Setup,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<(Outcome, Vec<String>), RunError> {
        let (made, lab) = make_lab(setup)?;
        let file = lab.join(&example.file_name);
        // The folder is removed whatever happens next, so the run's result
        // is kept until then.
        let result = fs::write(&file, &example.code)
            .map_err(|err| RunError::io(&file, &err))
            .and_then(|()| match setup.sandbox {
                Sandbox::Isolated { .. } => hand_over(&file, &setup.identity),
                Sandbox::Local { .. } => Ok(()),
            })
            .and_then(|()| {
                let command = command(
                    &setup.sandbox,
                    &lab,
                    &example.file_name,
                    &setup.identity.user,
                );
                run_in_group(command, &dir.join("output.txt"), timeout)
            });
        remove_lab(&lab)?;
        let folders = vec![lab.display().to_string(), made.display().to_string()];
        Ok((result?, folders))
    }
}

impl Runner for ShellRunner {
    fn kind(&self) -> RunnerKind {
        RunnerKind::Shell
    }

    /// Checks the sandbox and that `bash` (on the examples' `PATH`) is the
    /// pinned release.
    fn check_toolchain(&self) -> Result<(), RunError> {
        Sandbox::detect()?;
        let version = Command::new("bash")
            .arg("--version")
            .env("PATH", PATH)
            .stdin(Stdio::null())
            .output()
            .map_err(|err| RunError::ShellToolchain(format!("cannot start `bash` ({err})")))?;
        let text = String::from_utf8_lossy(&version.stdout);
        match bash_release(&text) {
            Some(release) if release == BASH_RELEASE => Ok(()),
            found => Err(RunError::ShellToolchain(format!(
                "the outputs are recorded with bash {BASH_RELEASE}, this machine has {} on {PATH}",
                found.unwrap_or_else(|| "an unknown bash".to_string())
            ))),
        }
    }

    /// Decides the sandbox and reads who the examples run as.
    fn prepare(&mut self, _examples: &[(usize, &Example)], _work: &Path) -> Result<(), RunError> {
        let sandbox = Sandbox::detect()?;
        let identity = Identity::of(&sandbox)?;
        self.setup = Some(Setup { sandbox, identity });
        Ok(())
    }

    fn run(
        &self,
        _index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        check_command(example.command.as_deref(), &example.file_name)?;
        let Some(setup) = &self.setup else {
            return Err(RunError::ShellSandbox(
                "the shell runner was not prepared".to_string(),
            ));
        };
        let (outcome, folders) = self.run_one(setup, example, dir, timeout)?;
        let folders: Vec<&str> = folders.iter().map(String::as_str).collect();
        Ok(judge(
            outcome,
            &example.expected,
            example.varies.as_deref(),
            |code, output, _| Reading {
                actual: normalize(&setup.identity.normalize_output(output, &folders)),
                // A terminal shows only the text, so the text is what must
                // match; how the script ended does not change the output.
                ends_as_recorded: true,
                clean: code == Some(0),
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_command_must_start_with_bash() {
        assert_eq!(check_command(None, "pipes.sh"), Ok(()));
        assert_eq!(check_command(Some("bash pipes.sh"), "pipes.sh"), Ok(()));
        for command in [
            "sh pipes.sh",
            "pipes.sh",
            "bash other.sh",
            "bash pipes.sh -x",
            "bash",
        ] {
            assert_eq!(
                check_command(Some(command), "pipes.sh"),
                Err(RunError::BadShellCommand {
                    command: command.to_string(),
                    file: "pipes.sh".to_string()
                }),
                "{command}"
            );
        }
        for name in ["", ".", "..", "../x.sh", "a/b.sh"] {
            assert_eq!(
                check_command(None, name),
                Err(RunError::BadShellFileName(name.to_string()))
            );
        }
    }

    #[test]
    fn work_dir_and_user_are_normalized() {
        let identity = Identity {
            user: "runner".to_string(),
            group: "docker".to_string(),
            uid: "1001".to_string(),
            gid: "118".to_string(),
            host: "fv-az17".to_string(),
        };
        let text = "/tmp/lambdaria-shell.Ab12/notes.txt\n\
                    /private/tmp/lambdaria-shell.Ab12\n\
                    600 runner docker\n\
                    uid=1001(runner) gid=118(docker)\n\
                    fv-az17\n\
                    10010 runners 1180";
        let folders = [
            "/private/tmp/lambdaria-shell.Ab12",
            "/tmp/lambdaria-shell.Ab12",
        ];
        assert_eq!(
            identity.normalize_output(text, &folders),
            "/home/dev/lab/notes.txt\n\
             /home/dev/lab\n\
             600 dev dev\n\
             uid=1000(dev) gid=1000(dev)\n\
             server\n\
             10010 runners 1180"
        );
        // Values that already read as the shown ones change nothing.
        let ci = Identity {
            user: "dev".to_string(),
            group: "dev".to_string(),
            uid: "1000".to_string(),
            gid: "1000".to_string(),
            host: String::new(),
        };
        assert_eq!(ci.normalize_output("dev 1000", &[""]), "dev 1000");
    }

    #[test]
    fn whole_words_only() {
        assert_eq!(
            replace_word("ana anabel _ana ana.", "ana", "dev"),
            "dev anabel _ana dev."
        );
        assert_eq!(replace_word("", "ana", "dev"), "");
    }

    #[test]
    fn root_needs_the_ci_opt_in() {
        assert!(matches!(choose(true, None), Err(RunError::ShellSandbox(_))));
        assert!(matches!(
            choose(true, Some("")),
            Err(RunError::ShellSandbox(_))
        ));
        assert_eq!(
            choose(true, Some("dev")),
            Ok(Choice::Isolated("dev".to_string()))
        );
        assert!(matches!(
            choose(false, Some("dev")),
            Err(RunError::ShellSandbox(_))
        ));
        assert_eq!(choose(false, None), Ok(Choice::Local));
        assert_eq!(
            Sandbox::Isolated {
                user: "dev".to_string()
            }
            .warning(),
            None
        );
        assert_eq!(Sandbox::Local { no_network: true }.warning(), None);
        assert!(Sandbox::Local { no_network: false }.warning().is_some());
    }

    #[test]
    fn bash_release_is_read_from_its_version_line() {
        let ubuntu = "GNU bash, version 5.2.21(1)-release (x86_64-pc-linux-gnu)\nCopyright";
        assert_eq!(bash_release(ubuntu), Some("5.2".to_string()));
        let mac = "GNU bash, version 3.2.57(1)-release (arm64-apple-darwin24)";
        assert_eq!(bash_release(mac), Some("3.2".to_string()));
        assert_eq!(bash_release("zsh 5.9"), None);
    }

    #[test]
    fn the_environment_is_only_the_fixed_variables() {
        let env = environment(Path::new("/tmp/lab"), "dev");
        let names: Vec<&str> = env.keys().copied().collect();
        assert_eq!(names, ["HOME", "LC_ALL", "LOGNAME", "PATH", "TZ", "USER"]);
        assert_eq!(env["HOME"], "/tmp/lab");
        assert_eq!(env["PATH"], "/usr/local/bin:/usr/bin:/bin");
    }

    #[test]
    fn ci_drops_to_the_user_inside_a_network_namespace() {
        let sandbox = Sandbox::Isolated {
            user: "dev".to_string(),
        };
        let command = command(&sandbox, Path::new("/tmp/lab"), "a.sh", "dev");
        assert_eq!(command.get_program(), "unshare");
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "--net",
                "--",
                "setpriv",
                "--reuid",
                "dev",
                "--regid",
                "dev",
                "--init-groups",
                "--",
                "bash",
                "--noprofile",
                "--norc",
                "-c",
                UMASK_THEN_RUN,
                "a.sh"
            ]
        );
        assert_eq!(command.get_current_dir(), Some(Path::new("/tmp/lab")));
        let local = super::command(
            &Sandbox::Local { no_network: false },
            Path::new("/tmp/lab"),
            "a.sh",
            "ana",
        );
        assert_eq!(local.get_program(), "bash");
        assert_eq!(local.get_args().next().unwrap(), "--noprofile");
    }
}
