//! The objects of the islands and the boss arena (M4), seen from above:
//! coffee shrubs, sacks of beans, barrels, the port sign, the drying
//! floors, the ferry, the braziers, the boss dais, the floor mark and the
//! wall banners. Ported from `m4-art.js` of the approved reference
//! (`docs/superpowers/specs/assets/m4-world-islands/`); the roaster shed
//! and the island's building variants are buildings (`buildings.rs`).
//!
//! As in `outdoor.rs`, each drawing works in local pixels around its
//! footprint's top-left corner. Nothing here touches the browser.

use super::art::{Pixels, dark, hash, pick};
use super::objects::Lit;
use super::palette::{
    FLOOR, FLOOR_D, FOAM, GOLD, LEAF, LEAF_D, LEAF_L, LEAF_LL, METAL, METAL_D, METAL_L, WOOD,
    WOOD_D, WOOD_EDGE, WOOD_L, island::*, lit,
};
use crate::render::color::Rgba;

/// A small picture written as rows of text, `#` for each pixel in `col`
/// (the reference's `sprite`).
fn pattern(px: &mut Pixels, rows: &[&str], x: i32, y: i32, col: Rgba) {
    // Book ch. 13 (iterators): `zip` with an endless `0..` numbers the rows
    // and the pixels in them.
    for (ry, row) in (0..).zip(rows) {
        for (rx, b) in (0..).zip(row.bytes()) {
            if b == b'#' {
                px.rect(x + rx, y + ry, 1, 1, col);
            }
        }
    }
}

/// A coffee shrub with red berries, inside its tile.
pub fn coffee_bush(px: &mut Pixels) {
    px.rect(14, 21, 4, 7, STEM);
    px.rect(16, 21, 2, 7, BEAN);
    px.blob(16, 13, 13, LEAF_D, 10);
    px.blob(15, 11, 11, LEAF, 8);
    px.blob(11, 7, 6, LEAF_L, 4);
    px.blob(21, 9, 3, LEAF_L, 2);
    for i in 0..10 {
        let col = if i % 2 == 1 { LEAF_LL } else { LEAF_D };
        px.rect(6 + pick(3, 4, i, 19), 4 + pick(3, 5, i, 16), 2, 1, col);
    }
    for (bx, by) in [
        (7, 13),
        (12, 17),
        (19, 15),
        (23, 11),
        (16, 8),
        (10, 20),
        (21, 20),
        (25, 16),
    ] {
        px.rect(bx, by, 2, 2, BERRY);
        px.rect(bx, by, 1, 1, BERRY_L);
        px.rect(bx + 1, by + 1, 1, 1, BERRY_D);
    }
}

/// One sack of beans, `w` × `h`, tied at the top (also by the roaster's
/// wall).
pub fn sack(px: &mut Pixels, x: i32, y: i32, w: i32, h: i32) {
    px.rect(x, y + 3, w, h - 3, SACK);
    px.rect(x, y + 3, 2, h - 3, SACK_L);
    px.rect(x + w - 2, y + 3, 2, h - 3, SACK_D);
    px.rect(x + 1, y + h - 1, w - 2, 1, SACK_SEAM);
    px.rect(x + 2, y, w - 4, 4, SACK);
    px.rect(x + (w >> 1) - 1, y - 2, 3, 3, SACK_TIE);
    px.rect(x + 2, y + 3, w - 4, 1, SACK_SEAM);
    px.rect(x + 3, y + 8, w - 6, 1, SACK_FOLD);
}

/// Three sacks of coffee beans, one on top, and a few spilled beans.
pub fn sack_pile(px: &mut Pixels) {
    sack(px, 2, 12, 14, 16);
    sack(px, 16, 13, 14, 15);
    sack(px, 9, 3, 14, 14);
    px.rect(6, 29, 2, 1, BEAN);
    px.rect(23, 29, 2, 1, BEAN);
    px.rect(13, 30, 1, 1, BEAN);
}

