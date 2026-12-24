//! The top-down palette: the colours of the approved references
//! (`docs/superpowers/specs/assets/top-down-village.html`, its `P` table,
//! and the object and map sheets of M1.6 Tasks 1 and 2), named once.
//!
//! By night nothing gets a colour of its own: the night pass (`night.rs`)
//! multiplies the day colours by a dusky tint, except the lit pixels
//! below, which keep their colour.

use lambdaria_shared::content::{IslandRef, Track};
use lambdaria_shared::map::{ARENA_GENERIC, ISLAND_GENERIC, ObjectKind};

use crate::render::color::Rgba;

const fn c(rgb: u32) -> Rgba {
    Rgba::hex(rgb)
}

// Floors.
pub const GRASS: Rgba = c(0x7aa84c);
pub const GRASS_D: Rgba = c(0x64923c);
pub const GRASS_L: Rgba = c(0x93bf5c);
pub const GRASS_T: Rgba = c(0x4f7f30);
pub const STONE: [Rgba; 4] = [c(0xc9bea9), c(0xbdb19d), c(0xd3c8b4), c(0xc2b6a0)];
pub const MORTAR: Rgba = c(0x8a7f70);
pub const DIRT: Rgba = c(0xc9a26e);
pub const DIRT_D: Rgba = c(0xb08757);
pub const DIRT_L: Rgba = c(0xdcb889);
pub const SAND: Rgba = c(0xe2cf96);
pub const SAND_D: Rgba = c(0xcdb87c);
pub const SAND_L: Rgba = c(0xf0e2b4);
pub const WATER: Rgba = c(0x4f9fc8);
pub const WATER_D: Rgba = c(0x3f88b2);
pub const WATER_L: Rgba = c(0xa3dcf2);
pub const FOAM: Rgba = c(0xd6eef7);
pub const FLOOR: Rgba = c(0xb47c4a);
pub const FLOOR_D: Rgba = c(0x93603a);
pub const FLOOR_L: Rgba = c(0xc8925c);
/// The odd flower on the grass, and the pebble on a dirt path.
pub const FLOWERS: [Rgba; 4] = [c(0xf2f0ea), c(0xf2c14a), c(0xe86ab0), c(0xe0505a)];
pub const PEBBLE: Rgba = c(0x9a9286);
pub const PEBBLE_L: Rgba = c(0xc8c0b4);
pub const SHELL: Rgba = c(0xf6efe0);

// Wood, leaves, metal.
pub const WOOD: Rgba = c(0x9c6a3c);
pub const WOOD_D: Rgba = c(0x744a26);
pub const WOOD_L: Rgba = c(0xb98654);
pub const WOOD_EDGE: Rgba = c(0xd6a370);
pub const KNOT: Rgba = c(0x5a3a20);
pub const LEAF: Rgba = c(0x3f7a34);
pub const LEAF_D: Rgba = c(0x2d5a27);
pub const LEAF_L: Rgba = c(0x5f9f45);
pub const LEAF_LL: Rgba = c(0x84c05a);
pub const METAL: Rgba = c(0x3a3a44);
pub const METAL_L: Rgba = c(0x5a5a66);
pub const METAL_D: Rgba = c(0x2a2a32);
/// The cream of building walls.
pub const WALL: Rgba = c(0xefe2c8);
/// Brass knobs, a candle flame, a flower's heart.
pub const GOLD: Rgba = c(0xf2c14a);
pub const PAPER: Rgba = c(0xf2efe6);
pub const LINE: Rgba = c(0x8a8a99);

// The room walls (maps sheet, wall rule).
pub const ROOM_WALL: Rgba = c(0xe7d6b8);
pub const ROOM_WALL_STRIPE: Rgba = c(0xddc9a8);
pub const ROOM_TRIM: Rgba = c(0x4a2e1c);
pub const ROOM_RAIL: Rgba = c(0xfff2d6);
pub const ROOM_PANEL: Rgba = c(0x8a5a34);
pub const ROOM_PANEL_D: Rgba = c(0x7a4c2a);
pub const ROOM_PANEL_L: Rgba = c(0x9e6c42);
pub const ROOM_SIDE: Rgba = c(0x2a1c14);
pub const ROOM_SIDE_FACE: Rgba = c(0x5a3a22);
pub const ROOM_SIDE_EDGE: Rgba = c(0x7a5232);
/// Around the room, where there is no map.
pub const VOID: Rgba = c(0x0d0d12);

