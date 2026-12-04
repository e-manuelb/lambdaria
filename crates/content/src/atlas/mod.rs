//! The one-shot Atlas converter (`lambdaria-content convert-atlas`, ADR
//! 016): reads the snapshot that `tools/atlas/export.mjs` wrote and writes
//! the lesson tree (`content/`) and the assessment tree (`lambdaria-quiz`).
//!
//! - `snapshot`: the snapshot's serde types (the Atlas field names);
//! - `ids` and `layout`: where each Atlas id and region goes;
//! - `convert`: snapshot → files, in memory;
//! - `write`: the TOML and Markdown helpers, and the files on disk.

pub mod convert;
pub mod ids;
pub mod layout;
pub mod snapshot;
pub mod write;

use std::fs;
use std::path::Path;

pub use convert::{Output, convert};

use crate::error::AtlasError;
use ids::IdMap;
use layout::Layout;
use snapshot::Snapshot;

/// Reads the snapshot at `snapshot`, converts it with the bundled id
/// mapping and layout, and writes both trees. `only` (`<track>/<island>`)
/// limits the run to one island.
pub fn run(
    snapshot: &Path,
    content: &Path,
    quiz: &Path,
    only: Option<&str>,
) -> Result<Output, AtlasError> {
    // Book ch. 9 (error handling): each `?` stops at the first error and
    // returns it; `map_err` first adds the path to an I/O error.
    let text = fs::read_to_string(snapshot).map_err(|err| AtlasError::io(snapshot, &err))?;
    let snapshot = Snapshot::from_json(&text)?;
    let output = convert(&snapshot, &IdMap::bundled()?, &Layout::bundled()?, only)?;
    write::write_output(&output, content, quiz)?;
    Ok(output)
}
