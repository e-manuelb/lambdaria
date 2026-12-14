//! The colours shared across the client: the characters', the minimap's,
//! and the ink and light of the click markers. The floors and objects of
//! the top-down view have their own (`topdown::palette`).
//!
//! The colours are the ones of the approved references: the HUD sheet of
//! M1.5 Task 3 (minimap and markers) and the characters of spec 11.

use lambdaria_shared::map::ObjectKind;

use super::color::Rgba;

/// The flat colours of the minimap (HUD sheet, M1.5 Task 3, choice 2; the
/// markers of the M4 reference).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinimapColors {
    pub grass: Rgba,
    pub path: Rgba,
    pub cobble: Rgba,
    pub sand: Rgba,
    pub water: Rgba,
    pub planks: Rgba,
    pub soil: Rgba,
    /// The arena's stone slabs (M4).
    pub stone: Rgba,
    /// Around a map that does not reach the panel's edges (a room).
    pub void: Rgba,
    /// Objects the sheet gives no colour.
    pub other: Rgba,
    /// You: a coral dot with a white ring.
    pub you: Rgba,
    pub you_ring: Rgba,
    /// Others: white dots with a dark outline.
    pub others: Rgba,
    pub others_ring: Rgba,
    /// A door that leads somewhere: cyan in a dark ring, so it never reads
    /// as a master's gold.
    pub door: Rgba,
    /// A master with a lesson to play (gold "!"), and one whose lessons are
    /// done (green, like the check over its head).
    pub master: Rgba,
    pub master_done: Rgba,
    /// The dock's boat: its pale hull.
    pub boat: Rgba,
}

/// The plaza's minimap colours.
pub const MINIMAP: MinimapColors = MinimapColors {
    grass: Rgba::hex(0x68a84e),
    path: Rgba::hex(0xd8c49a),
    cobble: Rgba::hex(0xcfc7b8),
    sand: Rgba::hex(0xe2cf9a),
    water: Rgba::hex(0x4f9fd0),
    planks: Rgba::hex(0xa87a52),
    soil: Rgba::hex(0x8a5a3a),
    stone: Rgba::hex(0x7a7288),
    void: Rgba::hex(0x14111b),
    other: Rgba::hex(0x5a5068),
    you: Rgba::hex(0xff5a4f),
    you_ring: Rgba::WHITE,
    others: Rgba::WHITE,
    others_ring: Rgba::hex(0x1d1a24),
    door: Rgba::hex(0x5ad8f0),
    master: Rgba::hex(0xffd23f),
    master_done: Rgba::hex(0x5ac86a),
    boat: Rgba::hex(0xe8e0d0),
};

/// The deep blue the minimap's ground sinks into at night; the markers
/// stay bright.
const MINIMAP_NIGHT: Rgba = Rgba::hex(0x0e1a2a);

/// A ground or object colour of the minimap by night.
pub fn minimap_night(c: Rgba) -> Rgba {
    c.mix(MINIMAP_NIGHT, 0.55)
}

/// The minimap colour of an object kind (HUD sheet, choice 2); `None` for
/// the pieces it leaves out (wall pieces, the room's door) and for
/// buildings, which show their roof (`topdown::palette::roof`).
pub fn minimap_object(kind: ObjectKind) -> Option<Rgba> {
    // Book ch. 6 (match): every kind is named, so a new kind on the sheet
    // does not compile until it gets a colour here.
    let hex = match kind {
        ObjectKind::Tree => 0x2f6b34,
        ObjectKind::Fountain => 0x8fcbe8,
        ObjectKind::Bench => 0x9c6a3e,
        ObjectKind::ChairWood => 0xd9645a,
        ObjectKind::Sofa => 0x6f9fd6,
        ObjectKind::Fence => 0xefe6d2,
        ObjectKind::LampPost => 0x3a3040,
        ObjectKind::Signpost | ObjectKind::NoticeBoard => 0x7a5235,
        ObjectKind::FlowerBed => 0xe86a92,
        ObjectKind::DeskStudy | ObjectKind::TableStudy => 0x6b4a2f,
        ObjectKind::Bookshelf => 0x4a2f1e,
        ObjectKind::FloorLamp => 0xf6dfa8,
        ObjectKind::PlantPot => 0x3f7d3a,
        // The island and arena kinds (M4 reference, `minimap`): the bushes
        // and the dais show; the boat has its own colour (`boat`).
        ObjectKind::CoffeeBush => 0x3a6a2a,
        ObjectKind::Dais => 0xb8b0c4,
        ObjectKind::Rug => 0xb0434f,
        ObjectKind::DeskComputer | ObjectKind::ChairOffice | ObjectKind::TvStand => 0x5a5068,
        ObjectKind::BuildingStudyRoom
        | ObjectKind::BuildingCafe
        | ObjectKind::BuildingLibrary
        | ObjectKind::BuildingArena
        | ObjectKind::HouseSmall
        | ObjectKind::DoorInterior
        | ObjectKind::Blackboard
        | ObjectKind::Window
        | ObjectKind::Poster => return None,
        // The rest of the island and arena kinds lie low or flat: the floor
        // under them shows.
        ObjectKind::SackPile
        | ObjectKind::Barrel
        | ObjectKind::PortSign
        | ObjectKind::DryingFloor
        | ObjectKind::Boat
        | ObjectKind::RoasterShed
        | ObjectKind::Brazier
        | ObjectKind::FloorMark
        | ObjectKind::WallBanner => return None,
    };
    Some(Rgba::hex(hex))
}