/// The lit colours: drawn by night and kept exactly as they are by the
/// night pass. No unlit pixel uses them.
pub mod lit {
    use super::{Rgba, c};
    pub const WIN: Rgba = c(0xffd76a);
    pub const WIN_T: Rgba = c(0xfff0b0);
    pub const LAMP: Rgba = c(0xffe07a);
    pub const LAMP_T: Rgba = c(0xfff6c8);
    pub const SCREEN: Rgba = c(0x7fd0ff);
    pub const SCREEN_T: Rgba = c(0xd8f4ff);
    pub const SHADE: Rgba = c(0xffe9a8);
    pub const SHADE_D: Rgba = c(0xf0cf7e);
    pub const STAR: Rgba = c(0xf4f0ff);
    pub const MOON: Rgba = c(0xfff4c2);
    pub const SLIT: Rgba = c(0xffcf5a);
    /// All of them, for the night pass.
    pub const ALL: [Rgba; 11] = [
        WIN, WIN_T, LAMP, LAMP_T, SCREEN, SCREEN_T, SHADE, SHADE_D, STAR, MOON, SLIT,
    ];
}

/// The colours of the islands and the boss arena (M4, the
/// `m4-world-islands` reference, `m4-art.js`), named once. The plaza and
/// the study room never use them.
// Book ch. 7 (modules): a module inside this file keeps the many new names
// apart from the plaza's; the drawings say `island::SOIL`.
pub mod island {
    use super::{Rgba, c};

    // The field soil: ridges and furrows.
    pub const SOIL: Rgba = c(0x8a5a38);
    pub const SOIL_RIDGE: Rgba = c(0xa26e44);
    pub const SOIL_RIDGE_L: Rgba = c(0xb8844f);
    pub const SOIL_FURROW: Rgba = c(0x6a4228);
    pub const SOIL_FURROW_D: Rgba = c(0x583520);
    pub const SOIL_CLOD: Rgba = c(0xc8955e);

    // The arena's stone slabs, with their light and dark edges and the
    // joints between them.
    pub const SLAB: Rgba = c(0x8e8698);
    pub const SLAB_L: Rgba = c(0xaaa2b4);
    pub const SLAB_D: Rgba = c(0x6e6678);
    pub const SLAB_JOINT: Rgba = c(0x4e4858);

    // The arena's stone walls (same geometry as the study room's).
    pub const WALL_STONE: Rgba = c(0x6e6680);
    pub const WALL_BLOCKS: [Rgba; 2] = [c(0x7e7690), c(0x766e88)];
    pub const WALL_BLOCK_L: Rgba = c(0x948ca6);
    pub const WALL_CORNICE: Rgba = c(0x2e2838);
    pub const WALL_SKIRT: Rgba = c(0x4e4860);
    pub const WALL_SKIRT_L: Rgba = c(0x8a82a0);
    pub const WALL_SIDE: Rgba = c(0x1e1a26);
    pub const WALL_SIDE_FACE: Rgba = c(0x3e3850);
    pub const WALL_SIDE_EDGE: Rgba = c(0x5a5270);

    // The JVM island's colours: banners, the dais runner, their gold.
    pub const BANNER: Rgba = c(0x6a5a8a);
    pub const BANNER_L: Rgba = c(0x8a7aa8);
    pub const BANNER_D: Rgba = c(0x4a3e62);
    pub const BANNER_DD: Rgba = c(0x3e3454);
    pub const ACCENT: Rgba = c(0xdcaa6a);
    pub const ACCENT_D: Rgba = c(0x7a5a2a);

