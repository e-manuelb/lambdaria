//! The one error type of this crate: a problem found in a content file,
//! with the file and, when known, the line.

use std::fmt;
use std::path::PathBuf;

use lambdaria_shared::content::{Lang, Track};

use crate::gaps::GapCheck;
use crate::run::RunnerKind;

/// A problem in a content file. Loading and checking report a list of
/// these, never only the first one, so a writer can fix them all at once.
#[derive(Debug, Clone, PartialEq)]
pub struct ContentError {
    pub path: PathBuf,
    /// The line in `path`, from 1, when the problem has one.
    pub line: Option<usize>,
    pub kind: ErrorKind,
}

/// What went wrong.
// Book ch. 6 (enums): each kind of problem is a variant with the data it
// needs to describe itself; `Display` below turns each one into a message.
#[derive(Debug, Clone, PartialEq)]
pub enum ErrorKind {
    /// The file could not be read.
    Io(String),
    /// A required file is not there.
    MissingFile(&'static str),
    /// A TOML syntax error or a value of the wrong shape.
    Toml(String),
    /// The Markdown does not follow the lesson format.
    Format(String),
    /// A folder or id that does not follow the naming rules.
    Naming(String),
    /// A key that only the assessment half may use (ADR 004).
    AssessmentKey(String),
    /// The same id twice where ids must be unique.
    Duplicate { what: &'static str, id: String },
    /// An order or index sequence that does not run 1, 2, 3, ...
    Order(String),
    /// The lesson does not match its `meta.toml`.
    Structure(String),
    /// PT and EN differ where they must be the same.
    Parity(String),
    /// A note points at a line that the code does not have.
    NoteOutsideCode { note: u16, lines: usize },
    /// Text longer than the Atlas limit.
    TooLong {
        what: String,
        words: usize,
        limit: usize,
    },
    /// An incident whose prefilled issue link is longer than GitHub takes.
    // Not a `TooLong`: that one counts the words of a text, and this one
    // the bytes of the encoded link.
    LinkTooLong { bytes: usize, limit: usize },
    /// An incident with no summary in `lang`, or a blank one.
    SummaryMissing { lang: Lang },
    /// An incident's summary in `lang` that has a line break.
    SummaryLineBreak { lang: Lang },
    /// An incident's title in `lang` that has a line break.
    TitleLineBreak { lang: Lang },
    /// An incident's summary in `lang` that is too long for its row.
    SummaryTooLong {
        lang: Lang,
        chars: usize,
        limit: usize,
    },
    /// The English file or text is missing.
    MissingEn,
    /// A lesson slot with no trap or incident in lambdaria-quiz.
    SlotWithoutQuiz(String),
    /// A trap or incident whose slot no lesson has.
    QuizWithoutSlot(String),
    /// An answer index past the end of the options in one language.
    AnswerOutOfRange {
        id: String,
        answer: u8,
        options: usize,
    },
    /// A bug line that the code of one language does not have.
    LineOutsideCode { id: String, line: u16, lines: usize },
    /// A master id that content/ does not have.
    UnknownMaster(String),
    /// A boss attack whose right technique none of the boss's required
    /// masters teaches.
    TechniqueNotTaught { attack: String, technique: String },
    /// A question with code that is not tagged with that code's track.
    TrackTag { id: String, track: Track },
    /// A question in a language-bound chapter that is not tagged with that
    /// chapter's track.
    BoundChapterTag {
        id: String,
        chapter: u8,
        track: Track,
    },
    /// A term that a question, trap or incident uses before the master
    /// teaches it (the gap checks).
    // Book ch. 9 (errors with own types): the track is data on the error,
    // not words in a string, so the tests match on it and `Display` decides
    // how to say it.
    Gap {
        check: GapCheck,
        /// The track whose pass found it (ADR 035); Java for the originals.
        track: Track,
        id: String,
        term: String,
    },
    /// An entry of a lesson's `[[further_reading]]` list that breaks a rule.
    FurtherReading {
        master: String,
        /// The entry's position in the list, from 1.
        entry: usize,
        problem: ReadingProblem,
    },
    /// A track's `project.toml` breaks a rule (M4.5 build mode).
    Project(ProjectProblem),
    /// A workshop exercise breaks a rule (M4.5 build mode).
    Workshop(WorkshopProblem),
}

/// What is wrong with one `[[further_reading]]` entry.
// Book ch. 9 (errors with own types): each rule is a variant, so a test
// can match the exact problem and `Display` words it once.
#[derive(Debug, Clone, PartialEq)]
pub enum ReadingProblem {
    /// A required key (`title`, `author` or `chapter`) is missing or blank.
    Missing(&'static str),
    /// `publisher_url` does not start with `https://`.
    NotHttps,
    /// `publisher_url` has no host the check can read.
    NoHost,
    /// `publisher_url`'s host is not in `publisher-allowlist.txt`.
    HostNotAllowed(String),
}

impl fmt::Display for ReadingProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingProblem::Missing(key) => write!(f, "`{key}` is missing or empty"),
            ReadingProblem::NotHttps => f.write_str("`publisher_url` must start with https://"),
            ReadingProblem::NoHost => f.write_str("`publisher_url` has no readable host"),
            ReadingProblem::HostNotAllowed(host) => write!(
                f,
                "`publisher_url` host `{host}` is not in publisher-allowlist.txt (official publisher sites only)"
            ),
        }
    }
}