/// The full set of colours the client draws with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub minimap: MinimapColors,
    /// The dark ink of outlines, the background and the markers.
    pub ink: Rgba,
    /// Warm light: the click marker.
    pub light: Rgba,
    /// The red of the "can't go there" marker.
    pub accent: Rgba,
    /// The characters' colours.
    pub character: CharacterPalette,
}

/// The colours of the characters (spec 11).
/// A `Look` from the server picks one entry
/// of each list by index; the lengths match the counts in
/// `lambdaria_shared::protocol::Look` (a test checks it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CharacterPalette {
    /// Lightest first, as `Look::skin` expects.
    pub skins: [Rgba; 8],
    /// Black, browns, auburn, blond and grey. The beard uses it too.
    pub hairs: [Rgba; 6],
    pub shirts: [Rgba; 8],
    pub pants: Rgba,
    pub shoes: Rgba,
    /// The light sole under each shoe.
    pub sole: Rgba,
    /// Dot eyes: the pupil and the lash line.
    pub eye: Rgba,
    /// The white of the eyes.
    pub eye_white: Rgba,
    /// The highlight in each eye.
    pub eye_glint: Rgba,
    /// Mixed into the skin for the blush on the cheeks.
    pub blush: Rgba,
    /// Mixed into the skin for the small smile.
    pub mouth: Rgba,
    /// The frame of the glasses.
    pub glasses: Rgba,
    /// The 1-pixel outline around the whole character.
    pub outline: Rgba,
    /// The soft shadow on the ground under the feet.
    pub ground_shadow: Rgba,
    /// The pill behind a name, your own name's pill, and the name itself.
    pub name_backing: Rgba,
    pub name_you: Rgba,
    pub name_text: Rgba,
    /// The thin line from a moved name to its player's head.
    pub name_leader: Rgba,
}

pub const CHARACTERS: CharacterPalette = CharacterPalette {
    skins: [
        Rgba::hex(0xf3d3b0),
        Rgba::hex(0xf1c7a0),
        Rgba::hex(0xe8b48c),
        Rgba::hex(0xd9a07a),
        Rgba::hex(0xc58c63),
        Rgba::hex(0xa8724c),
        Rgba::hex(0x8d5a3b),
        Rgba::hex(0x6e4630),
    ],
    hairs: [
        Rgba::hex(0x1a1a1a),
        Rgba::hex(0x3b2416),
        Rgba::hex(0x5a3a22),
        Rgba::hex(0x8a3a22),
        Rgba::hex(0xd9a441),
        Rgba::hex(0xc9c4ba),
    ],
    shirts: [
        Rgba::hex(0xe2574c),
        Rgba::hex(0x4f8fe0),
        Rgba::hex(0x55b37a),
        Rgba::hex(0x9a6ad6),
        Rgba::hex(0xe0a03a),
        Rgba::hex(0x3a7a9a),
        Rgba::hex(0xc8312a),
        Rgba::hex(0xf0ece0),
    ],
    pants: Rgba::hex(0x34426a),
    shoes: Rgba::hex(0x4a3428),
    sole: Rgba::hex(0xece6da),
    eye: Rgba::hex(0x231c22),
    eye_white: Rgba::hex(0xfbf8f2),
    eye_glint: Rgba::WHITE,
    blush: Rgba::hex(0xe8606a),
    mouth: Rgba::hex(0x7a2a30),
    glasses: Rgba::hex(0x2a2430),
    outline: Rgba::hex(0x1d1a24),
    ground_shadow: Rgba::BLACK.alpha(64),
    // The approved HUD reference: rgba(20, 16, 28, 0.78) and #d9534f.
    name_backing: Rgba::hex(0x14101c).alpha(199),
    name_you: Rgba::hex(0xd9534f),
    name_text: Rgba::WHITE,
    name_leader: Rgba::WHITE.alpha(128),
};

impl Palette {
    pub fn plaza() -> Palette {
        Palette {
            minimap: MINIMAP,
            ink: Rgba::hex(0x1d1a24),
            light: Rgba::hex(0xfff3c4),
            accent: Rgba::hex(0xc8312a),
            character: CHARACTERS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::CHARACTERS;
    use lambdaria_shared::protocol::Look;

    #[test]
    fn palette_matches_the_look_counts() {
        assert_eq!(CHARACTERS.skins.len(), usize::from(Look::SKIN_TONES));
        assert_eq!(CHARACTERS.hairs.len(), usize::from(Look::HAIR_COLORS));
        assert_eq!(CHARACTERS.shirts.len(), usize::from(Look::SHIRT_COLORS));
    }
}
