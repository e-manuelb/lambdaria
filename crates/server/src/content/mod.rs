//! Lessons on the server (ADR 029): the `import` subcommand writes a content
//! version into PostgreSQL, and at startup the server loads the active one
//! into an in-memory catalog, which the public content routes serve.

pub mod import;
pub(crate) mod routes;
pub mod store;

/// What `/health` says about the content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContentState {
    /// The active version has lessons and the assessment.
    Ok,
    /// The active version was imported without the quiz: lessons can be
    /// read, but nothing can be judged.
    LessonsOnly,
    /// No catalog: no database, or nothing imported yet.
    Off,
}

impl ContentState {
    /// The value shown in `/health`.
    pub fn as_str(self) -> &'static str {
        match self {
            ContentState::Ok => "ok",
            ContentState::LessonsOnly => "lessons-only",
            ContentState::Off => "off",
        }
    }
}