/// What is wrong with a track's `project.toml`.
// Book ch. 9 (errors with own types): one variant per rule, with the stage
// or island it is about, so a test matches the exact problem and `Display`
// words it once.
#[derive(Debug, Clone, PartialEq)]
pub enum ProjectProblem {
    /// `template` is not the track's template repository.
    WrongTemplate { expected: String },
    /// `template_version` is not `v` followed by digits, such as `"v1"`.
    BadTemplateVersion { track: Track, value: String },
    /// A stage from 0 to 8 is not in the file.
    MissingStage(u8),
    /// The same stage number twice.
    DuplicateStage(u8),
    /// A stage number past the last stage.
    StageOutOfRange(u8),
    /// `island` is not an island of the content tree.
    UnknownIsland(String),
    /// `island` belongs to a track other than this one and the core.
    IslandOfOtherTrack(String),
    /// `guide` is not a relative path inside the template repository.
    GuideNotRelative { stage: u8 },
    /// A stage's `field` (`"title"` or `"summary"`) is not there in `lang`,
    /// or has no letter or digit to read.
    StageTextMissing {
        stage: u8,
        field: &'static str,
        lang: Lang,
    },
    /// A stage's `field` in `lang` has a line break or a tab.
    StageTextLineBreak {
        stage: u8,
        field: &'static str,
        lang: Lang,
    },
    /// A stage's `field` in `lang` is too long for a phone's screen.
    StageTextTooLong {
        stage: u8,
        field: &'static str,
        lang: Lang,
        chars: usize,
        limit: usize,
    },
}

impl fmt::Display for ProjectProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProjectProblem::WrongTemplate { expected } => {
                write!(f, "`template` must be \"{expected}\"")
            }
            ProjectProblem::BadTemplateVersion { track, value } => write!(
                f,
                "track {track}: `template_version` is \"{value}\"; it must be `v` followed by digits, such as \"v1\""
            ),
            ProjectProblem::MissingStage(n) => {
                write!(f, "stage {n} is missing (stages run 0 to 8)")
            }
            ProjectProblem::DuplicateStage(n) => write!(f, "stage {n} appears more than once"),
            ProjectProblem::StageOutOfRange(n) => {
                write!(f, "stage {n} is out of range (stages run 0 to 8)")
            }
            ProjectProblem::UnknownIsland(key) => write!(f, "`{key}` is not an island"),
            ProjectProblem::IslandOfOtherTrack(key) => write!(
                f,
                "`{key}` belongs to another track; a stage follows an island of its own track or of the core"
            ),
            ProjectProblem::GuideNotRelative { stage } => write!(
                f,
                "stage {stage}: `guide` must be a relative path inside the template (no leading `/`, no `..`, not a URL)"
            ),
            ProjectProblem::StageTextMissing { stage, field, lang } => write!(
                f,
                "stage {stage}: the {field} in `{lang}` is missing or has no letter or digit"
            ),
            ProjectProblem::StageTextLineBreak { stage, field, lang } => write!(
                f,
                "stage {stage}: the {field} in `{lang}` has a line break or a tab: it is one line"
            ),
            ProjectProblem::StageTextTooLong {
                stage,
                field,
                lang,
                chars,
                limit,
            } => write!(
                f,
                "stage {stage}: the {field} in `{lang}` has {chars} characters (limit {limit})"
            ),
        }
    }
}

/// What is wrong with a workshop exercise, besides a missing file or a key.
// Book ch. 9 (errors with own types): the caller matches on the variant;
// the words live only in `Display`.
#[derive(Debug, Clone, PartialEq)]
pub enum WorkshopProblem {
    /// `runtime` is not one the browser can run.
    UnknownRuntime(String),
    /// `runtime` is a real one, but not the one of the exercise's track, so
    /// the exercise could merge without being run.
    RuntimeOfOtherTrack { runtime: String, track: Track },
    /// `island` is not an island of the content tree.
    UnknownIsland(String),
    /// `island` exists, but in another track than the exercise.
    IslandOfOtherTrack(String),
    /// The statement does not start with a `# Title` line and a text.
    NoTitle,
    /// `tests.py` has no top-level `def test_...`: nothing would run.
    NoTopLevelTest,
    /// `tests.py` has something that keeps the check from telling whether
    /// it has a test. It may have one, so this is not `NoTopLevelTest`.
    UnreadableTests(Unreadable),
}