    // Coffee: the shrub's stem and berries, the beans and cherries.
    pub const STEM: Rgba = c(0x5e3a20);
    pub const BERRY: Rgba = c(0xb8302a);
    pub const BERRY_L: Rgba = c(0xff7a5a);
    pub const BERRY_D: Rgba = c(0x7a1a18);
    pub const BEAN: Rgba = c(0x4a2c18);
    pub const BEAN_M: Rgba = c(0x6a4228);
    pub const CHERRY: Rgba = c(0x9a3a2a);

    // Sacks of beans.
    pub const SACK: Rgba = c(0xc8a874);
    pub const SACK_L: Rgba = c(0xdcc090);
    pub const SACK_D: Rgba = c(0xa08050);
    pub const SACK_SEAM: Rgba = c(0x8a6a40);
    pub const SACK_TIE: Rgba = c(0xb89464);
    pub const SACK_FOLD: Rgba = c(0xb8945e);

    // The drying floor: lime curb and packed earth.
    pub const CURB: Rgba = c(0xb8a88a);
    pub const CURB_L: Rgba = c(0xd6c8a8);
    pub const CURB_D: Rgba = c(0x8a7a60);
    pub const EARTH: Rgba = c(0xa8865e);
    pub const EARTH_D: Rgba = c(0x94744e);
    pub const EARTH_L: Rgba = c(0xb8966a);

    // The port sign: a cream board with an anchor and waves.
    pub const BOARD: Rgba = c(0xf2e2b0);
    pub const BOARD_L: Rgba = c(0xfff4d0);
    pub const BOARD_D: Rgba = c(0xd8c690);
    pub const ANCHOR: Rgba = c(0x2f4a7a);
    pub const WAVE: Rgba = c(0x5a8ab0);

    // The ferry.
    pub const HULL: Rgba = c(0x2f5a8a);
    pub const HULL_L: Rgba = c(0x4a7ab0);
    pub const HULL_D: Rgba = c(0x1f3a5a);
    pub const HULL_STRIPE: Rgba = c(0xf2f0ea);
    pub const CABIN_ROOF: Rgba = c(0xb4523a);
    pub const CABIN_WALL: Rgba = c(0xefe2c8);
    pub const CABIN_BASE: Rgba = c(0xa39a8c);
    pub const GLASS: Rgba = c(0x7fb6d2);
    pub const GLASS_GLINT: Rgba = c(0xd8f0fb);
    pub const LANTERN_GLASS: Rgba = c(0xcfe4ea);
    pub const LANTERN_GLINT: Rgba = c(0xf4fbfd);
    pub const ROPE: Rgba = c(0xd8c690);
    pub const ROPE_D: Rgba = c(0xb8a670);
    pub const CABIN_DOOR: Rgba = c(0x8a5530);
    pub const CABIN_DOOR_L: Rgba = c(0xa8703f);
    pub const SAIL: Rgba = c(0xf2ece0);
    pub const SAIL_L: Rgba = c(0xffffff);
    pub const SAIL_D: Rgba = c(0xcfc6b4);
    pub const SAIL_TIE: Rgba = c(0xa08a5a);
    pub const PENNANT: Rgba = c(0xe8c65a);
    pub const PENNANT_D: Rgba = c(0xc8a63a);
    pub const BOW_SEAT: Rgba = c(0xc8b07a);
    pub const BOW_SEAT_D: Rgba = c(0x9a8450);
    /// The hull's shadow on the water, `rgba(20,40,80,.22)`.
    pub const WATER_SHADOW: Rgba = Rgba {
        r: 20,
        g: 40,
        b: 80,
        a: 56,
    };

    // Fire: the braziers, the sconces and the roaster.
    pub const FLAME: Rgba = c(0xe8702a);
    pub const COALS: Rgba = c(0x2a1c14);
    pub const EMBER: Rgba = c(0xc84a2a);