/// A barrel: its lid seen from above, three hoops.
pub fn barrel(px: &mut Pixels) {
    px.rect(7, 8, 18, 20, WOOD);
    px.rect(7, 8, 3, 20, WOOD_L);
    px.rect(22, 8, 3, 20, WOOD_D);
    for yy in [11, 18, 25] {
        px.rect(6, yy, 20, 2, METAL);
        px.rect(6, yy, 20, 1, METAL_L);
    }
    px.blob(16, 7, 9, WOOD_D, 3);
    px.blob(16, 7, 8, WOOD_L, 2);
    px.rect(12, 7, 8, 1, WOOD);
}

/// The anchor on the port sign.
const ANCHOR_ROWS: [&str; 10] = [
    "....#....",
    "...#.#...",
    "....#....",
    ".#######.",
    "....#....",
    "....#....",
    "#...#...#",
    "##..#..##",
    ".##.#.##.",
    "..#####..",
];

/// The port sign: an anchor over waves on a board on two posts. The
/// place's name is a label on the screen, not drawn here.
pub fn port_sign(px: &mut Pixels) {
    px.rect(6, 2, 3, 27, WOOD_D);
    px.rect(6, 2, 1, 27, WOOD);
    px.rect(23, 2, 3, 27, WOOD_D.shade(-0.15));
    px.rect(2, -18, 28, 21, WOOD_D);
    px.rect(3, -17, 26, 19, BOARD);
    px.rect(3, -17, 26, 1, BOARD_L);
    px.rect(3, 1, 26, 1, BOARD_D);
    px.rect(28, -17, 1, 19, BOARD_D);
    pattern(px, &ANCHOR_ROWS, 12, -15, ANCHOR);
    for k in (0..24).step_by(4) {
        px.rect(4 + k, -3 + (k / 4) % 2, 3, 1, WAVE);
    }
}

/// How the drying floor's drawings differ: whether the beans are raked
/// across (`false`) or down (`true`), how much of the floor they cover,
/// and where the rake lies, if anywhere (across or down).
// Book ch. 5 (structs): one table row per drawing instead of four
// parallel arrays.
struct Raking {
    down: bool,
    cover: f64,
    rake: Option<(i32, i32, bool)>,
}

const RAKINGS: [Raking; 4] = [
    Raking {
        down: false,
        cover: 0.92,
        rake: Some((44, 46, false)),
    },
    Raking {
        down: true,
        cover: 0.8,
        rake: Some((12, 10, true)),
    },
    Raking {
        down: false,
        cover: 0.62,
        rake: Some((22, 36, false)),
    },
    Raking {
        down: true,
        cover: 0.86,
        rake: None,
    },
];