/// What the check of `tests.py` does not try to read
/// (`workshop::has_top_level_test`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unreadable {
    /// The file starts with a byte order mark, which Python refuses too.
    ByteOrderMark,
    /// An f-string (or t-string) whose `{}` hold more than simple code.
    FormatString,
    /// A line with nothing but a backslash.
    BlankContinuation,
    /// A function's name with a non-ASCII letter where `test_` would be:
    /// Python reads some of those as the plain letter.
    FunctionName,
}

impl fmt::Display for Unreadable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unreadable::ByteOrderMark => {
                "the file starts with a byte order mark; save it as UTF-8 without one"
            }
            Unreadable::FormatString => {
                "the check cannot read this f-string; inside its `{}` use no triple quote, backslash, comment or string with braces, and no quote after a `:`, or put the value in a variable first"
            }
            Unreadable::BlankContinuation => {
                "the check cannot read a line with only a backslash; remove the line"
            }
            Unreadable::FunctionName => {
                "the check cannot tell whether this function's name starts with `test_`; write the start of the name in ASCII letters"
            }
        })
    }
}

impl fmt::Display for WorkshopProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WorkshopProblem::UnknownRuntime(id) => {
                write!(f, "`{id}` is not a workshop runtime (only `python`)")
            }
            WorkshopProblem::RuntimeOfOtherTrack { runtime, track } => write!(
                f,
                "runtime `{runtime}` does not belong to track {track}, whose pull requests do not run it; the exercise goes in the workshop of the runtime's own track"
            ),
            WorkshopProblem::UnknownIsland(key) => write!(
                f,
                "`{key}` is not an island (`island` is `<track>/<island>`)"
            ),
            WorkshopProblem::IslandOfOtherTrack(key) => write!(
                f,
                "`{key}` belongs to another track; an exercise follows an island of its own track"
            ),
            WorkshopProblem::NoTitle => {
                f.write_str("expected a `# Title` line and then the statement")
            }
            WorkshopProblem::NoTopLevelTest => f.write_str(
                "no top-level `def test_...`; a test inside a class or a block, async, assigned or imported does not run",
            ),
            WorkshopProblem::UnreadableTests(what) => write!(f, "{what}"),
        }
    }
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::Io(message) => write!(f, "cannot read: {message}"),
            ErrorKind::MissingFile(name) => write!(f, "missing `{name}`"),
            ErrorKind::Toml(message) => write!(f, "TOML: {message}"),
            ErrorKind::Format(message)
            | ErrorKind::Naming(message)
            | ErrorKind::Order(message)
            | ErrorKind::Structure(message)
            | ErrorKind::Parity(message) => f.write_str(message),
            ErrorKind::AssessmentKey(key) => write!(
                f,
                "`{key}` is an assessment key; it belongs in lambdaria-quiz, not in content/"
            ),
            ErrorKind::Duplicate { what, id } => write!(f, "duplicate {what} id `{id}`"),
            ErrorKind::NoteOutsideCode { note, lines } => {
                write!(f, "note for line {note}, but the code has {lines} lines")
            }
            ErrorKind::TooLong { what, words, limit } => {
                write!(f, "{what} has {words} words (limit {limit})")
            }
            ErrorKind::LinkTooLong { bytes, limit } => write!(
                f,
                "the issue link has {bytes} bytes (limit {limit}): shorten the title or the story (encoded, a space or symbol takes 3 bytes and an accented letter 6)"
            ),
            ErrorKind::SummaryMissing { lang } => {
                write!(f, "the summary in `{lang}` is missing or blank")
            }
            ErrorKind::SummaryLineBreak { lang } => {
                write!(
                    f,
                    "the summary in `{lang}` has a line break: it is one line"
                )
            }
            ErrorKind::TitleLineBreak { lang } => {
                write!(f, "the title in `{lang}` has a line break: it is one line")
            }
            ErrorKind::SummaryTooLong { lang, chars, limit } => write!(
                f,
                "the summary in `{lang}` has {chars} characters (limit {limit})"
            ),
            ErrorKind::MissingEn => f.write_str("English version missing"),
            ErrorKind::SlotWithoutQuiz(slot) => {
                write!(f, "slot `{slot}` has no trap or incident in lambdaria-quiz")
            }
            ErrorKind::QuizWithoutSlot(slot) => {
                write!(f, "`{slot}` is not a slot of the lesson in content/")
            }
            ErrorKind::AnswerOutOfRange {
                id,
                answer,
                options,
            } => write!(
                f,
                "`{id}`: answer {answer} (from 0), but there are {options} options"
            ),
            ErrorKind::LineOutsideCode { id, line, lines } => {
                write!(f, "`{id}`: bug line {line}, but the code has {lines} lines")
            }
            ErrorKind::UnknownMaster(id) => write!(f, "no master `{id}` in content/"),
            ErrorKind::TechniqueNotTaught { attack, technique } => write!(
                f,
                "attack `{attack}`: right technique `{technique}` is not taught by any required master"
            ),
            ErrorKind::TrackTag { id, track } => {
                write!(f, "`{id}` has {track} code, so its tag must be \"{track}\"")
            }
            ErrorKind::BoundChapterTag { id, chapter, track } => write!(
                f,
                "`{id}` is in chapter {chapter}, which is bound to {track}, so its tag must be \"{track}\" (or the track of one of the chapter's variants)"
            ),
            ErrorKind::Gap {
                check,
                track,
                id,
                term,
            } => {
                let pass = match track {
                    Track::Java => String::new(),
                    Track::Core => ", no track".to_string(),
                    _ => format!(", {track} track"),
                };
                write!(
                    f,
                    "`{id}` uses `{term}` before the master teaches it ({check} gap check{pass}); teach it in the lesson or declare a prerequisite"
                )
            }
            ErrorKind::FurtherReading {
                master,
                entry,
                problem,
            } => write!(
                f,
                "master `{master}`, further reading entry {entry}: {problem}"
            ),
            ErrorKind::Project(problem) => write!(f, "project: {problem}"),
            ErrorKind::Workshop(problem) => write!(f, "workshop: {problem}"),
        }
    }
}

