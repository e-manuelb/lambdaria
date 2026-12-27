//! `lambdaria-content`: the content tool for CI and contributors.
//!
//! ```text
//! lambdaria-content check <content-dir>
//! lambdaria-content stats <content-dir> [--json]
//! lambdaria-content stats --content <dir> --quiz <dir> [--json]
//! lambdaria-content stats --quiz <dir> --by-tag [--json]
//! lambdaria-content check-quiz --content <dir> --quiz <dir> [--write-baseline] [--write-bias-baseline]
//!                                [--write-copy-baseline] [--write-parity-baseline]
//! lambdaria-content import-check --content <dir> --quiz <dir>
//! lambdaria-content check-ids <previous-dir> <new-dir> [--write-retired]
//! lambdaria-content pair --quiz <dir> --island <track>/<island> [--n 10] --seed <u64>
//! lambdaria-content convert-atlas --snapshot <file> --content <dir> --quiz <dir> [--only <track>/<island>]
//! lambdaria-content run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin|python|js-ts|go|csharp|php|c-cpp|ruby|shell]
//!                                 [--masters <key>,<key>,...]
//! ```
//!
//! `convert-atlas` is one-shot: it was run once for C0. A re-run overwrites
//! the reviewed question tags and `bound` fields, because the content files
//! are now the source of truth (ADR 016).
//!
//! `import-check` runs exactly the checks of the server's content import
//! (`lambdaria-server import` on deploy): the lesson and quiz checks with
//! the baselines, where a quiz master or boss that `content/` does not have
//! yet is skipped with a warning instead of failing. The quiz CI runs it, so
//! a pair the deploy would refuse is caught before it merges.
//!
//! `run-examples` also checks the Python workshop exercises, when the run
//! covers Python and has no `--only`: `solution.py` passes `tests.py` and
//! `start.py` does not. They belong to no master, so `--masters` does not
//! filter them.
//!
//! `run-examples --masters` runs only the examples of the named masters
//! (`core/ai/01-llms-rag,java/jvm/01-java-code-to-jvm`); the `content`
//! workflow passes the masters a pull request changed. A key that names no
//! master of the tree (a typo, or a master the pull request deleted) is a
//! warning and is skipped. If nothing is left to run, the command says so
//! and exits 0: a changed master may have no examples in that track or
//! language.

use std::collections::BTreeMap;
use std::env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

use lambdaria_content::baseline::GAPS_BASELINE;
use lambdaria_content::check::{self, Report};
use lambdaria_content::cross::QuizOnly;
use lambdaria_content::error::{ContentError, RunError};
use lambdaria_content::gaps::{self, GapCheck};
use lambdaria_content::run::workshop::WorkshopRunner;
use lambdaria_content::run::{self, RunnerKind, Verdict, python, rust, shell};
use lambdaria_content::stats::{self, QuizStats, Stats, TagStats};
use lambdaria_content::varies::VariesList;
use lambdaria_content::{atlas, bundle, cross, ids, lesson, pair, quiz};
use lambdaria_shared::content::{Lang, Track};

