//! The real outputs check (`lambdaria-content run-examples`, ADR 017): runs
//! every Java example that has an `output` block with `java --source 21`
//! and compares what it prints with the recorded output, as the Atlas
//! `tools/conferir-java.js` does.
//!
//! The examples' Maven `deps` are fetched once, before the first run, with
//! one generated `pom.xml`. The pure helpers (`normalize`, `classpath`,
//! `jvm_options`, ...) are unit-tested below; the runs themselves are
//! covered by `tests/run.rs`, which needs a JDK 25 (running the examples
//! with `--source 21`).
//!
//! An example listed in `run-examples-varies.toml` (see `varies.rs`) is run
//! the same way, but only has to finish cleanly: its output is not compared.

use std::collections::BTreeSet;
use std::env;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use lambdaria_shared::content::Lang;

use crate::error::RunError;
use crate::lesson::{ContentTree, FileRole};

/// How long one example may run before it is stopped and reported.
pub const TIMEOUT: Duration = Duration::from_secs(30);

/// The Java version the outputs are recorded with (spec 7.1).
pub const JAVA_SOURCE: &str = "21";

/// The Maven plugin that copies the jars, pinned so a run does not depend
/// on whatever version is newest that day.
const DEPENDENCY_PLUGIN: &str = "3.8.1";

/// How often the wait loop checks whether the program has finished.
const POLL: Duration = Duration::from_millis(10);

/// One Java code block of a lesson with its recorded output.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    /// The lesson file (`pt.md` or `en.md`).
    pub path: PathBuf,
    /// The master, `<track>/<island>/<NN>-<master-id>`.
    pub master: String,
    /// The line of the code block's opening fence.
    pub line: usize,
    /// The file name the code is written to, such as `Rtt.java`.
    pub file_name: String,
    pub code: String,
    /// The `output` block as written in the lesson.
    pub expected: String,
    /// Maven coordinates `group:artifact:version` for the classpath.
    pub deps: Vec<String>,
    /// JVM options from the shown command, such as `-Dname=value`.
    pub jvm_options: Vec<String>,
    /// Why the output varies by machine, when the example is listed in
    /// `run-examples-varies.toml`; `None` compares the output.
    pub varies: Option<String>,
}

/// What came out of running one example.
#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Match,
    /// The normalized output differs from the recorded one.
    Mismatch {
        /// The exit code; `None` if the program was killed by a signal.
        code: Option<i32>,
        expected: String,
        actual: String,
        /// The program's stderr, to explain a compile error or a crash.
        stderr: String,
    },
    /// The code does not compile with `--source 21`, but run at the
    /// level of the JDK in use it prints the recorded output: a warning,
    /// as in `conferir-java.js` (the example needs a newer Java).
    NeedsNewerJava,
    /// The program ran longer than `TIMEOUT` and was stopped.
    TimedOut,
    /// A listed example whose output varies by machine finished cleanly;
    /// its output was not compared. A warning.
    Varies {
        reason: String,
    },
}

impl Verdict {
    /// Whether this verdict fails the check. `NeedsNewerJava` and `Varies`
    /// are only warnings.
    pub fn fails(&self) -> bool {
        matches!(self, Verdict::Mismatch { .. } | Verdict::TimedOut)
    }
}

/// How a program run with `run_with_timeout` ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Finished {
        code: Option<i32>,
        stdout: String,
        stderr: String,
    },
    TimedOut,
}

/// A Maven coordinate `group:artifact:version`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Dep {
    pub group: String,
    pub artifact: String,
    pub version: String,
}

impl Dep {
    /// Parses `group:artifact:version`. Each part may use only letters,
    /// digits, `.`, `-` and `_`, so it can go into the `pom.xml` and into a
    /// path as it is.
    pub fn parse(coordinate: &str) -> Result<Dep, RunError> {
        let valid = |part: &str| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        };
        let parts: Vec<&str> = coordinate.split(':').collect();
        match parts.as_slice() {
            [group, artifact, version] if [group, artifact, version].iter().all(|p| valid(p)) => {
                Ok(Dep {
                    group: group.to_string(),
                    artifact: artifact.to_string(),
                    version: version.to_string(),
                })
            }
            _ => Err(RunError::BadDep(coordinate.to_string())),
        }
    }

    /// Where the fetch puts this dependency's jar under `lib`. Each
    /// coordinate gets its own folder, so two versions of the same artifact
    /// (the examples use several Spring versions) never overwrite each other.
    pub fn jar(&self, lib: &Path) -> PathBuf {
        lib.join(&self.group)
            .join(&self.artifact)
            .join(&self.version)
            .join(format!("{}-{}.jar", self.artifact, self.version))
    }
}