/// A drying floor, drawing `v` of 4 (the reference's `dryingDraw`): a low
/// lime curb around packed earth, coffee spread in raked rows. The third
/// has a heap being raked into the corner. Flat: it goes into the floor.
pub fn drying_floor(px: &mut Pixels, v: u8) {
    let v = i32::from(v) % RAKINGS.len() as i32;
    let raking = &RAKINGS[v as usize];
    px.rect(1, 1, 62, 62, CURB_D);
    px.rect(2, 2, 60, 60, CURB);
    px.rect(2, 2, 60, 1, CURB_L);
    px.rect(2, 2, 1, 60, CURB_L);
    px.rect(5, 5, 54, 54, EARTH);
    px.rect(5, 5, 54, 1, EARTH_D);
    px.rect(5, 5, 1, 54, EARTH_D);
    px.rect(5, 58, 54, 1, EARTH_L);
    px.rect(58, 5, 1, 54, EARTH_L);
    for i in 0..40 {
        let col = if i % 2 == 1 { EARTH_D } else { EARTH_L };
        px.rect(6 + pick(i, v, 61, 51), 6 + pick(i, v, 62, 51), 2, 1, col);
    }
    // Book ch. 13 (closures): `bean` captures the drawing's number `v` and
    // its cover, and tells the pixel loop below whether a bean lies at
    // `(a, b)` and in which colour.
    let bean = |a: i32, b: i32| -> Option<Rgba> {
        if hash(a, b, 70 + v) > raking.cover {
            None
        } else if hash(a, b, 80 + v) < 0.14 {
            Some(CHERRY)
        } else if hash(a, b, 90 + v) < 0.45 {
            Some(BEAN_M)
        } else {
            Some(BEAN)
        }
    };
    for a in (8..56).step_by(4) {
        for b in (7..57).step_by(2) {
            let Some(col) = bean(a, b) else {
                continue;
            };
            let off = (b >> 1) % 2;
            if raking.down {
                px.rect(a + off, b, 1, 2, col);
            } else {
                px.rect(b, a + off, 2, 1, col);
            }
        }
    }
    if v == 2 {
        for (x, y, w) in [(38, 40, 14), (36, 43, 18), (37, 46, 16), (40, 49, 10)] {
            px.rect(x, y, w, 3, BEAN_M);
            for k in (0..w).step_by(2) {
                px.rect(x + k, y + (k >> 1) % 2, 1, 1, BEAN);
            }
        }
        px.rect(38, 40, 14, 1, SOIL);
    }
    match raking.rake {
        Some((x, y, false)) => {
            px.rect(x, y, 13, 2, WOOD_D);
            px.rect(x, y, 13, 1, WOOD);
            px.rect(x + 12, y - 5, 2, 12, WOOD_D);
            px.rect(x + 12, y - 5, 1, 12, WOOD_L);
        }
        Some((x, y, true)) => {
            px.rect(x, y, 2, 13, WOOD_D);
            px.rect(x, y, 1, 13, WOOD);
            px.rect(x - 5, y + 12, 12, 2, WOOD_D);
            px.rect(x - 5, y + 12, 12, 1, WOOD_L);
        }
        None => {}
    }
}

/// How far the ferry's hull is moved in each of its pictures: it bobs one
/// pixel up and down in steps.
const BOB: [i32; 4] = [0, -1, 0, 1];

/// The boat's shadow and foam on the water, which stay put while the hull
/// bobs. Flat: it goes into the floor.
pub fn boat_waterline(px: &mut Pixels) {
    px.rect(8, 53, 80, 3, WATER_SHADOW);
    for x in (6..92).step_by(5) {
        let k = (x / 5) % 2;
        px.rect(x + k, 54 + k, 3, 1, FOAM);
    }
    for k in 0..6 {
        px.rect(112 + k * 2, 24 - k + k % 2, 2, 1, FOAM);
        px.rect(112 + k * 2, 30 + k - k % 2, 2, 1, FOAM);
    }
}