    // The dais: top face, steps and joints.
    pub const DAIS_TOP: Rgba = c(0xb8b0c4);
    pub const DAIS_TOP_L: Rgba = c(0xd4ccde);
    pub const DAIS_TOP_EDGE: Rgba = c(0xe2dcea);
    pub const DAIS_JOINT: Rgba = c(0x9a92a8);
    pub const DAIS_SIDE: Rgba = c(0x968ea4);
    pub const DAIS_STEP_LOW: Rgba = c(0x7a7288);
    pub const DAIS_BASE: Rgba = c(0x5a5468);
    pub const DAIS_STEP_JOINT: Rgba = c(0x5e5870);

    // The clay (terracotta) roofs and the island's walls.
    pub const CLAY: Rgba = c(0xc0603a);
    pub const CLAY_DARK: Rgba = c(0xa8482e);
    pub const CLAY_WALL: Rgba = c(0xf3e6cc);

    // The roaster shed: its roof, wall, door, drum and smoke.
    pub const ROASTER_ROOF: Rgba = c(0xb4523a);
    pub const ROASTER_WALL: Rgba = c(0xead7b4);
    pub const ROASTER_DOOR: Rgba = c(0x6a3a22);
    pub const DRUM_MOUTH: Rgba = c(0x2a1c16);
    pub const DRUM: Rgba = c(0x6a6a72);
    pub const DRUM_L: Rgba = c(0x9a9aa4);
    pub const DRUM_D: Rgba = c(0x3a3a42);
    /// The smoke's puffs, `rgba(150,146,140,.55)` and its light core
    /// `rgba(232,228,222,.75)`.
    pub const SMOKE: Rgba = Rgba {
        r: 150,
        g: 146,
        b: 140,
        a: 140,
    };
    pub const SMOKE_L: Rgba = Rgba {
        r: 232,
        g: 228,
        b: 222,
        a: 191,
    };

    // The JVM arena: slate roof, stone wall, plinth, slits, merlons and
    // the heavy door under its stone arch.
    pub const ARENA_ROOF: Rgba = c(0x4a4258);
    pub const ARENA_WALL: Rgba = c(0xcfc6d6);
    pub const PLINTH: [Rgba; 2] = [c(0x8a8298), c(0x9a92a6)];
    pub const PLINTH_L: Rgba = c(0xb4acc0);
    pub const SLIT_FRAME: Rgba = c(0x7a7288);
    pub const SLIT_DARK: Rgba = c(0x2a2630);
    pub const MERLON: Rgba = c(0x5a5268);
    pub const MERLON_L: Rgba = c(0x7a7290);
    pub const ARCH: Rgba = c(0xa8a0b4);
    pub const ARCH_L: Rgba = c(0xd0c8dc);
    pub const GATE: Rgba = c(0x4a2e1c);
    pub const GATE_PLANK: Rgba = c(0x3a2214);
    pub const GATE_SPLIT: Rgba = c(0x2a180e);
    pub const STUD: Rgba = c(0x9a9aa8);
}

/// The night tint multiplied over the plaza and over a room (maps sheet:
/// warm greys, so cream walls do not turn blue).
pub const NIGHT_PLAZA: Rgba = c(0x8a8698);
pub const NIGHT_ROOM: Rgba = c(0xb0a8b8);
/// The warm glow added around each light at night.
pub const GLOW: Rgba = c(0xffb050);

/// The minimap's own drawing (`minimap/still.rs`): the M4.6 reference's
/// colours (`minimapa.js`), and for the kinds it does not show, colours of
/// the same family.
pub mod mini {
    use super::{Rgba, c};

    // Marks on the floors.
    pub const COBBLE_D: Rgba = c(0xc2b9a8);
    pub const SLAB_D: Rgba = c(0x6e6680);
    pub const TUFT: Rgba = c(0x5a9a44);
    pub const WAVE: Rgba = c(0x86c2e4);
    pub const FOAM: Rgba = c(0xe9f4fa);
    pub const PLANK_LINE: Rgba = c(0x7c5636);
    pub const FURROW: Rgba = c(0x744a2e);