/// Drops carriage returns, trailing whitespace on each line and trailing
/// newlines: the comparison of `conferir-java.js`.
pub fn normalize(text: &str) -> String {
    let text = text.replace('\r', "");
    let lines: Vec<&str> = text.split('\n').map(str::trim_end).collect();
    lines.join("\n").trim_end_matches('\n').to_string()
}

/// Whether the recorded output shows an exception, in which case stderr is
/// part of the output. The same loose test as `conferir-java.js`.
pub fn shows_exception(expected: &str) -> bool {
    expected.contains("Exception") || expected.contains("at ")
}

/// The normalized output of a run: stdout, plus stderr when the recorded
/// output shows an exception.
pub fn actual_output(stdout: &str, stderr: &str, expected: &str) -> String {
    if shows_exception(expected) {
        normalize(&format!("{stdout}{stderr}"))
    } else {
        normalize(stdout)
    }
}

/// The jars of `deps` under `lib`, in order: the example's classpath.
pub fn classpath(deps: &[String], lib: &Path) -> Result<Vec<PathBuf>, RunError> {
    // Book ch. 9 (error handling): collecting an iterator of `Result`s into
    // a `Result<Vec<_>, _>` stops at the first `Err` and returns it.
    deps.iter()
        .map(|coordinate| Dep::parse(coordinate).map(|dep| dep.jar(lib)))
        .collect()
}

/// The JVM options of a shown command, such as
/// `java -Dname=value Main.java` → `["-Dname=value"]`. The classpath option
/// is left out: the check builds its own from `deps`.
pub fn jvm_options(command: &str) -> Vec<String> {
    let mut options = Vec::new();
    let mut words = command
        .split_whitespace()
        .skip_while(|word| *word != "java");
    words.next(); // `java` itself
    while let Some(word) = words.next() {
        if word.ends_with(".java") {
            break;
        }
        if matches!(word, "-cp" | "-classpath" | "--class-path") {
            words.next(); // its value
        } else if word.starts_with('-') {
            options.push(word.to_string());
        }
    }
    options
}

/// The Java examples with an output of `lang`, in tree order. `only` keeps
/// one island, named by its key (`java/jvm`) or its id (`jvm`).
pub fn collect(tree: &ContentTree, lang: Lang, only: Option<&str>) -> Vec<Example> {
    let mut examples = Vec::new();
    let islands = tree.tracks.iter().flat_map(|track| &track.islands);
    for island in islands.filter(|island| match only {
        Some(only) => island.key() == only || island.meta.id == only,
        None => true,
    }) {
        for master in &island.masters {
            let Some(lesson) = master.lessons.get(&lang) else {
                continue;
            };
            // `check` makes sure the lesson's chapters and files match
            // `meta.toml` one to one, so zipping them pairs each file with
            // its neutral data.
            for (chapter_meta, chapter) in master.meta.chapters.iter().zip(&lesson.chapters) {
                for (file_meta, file) in chapter_meta.files.iter().zip(&chapter.files) {
                    if file.role != FileRole::Example {
                        continue;
                    }
                    for block in file.body.iter().filter(|block| block.lang == "java") {
                        let Some(expected) = &block.output else {
                            continue;
                        };
                        examples.push(Example {
                            path: lesson.path.clone(),
                            master: format!("{}/{}", island.key(), master.folder()),
                            line: block.line,
                            file_name: java_file_name(&file.name),
                            code: block.code.clone(),
                            expected: expected.clone(),
                            deps: file_meta.deps.clone(),
                            jvm_options: file_meta
                                .command
                                .as_deref()
                                .map(jvm_options)
                                .unwrap_or_default(),
                            varies: None,
                        });
                    }
                }
            }
        }
    }
    examples
}

/// The file name to write the code to: the IDE file name, or `Main.java`
/// when that name is not a `.java` file (the source launcher needs one).
fn java_file_name(name: &str) -> String {
    if name.ends_with(".java") {
        name.to_string()
    } else {
        "Main.java".to_string()
    }
}