const USAGE: &str = "usage:
  lambdaria-content check <content-dir>          check the lessons; exit 1 on errors
  lambdaria-content stats <content-dir> [--json] count tracks, islands, masters, ...
  lambdaria-content stats --content <dir> --quiz <dir> [--json]
                                                 the same, plus questions, traps, bosses, ...
                                                 and the duel-ready questions of each master
  lambdaria-content stats --quiz <dir> --by-tag [--json]
                                                 chapter questions by track and tag; the text
                                                 form also lists each chapter's counts
  lambdaria-content check-quiz --content <dir> --quiz <dir> [--write-baseline] [--write-bias-baseline]
                                [--write-copy-baseline] [--write-parity-baseline]
                                                 check lambdaria-quiz against content/; exit 1 on errors.
                                                 --write-baseline first records every current gap
                                                 finding in <quiz>/checks/gaps-baseline.toml.
                                                 --write-bias-baseline first writes the length-bias
                                                 baselines (once one exists, this only removes or lowers);
                                                 --write-copy-baseline does the same for items
                                                 copied from their lesson;
                                                 --write-parity-baseline for items whose PT
                                                 and EN code or log differ
  lambdaria-content import-check --content <dir> --quiz <dir>
                                                 run the server import's checks on the pair, without a
                                                 database; quiz-only masters and bosses are skipped
                                                 with a warning. Exit 1 on errors
  lambdaria-content check-ids <previous-dir> <new-dir> [--write-retired]
                                                 compare two versions of content/ or of the quiz:
                                                 no master, slot, question or boss id is renamed,
                                                 reused or removed without a line in
                                                 <new-dir>/retired-ids.txt. --write-retired first
                                                 adds the missing lines. Exit 1 on errors
  lambdaria-content pair --quiz <dir> --island <track>/<island> [--n 10] --seed <u64>
                                                 print a seeded sample of questions, PT and EN paired
  lambdaria-content convert-atlas --snapshot <file> --content <dir> --quiz <dir> [--only <track>/<island>]
                                                 convert the Atlas snapshot into both trees (ADR 016).
                                                 One-shot: a re-run overwrites the reviewed question
                                                 tags and `bound` fields; the content files are now
                                                 the source of truth
  lambdaria-content run-examples <content-dir> [--lang pt|en] [--only <island>] [--track java|rust|kotlin|python|js-ts|go|csharp|php|c-cpp|ruby|shell]
                                 [--masters <key>,<key>,...]
                                                 run each example that has an output and compare what
                                                 it prints with it (ADR 017, ADR 034): Java with
                                                 `java --source 21` (from $JAVA_HOME if set) and Maven
                                                 deps; Rust with the pinned toolchain and crates of
                                                 crates/content/data/rust-examples (shared target
                                                 folder: $LAMBDARIA_EXAMPLES_TARGET_DIR; sqlx examples
                                                 need DATABASE_URL); Kotlin with the pinned compiler and
                                                 libraries of crates/content/data/kotlin-examples
                                                 (compile cache: $LAMBDARIA_KOTLIN_EXAMPLES_CACHE;
                                                 postgresql examples need DATABASE_URL); Python with
                                                 uv, the pinned CPython and one environment per pin
                                                 set of crates/content/data/python-examples
                                                 (environment cache: $LAMBDARIA_PYTHON_EXAMPLES_CACHE;
                                                 sqlalchemy examples need DATABASE_URL);
                                                 JavaScript/TypeScript with the pinned Node.js and one
                                                 `npm ci` of crates/content/data/js-ts-examples (pg
                                                 examples need DATABASE_URL); Go with the pinned
                                                 toolchain (GOTOOLCHAIN=local) and the pinned
                                                 modules of crates/content/data/go-examples (build
                                                 and module cache: $LAMBDARIA_GO_EXAMPLES_CACHE; pgx
                                                 examples need DATABASE_URL); shell (`bash` blocks)
                                                 with `bash <file>` on bash 5.2 in a throwaway folder,
                                                 never as root (CI drops to the user named by
                                                 $LAMBDARIA_SHELL_USER, with no network). Files marked
                                                 `transcript = true` are never run, only counted.
                                                 The Kotlin, Python, Go, C# and C/C++ caches default
                                                 to lambdaria/<track>-examples in the user's cache
                                                 folder (~/Library/Caches on macOS, else
                                                 $XDG_CACHE_HOME or ~/.cache).
                                                 --lang defaults to pt;
                                                 --only takes `jvm` or `java/jvm`; --track runs one runner
                                                 only, otherwise every track with examples runs, and a
                                                 missing toolchain is an error. Examples listed in
                                                 crates/content/data/run-examples-varies.toml only
                                                 have to finish cleanly. --masters runs only the
                                                 comma-separated masters, keyed
                                                 <track>/<island>/<NN>-<master-id>
                                                 (core/ai/01-llms-rag); an unknown key is a warning
                                                 and is skipped, and an empty selection exits 0.
                                                 The workshop exercises (<track>/workshop/) are
                                                 checked too when the run covers Python and has no
                                                 --only, whatever the --masters: solution.py passes
                                                 tests.py and start.py does not. Exit 1 on any
                                                 mismatch, timeout, stale list entry or exercise
                                                 with a problem";

/// What the command line asked for.
#[derive(Debug, PartialEq)]
enum Command {
    Check {
        dir: PathBuf,
    },
    Stats {
        dir: PathBuf,
        quiz: Option<PathBuf>,
        json: bool,
    },
    StatsByTag {
        quiz: PathBuf,
        json: bool,
    },
    CheckQuiz {
        content: PathBuf,
        quiz: PathBuf,
        write_baseline: bool,
        write_bias_baseline: bool,
        write_copy_baseline: bool,
        write_parity_baseline: bool,
    },
    ImportCheck {
        content: PathBuf,
        quiz: PathBuf,
    },
    CheckIds {
        previous: PathBuf,
        new: PathBuf,
        write_retired: bool,
    },
    Pair {
        quiz: PathBuf,
        island: String,
        n: usize,
        seed: u64,
    },
    ConvertAtlas {
        snapshot: PathBuf,
        content: PathBuf,
        quiz: PathBuf,
        only: Option<String>,
    },
    RunExamples {
        dir: PathBuf,
        lang: Lang,
        only: Option<String>,
        /// Run only this kind's runner (a track, or `shell`).
        track: Option<RunnerKind>,
        /// Run only these masters' examples (`--masters`).
        masters: Option<Vec<String>>,
    },
}

/// Reads `--name value` options and `--name` switches into a map (a switch
/// maps to `""`). `options` and `switches` list the accepted names.
fn flags<'a>(
    args: &[&'a str],
    options: &[&str],
    switches: &[&str],
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let mut found = BTreeMap::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let name = arg
            .strip_prefix("--")
            .ok_or_else(|| format!("unexpected argument `{arg}`"))?;
        let value = if switches.contains(&name) {
            ""
        } else if options.contains(&name) {
            args.next()
                .ok_or_else(|| format!("`--{name}` needs a value"))?
        } else {
            return Err(format!("unknown option `--{name}`"));
        };
        found.insert(name, value);
    }
    Ok(found)
}

/// The value of a required option.
fn required<'a>(flags: &BTreeMap<&str, &'a str>, name: &str) -> Result<&'a str, String> {
    flags
        .get(name)
        .copied()
        .ok_or_else(|| format!("missing `--{name} <value>`"))
}

