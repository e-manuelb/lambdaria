//! The top-down palette: the colours of the approved references
//! (`docs/superpowers/specs/assets/top-down-village.html`, its `P` table,
//! and the object and map sheets of M1.6 Tasks 1 and 2), named once.
//!
//! By night nothing gets a colour of its own: the night pass (`night.rs`)
//! multiplies the day colours by a dusky tint, except the lit pixels
//! below, which keep their colour.

use lambdaria_shared::map::ObjectKind;

use crate::render::color::Rgba;
use crate::render::palette::minimap_object;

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

/// The night tint multiplied over the plaza and over a room (maps sheet:
/// warm greys, so cream walls do not turn blue).
pub const NIGHT_PLAZA: Rgba = c(0x8a8698);
pub const NIGHT_ROOM: Rgba = c(0xb0a8b8);
/// The warm glow added around each light at night.
pub const GLOW: Rgba = c(0xffb050);

/// The roof colour of each building look, also its colour on the minimap.
pub fn roof(kind: ObjectKind, variant: Option<&str>) -> Option<Rgba> {
    let hex = match (kind, variant) {
        (ObjectKind::BuildingStudyRoom, _) => 0x3f6fb0,
        (ObjectKind::BuildingCafe, _) => 0xb4523a,
        (ObjectKind::BuildingArena, _) => 0x9a3f3a,
        (ObjectKind::BuildingLibrary, _) => 0x5d5a8e,
        (ObjectKind::HouseSmall, Some("orange")) => 0xd07a3a,
        (ObjectKind::HouseSmall, Some("green")) => 0x4f8a4a,
        (ObjectKind::HouseSmall, _) => 0xc46a82,
        _ => return None,
    };
    Some(c(hex))
}

/// An object's flat colour on the top-down minimap: the roof for a
/// building, the shared minimap colour (`palette::minimap_object`) for the
/// rest, and `None` for what lies flat on a wall or the floor.
pub fn minimap_color(kind: ObjectKind, variant: Option<&str>) -> Option<Rgba> {
    roof(kind, variant).or_else(|| minimap_object(kind))
}
