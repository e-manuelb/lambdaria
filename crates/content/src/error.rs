//! The one error type of this crate: a problem found in a content file,
//! with the file and, when known, the line.

use std::fmt;
use std::path::PathBuf;

use lambdaria_shared::content::Track;

use crate::gaps::GapCheck;
use crate::run::rust::TOOLCHAIN;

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
    Gap {
        check: GapCheck,
        id: String,
        term: String,
    },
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
                "`{id}` is in chapter {chapter}, which is bound to {track}, so its tag must be \"{track}\""
            ),
            ErrorKind::Gap { check, id, term } => write!(
                f,
                "`{id}` uses `{term}` before the master teaches it ({check} gap check); teach it in the lesson or declare a prerequisite"
            ),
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
    /// A `deps` entry that is not `group:artifact:version`.
    BadDep(String),
    /// Maven could not fetch the dependencies.
    Maven(String),
    /// A dependency jar that Maven did not put where expected.
    MissingJar(PathBuf),
    /// A Rust `deps` entry that is not `name@=x.y.z [features=a,b]`, with
    /// what is wrong in it.
    BadCrateDep { dep: String, reason: &'static str },
    /// A Rust example's shown command that is not a `cargo run` the runner
    /// can reproduce.
    BadCommand(String),
    /// The pinned Rust toolchain is not installed; `rustup`'s message.
    Toolchain(String),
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
            RunError::BadDep(dep) => write!(
                f,
                "dependency `{dep}` is not Maven coordinates `group:artifact:version`"
            ),
            RunError::Maven(message) => write!(f, "mvn: {message}"),
            RunError::MissingJar(path) => {
                write!(f, "Maven did not copy the jar {}", path.display())
            }
            RunError::BadCrateDep { dep, reason } => write!(
                f,
                "crate dependency `{dep}`: {reason}; write `name@=x.y.z` or `name@=x.y.z features=a,b`"
            ),
            RunError::BadCommand(command) => write!(
                f,
                "command `{command}` is not `cargo run [--release] [-- <args>]`, the only form a Rust example runs with"
            ),
            RunError::Toolchain(message) => write!(
                f,
                "the Rust toolchain {TOOLCHAIN} for the examples is not installed ({message}); install it with `rustup toolchain install {TOOLCHAIN} --profile minimal`"
            ),
        }
    }
}

impl std::error::Error for RunError {}