/// The ferry, bow to the east (the reference's `boatDraw`): the deck seen
/// from above over the hull's south side, a cabin, a mast with a furled
/// sail, a lantern at the stern, lit at night. `frame` picks the bob.
pub fn boat(px: &mut Pixels, o: &mut Lit, frame: u8) {
    let dy = BOB[usize::from(frame) % BOB.len()];
    // Book ch. 13 (closures): the deck's right edge (the bow's curve) and
    // the stern's left edge, row by row.
    let deck_right = |y: i32| {
        let t = f64::from((y - 24).abs()) / 14.0;
        (98.0 + (1.0 - t * t) * 26.0).round() as i32
    };
    let stern_left = |y: i32| 6 + (13 - y).max(0) + (y - 47).max(0);
    // The side face, under the deck's edge, narrowing toward the bow.
    for y in 36..=52 {
        let (l, r) = (
            stern_left(y),
            (104.0 - f64::from(y - 36) * 1.1).round() as i32,
        );
        let col = match y {
            ..=37 => HULL_L,
            50.. => HULL_D,
            41 | 42 => HULL_STRIPE,
            _ => HULL,
        };
        px.rect(l, y + dy, r - l, 1, col);
        px.rect(r - 3, y + dy, 3, 1, col.shade(-0.18));
    }
    // The deck.
    for y in 10..=38 {
        px.rect(
            stern_left(y),
            y + dy,
            deck_right(y) - stern_left(y),
            1,
            WOOD_L,
        );
    }
    for y in 13..=35 {
        let (l, r) = (stern_left(y) + 3, deck_right(y) - 4);
        if r > l {
            let col = if (y - 13) % 5 == 4 { FLOOR_D } else { FLOOR };
            px.rect(l, y + dy, r - l, 1, col);
        }
    }
    for y in 10..=38 {
        px.rect(deck_right(y) - 2, y + dy, 2, 1, WOOD_D);
    }
    px.rect(9, 10 + dy, 90, 1, WOOD_EDGE);
    // The rope to the pier, and the lantern post at the stern.
    px.rect(0, 22 + dy, 8, 1, ROPE);
    px.rect(1, 23 + dy, 2, 1, ROPE_D);
    px.rect(11, -4 + dy, 2, 16, METAL);
    px.rect(8, -12 + dy, 8, 8, METAL_D);
    if o.night {
        px.rect(9, -11 + dy, 6, 6, lit::LAMP);
        px.rect(10, -10 + dy, 2, 2, lit::LAMP_T);
        o.light(12, -8 + dy, 30);
    } else {
        px.rect(9, -11 + dy, 6, 6, LANTERN_GLASS);
        px.rect(10, -10 + dy, 1, 3, LANTERN_GLINT);
    }
    px.rect(7, -14 + dy, 10, 2, METAL);
    // The cabin: its front wall with a window and a door, then its roof.
    let (cx0, cx1) = (22, 58);
    px.rect(cx0 + 2, 25 + dy, cx1 - cx0 - 4, 11, CABIN_WALL);
    px.rect(cx1 - 6, 25 + dy, 4, 11, CABIN_WALL.shade(-0.12));
    px.rect(cx0 + 2, 34 + dy, cx1 - cx0 - 4, 2, CABIN_BASE);
    if o.night {
        px.rect(27, 27 + dy, 8, 6, lit::WIN);
        px.rect(27, 27 + dy, 8, 1, lit::WIN_T);
        o.light(31, 30 + dy, 18);
    } else {
        px.rect(27, 27 + dy, 8, 6, GLASS);
        px.rect(28, 28 + dy, 2, 1, GLASS_GLINT);
    }
    px.rect(26, 26 + dy, 10, 1, WOOD_D);
    px.rect(26, 33 + dy, 10, 1, WOOD_D);
    px.rect(30, 27 + dy, 1, 6, WOOD_D);
    px.rect(44, 27 + dy, 8, 9, CABIN_DOOR);
    px.rect(44, 27 + dy, 8, 1, CABIN_DOOR_L);
    px.rect(50, 31 + dy, 1, 1, GOLD);
    let roof = CABIN_ROOF;
    px.rect(cx0, 8 + dy, cx1 - cx0, 17, roof.shade(-0.22));
    for (k, yy) in (0..).zip((11..22).step_by(4)) {
        let mut xx = cx0 + 1 - (k % 2) * 4;
        while xx < cx1 - 1 {
            let (a, b) = (xx.max(cx0 + 1), (xx + 7).min(cx1 - 1));
            if b > a {
                px.rect(a, yy + dy, b - a, 3, roof);
                px.rect(a, yy + dy, b - a, 1, roof.shade(0.16));
            }
            xx += 8;
        }
    }
    px.rect(cx0, 8 + dy, cx1 - cx0, 2, roof.shade(-0.32));
    px.rect(cx0, 23 + dy, cx1 - cx0, 2, roof.shade(-0.35));
    px.rect(cx1 - 4, 8 + dy, 4, 17, dark(0.16));
    // The mast, the boom with the furled sail, the pennant.
    px.rect(83, -34 + dy, 3, 58, WOOD_D);
    px.rect(83, -34 + dy, 1, 58, WOOD);
    px.rect(64, 12 + dy, 26, 2, WOOD_D);
    px.rect(65, 7 + dy, 22, 5, SAIL);
    px.rect(65, 7 + dy, 22, 1, SAIL_L);
    px.rect(65, 11 + dy, 22, 1, SAIL_D);
    for tx in [69, 76, 81] {
        px.rect(tx, 7 + dy, 1, 5, SAIL_TIE);
    }
    px.rect(86, -34 + dy, 9, 2, PENNANT);
    px.rect(86, -32 + dy, 6, 2, PENNANT);
    px.rect(86, -30 + dy, 3, 1, PENNANT_D);
    px.rect(82, -36 + dy, 5, 2, METAL);
    // The bow: a small plank seat and a coil of rope.
    px.rect(100, 20 + dy, 8, 8, WOOD_D);
    px.rect(101, 21 + dy, 6, 6, BOW_SEAT);
    px.rect(103, 23 + dy, 2, 2, BOW_SEAT_D);
}

