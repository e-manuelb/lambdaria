//! Region palettes. Every colour a tile uses comes from here, so a new
//! region only adds one `RegionColors` constant.

use super::color::Rgba;

/// The few colours that define a region, as in the `paleta` of each Atlas
/// region. Everything else in `Palette` is derived from them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegionColors {
    /// Packed earth on the walkable paths.
    pub path: Rgba,
    /// Light ground, used for the step in front of doors.
    pub ground: Rgba,
    pub wall: Rgba,
    pub roof: Rgba,
    /// Trees and bushes.
    pub nature: Rgba,
    pub grass: Rgba,
    pub water: Rgba,
    pub metal: Rgba,
    /// Flowers, fruit and other small bright spots.
    pub accent: Rgba,
}

/// The lobby plaza. Same colours as the Ilha da JVM scene in
/// `docs/superpowers/specs/assets/cena-32x32.html`, the approved reference.
pub const PLAZA: RegionColors = RegionColors {
    path: Rgba::hex(0xb5704c),
    ground: Rgba::hex(0xdcc29a),
    wall: Rgba::hex(0xefe2c8),
    roof: Rgba::hex(0x9a4a2e),
    nature: Rgba::hex(0x3e5f2c),
    grass: Rgba::hex(0xb3ad5c),
    water: Rgba::hex(0x5a9fb0),
    metal: Rgba::hex(0x6e5a4a),
    accent: Rgba::hex(0xc8312a),
};

/// The full set of colours the tile code draws with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Palette {
    pub region: RegionColors,
    /// Dark wall base and side edges.
    pub wall_dark: Rgba,
    pub wood: Rgba,
    /// The dark ink of outlines and deep shadows.
    pub ink: Rgba,
    /// Warm light: lamp glass, door knobs, pale flowers.
    pub light: Rgba,
}

impl Palette {
    /// Derives the full palette from a region's colours, with the same
    /// defaults as the Atlas `paleta()` function.
    pub fn new(region: RegionColors) -> Palette {
        Palette {
            region,
            wall_dark: region.wall.shade(-0.16),
            wood: Rgba::hex(0x9c6a3c),
            ink: Rgba::hex(0x1d1a24),
            light: Rgba::hex(0xfff3c4),
        }
    }

    pub fn plaza() -> Palette {
        Palette::new(PLAZA)
    }
}