    // Buildings.
    pub const OUTLINE: Rgba = c(0x2a211c);
    pub const FRONT: Rgba = c(0xf1e6cf);
    pub const GLASS: Rgba = c(0x5f9fc4);
    pub const DOOR: Rgba = c(0x7a4526);
    /// A lit window or lamp, never darkened by the night.
    pub const LIGHT: Rgba = c(0xffd35a);

    // Leaves and flowers.
    pub const TRUNK: Rgba = c(0x6f4a2a);
    pub const PINE: Rgba = c(0x2f6b34);
    pub const LEAF: Rgba = c(0x3f7d3a);
    pub const LEAF_L: Rgba = c(0x57984a);
    pub const PETAL: Rgba = c(0xe86a92);
    pub const POLLEN: Rgba = c(0xf5d04a);
    pub const COFFEE: Rgba = c(0x3a6a2a);
    pub const CHERRY: Rgba = c(0xc8483a);

    // Wood, cloth, metal and stone.
    pub const WOOD: Rgba = c(0x8a5426);
    pub const WOOD_D: Rgba = c(0x4d2e18);
    pub const BOARD: Rgba = c(0x7a5235);
    pub const PAPER: Rgba = c(0xe9d9ae);
    pub const CASK: Rgba = c(0x8a5a34);
    pub const SHELF: Rgba = c(0x4a2f1e);
    pub const FENCE: Rgba = c(0xefe6d2);
    pub const JUTE: Rgba = c(0xc9a878);
    pub const JUTE_D: Rgba = c(0x9a7a4e);
    pub const BEANS: Rgba = c(0x7a4a2c);
    pub const BEANS_L: Rgba = c(0x96623e);
    pub const CUSHION: Rgba = c(0xd9645a);
    pub const SOFA: Rgba = c(0x6f9fd6);
    pub const SOFA_D: Rgba = c(0x4a78ac);
    pub const RUG: Rgba = c(0xb0434f);
    pub const RUG_D: Rgba = c(0x86303c);
    pub const CHALKBOARD: Rgba = c(0x2f5a48);
    pub const IRON: Rgba = c(0x3a3040);
    pub const METAL: Rgba = c(0x5a5068);
    pub const SHADE: Rgba = c(0xf6dfa8);
    pub const STONE_D: Rgba = c(0x8d857a);
    pub const STONE_L: Rgba = c(0xd8d2c6);

    // The dock's boat.
    pub const HULL: Rgba = c(0xe8e0d0);
    pub const SAIL: Rgba = c(0xf4efe4);

    // The arena.
    pub const DAIS: Rgba = c(0xb8b0c4);
    pub const DAIS_L: Rgba = c(0xd8d2e2);
    pub const DAIS_D: Rgba = c(0x8f869e);
    pub const RING: Rgba = c(0xe8c25a);
    pub const FLAME: Rgba = c(0xf08a3c);
    pub const LIGHT_CORE: Rgba = c(0xffe08a);
}

/// The colours of one track's generic island (M4 Task 17, `TINT` of the
/// `m4-world-islands` reference): its four grass tones, the roof of its
/// `variant=biome` buildings, its banners and its accent (the gold of the
/// dais runner and the banners' trim).
// Book ch. 5 (structs) and ch. 8 (HashMap keys): `Copy` because it is a
// handful of colours, `Hash` and `Eq` so a cache can be keyed by it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Tint {
    pub grass: [Rgba; 4],
    pub roof: Rgba,
    pub banner: Rgba,
    pub accent: Rgba,
}

/// The base grass tones the floors are drawn in, in the order of
/// [`Tint::grass`].
const BASE_GRASS: [Rgba; 4] = [GRASS, GRASS_D, GRASS_L, GRASS_T];
/// The base banner tones (the JVM island's), in the order the tint's are
/// made from its banner colour: itself, lighter, darker, darkest.
const BASE_BANNER: [Rgba; 4] = [
    island::BANNER,
    island::BANNER_L,
    island::BANNER_D,
    island::BANNER_DD,
];