/// The `java` program: `$JAVA_HOME/bin/java` when `JAVA_HOME` is set,
/// otherwise `java` from the `PATH`.
pub fn java_program() -> PathBuf {
    match env::var_os("JAVA_HOME") {
        Some(home) => Path::new(&home).join("bin").join("java"),
        None => PathBuf::from("java"),
    }
}

/// A `pom.xml` whose `dependency:copy` goal copies each of `deps` into its
/// own folder under `lib/` (see `Dep::jar`). Only the listed jars are
/// copied, not their own dependencies: each example lists its full
/// classpath, as in the Atlas.
pub fn pom(deps: &BTreeSet<Dep>) -> String {
    let mut items = String::new();
    for dep in deps {
        items.push_str(&format!(
            "        <artifactItem>
          <groupId>{group}</groupId>
          <artifactId>{artifact}</artifactId>
          <version>{version}</version>
          <outputDirectory>${{project.basedir}}/lib/{group}/{artifact}/{version}</outputDirectory>
        </artifactItem>
",
            group = dep.group,
            artifact = dep.artifact,
            version = dep.version,
        ));
    }
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!-- Generated by `lambdaria-content run-examples`; do not edit. -->
<project xmlns="http://maven.apache.org/POM/4.0.0">
  <modelVersion>4.0.0</modelVersion>
  <groupId>lambdaria</groupId>
  <artifactId>run-examples</artifactId>
  <version>0</version>
  <packaging>pom</packaging>
  <build>
    <plugins>
      <plugin>
        <groupId>org.apache.maven.plugins</groupId>
        <artifactId>maven-dependency-plugin</artifactId>
        <version>{DEPENDENCY_PLUGIN}</version>
        <configuration>
          <artifactItems>
{items}          </artifactItems>
        </configuration>
      </plugin>
    </plugins>
  </build>
</project>
"#
    )
}

/// Writes the `pom.xml` for every dependency of `examples` into `work` and
/// runs Maven once to copy the jars into `work/lib`. Returns `work/lib`.
pub fn fetch_deps(examples: &[Example], work: &Path) -> Result<PathBuf, RunError> {
    // Book ch. 8 (collections): a `BTreeSet` drops the coordinates that
    // several examples share and keeps the rest sorted, so the same content
    // always gives the same `pom.xml`.
    let mut deps = BTreeSet::new();
    for example in examples {
        for coordinate in &example.deps {
            deps.insert(Dep::parse(coordinate)?);
        }
    }
    let lib = work.join("lib");
    if deps.is_empty() {
        return Ok(lib);
    }
    let pom_path = work.join("pom.xml");
    fs::write(&pom_path, pom(&deps)).map_err(|err| RunError::io(&pom_path, &err))?;
    // Book ch. 12 (an I/O project): `Command::output` runs the program to
    // the end and collects its exit status, stdout and stderr.
    let output = Command::new("mvn")
        .args(["-q", "-B", "-f"])
        .arg(&pom_path)
        .arg("dependency:copy")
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
    for dep in &deps {
        let jar = dep.jar(&lib);
        if !jar.is_file() {
            return Err(RunError::MissingJar(jar));
        }
    }
    Ok(lib)
}

/// Runs `command` with its stdout and stderr going to the files `stdout`
/// and `stderr`, and stops it after `timeout`.
///
/// Writing to files instead of pipes means nobody has to read while the
/// program runs (a full pipe would block it), so a simple wait loop on this
/// one thread is enough: no extra thread is needed for the timeout.
pub fn run_with_timeout(
    mut command: Command,
    stdout: &Path,
    stderr: &Path,
    timeout: Duration,
) -> Result<Outcome, RunError> {
    let out_file = File::create(stdout).map_err(|err| RunError::io(stdout, &err))?;
    let err_file = File::create(stderr).map_err(|err| RunError::io(stderr, &err))?;
    let program = command.get_program().to_string_lossy().into_owned();
    let mut child = command
        .stdin(Stdio::null())
        .stdout(out_file)
        .stderr(err_file)
        .spawn()
        .map_err(|err| RunError::Spawn {
            program: program.clone(),
            message: err.to_string(),
        })?;
    let started = Instant::now();
    let status = loop {
        // `try_wait` returns at once: `Some(status)` if the program has
        // ended, `None` if it is still running.
        let finished = child.try_wait().map_err(|err| RunError::Spawn {
            program: program.clone(),
            message: err.to_string(),
        })?;
        if let Some(status) = finished {
            break status;
        }
        if started.elapsed() >= timeout {
            // Ignoring these results is deliberate: the program may have
            // ended between the check and the kill, which is fine.
            let _ = child.kill();
            let _ = child.wait();
            return Ok(Outcome::TimedOut);
        }
        thread::sleep(POLL);
    };
    let read = |path: &Path| {
        fs::read(path)
            .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
            .map_err(|err| RunError::io(path, &err))
    };
    Ok(Outcome::Finished {
        code: status.code(),
        stdout: read(stdout)?,
        stderr: read(stderr)?,
    })
}