impl fmt::Display for ContentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{}: {}", self.path.display(), line, self.kind),
            None => write!(f, "{}: {}", self.path.display(), self.kind),
        }
    }
}

// Book ch. 9 (error handling): implementing `std::error::Error` (which needs
// `Debug` and `Display`) makes `ContentError` a real error type that works
// with `?` and `Box<dyn Error>`.
impl std::error::Error for ContentError {}

impl ContentError {
    pub fn new(path: impl Into<PathBuf>, line: Option<usize>, kind: ErrorKind) -> ContentError {
        ContentError {
            path: path.into(),
            line,
            kind,
        }
    }
}

/// A problem while converting the Atlas snapshot (`convert-atlas`, ADR 016).
///
/// The converter stops at the first one: unlike a content check, there is
/// nothing useful to write from a snapshot it does not fully understand.
#[derive(Debug, Clone, PartialEq)]
pub enum AtlasError {
    /// A file could not be read or written.
    Io { path: PathBuf, message: String },
    /// The snapshot is not valid JSON, or has a field or value the converter
    /// does not know (`deny_unknown_fields`).
    Snapshot(String),
    /// A data file of the converter (`atlas-ids.toml`, `atlas-islands.toml`)
    /// is not valid.
    Data(String),
    /// An Atlas id with no English id in `atlas-ids.toml`.
    MissingId {
        kind: &'static str,
        atlas_id: String,
    },
    /// The snapshot does not fit the format, such as a technique that its
    /// region does not define or a region with no island.
    Convert(String),
}

impl AtlasError {
    /// An I/O error on `path`.
    pub fn io(path: &std::path::Path, err: &std::io::Error) -> AtlasError {
        AtlasError::Io {
            path: path.to_path_buf(),
            message: err.to_string(),
        }
    }
}

