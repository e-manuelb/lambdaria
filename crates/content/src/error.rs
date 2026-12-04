//! The one error type of this crate: a problem found in a content file,
//! with the file and, when known, the line.

use std::fmt;
use std::path::PathBuf;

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