/// Whether a failed run is a compile error rather than an exception: the
/// test `conferir-java.js` uses to retry without `--source 21`.
pub fn is_compile_error(code: Option<i32>, stderr: &str) -> bool {
    code != Some(0)
        && (stderr.contains("error:") || stderr.contains("erro:"))
        && !stderr.contains("Exception")
}

/// Runs one example in `dir` (a fresh folder), with the jars under `lib`,
/// and compares its output with the recorded one.
///
/// As in `conferir-java.js`, an example that does not compile with
/// `--source 21` is run once more at the JDK's own level; if that matches,
/// the verdict is the warning `NeedsNewerJava`.
pub fn run_example(
    java: &Path,
    example: &Example,
    lib: &Path,
    dir: &Path,
    timeout: Duration,
) -> Result<Verdict, RunError> {
    let src = dir.join("src");
    fs::create_dir_all(&src).map_err(|err| RunError::io(&src, &err))?;
    let file = src.join(&example.file_name);
    fs::write(&file, &example.code).map_err(|err| RunError::io(&file, &err))?;

    let jars = classpath(&example.deps, lib)?;
    let classpath = if jars.is_empty() {
        None
    } else {
        Some(env::join_paths(&jars).map_err(|err| RunError::BadDep(err.to_string()))?)
    };
    // Book ch. 13 (closures): `java_run` captures what both runs share and
    // takes only what differs, the `--source` option.
    let java_run = |source: Option<&str>| -> Result<Verdict, RunError> {
        let mut command = Command::new(java);
        if let Some(classpath) = &classpath {
            command.arg("-cp").arg(classpath);
        }
        command.args(&example.jvm_options);
        if let Some(source) = source {
            command.args(["--source", source]);
        }
        command.arg(&example.file_name).current_dir(&src);
        // The output files sit next to `src/`, not in it, so an example that
        // lists its own folder does not see them.
        let outcome = run_with_timeout(
            command,
            &dir.join("stdout.txt"),
            &dir.join("stderr.txt"),
            timeout,
        )?;
        Ok(judge(outcome, &example.expected, example.varies.as_deref()))
    };
    let verdict = java_run(Some(JAVA_SOURCE))?;
    if let Verdict::Mismatch { code, stderr, .. } = &verdict
        && is_compile_error(*code, stderr)
        && matches!(java_run(None)?, Verdict::Match | Verdict::Varies { .. })
    {
        return Ok(Verdict::NeedsNewerJava);
    }
    Ok(verdict)
}

/// The class of the uncaught exception a program ended with, read from the
/// JVM's line `Exception in thread "main" java.net.ConnectException: ...`.
/// `None` when no such line is there (an exception the program catches and
/// prints is not one).
pub fn uncaught_exception(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|line| line.strip_prefix("Exception in thread \"main\" "))
        .and_then(|rest| rest.split([':', ' ']).next())
        .filter(|class| !class.is_empty())
}

/// Whether a finished run ended cleanly: exit code 0 and no exception. The
/// one exception is a recorded output that ends with an uncaught exception
/// (the exception is the point of the example): then the run must end with
/// an uncaught exception of the same class. An exception the program catches
/// and prints does not allow any other end, and neither does a compile error.
pub fn finished_cleanly(code: Option<i32>, stderr: &str, recorded: &str) -> bool {
    match uncaught_exception(recorded) {
        Some(class) => uncaught_exception(stderr) == Some(class),
        None => code == Some(0) && !stderr.contains("Exception"),
    }
}