/// Turns the arguments (without the program name) into a `Command`.
// Book ch. 12 (an I/O project): the arguments arrive as a list of strings.
// Matching on a slice pattern reads each accepted shape of the command line
// directly; anything else is a usage error, returned as `Err` instead of
// exiting from deep inside the parser.
fn parse_args(args: &[String]) -> Result<Command, String> {
    // `as_str` on each item gives `&str`s, which string literals can match.
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["check", dir] => Ok(Command::Check { dir: dir.into() }),
        // Book ch. 19 (patterns): `rest @ ..` binds the rest of the slice,
        // and the guard after `if` picks this arm only for the named form.
        ["stats", rest @ ..] if rest.contains(&"--by-tag") => {
            let flags = flags(rest, &["quiz"], &["by-tag", "json"])?;
            Ok(Command::StatsByTag {
                quiz: required(&flags, "quiz")?.into(),
                json: flags.contains_key("json"),
            })
        }
        ["stats", rest @ ..] if rest.contains(&"--content") => {
            let flags = flags(rest, &["content", "quiz"], &["json"])?;
            Ok(Command::Stats {
                dir: required(&flags, "content")?.into(),
                quiz: flags.get("quiz").map(PathBuf::from),
                json: flags.contains_key("json"),
            })
        }
        ["stats", dir] => Ok(Command::Stats {
            dir: dir.into(),
            quiz: None,
            json: false,
        }),
        ["stats", dir, "--json"] | ["stats", "--json", dir] => Ok(Command::Stats {
            dir: dir.into(),
            quiz: None,
            json: true,
        }),
        ["check-quiz", rest @ ..] => {
            let switches = [
                "write-baseline",
                "write-bias-baseline",
                "write-copy-baseline",
                "write-parity-baseline",
            ];
            let flags = flags(rest, &["content", "quiz"], &switches)?;
            Ok(Command::CheckQuiz {
                content: required(&flags, "content")?.into(),
                quiz: required(&flags, "quiz")?.into(),
                write_baseline: flags.contains_key("write-baseline"),
                write_bias_baseline: flags.contains_key("write-bias-baseline"),
                write_copy_baseline: flags.contains_key("write-copy-baseline"),
                write_parity_baseline: flags.contains_key("write-parity-baseline"),
            })
        }
        ["import-check", rest @ ..] => {
            let flags = flags(rest, &["content", "quiz"], &[])?;
            Ok(Command::ImportCheck {
                content: required(&flags, "content")?.into(),
                quiz: required(&flags, "quiz")?.into(),
            })
        }
        ["check-ids", previous, new, rest @ ..] => {
            let flags = flags(rest, &[], &["write-retired"])?;
            Ok(Command::CheckIds {
                previous: previous.into(),
                new: new.into(),
                write_retired: flags.contains_key("write-retired"),
            })
        }
        ["pair", rest @ ..] => {
            let flags = flags(rest, &["quiz", "island", "n", "seed"], &[])?;
            let n = match flags.get("n") {
                None => 10,
                Some(n) => n.parse().map_err(|_| format!("`--n {n}` is not a count"))?,
            };
            let seed = required(&flags, "seed")?;
            Ok(Command::Pair {
                quiz: required(&flags, "quiz")?.into(),
                island: required(&flags, "island")?.to_string(),
                n,
                seed: seed
                    .parse()
                    .map_err(|_| format!("`--seed {seed}` is not a whole number"))?,
            })
        }
        ["convert-atlas", rest @ ..] => {
            let flags = flags(rest, &["snapshot", "content", "quiz", "only"], &[])?;
            Ok(Command::ConvertAtlas {
                snapshot: required(&flags, "snapshot")?.into(),
                content: required(&flags, "content")?.into(),
                quiz: required(&flags, "quiz")?.into(),
                only: flags.get("only").map(|only| only.to_string()),
            })
        }
        ["run-examples", dir, rest @ ..] => {
            let flags = flags(rest, &["lang", "only", "track", "masters"], &[])?;
            let lang = match flags.get("lang") {
                None => Lang::Pt,
                Some(code) => Lang::ALL
                    .into_iter()
                    .find(|lang| lang.code() == *code)
                    .ok_or_else(|| format!("`--lang {code}` is not pt or en"))?,
            };
            let track = match flags.get("track") {
                None => None,
                Some(id) => Some(
                    Track::from_id(id)
                        .map(RunnerKind::Track)
                        .or((*id == "shell").then_some(RunnerKind::Shell))
                        .filter(|kind| run::has_runner(*kind))
                        .ok_or_else(|| {
                            format!(
                                "`--track {id}` is not java, rust, kotlin, python, js-ts, go, csharp, php, c-cpp, ruby or shell"
                            )
                        })?,
                ),
            };
            let masters = match flags.get("masters") {
                None => None,
                Some(list) => Some(parse_masters(list)?),
            };
            Ok(Command::RunExamples {
                dir: dir.into(),
                lang,
                only: flags.get("only").map(|only| only.to_string()),
                track,
                masters,
            })
        }
        [] => Err("missing command".to_string()),
        [command, ..] => Err(format!("unexpected arguments for `{command}`")),
    }
}

