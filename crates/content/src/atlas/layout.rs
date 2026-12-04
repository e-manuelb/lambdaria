//! Where each Atlas region goes: its track, its island, the island order
//! and the track and island names (`crates/content/data/atlas-islands.toml`).
//! The names are content in both languages, never strings in code.

use std::collections::BTreeSet;

use lambdaria_shared::content::{Track, is_kebab_case};
use serde::Deserialize;

use crate::error::AtlasError;

const BUNDLED: &str = include_str!("../../data/atlas-islands.toml");

/// The track and island layout.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub tracks: Vec<TrackLayout>,
    /// Islands in the order they are written; `order` is per track.
    pub islands: Vec<IslandLayout>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrackLayout {
    pub id: Track,
    pub pt: Names,
    pub en: Option<Names>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IslandLayout {
    pub track: Track,
    pub id: String,
    pub order: u16,
    /// Atlas regions, in the order their masters are numbered.
    pub atlas_regions: Vec<String>,
    pub pt: Names,
    pub en: Option<Names>,
}

impl IslandLayout {
    /// `<track>/<island>`, as in `i18n.toml` and `--only`.
    pub fn key(&self) -> String {
        format!("{}/{}", self.track, self.id)
    }
}

/// A track's or island's name and intro in one language.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Names {
    pub name: String,
    pub intro: String,
}

impl Layout {
    /// The layout in `crates/content/data/atlas-islands.toml`.
    pub fn bundled() -> Result<Layout, AtlasError> {
        Layout::parse(BUNDLED)
    }

    /// Parses a layout file: island ids are kebab-case, and every track
    /// and region appears once.
    pub fn parse(src: &str) -> Result<Layout, AtlasError> {
        let layout: Layout = toml::from_str(src)?;
        let mut regions = BTreeSet::new();
        let mut keys = BTreeSet::new();
        for island in &layout.islands {
            if !is_kebab_case(&island.id) || !keys.insert(island.key()) {
                return Err(AtlasError::Data(format!(
                    "island `{}` is not kebab-case or is listed twice",
                    island.key()
                )));
            }
            if !layout.tracks.iter().any(|track| track.id == island.track) {
                return Err(AtlasError::Data(format!(
                    "island `{}`: its track has no [[tracks]] entry",
                    island.key()
                )));
            }
            if let Some(region) = island.atlas_regions.iter().find(|r| !regions.insert(*r)) {
                return Err(AtlasError::Data(format!(
                    "Atlas region `{region}` is in two islands"
                )));
            }
        }
        Ok(layout)
    }

    /// The island an Atlas region belongs to.
    pub fn island_of(&self, region: &str) -> Option<&IslandLayout> {
        self.islands
            .iter()
            .find(|island| island.atlas_regions.iter().any(|r| r == region))
    }

    pub fn track(&self, track: Track) -> Option<&TrackLayout> {
        self.tracks.iter().find(|layout| layout.id == track)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_layout_follows_the_owner_decisions() {
        let layout = Layout::bundled().unwrap();
        let mut core: Vec<(u16, &str)> = layout
            .islands
            .iter()
            .filter(|island| island.track == Track::Core)
            .map(|island| (island.order, island.id.as_str()))
            .collect();
        core.sort();
        // Owner decision 3: the Atlas order.
        let ids: Vec<&str> = core.iter().map(|(_, id)| *id).collect();
        assert_eq!(
            ids,
            [
                "networking",
                "algorithms",
                "delivery",
                "data",
                "http-security",
                "scale-observability",
                "architecture",
                "fintech",
                "ai",
                "system-design",
                "career",
            ]
        );
        let orders: Vec<u16> = core.iter().map(|(order, _)| *order).collect();
        assert_eq!(orders, (1..=11).collect::<Vec<u16>>());
        // Owner decision 4: the two Atlas Java regions are the Java islands.
        assert_eq!(layout.island_of("jvm").unwrap().key(), "java/jvm");
        assert_eq!(layout.island_of("vale").unwrap().key(), "java/spring");
        assert_eq!(layout.island_of("dojo").unwrap().key(), "core/algorithms");
    }
}
