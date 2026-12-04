//! The Atlas id → English id mapping (`crates/content/data/atlas-ids.toml`,
//! ADR 014). Masters, techniques and bosses each have their own table; an
//! Atlas id with no entry is an error, never a guess.

use std::collections::BTreeMap;

use lambdaria_shared::content::is_kebab_case;
use serde::Deserialize;

use crate::error::AtlasError;

/// The reviewed mapping shipped with the crate.
const BUNDLED: &str = include_str!("../../data/atlas-ids.toml");

/// `atlas-ids.toml` as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdFile {
    #[serde(default)]
    masters: Vec<IdEntry>,
    #[serde(default)]
    techniques: Vec<IdEntry>,
    #[serde(default)]
    bosses: Vec<IdEntry>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdEntry {
    atlas_id: String,
    id: String,
}

/// Lookups from Atlas ids to English ids.
#[derive(Debug)]
pub struct IdMap {
    masters: BTreeMap<String, String>,
    techniques: BTreeMap<String, String>,
    bosses: BTreeMap<String, String>,
}

impl IdMap {
    /// The mapping in `crates/content/data/atlas-ids.toml`.
    pub fn bundled() -> Result<IdMap, AtlasError> {
        IdMap::parse(BUNDLED)
    }

    /// Parses a mapping file. Every English id must be kebab-case, and
    /// neither side may repeat inside a table.
    pub fn parse(src: &str) -> Result<IdMap, AtlasError> {
        let file: IdFile = toml::from_str(src)?;
        Ok(IdMap {
            masters: table("masters", file.masters)?,
            techniques: table("techniques", file.techniques)?,
            bosses: table("bosses", file.bosses)?,
        })
    }

    pub fn master(&self, atlas_id: &str) -> Result<&str, AtlasError> {
        lookup(&self.masters, "master", atlas_id)
    }

    pub fn technique(&self, atlas_id: &str) -> Result<&str, AtlasError> {
        lookup(&self.techniques, "technique", atlas_id)
    }

    pub fn boss(&self, atlas_id: &str) -> Result<&str, AtlasError> {
        lookup(&self.bosses, "boss", atlas_id)
    }

    /// Whether `atlas_id` is a boss (a boss may require an earlier boss).
    pub fn is_boss(&self, atlas_id: &str) -> bool {
        self.bosses.contains_key(atlas_id)
    }
}

fn table(name: &str, entries: Vec<IdEntry>) -> Result<BTreeMap<String, String>, AtlasError> {
    let mut map = BTreeMap::new();
    let mut english = BTreeMap::new();
    for IdEntry { atlas_id, id } in entries {
        if !is_kebab_case(&id) {
            return Err(AtlasError::Data(format!(
                "{name}: `{id}` (for `{atlas_id}`) is not kebab-case"
            )));
        }
        if let Some(other) = english.insert(id.clone(), atlas_id.clone()) {
            return Err(AtlasError::Data(format!(
                "{name}: `{id}` is the English id of both `{other}` and `{atlas_id}`"
            )));
        }
        if map.insert(atlas_id.clone(), id).is_some() {
            return Err(AtlasError::Data(format!(
                "{name}: `{atlas_id}` is listed twice"
            )));
        }
    }
    Ok(map)
}

fn lookup<'a>(
    map: &'a BTreeMap<String, String>,
    kind: &'static str,
    atlas_id: &str,
) -> Result<&'a str, AtlasError> {
    map.get(atlas_id)
        .map(String::as_str)
        .ok_or_else(|| AtlasError::MissingId {
            kind,
            atlas_id: atlas_id.to_string(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_mapping_loads() {
        let ids = IdMap::bundled().unwrap();
        assert_eq!(ids.masters.len(), 128);
        assert_eq!(ids.techniques.len(), 381);
        assert_eq!(ids.bosses.len(), 17);
    }

    #[test]
    fn repeated_english_id_is_error() {
        let src = "[[masters]]\natlas_id = \"a\"\nid = \"x\"\n\n[[masters]]\natlas_id = \"b\"\nid = \"x\"\n";
        assert!(matches!(IdMap::parse(src), Err(AtlasError::Data(_))));
    }
}