/// The keys of a `--masters` list: comma-separated, trimmed, without empty
/// items. A list with no key at all is an error, so an empty value can never
/// be mistaken for "every master" (leave the option out for that).
fn parse_masters(list: &str) -> Result<Vec<String>, String> {
    // Book ch. 13 (iterators): `split`, `map` and `filter` are lazy
    // adaptors; `collect` runs them and builds the `Vec`.
    let keys: Vec<String> = list
        .split(',')
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .map(String::from)
        .collect();
    if keys.is_empty() {
        return Err(format!("`--masters {list}` names no master"));
    }
    Ok(keys)
}

fn main() -> ExitCode {
    // Book ch. 12 (an I/O project): `env::args` yields the program name
    // first; `skip(1)` drops it.
    let args: Vec<String> = env::args().skip(1).collect();
    let command = match parse_args(&args) {
        Ok(command) => command,
        Err(message) => {
            eprintln!("error: {message}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match command {
        Command::Check { dir } => {
            let report = check::run(&dir);
            print_report(&format!("check {}", dir.display()), &report)
        }
        Command::Stats { dir, quiz, json } => run_stats(dir, quiz, json),
        Command::StatsByTag { quiz, json } => run_stats_by_tag(quiz, json),
        Command::CheckQuiz {
            content,
            quiz,
            write_baseline,
            write_bias_baseline,
            write_copy_baseline,
            write_parity_baseline,
        } => {
            if write_baseline && !write_gaps_baseline(&content, &quiz) {
                return ExitCode::FAILURE;
            }
            if write_bias_baseline {
                match cross::write_bias_baseline(&content, &quiz) {
                    Ok(entries) => println!(
                        "lambdaria-content check-quiz: wrote {entries} length-bias entries"
                    ),
                    Err(errors) => {
                        for error in &errors {
                            eprintln!("error: {error}");
                        }
                        return ExitCode::FAILURE;
                    }
                }
            }
            if write_copy_baseline {
                match cross::write_copy_baseline(&content, &quiz) {
                    Ok(entries) => {
                        println!("lambdaria-content check-quiz: wrote {entries} copy entries");
                    }
                    Err(errors) => {
                        for error in &errors {
                            eprintln!("error: {error}");
                        }
                        return ExitCode::FAILURE;
                    }
                }
            }
            if write_parity_baseline {
                match cross::write_parity_baseline(&content, &quiz) {
                    Ok(entries) => {
                        println!("lambdaria-content check-quiz: wrote {entries} parity entries");
                    }
                    Err(errors) => {
                        for error in &errors {
                            eprintln!("error: {error}");
                        }
                        return ExitCode::FAILURE;
                    }
                }
            }
            let report = cross::run(&content, &quiz);
            print_report(
                &format!("check-quiz {} {}", content.display(), quiz.display()),
                &report,
            )
        }
        Command::ImportCheck { content, quiz } => run_import_check(&content, &quiz),
        Command::CheckIds {
            previous,
            new,
            write_retired,
        } => run_check_ids(&previous, &new, write_retired),
        Command::Pair {
            quiz,
            island,
            n,
            seed,
        } => run_pair(quiz, &island, n, seed),
        Command::ConvertAtlas {
            snapshot,
            content,
            quiz,
            only,
        } => match atlas::run(&snapshot, &content, &quiz, only.as_deref()) {
            Ok(output) => {
                println!(
                    "lambdaria-content convert-atlas: {} masters, {} bosses; {} files in {}, {} files in {}",
                    output.masters,
                    output.bosses,
                    output.content.len(),
                    content.display(),
                    output.quiz.len(),
                    quiz.display()
                );
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::FAILURE
            }
        },
        Command::RunExamples {
            dir,
            lang,
            only,
            track,
            masters,
        } => run_examples(&dir, lang, only.as_deref(), track, masters.as_deref()),
    }
}

/// True if `dir` is the repo's `content/` tree, the one the bundled varies
/// list is written for. Both paths are canonicalized, so `content`,
/// `./content` and an absolute path all compare equal; a folder that does
/// not exist is never the repo's tree.
fn is_repo_content(dir: &Path) -> bool {
    // `env!` reads the variable when this crate is compiled, so the path
    // points at this checkout's `crates/content`; the tree is two levels up.
    let repo_content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../content");
    // Book ch. 6 (if let / match): the comparison only happens when both
    // paths resolve; any error means "not the repo's tree".
    match (dir.canonicalize(), repo_content.canonicalize()) {
        (Ok(dir), Ok(repo_content)) => dir == repo_content,
        _ => false,
    }
}

/// Runs the examples of `lang` (of `track` only, if given) and prints each
/// mismatch or timeout as it happens, then a summary line with the counts
/// and the time taken. `masters`, if given, keeps only those masters.
fn run_examples(
    dir: &Path,
    lang: Lang,
    only: Option<&str>,
    track: Option<RunnerKind>,
    masters: Option<&[String]>,
) -> ExitCode {
    // Examples run in process groups of their own: stopping the tool has to
    // stop them too.
    if let Err(err) = run::stop_on_signal() {
        eprintln!("error: cannot watch for signals: {err}");
        return ExitCode::FAILURE;
    }
    let tree = match lesson::load_tree(dir) {
        Ok(tree) => tree,
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    };
    // The list of examples whose output varies by machine: every entry
    // must name one example of the tree, or the run fails before it starts.
    let varies = match VariesList::bundled() {
        Ok(varies) => varies,
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    };
    // The list names examples of the repo's own tree, so on any other tree
    // (a test fixture, a contributor's draft) every entry would look stale.
    if is_repo_content(dir) {
        let errors = varies.check(&tree);
        if !errors.is_empty() {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    }
    // The exercises have one Python source for both languages and belong to
    // no master, so neither `lang` nor `masters` matters to them.
    let covers_python = track.is_none_or(|track| track == RunnerKind::Track(Track::Python));
    let exercises_ok = if covers_python && only.is_none() {
        match check_exercises(&tree) {
            Ok(ok) => ok,
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        }
    } else {
        true
    };
    let mut runners = run::runners();
    runners.retain(|runner| track.is_none_or(|track| runner.kind() == track));
    let mut examples = run::collect(&tree, lang, only);
    examples.retain(|example| track.is_none_or(|track| example.kind == track));
    // Transcripts are never run; they are only counted in the summary.
    let mut transcripts = run::transcripts(&tree, lang, only);
    transcripts.retain(|example| track.is_none_or(|track| example.kind == track));
    // The shell runner refuses root (unless CI opted in) before anything
    // runs, even with no shell example to run, so `sudo run-examples
    // --track shell` always refuses; and it says when a run is not
    // sandboxed.
    let shell_asked = track == Some(RunnerKind::Shell)
        || examples
            .iter()
            .any(|example| example.kind == RunnerKind::Shell);
    if shell_asked {
        match shell::Sandbox::detect() {
            Ok(sandbox) => {
                if let Some(warning) = sandbox.warning() {
                    eprintln!("WARNING {warning}");
                }
            }
            Err(err) => {
                eprintln!("error: {err}");
                return ExitCode::FAILURE;
            }
        }
    }
    if let Some(masters) = masters {
        run::retain_masters(&mut transcripts, &tree, masters);
        for key in run::retain_masters(&mut examples, &tree, masters) {
            eprintln!(
                "WARNING --masters {key}: no such master in {}; skipped",
                dir.display()
            );
        }
        // A changed master may have no examples in this track or language
        // (no Java code, no `en.md` yet): nothing to run is a pass, unless
        // an exercise has a problem.
        if examples.is_empty() {
            println!(
                "lambdaria-content run-examples {} ({lang}): no examples to run for the selected masters",
                dir.display()
            );
            return exit_code(exercises_ok);
        }
    }
    // Collecting nothing at all is a mistake (a wrong folder or filter). A
    // track asked for by name may have no examples yet, as Rust before its
    // first master: then the run reports 0 and passes.
    if examples.is_empty() && track.is_none() {
        eprintln!("error: no example with an output in {lang}");
        return ExitCode::FAILURE;
    }
    varies.mark(&mut examples);
    let total = examples.len();
    // One folder per process, so two runs at once do not collide.
    let work = env::temp_dir().join(format!("lambdaria-run-examples-{}", std::process::id()));
    let started = Instant::now();
    let (mut done, mut matched, mut failed, mut newer, mut varied) = (0, 0, 0, 0, 0);
    let result = run::run(&mut runners, &examples, &work, |example, verdict| {
        done += 1;
        let place = format!("{}:{}", example.path.display(), example.line);
        match verdict {
            Verdict::Match => matched += 1,
            Verdict::NeedsNewerJava => {
                newer += 1;
                eprintln!(
                    "WARNING {place} ({}): does not compile with --source {}; matches only at the JDK's own level",
                    example.file_name,
                    run::JAVA_SOURCE
                );
            }
            Verdict::Varies { reason } => {
                varied += 1;
                eprintln!(
                    "WARNING {place} ({}): output varies by machine: {reason}",
                    example.file_name
                );
            }
            Verdict::TimedOut => {
                failed += 1;
                // A Rust example's build has a limit of its own. (A Kotlin
                // compile past its limit stops the run with an error instead.)
                let limit = match example.kind {
                    RunnerKind::Track(Track::Rust) => format!(
                        "{:?} to run, or {:?} for all the builds",
                        run::TIMEOUT,
                        rust::BUILD_LIMIT
                    ),
                    _ => format!("{:?}", run::TIMEOUT),
                };
                eprintln!("TIMEOUT {place} ({}): over {limit}", example.file_name);
            }
            Verdict::TooMuchOutput => {
                failed += 1;
                eprintln!(
                    "TOO MUCH OUTPUT {place} ({}): more than {} MiB on stdout or stderr; the program was stopped",
                    example.file_name,
                    run::OUTPUT_LIMIT / (1024 * 1024)
                );
            }
            Verdict::DidNotFinish {
                code,
                actual,
                stderr,
            } => {
                failed += 1;
                eprintln!(
                    "FAILED {place} ({}): did not finish cleanly ({}); its output varies by machine and is not compared",
                    example.file_name,
                    run::exit_text(*code)
                );
                eprintln!("  output:\n{}", indent(actual));
                if !stderr.trim().is_empty() && !actual.contains(stderr.trim()) {
                    eprintln!("  stderr:\n{}", indent(stderr));
                }
            }
            Verdict::Mismatch {
                code,
                expected_exit,
                expected,
                actual,
                stderr,
            } => {
                failed += 1;
                eprintln!(
                    "MISMATCH {place} ({}): {}",
                    example.file_name,
                    expected_exit.against(*code)
                );
                eprintln!("  expected:\n{}", indent(expected));
                eprintln!("  actual:\n{}", indent(actual));
                if !stderr.trim().is_empty() && !actual.contains(stderr.trim()) {
                    eprintln!("  stderr:\n{}", indent(stderr));
                }
            }
        }
        if done % 50 == 0 {
            eprintln!("... {done}/{total}");
        }
    });
    if let Err(err) = result {
        eprintln!("error: {err}");
        return ExitCode::FAILURE;
    }
    // Only a run that has transcripts says so, so the summaries of the
    // tracks without any read exactly as before.
    let skipped = match transcripts.len() {
        0 => String::new(),
        count => format!(", {count} transcripts skipped (not run)"),
    };
    println!(
        "lambdaria-content run-examples {} ({lang}): {total} examples, {matched} match, {newer} match only above --source {}, {varied} vary by machine (not compared), {failed} differ or time out{skipped}, {:.0} s",
        dir.display(),
        run::JAVA_SOURCE,
        started.elapsed().as_secs_f64()
    );
    exit_code(failed == 0 && exercises_ok)
}

fn exit_code(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Runs every workshop exercise of `tree` and prints each problem; whether
/// there was none. A tree without exercises needs no Python and prints
/// nothing.
fn check_exercises(tree: &lesson::ContentTree) -> Result<bool, RunError> {
    let exercises: Vec<_> = tree.tracks.iter().flat_map(|t| &t.exercises).collect();
    if exercises.is_empty() {
        return Ok(true);
    }
    let work = env::temp_dir().join(format!("lambdaria-workshop-{}", std::process::id()));
    let runner = WorkshopRunner::prepare(PathBuf::from("uv"), python::cache_dir(), &work)?;
    let mut bad = 0;
    for exercise in &exercises {
        let problems = runner.check(exercise)?;
        for problem in &problems {
            eprintln!("EXERCISE {}: {problem}", exercise.dir.display());
        }
        if !problems.is_empty() {
            bad += 1;
        }
    }
    // Leftovers in the temporary folder harm nobody.
    let _ = std::fs::remove_dir_all(&work);
    println!(
        "lambdaria-content run-examples: {} workshop exercises, {bad} with problems",
        exercises.len()
    );
    Ok(bad == 0)
}

/// `text` with every line indented, for the mismatch report.
fn indent(text: &str) -> String {
    text.lines()
        .map(|line| format!("    | {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Writes the gaps baseline and prints its counts per language and check,
/// in the Atlas scripts' terms (findings, and terms in them). Returns
/// `false` after printing the errors if it could not.
fn write_gaps_baseline(content: &Path, quiz: &Path) -> bool {
    match cross::write_gaps_baseline(content, quiz) {
        Ok(found) => {
            println!(
                "lambdaria-content check-quiz: wrote {} entries to {}",
                found.len(),
                quiz.join(GAPS_BASELINE).display()
            );
            for lang in Lang::ALL {
                for check in [GapCheck::Lessons, GapCheck::Questions] {
                    let (findings, terms) = gaps::counts(&found, lang, check);
                    println!("  {lang} {check}: {findings} findings, {terms} terms");
                }
            }
            true
        }
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            false
        }
    }
}

/// Builds the bundle exactly as the server's import does and prints each
/// error, the skipped quiz-only items and a summary line.
///
/// The atlas base URL is `None`, as on staging, where
/// `LAMBDARIA_ATLAS_BASE_URL` is not set. It only goes into the lesson views
/// and the digest, never into a check, so it cannot change the verdict.
fn run_import_check(content: &Path, quiz: &Path) -> ExitCode {
    let what = format!("import-check {} {}", content.display(), quiz.display());
    // Book ch. 9 (Result): `build` gives either the bundle or every error
    // it found; `match` handles both arms, so neither can be forgotten.
    // `ContentError`'s message names a path, a line and an id, never a text
    // of the quiz (ADR 015), so it is safe in a public log.
    match bundle::build(content, Some(quiz), None, QuizOnly::Skip) {
        Ok(bundle) => {
            for warning in &bundle.skipped {
                eprintln!("WARNING {warning}");
            }
            println!(
                "lambdaria-content {what}: import check: ok, {} skipped",
                bundle.skipped.len()
            );
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            println!(
                "lambdaria-content {what}: import check: {} errors",
                errors.len()
            );
            ExitCode::FAILURE
        }
    }
}

/// `check-ids`: writes the missing retirements when asked, then compares.
fn run_check_ids(previous: &Path, new: &Path, write_retired: bool) -> ExitCode {
    let result = if write_retired {
        ids::write_retired(previous, new).map(|added| {
            println!("lambdaria-content check-ids: retired {added} ids");
        })
    } else {
        Ok(())
    };
    // Book ch. 9 (Result): `and_then` runs the check only if the write,
    // when there was one, succeeded.
    match result.and_then(|()| ids::check(previous, new)) {
        Ok(report) => {
            for notice in &report.notices {
                eprintln!("NOTICE {notice}");
            }
            for problem in &report.problems {
                eprintln!("error: {problem}");
            }
            println!(
                "lambdaria-content check-ids {} {}: {} errors, {} notices",
                previous.display(),
                new.display(),
                report.problems.len(),
                report.notices.len()
            );
            if report.problems.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

/// Prints the report's lines to stderr and a summary line to stdout.
fn print_report(what: &str, report: &Report) -> ExitCode {
    // `Report` implements `Display`, so `{report}` prints all its lines.
    eprint!("{report}");
    println!(
        "lambdaria-content {what}: {} errors, {} warnings",
        report.errors.len(),
        report.warnings.len()
    );
    if report.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn run_stats(dir: PathBuf, quiz_dir: Option<PathBuf>, json: bool) -> ExitCode {
    let (rows, errors) = stats_rows(&dir, quiz_dir.as_deref());
    if !errors.is_empty() {
        for error in &errors {
            eprintln!("error: {error}");
        }
        return ExitCode::FAILURE;
    }
    print_rows(&rows, json);
    ExitCode::SUCCESS
}

/// The rows `stats` prints, and the errors of the trees that did not load.
fn stats_rows(dir: &Path, quiz_dir: Option<&Path>) -> (Vec<(String, usize)>, Vec<ContentError>) {
    let mut errors = Vec::new();
    // Book ch. 9 (`Result` to `Option`): a tree that does not load leaves
    // its errors behind, so both trees are tried before giving up.
    let content = lesson::load_tree(dir)
        .map_err(|found| errors.extend(found))
        .ok();
    let mut rows = content
        .as_ref()
        .map(|tree| Stats::of(tree).rows())
        .unwrap_or_default();
    if let Some(quiz_dir) = quiz_dir {
        match quiz::load_tree(quiz_dir) {
            Ok(quiz) => {
                rows.extend(QuizStats::of(&quiz).rows());
                if let Some(content) = &content {
                    rows.extend(stats::duel_ready_rows(content, &quiz));
                }
            }
            Err(found) => errors.extend(found),
        }
    }
    (rows, errors)
}

/// Prints `(name, value)` rows as `name: value` lines, or as one JSON object.
fn print_rows(rows: &[(String, usize)], json: bool) {
    if json {
        // The values are plain numbers and the names are fixed identifiers,
        // so the JSON can be written by hand without a JSON library.
        let fields: Vec<String> = rows
            .iter()
            .map(|(name, value)| format!("\"{name}\":{value}"))
            .collect();
        println!("{{{}}}", fields.join(","));
    } else {
        for (name, value) in rows {
            println!("{name}: {value}");
        }
    }
}

fn run_stats_by_tag(quiz_dir: PathBuf, json: bool) -> ExitCode {
    let tree = match quiz::load_tree(&quiz_dir) {
        Ok(tree) => tree,
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    };
    let stats = TagStats::of(&tree);
    print_rows(&stats.rows(), json);
    if !json {
        for line in stats.chapter_lines() {
            println!("{line}");
        }
    }
    ExitCode::SUCCESS
}

fn run_pair(quiz_dir: PathBuf, island: &str, n: usize, seed: u64) -> ExitCode {
    let tree = match quiz::load_tree(&quiz_dir) {
        Ok(tree) => tree,
        Err(errors) => {
            for error in &errors {
                eprintln!("error: {error}");
            }
            return ExitCode::FAILURE;
        }
    };
    match pair::render(&tree, island, n, seed) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|arg| arg.to_string()).collect()
    }

    #[test]
    fn stats_with_the_quiz_has_the_duel_ready_rows() {
        let fixtures = Path::new("tests/fixtures");
        let quiz = fixtures.join("quiz");
        let (rows, errors) = stats_rows(&fixtures.join("content"), Some(&quiz));
        assert!(errors.is_empty());
        assert!(rows.contains(&("duel_ready_packet-loss".to_string(), 2)));
    }

    #[test]
    fn only_the_repo_content_tree_is_the_repo_content() {
        // `cargo test` runs this from `crates/content`, so relative paths
        // start there.
        let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(is_repo_content(&crate_dir.join("../../content")));
        assert!(is_repo_content(Path::new("../../content")));
        assert!(is_repo_content(Path::new("./../../content")));
        assert!(is_repo_content(Path::new("../../content/")));
        assert!(!is_repo_content(Path::new("tests/fixtures/rust-content")));
        assert!(!is_repo_content(Path::new("tests/fixtures/content")));
        assert!(!is_repo_content(Path::new("no-such-folder")));
    }

    #[test]
    fn parses_the_commands() {
        assert_eq!(
            parse_args(&args(&["check", "content"])),
            Ok(Command::Check {
                dir: "content".into()
            })
        );
        assert_eq!(
            parse_args(&args(&["stats", "content", "--json"])),
            Ok(Command::Stats {
                dir: "content".into(),
                quiz: None,
                json: true
            })
        );
        assert_eq!(
            parse_args(&args(&["stats", "--content", "c", "--quiz", "q", "--json"])),
            Ok(Command::Stats {
                dir: "c".into(),
                quiz: Some("q".into()),
                json: true
            })
        );
        assert_eq!(
            parse_args(&args(&["stats", "--quiz", "q", "--by-tag"])),
            Ok(Command::StatsByTag {
                quiz: "q".into(),
                json: false
            })
        );
        assert!(parse_args(&args(&["stats", "--content", "c", "--by-tag"])).is_err());
        assert_eq!(
            parse_args(&args(&["check-quiz", "--quiz", "q", "--content", "c"])),
            Ok(Command::CheckQuiz {
                content: "c".into(),
                quiz: "q".into(),
                write_baseline: false,
                write_bias_baseline: false,
                write_copy_baseline: false,
                write_parity_baseline: false
            })
        );
        assert_eq!(
            parse_args(&args(&[
                "check-quiz",
                "--content",
                "c",
                "--quiz",
                "q",
                "--write-baseline"
            ])),
            Ok(Command::CheckQuiz {
                content: "c".into(),
                quiz: "q".into(),
                write_baseline: true,
                write_bias_baseline: false,
                write_copy_baseline: false,
                write_parity_baseline: false
            })
        );
        assert_eq!(
            parse_args(&args(&[
                "pair",
                "--quiz",
                "q",
                "--island",
                "core/networking",
                "--seed",
                "7"
            ])),
            Ok(Command::Pair {
                quiz: "q".into(),
                island: "core/networking".to_string(),
                n: 10,
                seed: 7
            })
        );
        assert!(parse_args(&args(&["check-quiz", "--content", "c"])).is_err());
        assert_eq!(
            parse_args(&args(&["import-check", "--quiz", "q", "--content", "c"])),
            Ok(Command::ImportCheck {
                content: "c".into(),
                quiz: "q".into(),
            })
        );
        // Both trees are required, and nothing else is accepted.
        assert!(parse_args(&args(&["import-check", "--content", "c"])).is_err());
        assert!(parse_args(&args(&["import-check", "--quiz", "q"])).is_err());
        assert!(
            parse_args(&args(&[
                "import-check",
                "--content",
                "c",
                "--quiz",
                "q",
                "--write-baseline"
            ]))
            .is_err()
        );
        assert!(
            parse_args(&args(&[
                "pair", "--quiz", "q", "--island", "i", "--seed", "x"
            ]))
            .is_err()
        );
        assert!(parse_args(&args(&["check-quiz", "--content", "c", "--quiz"])).is_err());
        assert_eq!(
            parse_args(&args(&[
                "convert-atlas",
                "--snapshot",
                "s.json",
                "--content",
                "c",
                "--quiz",
                "q",
                "--only",
                "java/jvm"
            ])),
            Ok(Command::ConvertAtlas {
                snapshot: "s.json".into(),
                content: "c".into(),
                quiz: "q".into(),
                only: Some("java/jvm".to_string())
            })
        );
        assert!(parse_args(&args(&["convert-atlas", "--snapshot", "s.json"])).is_err());
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--only", "jvm"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: Some("jvm".to_string()),
                track: None,
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--lang", "en"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::En,
                only: None,
                track: None,
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "rust"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Rust)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "kotlin"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Kotlin)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "python"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Python)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&[
                "run-examples",
                "content",
                "--track",
                "java",
                "--masters",
                "core/ai/01-llms-rag, java/jvm/01-java-code-to-jvm,"
            ])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Java)),
                masters: Some(vec![
                    "core/ai/01-llms-rag".to_string(),
                    "java/jvm/01-java-code-to-jvm".to_string()
                ])
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "js-ts"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::JsTs)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "go"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Go)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "csharp"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::CSharp)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "php"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Php)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "c-cpp"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::CCpp)),
                masters: None
            })
        );
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "shell"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Shell),
                masters: None
            })
        );
        // A list with no key at all is a mistake, not "every master".
        assert!(parse_args(&args(&["run-examples", "content", "--masters", ""])).is_err());
        assert!(parse_args(&args(&["run-examples", "content", "--masters", " , "])).is_err());
        assert!(parse_args(&args(&["run-examples", "content", "--masters"])).is_err());
        // Only tracks with a runner.
        assert!(parse_args(&args(&["run-examples", "content", "--track", "swift"])).is_err());
        assert_eq!(
            parse_args(&args(&["run-examples", "content", "--track", "ruby"])),
            Ok(Command::RunExamples {
                dir: "content".into(),
                lang: Lang::Pt,
                only: None,
                track: Some(RunnerKind::Track(Track::Ruby)),
                masters: None
            })
        );
        assert!(parse_args(&args(&["run-examples", "content", "--track", "cobol"])).is_err());
        assert!(parse_args(&args(&["run-examples", "content", "--lang", "de"])).is_err());
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["check"])).is_err());
        assert!(parse_args(&args(&["check", "a", "b"])).is_err());
        assert_eq!(
            parse_args(&args(&["check-ids", "a", "b", "--write-retired"])),
            Ok(Command::CheckIds {
                previous: "a".into(),
                new: "b".into(),
                write_retired: true,
            })
        );
        assert!(parse_args(&args(&["check-ids", "a"])).is_err());
    }
}