/// The three tongues of a brazier's fire in each of its pictures: their
/// heights, moving a pixel at a time.
const FLAMES: [[i32; 3]; 3] = [[12, 16, 11], [13, 15, 12], [12, 17, 12]];

/// A brazier on three legs, its fire in picture `frame`. The fire's heart
/// keeps its colour at night, and lights the floor around it.
pub fn brazier(px: &mut Pixels, o: &mut Lit, frame: u8) {
    px.rect(9, 20, 2, 9, METAL_D);
    px.rect(21, 20, 2, 9, METAL_D);
    px.rect(15, 21, 2, 8, METAL);
    px.rect(6, 14, 20, 7, METAL);
    px.rect(6, 14, 20, 1, METAL_L);
    px.rect(23, 14, 3, 7, METAL_D);
    px.rect(8, 21, 16, 1, METAL_D);
    px.rect(7, 12, 18, 3, COALS);
    px.rect(10, 12, 3, 1, EMBER);
    px.rect(18, 13, 2, 1, EMBER);
    for (x, h) in (10..)
        .step_by(6)
        .zip(FLAMES[usize::from(frame) % FLAMES.len()])
    {
        px.rect(x - 2, 13 - h, 5, h, FLAME);
        px.rect(x - 1, 15 - h, 3, h - 2, lit::SLIT);
        px.rect(x, 17 - h, 1, h - 4, lit::LAMP_T);
    }
    if o.night {
        o.light(16, 2, 44);
    }
}

/// The boss dais (3 × 2): a top face of slabs and two steps, with a runner
/// in the island's colours. The boss stands on the top face (M4 Task 14).
pub fn dais(px: &mut Pixels) {
    px.rect(2, 2, 92, 36, DAIS_TOP);
    for r in 0..3 {
        let mut sx = 2 - (r % 2) * 8;
        while sx < 94 {
            let (a, b) = (sx.max(2), (sx + 15).min(94));
            px.rect(a, 2 + r * 12, b - a, 1, DAIS_TOP_L);
            px.rect(a, 13 + r * 12, b - a, 1, DAIS_JOINT);
            if sx >= 2 {
                px.rect(a, 2 + r * 12, 1, 12, DAIS_JOINT);
            }
            sx += 16;
        }
    }
    px.rect(2, 2, 92, 1, DAIS_TOP_EDGE);
    px.rect(90, 2, 4, 36, DAIS_SIDE);
    px.rect(2, 38, 92, 12, SLAB);
    px.rect(2, 38, 92, 1, SLAB_L);
    px.rect(0, 50, 96, 12, DAIS_STEP_LOW);
    px.rect(0, 50, 96, 1, DAIS_JOINT);
    px.rect(0, 61, 96, 1, DAIS_BASE);
    for x in (18..94).step_by(16) {
        px.rect(x, 39, 1, 11, SLAB_D);
        px.rect(x - 8, 51, 1, 10, DAIS_STEP_JOINT);
    }
    px.rect(38, 6, 20, 56, BANNER);
    px.rect(38, 6, 2, 56, BANNER_L);
    px.rect(56, 6, 2, 56, BANNER_D);
    px.rect(41, 6, 1, 56, ACCENT);
    px.rect(54, 6, 1, 56, ACCENT);
    px.rect(38, 38, 20, 1, BANNER_L);
    px.rect(38, 50, 20, 1, BANNER_L);
    px.rect(38, 49, 20, 1, BANNER_DD);
    px.rect(38, 61, 20, 1, BANNER_DD);
}

