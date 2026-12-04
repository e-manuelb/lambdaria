//! The Atlas id → English id mapping (`crates/content/data/atlas-ids.toml`,
//! ADR 014). Masters, techniques and bosses each have their own table; an
//! Atlas id with no entry is an error, never a guess. A track master's entry
//! also names its curriculum topic (spec 7.2, C0 owner decision 4).

use std::collections::BTreeMap;

use lambdaria_shared::content::is_kebab_case;
use serde::Deserialize;

use crate::error::AtlasError;

/// The reviewed mapping shipped with the crate.
const BUNDLED: &str = include_str!("../../data/atlas-ids.toml");

/// The curriculum topics of a language track (spec 7.2, the minimum
/// curriculum), in the spec's order.
pub const TOPICS: [&str; 8] = [
    "fundamentals",
    "types-memory",
    "collections-generics",
    "errors",
    "concurrency",
    "backend",
    "testing-tooling",
    "runtime-performance",
];

/// `atlas-ids.toml` as written.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct IdFile {
    #[serde(default)]
    masters: Vec<MasterEntry>,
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

/// A `[[masters]]` entry: the ids, plus the curriculum topic of a track
/// master (none for a core master).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MasterEntry {
    atlas_id: String,
    id: String,
    topic: Option<String>,
}

/// Lookups from Atlas ids to English ids.
#[derive(Debug)]
pub struct IdMap {
    masters: BTreeMap<String, String>,
    /// Topics by Atlas master id; only track masters have one.
    topics: BTreeMap<String, String>,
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
        let mut topics = BTreeMap::new();
        let mut masters = Vec::new();
        for MasterEntry {
            atlas_id,
            id,
            topic,
        } in file.masters
        {
            if let Some(topic) = topic {
                if !TOPICS.contains(&topic.as_str()) {
                    return Err(AtlasError::Data(format!(
                        "masters: `{atlas_id}` has topic `{topic}`, which is not one of {TOPICS:?}"
                    )));
                }
                topics.insert(atlas_id.clone(), topic);
            }
            masters.push(IdEntry { atlas_id, id });
        }
        Ok(IdMap {
            masters: table("masters", masters)?,
            topics,
            techniques: table("techniques", file.techniques)?,
            bosses: table("bosses", file.bosses)?,
        })
    }

    pub fn master(&self, atlas_id: &str) -> Result<&str, AtlasError> {
        lookup(&self.masters, "master", atlas_id)
    }

    /// The curriculum topic of a track master, if its entry has one.
    pub fn topic(&self, atlas_id: &str) -> Option<&str> {
        self.topics.get(atlas_id).map(String::as_str)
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
        // Owner decision 4: each of the 33 Java masters has its topic.
        assert_eq!(ids.topics.len(), 33);
    }

    #[test]
    fn unknown_topic_is_error() {
        let src = "[[masters]]\natlas_id = \"a\"\nid = \"x\"\ntopic = \"frameworks\"\n";
        assert!(matches!(IdMap::parse(src), Err(AtlasError::Data(_))));
    }

    #[test]
    fn repeated_english_id_is_error() {
        let src = "[[masters]]\natlas_id = \"a\"\nid = \"x\"\n\n[[masters]]\natlas_id = \"b\"\nid = \"x\"\n";
        assert!(matches!(IdMap::parse(src), Err(AtlasError::Data(_))));
    }
}
