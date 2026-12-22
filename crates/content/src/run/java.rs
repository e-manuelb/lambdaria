//! The Java runner (ADR 017): every Java example runs with
//! `java --source 21` on JDK 25, as the Atlas `tools/conferir-java.js` does.
//!
//! The examples' Maven `deps` are fetched once, before the first run, with
//! one generated `pom.xml`. The pure helpers (`classpath`, `jvm_options`,
//! `pom`, ...) are unit-tested below; the runs themselves are covered by
//! `tests/it/run.rs`, which needs a JDK 25 (running the examples with
//! `--source 21`).

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use lambdaria_shared::content::Track;

use super::Exit;
use super::RunnerKind;
use super::child;

use crate::error::RunError;

use super::{Example, Reading, Runner, Verdict, judge, normalize, run_with_timeout};

/// The Java version the outputs are recorded with (spec 7.1).
pub const JAVA_SOURCE: &str = "21";

/// The Maven plugin that copies the jars, pinned so a run does not depend
/// on whatever version is newest that day.
pub(crate) const DEPENDENCY_PLUGIN: &str = "3.8.1";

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

/// What the Java rules read from a finished run: the output as
/// `actual_output` gives it, compared whatever the exit code (as in
/// `conferir-java.js`), and `finished_cleanly` for a listed example.
pub fn read(code: Option<i32>, stdout: &str, stderr: &str, recorded: &str) -> Reading {
    Reading {
        actual: actual_output(stdout, stderr, recorded),
        ends_as_recorded: true,
        expected_exit: Exit::Any,
        clean: finished_cleanly(code, stderr, recorded),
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

/// The file name to write the code to: the IDE file name, or `Main.java`
/// when that name is not a `.java` file (the source launcher needs one).
pub fn file_name(name: &str) -> String {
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
pub fn fetch_deps(examples: &[&Example], work: &Path) -> Result<PathBuf, RunError> {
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
    let output = child::command("mvn", child::JVM)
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

/// Whether a failed run is a compile error rather than an exception: the
/// test `conferir-java.js` uses to retry without `--source 21`.
pub fn is_compile_error(code: Option<i32>, stderr: &str) -> bool {
    code != Some(0)
        && (stderr.contains("error:") || stderr.contains("erro:"))
        && !stderr.contains("Exception")
}

/// The Java runner: the `java` program and the folder of the fetched jars.
pub struct JavaRunner {
    java: PathBuf,
    lib: PathBuf,
}

impl Default for JavaRunner {
    /// The `java` of `java_program`; the jars folder is set by `prepare`.
    fn default() -> JavaRunner {
        JavaRunner {
            java: java_program(),
            lib: PathBuf::new(),
        }
    }
}

// Book ch. 10 (traits): `impl Runner for JavaRunner` gives the Java runner
// the methods the shared loop calls; the Java-only details (`jvm_options`,
// the `--source` retry) stay behind them.
impl Runner for JavaRunner {
    fn kind(&self) -> RunnerKind {
        RunnerKind::Track(Track::Java)
    }

    /// Runs `java -version`.
    fn check_toolchain(&self) -> Result<(), RunError> {
        let output = child::command(&self.java, child::JVM)
            .arg("-version")
            .stdin(Stdio::null())
            .output();
        match output {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(RunError::Toolchain {
                track: Track::Java,
                message: String::from_utf8_lossy(&output.stderr).trim().to_string(),
            }),
            Err(err) => Err(RunError::Toolchain {
                track: Track::Java,
                message: format!(
                    "cannot start `{}` ({err}); set JAVA_HOME to a JDK 25",
                    self.java.display()
                ),
            }),
        }
    }

    /// Fetches the Maven `deps` of `examples` once, into `work/lib`.
    fn prepare(&mut self, examples: &[(usize, &Example)], work: &Path) -> Result<(), RunError> {
        let examples: Vec<&Example> = examples.iter().map(|(_, example)| *example).collect();
        self.lib = fetch_deps(&examples, work)?;
        Ok(())
    }

    fn run(
        &self,
        _index: usize,
        example: &Example,
        dir: &Path,
        timeout: Duration,
    ) -> Result<Verdict, RunError> {
        run_example(&self.java, example, &self.lib, dir, timeout)
    }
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
    let options = example
        .command
        .as_deref()
        .map(jvm_options)
        .unwrap_or_default();
    // Book ch. 13 (closures): `java_run` captures what both runs share and
    // takes only what differs, the `--source` option.
    let java_run = |source: Option<&str>| -> Result<Verdict, RunError> {
        let mut command = child::command(java, child::JVM);
        if let Some(classpath) = &classpath {
            command.arg("-cp").arg(classpath);
        }
        command.args(&options);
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
        Ok(judge(
            outcome,
            &example.expected,
            example.varies.as_deref(),
            |code, stdout, stderr| read(code, stdout, stderr, &example.expected),
        ))
    };
    let verdict = java_run(Some(JAVA_SOURCE))?;
    // Book ch. 19 (patterns): `|` accepts either variant; both bind the
    // same names.
    if let Verdict::Mismatch { code, stderr, .. } | Verdict::DidNotFinish { code, stderr, .. } =
        &verdict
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::run::Outcome;

    /// `judge` for a Java example.
    fn judge(outcome: Outcome, recorded: &str, varies: Option<&str>) -> Verdict {
        super::judge(outcome, recorded, varies, |code, stdout, stderr| {
            read(code, stdout, stderr, recorded)
        })
    }

    #[test]
    fn stderr_counts_only_when_an_exception_is_recorded() {
        assert_eq!(actual_output("out\n", "noise\n", "out"), "out");
        assert_eq!(
            actual_output("out\n", "Exception in thread \"main\"\n", "out\nException"),
            "out\nException in thread \"main\""
        );
        // The exit code does not matter for a match, as in `conferir-java.js`.
        assert_eq!(judge(finished(1, "out\n", ""), "out", None), Verdict::Match);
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
}