/// The biome tint of `track`'s generic island.
// Book ch. 6 (match): one arm per track. With no `_` arm, a new track in
// `Track` will not compile until it gets its colours here.
pub fn tint(track: Track) -> Tint {
    let tint = |grass: [u32; 4], roof: u32, banner: u32, accent: u32| Tint {
        grass: grass.map(c),
        roof: c(roof),
        banner: c(banner),
        accent: c(accent),
    };
    const BASE: [u32; 4] = [0x7aa84c, 0x64923c, 0x93bf5c, 0x4f7f30];
    match track {
        Track::Core => tint(BASE, 0x3f6fb0, 0x3f78b0, 0xf2c14a),
        Track::Java => tint(BASE, 0xc0603a, 0x6a5a8a, 0xdcaa6a),
        Track::Kotlin => tint(
            [0x86a65e, 0x6e8e4a, 0x9cbc72, 0x5a7a3a],
            0x6a5a9a,
            0x8a62c8,
            0xffd75e,
        ),
        Track::Python => tint(
            [0x6aa84a, 0x56923a, 0x82c05c, 0x447e2c],
            0xa8603a,
            0x3a7a9a,
            0xffd75e,
        ),
        Track::JsTs => tint(
            [0xa8b45a, 0x909c48, 0xc0c870, 0x76803a],
            0xc8603a,
            0xc8a02a,
            0x2a2a35,
        ),
        Track::Go => tint(BASE, 0x5a7aa8, 0x3a9ab8, 0xf4efe4),
        Track::Rust => tint(
            [0x7a6a58, 0x665848, 0x8e7e6a, 0x54463a],
            0x4a3a3a,
            0xa8482e,
            0xe8a23a,
        ),
        Track::CCpp => tint(
            [0x8a9286, 0x737a70, 0xa0a89a, 0x5e645a],
            0x5a5a66,
            0x4a5a7a,
            0xc8d0dc,
        ),
        Track::CSharp => tint(
            [0x5e9a7a, 0x4a8264, 0x74b08e, 0x3a6a50],
            0x4a6a8a,
            0x6a4ab0,
            0x5ad8e8,
        ),
        Track::Php => tint(
            [0x4a7a50, 0x3a6440, 0x5e9064, 0x2e5034],
            0x3a3a4a,
            0x5a5a9a,
            0xc8c8e8,
        ),
        // Red sandstone (the approved Ruby reference, C9 Task 0).
        Track::Ruby => tint(
            [0xb4623e, 0x984c30, 0xc87a52, 0x7e3e28],
            0x7a2e3e,
            0xb03050,
            0xf2c66a,
        ),
    }
}

/// The tint map `map_id` is drawn in when it shows `island`: its track's,
/// on the generic island and arena (M4 Task 17); none on every other map,
/// which keeps its own colours. Before the island is known (a debug view
/// of the bare map), the generic map shows the core's.
pub fn biome_of(map_id: &str, island: Option<&IslandRef>) -> Option<Tint> {
    let generic = map_id == ISLAND_GENERIC || map_id == ARENA_GENERIC;
    generic.then(|| tint(island.map_or(Track::Core, IslandRef::track)))
}

impl Tint {
    /// The exact colour swaps that turn the base drawing into this
    /// biome's (`tintMap` of the reference): the four grass tones, the
    /// four banner tones (made from the banner colour as the base ones are)
    /// and the accent. A swap that changes nothing is left out.
    pub fn swaps(&self) -> Vec<(Rgba, Rgba)> {
        let b = self.banner;
        let banner = [b, b.shade(0.2), b.shade(-0.28), b.shade(-0.4)];
        // Book ch. 13 (iterators): three lists of pairs chained into one,
        // without the pairs that keep their colour.
        BASE_GRASS
            .into_iter()
            .zip(self.grass)
            .chain(BASE_BANNER.into_iter().zip(banner))
            .chain([(island::ACCENT, self.accent)])
            .filter(|(from, to)| from != to)
            .collect()
    }