impl fmt::Display for AtlasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AtlasError::Io { path, message } => write!(f, "{}: {message}", path.display()),
            AtlasError::Snapshot(message) => write!(f, "snapshot: {message}"),
            AtlasError::Data(message) => write!(f, "converter data: {message}"),
            AtlasError::MissingId { kind, atlas_id } => write!(
                f,
                "Atlas {kind} `{atlas_id}` has no English id in crates/content/data/atlas-ids.toml"
            ),
            AtlasError::Convert(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for AtlasError {}

// Book ch. 10 (traits): implementing `From<serde_json::Error>` tells the `?`
// operator how to turn a JSON error into an `AtlasError`, so a function that
// returns `Result<_, AtlasError>` can write `serde_json::from_str(..)?`.
impl From<serde_json::Error> for AtlasError {
    fn from(err: serde_json::Error) -> AtlasError {
        AtlasError::Snapshot(err.to_string())
    }
}

// Book ch. 10 (traits): the same conversion for the TOML data files.
impl From<toml::de::Error> for AtlasError {
    fn from(err: toml::de::Error) -> AtlasError {
        AtlasError::Data(err.to_string())
    }
}

/// A problem that stops `run-examples` before it can judge the examples:
/// a missing tool, a broken dependency list or a file it cannot write.
/// A wrong output is not an error: it is a `Mismatch` in the report.
#[derive(Debug, Clone, PartialEq)]
pub enum RunError {
    /// A file or folder could not be read or written.
    Io { path: PathBuf, message: String },
    /// A program (`java`, `mvn`) could not be started.
    Spawn { program: String, message: String },
    /// The processes an example started could not be stopped.
    KillGroup { group: u32, message: String },
    /// A `deps` entry that is not `group:artifact:version`.
    BadDep(String),
    /// Maven could not fetch the dependencies.
    Maven(String),
    /// A dependency jar that Maven did not put where expected.
    MissingJar(PathBuf),
    /// An example of a kind that no runner of this run takes.
    NoRunner(RunnerKind),
    /// A language's toolchain is missing (a JDK, the pinned Rust release),
    /// with what was tried and how to install it.
    Toolchain { track: Track, message: String },
    /// A bundled file of `data/rust-examples/` that cannot be read.
    PinFile(String),
    /// A Rust example's `deps` names a crate that is not in the pin table.
    UnknownCrate { name: String, example: String },
    /// A Rust example's command is not one of the four forms the runner
    /// runs, or its `--bin` is not the file's stem; with why.
    BadRustCommand { command: String, reason: String },
    /// A Rust example's file name that cannot be a binary's file.
    BadRustFileName(String),
    /// The run would change these crates in the committed `Cargo.lock`.
    LockChanged(Vec<String>),
    /// A `cargo` step of the preparation failed; its output.
    Cargo(String),
    /// The examples' builds went past their limit.
    BuildTimedOut,
    /// An example needs a PostgreSQL (it uses `sqlx`, the Kotlin
    /// `postgresql` pin, the Python `sqlalchemy` pin, the JS/TS `pg` pin or
    /// the Go `pgx` pin, the PHP `pdo-pgsql` pin, the C/C++ `libpq` pin, the
    /// Ruby `pg` or `rails` pin) but
    /// `DATABASE_URL` is not set.
    NoDatabase { example: String, uses: String },
    /// Creating or dropping an example's database failed; `psql`'s output.
    Database(String),
    /// A bundled file of `data/kotlin-examples/` that cannot be read.
    KotlinPinFile(String),
    /// A Kotlin example's `deps` names a pin that is not in the pin table.
    UnknownPin { name: String, example: String },
    /// A Kotlin example's command is not one of the five shapes the runner
    /// runs, or its file or class is not the heading's; with why.
    BadKotlinCommand { command: String, reason: String },
    /// A Kotlin example's file name that cannot be a Kotlin source file.
    BadKotlinFileName(String),
    /// Resolved jars (or checksums) that are not in the committed
    /// `lock.txt`.
    LockMismatch(Vec<String>),
    /// The Kotlin examples' compile went past its limit.
    CompileTimedOut,
    /// The batch compile driver itself failed; its output.
    KotlinCompiler(String),
    /// A bundled file of `data/python-examples/` that cannot be read.
    PythonPinFile(String),
    /// A Python example's `deps` names a pin that is not a dependency group
    /// of the pin table.
    UnknownPythonPin { name: String, example: String },
    /// A Python example's command is not one of the six shapes the runner
    /// runs, or its file is not the heading's; with why.
    BadPythonCommand { command: String, reason: String },
    /// A Python example's file name that cannot be a module's file.
    BadPythonFileName(String),
    /// A `uv` step of the preparation failed (a lock out of date, a hash
    /// mismatch, a package missing from the lock); its output.
    Uv(String),
    /// Creating the Python examples' environments went past its limit.
    EnvironmentsTimedOut,
    /// A bundled file of `data/js-ts-examples/` that cannot be read, or
    /// whose pins disagree.
    JsTsPinFile(String),
    /// A JS/TS example's `deps` names a pin that is not in `lambdariaPins`.
    UnknownJsTsPin { name: String, example: String },
    /// A JS/TS example's command is not one of the five shapes the runner
    /// runs, or its file is not the heading's; with why.
    BadJsTsCommand { command: String, reason: String },
    /// A JS/TS example's file name that the runner cannot use, or that does
    /// not fit its code block's language; with why.
    BadJsTsFile { file: String, reason: String },
    /// A JS/TS example imports something its pins do not allow; with why.
    JsTsImport {
        example: String,
        specifier: String,
        reason: String,
    },
    /// `npm ci` failed (an integrity mismatch, a package missing from the
    /// lock, a lock that disagrees with `package.json`); its output.
    Npm(String),
    /// The batch `tsc` failed in a way no example explains (a bad
    /// `tsconfig.json`); its output.
    Tsc(String),
    /// `npm ci` and the batch `tsc` went past their limit.
    JsTsPrepareTimedOut,
    /// A bundled file of `data/go-examples/` that cannot be read, or whose
    /// pins disagree.
    GoPinFile(String),
    /// A Go example's `deps` names a pin that is not in `pins.toml`.
    UnknownGoPin { name: String, example: String },
    /// A Go example's command is not one of the seven shapes the runner
    /// runs, or its file is not the heading's; with why.
    BadGoCommand { command: String, reason: String },
    /// A Go example's file name that the runner cannot use; with why.
    BadGoFile { file: String, reason: String },
    /// A Go example imports a module its pins do not allow; with why.
    GoImport {
        example: String,
        import: String,
        reason: String,
    },
    /// A `go` step of the preparation failed (`go mod download`, or a batch
    /// `gofmt`/`go vet` that failed in a way no example explains); its
    /// output.
    Go(String),
    /// The preparation of the Go examples went past its limit.
    GoPrepareTimedOut,
    /// A bundled file of `data/csharp-examples/` that cannot be read, or
    /// whose pins disagree.
    CSharpPinFile(String),
    /// A C# example's `deps` names a pin that is not in `pins.toml`.
    UnknownCSharpPin { name: String, example: String },
    /// A C# example's command is not one of the shapes the runner runs, or
    /// its file is not the heading's; with why.
    BadCSharpCommand { command: String, reason: String },
    /// A C# example's file name that the runner cannot use; with why.
    BadCSharpFile { file: String, reason: String },
    /// A `#:` directive (or `#!` line) at the top of a C# example that the
    /// runner does not allow; with why.
    BadCSharpDirective {
        example: String,
        line: String,
        reason: String,
    },
    /// A `dotnet` step of the preparation failed; its output.
    CSharp(String),
    /// The preparation of the C# examples went past its limit.
    CSharpPrepareTimedOut,
    /// A bundled file of `data/php-examples/` that cannot be read, or two
    /// that disagree.
    PhpPinFile(String),
    /// A PHP example's `deps` names a pin that is not in the pin table.
    UnknownPhpPin { name: String, example: String },
    /// A PHP example's command is not one of the four shapes the runner
    /// runs, or its file is not the heading's; with why.
    BadPhpCommand { command: String, reason: String },
    /// A PHP example's file, `deps` or names break a rule; with why.
    BadPhpExample { example: String, reason: String },
    /// Composer, the name check, the lint or PHPStan failed; its output.
    Php(String),
    /// The install and the checks of the PHP examples went past their limit.
    PhpPrepareTimedOut,
    /// A bundled file of `data/ruby-examples/` that cannot be read, or two
    /// that disagree.
    RubyPinFile(String),
    /// A Ruby example's `deps` names a pin that is not in the pin table.
    UnknownRubyPin { name: String, example: String },
    /// A Ruby example's command is not one of the shapes the runner runs, or
    /// its file is not the heading's; with why.
    BadRubyCommand { command: String, reason: String },
    /// A Ruby example's file or `deps` break a rule; with why.
    BadRubyExample { example: String, reason: String },
    /// Bundler or RuboCop failed; its output.
    Ruby(String),
    /// The install and the checks of the Ruby examples went past their limit.
    RubyPrepareTimedOut,
    /// A bundled file of `data/c-cpp-examples/` that cannot be read.
    CCppPinFile(String),
    /// A C or C++ example's `deps` names a pin that is not in the pin table.
    UnknownCCppPin { name: String, example: String },
    /// A C or C++ example's command is not one of the shapes the runner
    /// runs, or its file is not the heading's; with why.
    BadCCppCommand { command: String, reason: String },
    /// A C or C++ example the runner cannot take (file name, info string,
    /// `deps` without a command); with why.
    BadCCppExample { example: String, reason: String },
    /// A step of the C/C++ preparation or run failed.
    CCpp(String),
    /// The C/C++ checks and builds went past their limit.
    CCppPrepareTimedOut,
    /// A preparation step (install, build, check) wrote more than
    /// `OUTPUT_LIMIT` and was stopped.
    PrepareTooMuchOutput,
    /// The shell runner will not run here: as root without the CI opt-in,
    /// the opt-in without root, or a sandbox that cannot be set up; with
    /// why.
    ShellSandbox(String),
    /// `bash` is missing or is not the pinned release; with what was found.
    ShellToolchain(String),
    /// A shell example's command is not `bash <file>`, with the file the
    /// example's heading names.
    BadShellCommand { command: String, file: String },
    /// A shell example's file name that is not a plain file name in its
    /// folder.
    BadShellFileName(String),
}

impl RunError {
    /// An I/O error on `path`.
    pub fn io(path: &std::path::Path, err: &std::io::Error) -> RunError {
        RunError::Io {
            path: path.to_path_buf(),
            message: err.to_string(),
        }
    }
}

impl fmt::Display for RunError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RunError::Io { path, message } => write!(f, "{}: {message}", path.display()),
            RunError::Spawn { program, message } => {
                write!(f, "cannot start `{program}`: {message}")
            }
            RunError::KillGroup { group, message } => {
                write!(f, "cannot kill the process group {group}: {message}")
            }
            RunError::BadDep(dep) => write!(
                f,
                "dependency `{dep}` is not Maven coordinates `group:artifact:version`"
            ),
            RunError::Maven(message) => write!(f, "mvn: {message}"),
            RunError::MissingJar(path) => {
                write!(f, "Maven did not copy the jar {}", path.display())
            }
            RunError::NoRunner(kind) => {
                write!(f, "no runner for the {kind} examples in this run")
            }
            RunError::Toolchain { track, message } => {
                write!(
                    f,
                    "the {track} toolchain for the examples is missing: {message}"
                )
            }
            RunError::PinFile(message) => {
                write!(f, "crates/content/data/rust-examples: {message}")
            }
            RunError::UnknownCrate { name, example } => write!(
                f,
                "{example}: crate `{name}` is not in the pin table (crates/content/data/rust-examples/Cargo.toml); adding a crate is a Dev PR"
            ),
            RunError::BadRustCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; a Rust example runs `cargo run|build|test|clippy --bin <stem>`, optionally with `--release`"
            ),
            RunError::BadRustFileName(name) => write!(
                f,
                "file `{name}` is not a Rust example file name: `<stem>.rs`, the stem of letters, digits and `_`"
            ),
            RunError::LockChanged(crates) => write!(
                f,
                "the run would change {} in crates/content/data/rust-examples/Cargo.lock; update the pin table and the lock together in a Dev PR",
                crates.join(", ")
            ),
            RunError::Cargo(message) => write!(f, "cargo: {message}"),
            RunError::BuildTimedOut => write!(
                f,
                "the Rust examples' builds took longer than {:?}",
                crate::run::rust::BUILD_LIMIT
            ),
            RunError::NoDatabase { example, uses } => write!(
                f,
                "{example} uses {uses} and needs a PostgreSQL: set DATABASE_URL (see CONTRIBUTING.md, \"Database tests\")"
            ),
            RunError::Database(message) => write!(f, "psql: {message}"),
            RunError::KotlinPinFile(message) => {
                write!(f, "crates/content/data/kotlin-examples: {message}")
            }
            RunError::UnknownPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the Kotlin pin table (crates/content/data/kotlin-examples/pins.toml); adding a library is a Dev PR"
            ),
            RunError::BadKotlinCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see docs/content-format.md, \"Real outputs\", for the five Kotlin command shapes"
            ),
            RunError::BadKotlinFileName(name) => write!(
                f,
                "file `{name}` is not a Kotlin example file name: `<name>.kt`, the name of ASCII letters, digits and `_`, not starting with a digit"
            ),
            RunError::LockMismatch(jars) => write!(
                f,
                "resolved jars not in crates/content/data/kotlin-examples/lock.txt: {}; update the pin table and the lock together in a Dev PR",
                jars.join(", ")
            ),
            RunError::CompileTimedOut => write!(
                f,
                "the Kotlin examples' compile took longer than {:?}",
                crate::run::kotlin::COMPILE_LIMIT
            ),
            RunError::KotlinCompiler(message) => write!(f, "Kotlin compile driver: {message}"),
            RunError::PythonPinFile(message) => {
                write!(f, "crates/content/data/python-examples: {message}")
            }
            RunError::UnknownPythonPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the Python pin table (crates/content/data/python-examples/pyproject.toml); adding a library is a Dev PR"
            ),
            RunError::BadPythonCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see docs/content-format.md, \"Real outputs\", for the six Python command shapes"
            ),
            RunError::BadPythonFileName(name) => write!(
                f,
                "file `{name}` is not a Python example file name: `<module>.py`, the module a valid ASCII identifier"
            ),
            RunError::Uv(message) => write!(f, "uv: {message}"),
            RunError::EnvironmentsTimedOut => write!(
                f,
                "creating the Python examples' environments took longer than {:?}",
                crate::run::python::ENVIRONMENTS_LIMIT
            ),
            RunError::JsTsPinFile(message) => {
                write!(f, "crates/content/data/js-ts-examples: {message}")
            }
            RunError::UnknownJsTsPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the JS/TS pin table (`lambdariaPins` in crates/content/data/js-ts-examples/package.json); adding a library is a Dev PR"
            ),
            RunError::BadJsTsCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see docs/content-format.md, \"Real outputs\", for the five JS/TS command shapes"
            ),
            RunError::BadJsTsFile { file, reason } => {
                write!(f, "file `{file}` is not a JS/TS example file: {reason}")
            }
            RunError::JsTsImport {
                example,
                specifier,
                reason,
            } => write!(f, "{example}: import `{specifier}`: {reason}"),
            RunError::Npm(message) => write!(f, "npm ci: {message}"),
            RunError::Tsc(message) => write!(f, "tsc: {message}"),
            RunError::JsTsPrepareTimedOut => write!(
                f,
                "`npm ci` and the batch `tsc` of the JS/TS examples took longer than {:?}",
                crate::run::js_ts::PREPARE_LIMIT
            ),
            RunError::GoPinFile(message) => {
                write!(f, "crates/content/data/go-examples: {message}")
            }
            RunError::UnknownGoPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the Go pin table (crates/content/data/go-examples/pins.toml); adding a module is a Dev PR"
            ),
            RunError::BadGoCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see docs/content-format.md, \"Real outputs\", for the seven Go command shapes"
            ),
            RunError::BadGoFile { file, reason } => {
                write!(f, "file `{file}` is not a Go example file: {reason}")
            }
            RunError::GoImport {
                example,
                import,
                reason,
            } => write!(f, "{example}: import \"{import}\": {reason}"),
            RunError::Go(message) => write!(f, "go: {message}"),
            RunError::GoPrepareTimedOut => write!(
                f,
                "`go mod download` and the batch `gofmt` and `go vet` of the Go examples took longer than {:?}",
                crate::run::go::PREPARE_LIMIT
            ),
            RunError::CSharpPinFile(message) => {
                write!(f, "crates/content/data/csharp-examples: {message}")
            }
            RunError::UnknownCSharpPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the C# pin table (crates/content/data/csharp-examples/pins.toml); adding a package is a Dev PR"
            ),
            RunError::BadCSharpCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see docs/content-format.md, \"Real outputs\", for the C# command shapes"
            ),
            RunError::BadCSharpFile { file, reason } => {
                write!(f, "file `{file}` is not a C# example file: {reason}")
            }
            RunError::BadCSharpDirective {
                example,
                line,
                reason,
            } => write!(f, "{example}: `{line}`: {reason}"),
            RunError::CSharp(message) => write!(f, "dotnet: {message}"),
            RunError::CSharpPrepareTimedOut => write!(
                f,
                "the restore, the format check and the builds of the C# examples took longer than {:?}",
                crate::run::csharp::PREPARE_LIMIT
            ),
            RunError::PhpPinFile(message) => {
                write!(f, "crates/content/data/php-examples: {message}")
            }
            RunError::UnknownPhpPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the PHP pin table (crates/content/data/php-examples/composer.json); adding a package is a Dev PR"
            ),
            RunError::BadPhpCommand { command, reason } => {
                write!(f, "command `{command}`: {reason}")
            }
            RunError::BadPhpExample { example, reason } => write!(f, "{example}: {reason}"),
            RunError::Php(message) => write!(f, "php: {message}"),
            RunError::RubyPinFile(message) => {
                write!(f, "crates/content/data/ruby-examples: {message}")
            }
            RunError::UnknownRubyPin { name, example } => write!(
                f,
                "{example}: `{name}` is not in the Ruby pin table (crates/content/data/ruby-examples/pins.toml); adding a gem is a Dev PR"
            ),
            RunError::BadRubyCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see the Ruby command shapes in docs/content-format.md"
            ),
            RunError::BadRubyExample { example, reason } => write!(f, "{example}: {reason}"),
            RunError::Ruby(message) => write!(f, "ruby: {message}"),
            RunError::RubyPrepareTimedOut => write!(
                f,
                "the install and the checks of the Ruby examples took longer than {:?}",
                crate::run::ruby::PREPARE_LIMIT
            ),
            RunError::CCppPinFile(message) => {
                write!(f, "crates/content/data/c-cpp-examples: {message}")
            }
            RunError::UnknownCCppPin { name, example } => write!(
                f,
                "{example}: pin `{name}` is not in the pin table (crates/content/data/c-cpp-examples/pins.toml); adding a pin is a Dev PR"
            ),
            RunError::BadCCppCommand { command, reason } => write!(
                f,
                "command `{command}`: {reason}; see the C and C++ command shapes in docs/content-format.md"
            ),
            RunError::BadCCppExample { example, reason } => write!(f, "{example}: {reason}"),
            RunError::CCpp(message) => write!(f, "c-cpp: {message}"),
            RunError::CCppPrepareTimedOut => write!(
                f,
                "the C and C++ checks and builds took longer than {:?}",
                crate::run::c_cpp::PREPARE_LIMIT
            ),
            RunError::PrepareTooMuchOutput => write!(
                f,
                "a preparation step of the examples wrote more than {} MiB and was stopped",
                crate::run::OUTPUT_LIMIT / (1024 * 1024)
            ),
            RunError::PhpPrepareTimedOut => write!(
                f,
                "the install and the checks of the PHP examples took longer than {:?}",
                crate::run::php::PREPARE_LIMIT
            ),
            RunError::ShellSandbox(message) => {
                write!(f, "the shell examples cannot run here: {message}")
            }
            RunError::ShellToolchain(message) => write!(
                f,
                "the shell toolchain for the examples is missing: {message}"
            ),
            RunError::BadShellCommand { command, file } => write!(
                f,
                "command `{command}`: a shell example runs `bash {file}` only"
            ),
            RunError::BadShellFileName(name) => write!(
                f,
                "`{name}` cannot be a shell example's file: use a plain file name such as `pipes.sh`"
            ),
        }
    }
}

impl std::error::Error for RunError {}
