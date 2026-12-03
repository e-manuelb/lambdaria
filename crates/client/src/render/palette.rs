//! Region palettes. Every coloured pixel of a tile or a character comes
//! from here, so a new region only adds one `RegionColors` constant. The
//! exceptions are light and shade: `tiles.rs` lays neutral
//! `Rgba::BLACK` and `Rgba::WHITE` with some alpha over the colours, for
//! shadows and highlights that suit every region.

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
    /// The small fixed details every region shares.
    pub detail: DetailColors,
    /// The characters' colours.
    pub character: CharacterPalette,
    /// The layer of life: ambient creatures, water, weather and night.
    pub life: LifeColors,
}

/// Small details drawn in the same colours in every region: flowers,
/// pebbles, the window box, the chimney and the lamp glow.
// Book ch. 5 (structs): grouping related values in one struct lets
// `Palette` hand them around as a single field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DetailColors {
    /// Pink petals, next to the accent and the light ones.
    pub petal_pink: Rgba,
    /// Red petals in the window box.
    pub petal_red: Rgba,
    /// Flower centres, the brass door knob and yellow petals.
    pub yellow: Rgba,
    /// The green stems in the window box.
    pub stem: Rgba,
    pub flower_box: Rgba,
    pub shutter: Rgba,
    pub hinge: Rgba,
    /// The odd pebble in the grass: its shadow and its lit top.
    pub pebble: Rgba,
    pub pebble_lit: Rgba,
    /// Chimney bricks: the side, the lit face and the dark cap.
    pub chimney: Rgba,
    pub chimney_lit: Rgba,
    pub chimney_cap: Rgba,
    /// The warm glow mixed into the lamp glass.
    pub lamp_glow: Rgba,
    /// Barrels beside the houses: the dark staves, the hoops, the lit
    /// stave and the lid. The wood itself is `Palette::wood`.
    pub barrel_dark: Rgba,
    pub barrel_hoop: Rgba,
    pub barrel_lit: Rgba,
    pub barrel_lid: Rgba,
    /// Clay pots beside the houses: the pot, its lit face and its rim.
    pub pot: Rgba,
    pub pot_lit: Rgba,
    pub pot_rim: Rgba,
    /// The lighter leaves of the potted plant.
    pub leaf: Rgba,
}

/// The details shared by every region, from the approved
/// `cena-32x32.html`.
pub const DETAILS: DetailColors = DetailColors {
    petal_pink: Rgba::hex(0xf6b6c8),
    petal_red: Rgba::hex(0xe2574c),
    yellow: Rgba::hex(0xf2d14a),
    stem: Rgba::hex(0x3f8338),
    flower_box: Rgba::hex(0x7a4a2a),
    shutter: Rgba::hex(0xe8d6b0),
    hinge: Rgba::hex(0xc9a24a),
    pebble: Rgba::hex(0x8f897c),
    pebble_lit: Rgba::hex(0xcfc8b8),
    chimney: Rgba::hex(0x6a3a2a),
    chimney_lit: Rgba::hex(0x8a4a34),
    chimney_cap: Rgba::hex(0x4a2a20),
    lamp_glow: Rgba::hex(0xffb84a),
    barrel_dark: Rgba::hex(0x5a3519),
    barrel_hoop: Rgba::hex(0x3a3a40),
    barrel_lit: Rgba::hex(0xb88452),
    barrel_lid: Rgba::hex(0x6e4626),
    pot: Rgba::hex(0xa4502e),
    pot_lit: Rgba::hex(0xc8683a),
    pot_rim: Rgba::hex(0x8a3f22),
    leaf: Rgba::hex(0x4f9a45),
};

/// The colours of the layer of life (spec 11): the ambient creatures and
/// weather of `vida(...)` in `cena-32x32.html`, and the night light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LifeColors {
    /// Chimney smoke; each puff fades out as it rises.
    pub smoke: Rgba,
    /// Butterfly wings, one colour per butterfly.
    pub wings: [Rgba; 3],
    /// Falling leaves: a dry one and a green one.
    pub leaves: [Rgba; 2],
    /// The jumping fish.
    pub fish: Rgba,
    /// Water sparkles and the fish's splash.
    pub sparkle: Rgba,
    /// The soft shadow a bird casts on the ground.
    pub bird_shadow: Rgba,
    /// Cloud shadows drifting over the map. Faint: a shadow stacks five
    /// rings of it, darkest in the middle.
    pub cloud_shadow: Rgba,
    /// Multiplied over the whole scene at full night: darker and bluer.
    pub night_tint: Rgba,
    /// The warm halo around a lamp at night, added to the scene (one of
    /// its five stacked rings).
    pub lamp_halo: Rgba,
    /// Lit window panes at night, and their halo.
    pub window_lit: Rgba,
    pub window_lit_core: Rgba,
    pub window_halo: Rgba,
}

pub const LIFE: LifeColors = LifeColors {
    smoke: Rgba::hex(0xebebf0),
    wings: [
        Rgba::hex(0xf2d14a),
        Rgba::hex(0xf6b6c8),
        Rgba::hex(0x9fd3ff),
    ],
    leaves: [Rgba::hex(0xc9a24a), Rgba::hex(0x7cc06a)],
    fish: Rgba::hex(0xc9d6e0),
    sparkle: Rgba::WHITE,
    bird_shadow: Rgba::BLACK.alpha(36),
    cloud_shadow: Rgba::hex(0x141e3c).alpha(5),
    night_tint: Rgba::hex(0x5a6aa8),
    lamp_halo: Rgba::hex(0xffd68c).alpha(26),
    window_lit: Rgba::hex(0xf5c66a),
    window_lit_core: Rgba::hex(0xffe9a8),
    window_halo: Rgba::hex(0xffc870).alpha(22),
};

/// The colours of the "A · Compact" characters (spec 11, option A of
/// `proporcoes-personagens.html`). A `Look` from the server picks one entry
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
    /// Dot eyes, and the frame of the glasses.
    pub eye: Rgba,
    /// The highlight in each eye.
    pub eye_glint: Rgba,
    /// Mixed into the skin for the blush on the cheeks.
    pub blush: Rgba,
    /// The 1-pixel outline around the whole character.
    pub outline: Rgba,
    /// The soft shadow on the ground under the feet.
    pub ground_shadow: Rgba,
    /// The backing behind a name, and the name itself.
    pub name_backing: Rgba,
    pub name_text: Rgba,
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
    pants: Rgba::hex(0x2f3a56),
    shoes: Rgba::hex(0x3e2a20),
    eye: Rgba::hex(0x231c22),
    eye_glint: Rgba::WHITE,
    blush: Rgba::hex(0xe8606a),
    outline: Rgba::hex(0x1d1a24),
    ground_shadow: Rgba::BLACK.alpha(64),
    name_backing: Rgba::hex(0x0f0f19).alpha(184),
    name_text: Rgba::WHITE,
};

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
            detail: DETAILS,
            character: CHARACTERS,
            life: LIFE,
        }
    }

    pub fn plaza() -> Palette {
        Palette::new(PLAZA)
    }
}