/// The floor mark in front of the dais, where stepping starts the fight: a
/// gold diamond around a purple one, and corner ticks. Flat and walkable.
pub fn floor_mark(px: &mut Pixels) {
    for k in 0..=11 {
        for (sx, sy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let x = 16 + sx * k - i32::from(sx < 0);
            let y = 16 + sy * (11 - k) - i32::from(sy < 0);
            px.rect(x, y, 1, 1, ACCENT);
            px.rect(x, y + sy, 1, 1, ACCENT_D);
        }
    }
    for k in 0..=5 {
        px.rect(16 - k, 11 + k, 2 * k, 1, BANNER);
        px.rect(16 - k, 20 - k, 2 * k, 1, BANNER);
    }
    for (x, y, w, h) in [
        (2, 2, 5, 1),
        (2, 2, 1, 5),
        (25, 2, 5, 1),
        (29, 2, 1, 5),
        (2, 29, 5, 1),
        (2, 25, 1, 5),
        (25, 29, 5, 1),
        (29, 25, 1, 5),
    ] {
        px.rect(x, y, w, h, ACCENT);
    }
}

/// A banner on the arena's top wall (a wall piece, lifted onto the wall's
/// face by `objects::render`): the island's colours and a stepped diamond,
/// no symbol.
pub fn wall_banner(px: &mut Pixels) {
    px.rect(3, -26, 26, 3, WOOD_D);
    px.rect(3, -26, 26, 1, WOOD_L);
    px.rect(2, -27, 3, 4, METAL);
    px.rect(27, -27, 3, 4, METAL);
    px.rect(7, -23, 18, 40, BANNER);
    px.rect(7, -23, 2, 40, BANNER_L);
    px.rect(23, -23, 2, 40, BANNER_D);
    px.rect(7, -23, 18, 1, ACCENT);
    px.rect(9, 13, 14, 1, ACCENT);
    px.rect(7, 17, 6, 4, BANNER);
    px.rect(19, 17, 6, 4, BANNER_D);
    px.rect(7, 17, 2, 3, BANNER_L);
    for i in 0..5 {
        px.rect(16 - i, -14 + i, 2 * i + 1, 1, ACCENT);
        px.rect(16 - i, -6 - i, 2 * i + 1, 1, ACCENT);
    }
    px.rect(15, -10, 3, 1, BANNER);
    px.rect(11, 4, 11, 2, ACCENT);
    px.rect(13, 8, 7, 2, ACCENT);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use lambdaria_shared::map::{ARENA_JVM, ISLAND_JVM, Map, Object, ObjectKind as K, maps};

    use super::super::TILE;
    use super::super::art::{Pixels, pick};
    use super::super::objects::{
        BOAT_FRAMES, BRAZIER_FRAMES, DRYING_FLOORS, Look, SMOKE_FRAMES, render,
    };
    use super::super::palette::{island, roof};
    use super::super::scene::{self, Anim};
    use crate::render::life::top::{BOAT_STEP_MS, FLAME_STEP_MS, SMOKE_STEP_MS};

    /// The eleven kinds the islands and the arena added (plan, Task 5).
    const KINDS: [K; 11] = [
        K::CoffeeBush,
        K::SackPile,
        K::Barrel,
        K::PortSign,
        K::DryingFloor,
        K::Boat,
        K::RoasterShed,
        K::Brazier,
        K::Dais,
        K::FloorMark,
        K::WallBanner,
    ];

    fn island() -> &'static Map {
        maps().get(ISLAND_JVM).expect("the JVM island")
    }

    fn arena() -> &'static Map {
        maps().get(ARENA_JVM).expect("the JVM arena")
    }

    /// Every object of both maps, with its map.
    fn objects() -> impl Iterator<Item = (&'static Map, &'static Object)> {
        [island(), arena()]
            .into_iter()
            .flat_map(|m| m.objects().iter().map(move |o| (m, o)))
    }

    /// Whether a picture has any drawn pixel.
    fn drawn(p: &Pixels) -> bool {
        p.drawn_bounds().is_some()
    }

    #[test]
    fn every_object_kind_has_a_drawing() {
        // Book ch. 8 (collections): a `HashSet` notes each kind once.
        let mut seen = HashSet::new();
        for (map, o) in objects() {
            let look = Look::of(map, o);
            for night in [false, true] {
                let layers = render(&look, night);
                let upper = layers.upper.as_ref().is_some_and(drawn);
                assert!(
                    drawn(&layers.under) || upper,
                    "{} at {:?} draws nothing",
                    o.kind,
                    o.origin
                );
            }
            seen.insert(o.kind);
        }
        for kind in KINDS {
            assert!(seen.contains(&kind), "{kind} is in neither map");
        }
        // The standing kinds have a standing part; the flat ones lie in
        // the floor picture only.
        for (map, o) in objects().filter(|(_, o)| KINDS.contains(&o.kind)) {
            let upper = render(&Look::of(map, o), false).upper;
            let flat = matches!(o.kind, K::DryingFloor | K::FloorMark);
            assert_eq!(upper.is_none(), flat, "{} standing part", o.kind);
        }
        // The four building variants each get their own roof colour, and
        // it is the one drawn.
        for (kind, variant) in [
            (K::BuildingArena, "jvm"),
            (K::BuildingStudyRoom, "clay"),
            (K::HouseSmall, "clay"),
            (K::HouseSmall, "clay_dark"),
        ] {
            let colour = roof(kind, Some(variant)).expect("a roof");
            assert_ne!(Some(colour), roof(kind, None), "{kind}:{variant}");
            let (map, o) = objects()
                .find(|(_, o)| o.kind == kind && o.variant.as_deref() == Some(variant))
                .expect("on the island");
            let p = render(&Look::of(map, o), false).upper.expect("a building");
            let (x, y, w, h) = p.drawn_bounds().unwrap();
            let has = (y..y + h).any(|py| (x..x + w).any(|px| p.get(px, py) == colour));
            assert!(has, "{kind}:{variant} roof not drawn");
        }
    }

    #[test]
    fn drawings_inside_footprint_and_height() {
        for (map, o) in objects() {
            let look = Look::of(map, o);
            let (w, h) = (i32::from(o.width) * TILE, i32::from(o.depth) * TILE);
            let rise = i32::from(o.height_px);
            let what = format!("{} at {:?}", o.kind, o.origin);
            let mut top = 0;
            for frame in look.frames() {
                for night in [false, true] {
                    let layers = render(&frame, night);
                    if let Some((x, y, bw, bh)) = layers.under.drawn_bounds() {
                        assert!(x >= 0 && y >= 0, "under {what}");
                        assert!(x + bw <= w && y + bh <= h, "under {what}");
                    }
                    let Some(p) = &layers.upper else {
                        continue;
                    };
                    let (x, y, bw, bh) = p.drawn_bounds().expect("cropped to its pixels");
                    assert!(x >= 0 && x + bw <= w, "beside {what}: {x} {bw}");
                    assert!(y + bh <= h, "below {what}");
                    // A wall piece hangs on the wall's face, a tile above
                    // its footprint.
                    if look.on_wall() {
                        assert!(y + bh <= 0, "{what} off the wall's face");
                    }
                    assert!(y >= -rise, "{what} rises {} > h={rise}", -y);
                    top = top.min(y);
                }
            }
            // `h=` is the tallest frame's real rise (the boat's mast at the
            // top of its bob, the roaster's highest puff).
            assert_eq!(-top, rise, "{what}: drawn rise vs h=");
        }
    }

    #[test]
    fn animation_frame_counts() {
        let first = |kind| {
            objects()
                .find(|(_, o)| o.kind == kind)
                .map(|(m, o)| Look::of(m, o))
                .expect("on a map")
        };
        for (kind, frames) in [
            (K::Boat, BOAT_FRAMES),
            (K::Brazier, BRAZIER_FRAMES),
            (K::RoasterShed, SMOKE_FRAMES),
        ] {
            let looks = first(kind).frames();
            assert_eq!(looks.len(), usize::from(frames), "{kind}");
            // Each picture differs from the one before: the hull bobs, the
            // flames and the smoke move.
            let pictures: Vec<Pixels> = looks
                .iter()
                .map(|l| render(l, false).upper.expect("standing"))
                .collect();
            for (i, p) in pictures.iter().enumerate() {
                let next = &pictures[(i + 1) % pictures.len()];
                assert_ne!(p, next, "{kind} frames {i} and {}", i + 1);
            }
        }
        // The still kinds keep one picture.
        for kind in [K::CoffeeBush, K::SackPile, K::Dais, K::PortSign] {
            assert_eq!(first(kind).frames().len(), 1, "{kind}");
        }
        // The scene steps them on the layer of life's clock, each kind at
        // its own pace; braziers each with their own phase.
        for map in [island(), arena()] {
            let stage = scene::stage(map, map.spawn().is_none(), false, None);
            for p in &stage.placed {
                let o = &map.objects()[p.object];
                let (x, y) = (i32::from(o.origin.x), i32::from(o.origin.y));
                let want = match o.kind {
                    K::Boat => Anim::Steps {
                        ms: BOAT_STEP_MS,
                        phase: 0,
                    },
                    K::Brazier => Anim::Steps {
                        ms: FLAME_STEP_MS,
                        phase: x + y,
                    },
                    K::RoasterShed => Anim::Steps {
                        ms: SMOKE_STEP_MS,
                        phase: 0,
                    },
                    _ => continue,
                };
                assert_eq!(p.anim, want, "{}", o.kind);
                // Over one full turn every picture shows, in order, one
                // step at a time.
                let Anim::Steps { ms, .. } = want else {
                    unreachable!()
                };
                let n = p.frames.len();
                let shown: Vec<usize> = (0..n)
                    .map(|k| p.anim.frame(f64::from(ms) * k as f64 + 1.0, n))
                    .collect();
                for (k, f) in shown.iter().enumerate() {
                    assert_eq!(*f, (shown[0] + k) % n, "{} step {k}", o.kind);
                }
            }
        }
    }

    #[test]
    fn drying_floor_varies_by_seed() {
        let floors: Vec<(&Object, Look)> = objects()
            .filter(|(_, o)| o.kind == K::DryingFloor)
            .map(|(m, o)| (o, Look::of(m, o)))
            .collect();
        assert!(floors.len() >= 6, "{}", floors.len());
        // The seed is the tile position, as the reference picks it.
        for (o, look) in &floors {
            let (x, y) = (i32::from(o.origin.x), i32::from(o.origin.y));
            assert_eq!(i32::from(look.drawing), pick(x, y, 77, 4), "{:?}", o.origin);
            assert!(look.drawing < DRYING_FLOORS);
        }
        let drawings: HashSet<u8> = floors.iter().map(|(_, l)| l.drawing).collect();
        assert!(drawings.len() >= 3, "{drawings:?}");
        // Each of the four drawings is a different picture, and the same
        // seed always draws the same one.
        let base = floors[0].1.clone();
        let pictures: Vec<Pixels> = (0..DRYING_FLOORS)
            .map(|drawing| {
                render(
                    &Look {
                        drawing,
                        ..base.clone()
                    },
                    false,
                )
                .under
            })
            .collect();
        for (i, a) in pictures.iter().enumerate() {
            assert!(drawn(a), "drawing {i} is empty");
            for b in &pictures[i + 1..] {
                assert_ne!(a, b, "two drawings alike");
            }
        }
        assert_eq!(render(&base, false).under, render(&base, false).under);
        // The curb is lime and the earth packed.
        let p = &pictures[0];
        assert_eq!(p.get(3, 3), island::CURB);
        assert_eq!(p.get(1, 1), island::CURB_D);
    }
}