/// Compares the outcome of a run with the recorded output. With a `varies`
/// reason the output is not compared: the run only has to finish cleanly.
pub fn judge(outcome: Outcome, recorded: &str, varies: Option<&str>) -> Verdict {
    match outcome {
        Outcome::TimedOut => Verdict::TimedOut,
        Outcome::Finished {
            code,
            stdout,
            stderr,
        } => {
            let expected = normalize(recorded);
            let actual = actual_output(&stdout, &stderr, recorded);
            // Book ch. 19 (patterns): a `match` guard (`if ...`) adds a
            // condition to an arm, and `Some(reason)` also binds the reason.
            // A listed example that did not finish cleanly falls through to
            // the last arm and fails, even if its output happens to match.
            match varies {
                Some(reason) if finished_cleanly(code, &stderr, recorded) => Verdict::Varies {
                    reason: reason.to_string(),
                },
                None if actual == expected => Verdict::Match,
                _ => Verdict::Mismatch {
                    code,
                    expected,
                    actual,
                    stderr,
                },
            }
        }
    }
}

/// Runs every example in a folder of its own under `work`, after fetching
/// the dependencies, and calls `on_result` after each one. `work` is
/// removed at the end.
// Book ch. 13 (closures): `on_result` is any closure the caller passes, so
// the command line can print progress while the run goes on and a test can
// just collect the verdicts.
pub fn run(
    examples: &[Example],
    java: &Path,
    work: &Path,
    mut on_result: impl FnMut(&Example, &Verdict),
) -> Result<(), RunError> {
    if work.exists() {
        fs::remove_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    }
    fs::create_dir_all(work).map_err(|err| RunError::io(work, &err))?;
    let lib = fetch_deps(examples, work)?;
    for (index, example) in examples.iter().enumerate() {
        let dir = work.join(format!("{index:04}"));
        let verdict = run_example(java, example, &lib, &dir, TIMEOUT)?;
        on_result(example, &verdict);
    }
    fs::remove_dir_all(work).map_err(|err| RunError::io(work, &err))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_trailing_whitespace() {
        assert_eq!(normalize("a  \r\nb\t\n\n\n"), "a\nb");
        assert_eq!(normalize("  keep leading\n"), "  keep leading");
        assert_eq!(normalize("a\n\n b"), "a\n\n b");
        assert_eq!(normalize(""), "");
        // stderr counts only when the recorded output shows an exception.
        assert_eq!(actual_output("out\n", "noise\n", "out"), "out");
        assert_eq!(
            actual_output("out\n", "Exception in thread \"main\"\n", "out\nException"),
            "out\nException in thread \"main\""
        );
    }

    #[test]
    fn builds_classpath_from_deps() {
        let lib = Path::new("lib");
        let deps = vec![
            "org.example:core-lib:1.2.3".to_string(),
            "org.example:core-lib:2.0".to_string(),
        ];
        assert_eq!(
            classpath(&deps, lib),
            Ok(vec![
                lib.join("org.example/core-lib/1.2.3/core-lib-1.2.3.jar"),
                lib.join("org.example/core-lib/2.0/core-lib-2.0.jar"),
            ])
        );
        assert_eq!(classpath(&[], lib), Ok(vec![]));
        for bad in ["only:two", "a:b:c:d", "a::1", "a:b:1 </version>"] {
            assert_eq!(
                classpath(&[bad.to_string()], lib),
                Err(RunError::BadDep(bad.to_string()))
            );
        }
        // Both versions get an item of their own in the generated pom.
        let set: BTreeSet<Dep> = deps.iter().map(|d| Dep::parse(d).unwrap()).collect();
        let pom = pom(&set);
        assert_eq!(pom.matches("<artifactItem>").count(), 2);
        assert!(pom.contains("<version>2.0</version>"));
    }

    #[test]
    fn compile_errors_are_told_from_exceptions() {
        assert!(is_compile_error(
            Some(1),
            "A.java:2: error: cannot find symbol"
        ));
        assert!(!is_compile_error(
            Some(0),
            "A.java:2: error: cannot find symbol"
        ));
        assert!(!is_compile_error(
            Some(1),
            "Exception in thread \"main\" java.lang.IllegalStateException: error: x"
        ));
    }

    #[test]
    fn reads_jvm_options_from_the_command() {
        assert_eq!(jvm_options("java Main.java"), Vec::<String>::new());
        assert_eq!(
            jvm_options("java -cp \"libs/*\" -Da=1 Main.java arg"),
            vec!["-Da=1".to_string()]
        );
        assert_eq!(jvm_options("bash run.sh"), Vec::<String>::new());
    }

    fn finished(code: i32, stdout: &str, stderr: &str) -> Outcome {
        Outcome::Finished {
            code: Some(code),
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
        }
    }

    #[test]
    fn varies_entry_skips_output_comparison() {
        let verdict = judge(finished(0, "~300 ms\n", ""), "~200 ms", Some("timing"));
        assert_eq!(
            verdict,
            Verdict::Varies {
                reason: "timing".to_string()
            }
        );
        assert!(!verdict.fails());
        // Not listed: the same run is a mismatch.
        assert!(judge(finished(0, "~300 ms\n", ""), "~200 ms", None).fails());
        // A recorded exception may still show up in a listed example.
        assert!(
            !judge(
                finished(
                    1,
                    "",
                    "Exception in thread \"main\" java.net.ConnectException: x\n"
                ),
                "Exception in thread \"main\" java.net.ConnectException: y",
                Some("OS message"),
            )
            .fails()
        );
    }

    #[test]
    fn varies_entry_still_must_run() {
        // A non-zero exit code fails, whatever the output.
        assert!(judge(finished(1, "~200 ms\n", ""), "~200 ms", Some("timing")).fails());
        // So does an exception the recorded output does not show.
        assert!(
            judge(
                finished(
                    0,
                    "~200 ms\n",
                    "Exception in thread \"t\" java.lang.Error\n"
                ),
                "~200 ms",
                Some("timing"),
            )
            .fails()
        );
        // And a timeout.
        assert_eq!(
            judge(Outcome::TimedOut, "~200 ms", Some("timing")),
            Verdict::TimedOut
        );
    }

    #[test]
    fn caught_exception_in_recorded_output_allows_no_bad_end() {
        // Recusa.java prints the message of an exception it catches.
        let recorded = "no ar: conectou\nfora do ar: ConnectException\nmsg: Connection refused";
        let out = "no ar: conectou\nfora do ar: ConnectException\nmsg: Connection refused\n";
        let listed = |outcome| judge(outcome, recorded, Some("OS message"));
        assert!(!listed(finished(0, out, "")).fails());
        // (a) `System.exit(3)` after the catch.
        assert!(listed(finished(3, out, "")).fails());
        // (b) An uncaught exception after the catch.
        assert!(
            listed(finished(
                1,
                out,
                "Exception in thread \"main\" java.lang.NullPointerException: x\n\tat Recusa.main(Recusa.java:20)\n"
            ))
            .fails()
        );
        // (c) A compile error.
        assert!(
            listed(finished(
                1,
                "",
                "Recusa.java:20: error: incompatible types: String cannot be converted to int\nerror: compilation failed\n"
            ))
            .fails()
        );
    }

    #[test]
    fn recorded_uncaught_exception_must_be_the_same_class() {
        let recorded = "Exception in thread \"main\" java.net.ConnectException: refused";
        let listed = |stderr: &str| judge(finished(1, "", stderr), recorded, Some("OS message"));
        assert!(!listed("Exception in thread \"main\" java.net.ConnectException: other\n").fails());
        assert!(listed("Exception in thread \"main\" java.lang.NullPointerException\n").fails());
        assert_eq!(
            uncaught_exception(recorded),
            Some("java.net.ConnectException")
        );
        assert_eq!(uncaught_exception("msg: ConnectException"), None);
    }

    // `sleep` is a Unix program; CI runs on Linux.
    #[cfg(unix)]
    #[test]
    fn timeout_is_reported() {
        let dir = env::temp_dir().join(format!("lambdaria-timeout-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut command = Command::new("sleep");
        command.arg("10");
        let started = Instant::now();
        let outcome = run_with_timeout(
            command,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_millis(200),
        );
        assert_eq!(outcome, Ok(Outcome::TimedOut));
        assert!(started.elapsed() < Duration::from_secs(5));

        let mut command = Command::new("echo");
        command.arg("done");
        let outcome = run_with_timeout(
            command,
            &dir.join("out"),
            &dir.join("err"),
            Duration::from_secs(10),
        );
        assert_eq!(
            outcome,
            Ok(Outcome::Finished {
                code: Some(0),
                stdout: "done\n".to_string(),
                stderr: String::new(),
            })
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