    /// The roof of a `variant=biome` building: the tint's roof, a shade
    /// darker on the arena (`biomeDef` of the reference).
    pub fn roof_of(&self, kind: ObjectKind) -> Rgba {
        match kind {
            ObjectKind::BuildingArena => self.roof.shade(-0.25),
            _ => self.roof,
        }
    }
}

/// The roof colour of each building look, on the scene and on the minimap.
pub fn roof(kind: ObjectKind, variant: Option<&str>) -> Option<Rgba> {
    // The island variants (M4) come first: a more general arm below would
    // otherwise match them.
    let found = match (kind, variant) {
        (ObjectKind::BuildingStudyRoom, Some("clay")) => island::CLAY,
        (ObjectKind::BuildingArena, Some("jvm")) => island::ARENA_ROOF,
        (ObjectKind::HouseSmall, Some("clay")) => island::CLAY,
        (ObjectKind::HouseSmall, Some("clay_dark")) => island::CLAY_DARK,
        (ObjectKind::RoasterShed, _) => island::ROASTER_ROOF,
        (ObjectKind::BuildingStudyRoom, _) => c(0x3f6fb0),
        (ObjectKind::BuildingCafe, _) => c(0xb4523a),
        (ObjectKind::BuildingArena, _) => c(0x9a3f3a),
        (ObjectKind::BuildingLibrary, _) => c(0x5d5a8e),
        (ObjectKind::HouseSmall, Some("orange")) => c(0xd07a3a),
        (ObjectKind::HouseSmall, Some("green")) => c(0x4f8a4a),
        (ObjectKind::HouseSmall, _) => c(0xc46a82),
        _ => return None,
    };
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every track (the core too) has a biome tint, and no two tracks
    /// share one: each generic island reads as its own place.
    #[test]
    fn biome_tint_per_track() {
        let tints: Vec<Tint> = Track::ALL.iter().map(|&t| tint(t)).collect();
        for (i, a) in tints.iter().enumerate() {
            for (j, b) in tints.iter().enumerate().skip(i + 1) {
                assert_ne!(a, b, "{:?} and {:?}", Track::ALL[i], Track::ALL[j]);
            }
        }
        // The reference's colours, for the core and for Rust.
        assert_eq!(tint(Track::Core).roof, c(0x3f6fb0));
        assert_eq!(tint(Track::Rust).grass[0], c(0x7a6a58));
        assert_eq!(tint(Track::Rust).banner, c(0xa8482e));
        // Java's tint is the JVM island's own grass, banner and accent, so
        // its swaps leave those alone.
        let java = tint(Track::Java).swaps();
        assert!(java.iter().all(|(from, _)| {
            ![
                GRASS,
                GRASS_D,
                GRASS_L,
                GRASS_T,
                island::BANNER,
                island::ACCENT,
            ]
            .contains(from)
        }));
        // The core keeps the base grass but swaps the banners and accent.
        let core = tint(Track::Core).swaps();
        assert!(core.iter().all(|(from, _)| *from != GRASS));
        assert!(core.contains(&(island::BANNER, c(0x3f78b0))));
        assert!(core.contains(&(island::ACCENT, c(0xf2c14a))));
        // Only the generic maps are tinted, in their island's track.
        let rust = IslandRef::try_from("rust/ownership".to_string()).unwrap();
        assert_eq!(
            biome_of(ISLAND_GENERIC, Some(&rust)),
            Some(tint(Track::Rust))
        );
        assert_eq!(
            biome_of(ARENA_GENERIC, Some(&rust)),
            Some(tint(Track::Rust))
        );
        assert_eq!(biome_of(ISLAND_GENERIC, None), Some(tint(Track::Core)));
        assert_eq!(biome_of("island_jvm", Some(&rust)), None);
        assert_eq!(biome_of("plaza", None), None);
        // Rust swaps all four grass tones.
        let rust = tint(Track::Rust).swaps();
        for (base, tinted) in [GRASS, GRASS_D, GRASS_L, GRASS_T]
            .iter()
            .zip(tint(Track::Rust).grass)
        {
            assert!(rust.contains(&(*base, tinted)), "{base:?}");
        }
    }
}
