//! The study room's furniture and wall pieces seen from above. Ported from
//! the "interior" part of the approved object sheet
//! (`docs/superpowers/specs/assets/top-down-objects.html`, M1.6 Task 1).
//! The wall pieces (blackboard, window, poster) are drawn here on their own
//! footprint; `objects.rs` lifts them onto the top wall's face, as the maps
//! sheet's wall rule says.

use lambdaria_shared::map::Facing;

use super::art::{Pixels, dark, hash};
use super::objects::Lit;
use super::palette::*;
use crate::render::color::Rgba;

const fn c(rgb: u32) -> Rgba {
    Rgba::hex(rgb)
}

/// An interior door on a top wall: a tall frame, the door and its knob.
pub fn door_top(px: &mut Pixels) {
    px.rect(3, -26, 26, 58, WOOD_D);
    px.rect(3, -26, 26, 1, WOOD_L);
    px.rect(6, -23, 20, 52, c(0x8a5530));
    px.rect(6, -23, 20, 1, c(0xa8703f));
    for k in 1..4 {
        px.rect(6 + k * 5, -23, 1, 52, c(0x6e4022));
    }
    px.rect(8, -19, 16, 14, c(0x7a4a2a));
    px.rect(8, 1, 16, 20, c(0x7a4a2a));
    px.rect(8, -19, 16, 1, c(0x9a6038));
    px.rect(8, 1, 16, 1, c(0x9a6038));
    px.rect(21, 4, 2, 3, GOLD);
    px.rect(26, -26, 3, 58, WOOD_D.shade(-0.2));
    px.rect(3, 29, 26, 3, c(0x5a3a22));
}

/// The same door on the bottom wall: only the mat on the door tile.
pub fn door_mat(px: &mut Pixels) {
    px.rect(3, 4, 26, 22, c(0x6a3a3a));
    px.rect(5, 6, 22, 18, c(0x8a4a44));
    for k in 0..5 {
        px.rect(6 + k * 4, 8, 2, 14, c(0x9a5a50));
    }
}

/// A study desk with an open book and a closed one.
pub fn desk_study(px: &mut Pixels) {
    px.rect(3, 22, 3, 7, WOOD_D);
    px.rect(26, 22, 3, 7, WOOD_D.shade(-0.2));
    px.rect(1, 4, 30, 13, WOOD_L);
    px.rect(1, 4, 30, 1, WOOD_EDGE);
    px.rect(1, 17, 30, 6, WOOD_D);
    px.rect(28, 4, 3, 19, WOOD_D.shade(-0.12));
    px.rect(11, 18, 10, 3, WOOD);
    px.rect(15, 19, 2, 1, GOLD);
    px.rect(4, 7, 14, 8, PAPER);
    px.rect(11, 7, 1, 8, c(0xc8c2b4));
    px.rect(5, 9, 4, 1, LINE);
    px.rect(13, 9, 4, 1, LINE);
    px.rect(5, 11, 3, 1, LINE);
    px.rect(13, 11, 3, 1, LINE);
    px.rect(21, 6, 6, 8, c(0x3f6fb0));
    px.rect(25, 6, 2, 8, c(0x2f5590));
    px.rect(22, 3, 1, 3, GOLD);
    px.rect(24, 2, 1, 4, c(0xe0505a));
}

/// A monitor seen from the front, its screen lit at night.
fn monitor_front(px: &mut Pixels, o: &mut Lit, x: i32, y: i32) {
    px.rect(x, y, 24, 13, c(0x22222a));
    if o.night {
        px.rect(x + 2, y + 2, 20, 9, lit::SCREEN);
        px.rect(x + 3, y + 3, 9, 1, lit::SCREEN_T);
        px.rect(x + 3, y + 5, 13, 1, lit::SCREEN_T);
        px.rect(x + 3, y + 7, 7, 1, lit::SCREEN_T);
        o.light(x + 12, y + 6, 24);
    } else {
        px.rect(x + 2, y + 2, 20, 9, c(0x2e5a78));
        px.rect(x + 3, y + 3, 9, 1, c(0x9fd0ec));
        px.rect(x + 3, y + 5, 13, 1, c(0xe8c65a));
        px.rect(x + 3, y + 7, 7, 1, c(0x9fd0ec));
    }
    px.rect(x + 10, y + 13, 4, 2, METAL);
}

/// A computer desk, 2 × 1 facing down (`sw`) or 1 × 2 facing right.
pub fn desk_computer(px: &mut Pixels, o: &mut Lit, f: Facing) {
    if f == Facing::Se {
        px.rect(3, 56, 4, 5, WOOD_D);
        px.rect(24, 56, 4, 5, WOOD_D.shade(-0.2));
        px.rect(2, 2, 22, 51, WOOD_L);
        px.rect(2, 2, 22, 1, WOOD_EDGE);
        px.rect(24, 2, 6, 51, WOOD_D);
        px.rect(2, 53, 28, 4, WOOD_D.shade(-0.1));
        px.rect(25, 10, 4, 12, WOOD);
        px.rect(26, 15, 1, 2, GOLD);
        px.rect(4, 16, 5, 30, c(0x22222a));
        px.rect(4, 16, 5, 1, c(0x3a3a44));
        if o.night {
            px.rect(9, 17, 2, 28, lit::SCREEN);
            o.light(12, 31, 22);
        } else {
            px.rect(9, 17, 2, 28, c(0x2e5a78));
        }
        px.rect(3, 29, 2, 4, METAL);
        px.rect(14, 21, 4, 20, c(0xd8d8e0));
        px.rect(17, 21, 1, 20, c(0xa8a8b4));
        px.rect(14, 44, 3, 3, c(0xd8d8e0));
        px.rect(6, 5, 8, 7, c(0xe8e0d0));
        px.rect(7, 6, 6, 2, c(0x5a3820));
    } else {
        px.rect(3, 24, 4, 5, WOOD_D);
        px.rect(57, 24, 4, 5, WOOD_D.shade(-0.2));
        px.rect(1, 6, 62, 13, WOOD_L);
        px.rect(1, 6, 62, 1, WOOD_EDGE);
        px.rect(1, 19, 62, 6, WOOD_D);
        px.rect(60, 6, 3, 19, WOOD_D.shade(-0.12));
        px.rect(6, 20, 14, 4, WOOD);
        px.rect(12, 21, 2, 1, GOLD);
        monitor_front(px, o, 20, 1);
        px.rect(21, 15, 22, 3, c(0xd8d8e0));
        px.rect(21, 17, 22, 1, c(0xa8a8b4));
        px.rect(47, 15, 3, 3, c(0xd8d8e0));
        px.rect(6, 9, 8, 6, c(0xe8e0d0));
        px.rect(7, 10, 6, 2, c(0x5a3820));
    }
}

/// A wooden chair in each facing, the backrest behind whoever sits.
pub fn chair_wood(px: &mut Pixels, f: Facing) {
    let (wd, w, wl) = (WOOD_D, WOOD, WOOD_L);
    let dd = WOOD_D.shade(-0.2);
    match f {
        Facing::Sw => {
            px.rect(7, -8, 18, 12, wd);
            px.rect(8, -7, 16, 4, wl);
            px.rect(8, -2, 16, 4, w);
            px.rect(23, -7, 2, 10, dd);
            px.rect(8, 4, 2, 6, wd);
            px.rect(22, 4, 2, 6, dd);
            px.rect(6, 9, 20, 13, wd);
            px.rect(7, 10, 18, 8, wl);
            px.rect(6, 18, 20, 4, wd);
            px.rect(24, 10, 2, 12, dd);
            px.rect(7, 22, 3, 7, wd);
            px.rect(22, 22, 3, 7, dd);
        }
        Facing::Ne => {
            px.rect(6, 4, 20, 10, wd);
            px.rect(7, 5, 18, 6, wl);
            px.rect(7, 12, 18, 13, wd);
            px.rect(8, 13, 16, 4, w);
            px.rect(8, 18, 16, 4, w);
            px.rect(7, 12, 18, 1, wl);
            px.rect(23, 13, 2, 12, dd);
            px.rect(7, 25, 3, 4, wd);
            px.rect(22, 25, 3, 4, dd);
        }
        Facing::Se => {
            px.rect(5, -6, 6, 29, wd);
            px.rect(6, -5, 2, 27, wl);
            px.rect(8, -5, 2, 27, w);
            px.rect(10, 6, 17, 16, wd);
            px.rect(11, 7, 13, 11, wl);
            px.rect(24, 6, 3, 16, dd);
            px.rect(10, 18, 17, 4, wd);
            px.rect(6, 23, 3, 6, wd);
            px.rect(12, 22, 3, 7, wd);
            px.rect(23, 22, 3, 7, dd);
        }
        Facing::Nw => {
            px.rect(5, 6, 17, 16, wd);
            px.rect(6, 7, 15, 11, wl);
            px.rect(5, 18, 17, 4, wd);
            px.rect(21, -6, 6, 29, wd);
            px.rect(22, -5, 2, 27, w);
            px.rect(24, -5, 2, 27, dd);
            px.rect(6, 22, 3, 7, wd);
            px.rect(17, 22, 3, 7, wd);
            px.rect(23, 23, 3, 6, dd);
        }
    }
}

/// An office chair in each facing, on a five-wheeled base.
pub fn chair_office(px: &mut Pixels, f: Facing) {
    let (fab, fab_l, fab_d) = (c(0x3a3f58), c(0x5a6080), c(0x2a2e40));
    let (m, m_d) = (c(0x4a4a56), c(0x2a2a32));
    let base = |px: &mut Pixels, y: i32| {
        px.rect(15, y - 5, 2, 5, m);
        px.rect(8, y, 16, 2, m);
        px.rect(8, y, 16, 1, c(0x6a6a76));
        px.rect(6, y + 2, 3, 3, m_d);
        px.rect(15, y + 2, 2, 3, m_d);
        px.rect(23, y + 2, 3, 3, m_d);
    };
    match f {
        Facing::Sw => {
            px.rect(9, -9, 14, 1, fab);
            px.rect(8, -8, 16, 12, fab);
            px.rect(9, -7, 6, 3, fab_l);
            px.rect(22, -8, 2, 12, fab_d);
            px.rect(15, 4, 2, 4, m);
            px.rect(5, 6, 3, 8, m_d);
            px.rect(24, 6, 3, 8, m_d);
            px.rect(7, 8, 18, 1, fab);
            px.rect(6, 9, 20, 10, fab);
            px.rect(7, 9, 10, 3, fab_l);
            px.rect(6, 17, 20, 2, fab_d);
            px.rect(24, 9, 2, 10, fab_d);
            base(px, 24);
        }
        Facing::Ne => {
            px.rect(7, 3, 18, 1, fab);
            px.rect(6, 4, 20, 9, fab);
            px.rect(7, 4, 10, 3, fab_l);
            px.rect(5, 5, 3, 7, m_d);
            px.rect(24, 5, 3, 7, m_d);
            px.rect(9, 10, 14, 1, fab_d);
            px.rect(8, 11, 16, 11, fab_d);
            px.rect(9, 12, 14, 1, fab);
            px.rect(15, 12, 2, 9, c(0x22263a));
            px.rect(22, 11, 2, 11, c(0x1f2232));
            base(px, 24);
        }
        Facing::Se => {
            px.rect(5, -6, 6, 26, fab);
            px.rect(6, -7, 4, 1, fab);
            px.rect(6, -5, 2, 24, fab_l);
            px.rect(9, -5, 2, 25, fab_d);
            px.rect(11, 5, 15, 1, fab);
            px.rect(10, 6, 17, 14, fab);
            px.rect(11, 6, 8, 3, fab_l);
            px.rect(25, 6, 2, 14, fab_d);
            px.rect(10, 18, 17, 2, fab_d);
            px.rect(13, 3, 10, 3, m_d);
            base(px, 25);
        }
        Facing::Nw => {
            px.rect(6, 5, 15, 1, fab);
            px.rect(5, 6, 17, 14, fab);
            px.rect(6, 6, 8, 3, fab_l);
            px.rect(5, 18, 17, 2, fab_d);
            px.rect(9, 3, 10, 3, m_d);
            px.rect(21, -6, 6, 26, fab);
            px.rect(22, -7, 4, 1, fab);
            px.rect(22, -5, 2, 24, fab);
            px.rect(24, -5, 3, 25, fab_d);
            base(px, 25);
        }
    }
}

const FAB: Rgba = c(0x3f7f8a);
const FAB_L: Rgba = c(0x5aa0a8);
const FAB_D: Rgba = c(0x2c5e68);
const FAB_HI: Rgba = c(0x7cc0c6);

/// The sofa, one piece: 1 × 2 facing right (`se`) or 2 × 1 facing down.
pub fn sofa(px: &mut Pixels, f: Facing) {
    if f == Facing::Se {
        px.rect(1, 1, 10, 61, FAB_D);
        px.rect(2, 2, 4, 58, FAB);
        px.rect(2, 2, 8, 1, FAB_L);
        px.rect(1, 1, 29, 10, FAB);
        px.rect(2, 2, 27, 2, FAB_L);
        px.rect(26, 3, 4, 8, FAB_D);
        px.rect(11, 11, 16, 20, FAB_L);
        px.rect(11, 32, 16, 20, FAB_L);
        px.rect(11, 31, 16, 1, FAB_D);
        px.rect(12, 12, 6, 2, FAB_HI);
        px.rect(12, 33, 6, 2, FAB_HI);
        px.rect(27, 11, 3, 41, FAB_D);
        px.rect(1, 52, 29, 9, FAB);
        px.rect(2, 52, 27, 2, FAB_L);
        px.rect(1, 57, 29, 4, FAB_D);
        px.rect(26, 52, 4, 9, FAB_D);
        px.rect(3, 61, 3, 1, WOOD_D);
        px.rect(25, 61, 3, 1, WOOD_D);
    } else {
        px.rect(1, -8, 62, 15, FAB_D);
        px.rect(2, -7, 60, 4, FAB);
        px.rect(2, -7, 60, 1, FAB_L);
        px.rect(1, 0, 10, 28, FAB);
        px.rect(2, 1, 8, 2, FAB_L);
        px.rect(53, 0, 10, 28, FAB);
        px.rect(54, 1, 8, 2, FAB_L);
        px.rect(60, 0, 3, 28, FAB_D);
        px.rect(11, 7, 21, 16, FAB_L);
        px.rect(32, 7, 21, 16, FAB_L);
        px.rect(31, 7, 1, 16, FAB_D);
        px.rect(12, 8, 7, 2, FAB_HI);
        px.rect(33, 8, 7, 2, FAB_HI);
        px.rect(1, 23, 62, 6, FAB_D);
        px.rect(1, 23, 10, 1, FAB);
        px.rect(53, 23, 10, 1, FAB);
        px.rect(4, 29, 3, 2, WOOD_D);
        px.rect(57, 29, 3, 2, WOOD_D);
    }
}

/// A study table, its long side along x (2 × 1) or along y (1 × 2).
pub fn table_study(px: &mut Pixels, along_y: bool) {
    if along_y {
        px.rect(5, 57, 4, 4, WOOD_D);
        px.rect(23, 57, 4, 4, WOOD_D.shade(-0.2));
        px.rect(3, 2, 26, 50, WOOD_L);
        px.rect(3, 2, 26, 1, WOOD_EDGE);
        px.rect(26, 2, 3, 55, WOOD_D.shade(-0.12));
        px.rect(3, 52, 26, 5, WOOD_D);
        px.rect(7, 8, 13, 15, PAPER);
        px.rect(9, 11, 8, 1, LINE);
        px.rect(9, 14, 6, 1, LINE);
        px.rect(9, 17, 7, 1, LINE);
        px.rect(9, 28, 2, 10, GOLD);
        px.rect(9, 38, 2, 2, METAL);
        px.rect(13, 38, 7, 8, c(0xe8e0d0));
        px.rect(20, 40, 2, 4, c(0xe8e0d0));
        px.rect(14, 39, 5, 2, c(0x5a3820));
        px.rect(18, 39, 2, 7, c(0xc8c0b4));
    } else {
        px.rect(3, 24, 4, 5, WOOD_D);
        px.rect(57, 24, 4, 5, WOOD_D.shade(-0.2));
        px.rect(1, 3, 62, 17, WOOD_L);
        px.rect(1, 3, 62, 1, WOOD_EDGE);
        px.rect(1, 20, 62, 5, WOOD_D);
        px.rect(60, 3, 3, 22, WOOD_D.shade(-0.12));
        px.rect(8, 7, 14, 10, PAPER);
        px.rect(10, 9, 9, 1, LINE);
        px.rect(10, 11, 7, 1, LINE);
        px.rect(10, 13, 8, 1, LINE);
        px.rect(25, 12, 10, 2, GOLD);
        px.rect(35, 12, 2, 2, METAL);
        px.rect(44, 7, 7, 8, c(0xe8e0d0));
        px.rect(51, 9, 2, 4, c(0xe8e0d0));
        px.rect(45, 8, 5, 2, c(0x5a3820));
        px.rect(49, 8, 2, 7, c(0xc8c0b4));
    }
}

/// A bookshelf against the wall: three shelves of books rising above the
/// tile.
pub fn bookshelf(px: &mut Pixels) {
    px.rect(1, -34, 30, 3, WOOD);
    px.rect(1, -34, 30, 1, WOOD_L);
    px.rect(2, -31, 28, 59, WOOD_D);
    px.rect(4, -29, 23, 53, c(0x5a3820));
    px.rect(27, -31, 3, 59, WOOD_D.shade(-0.2));
    let covers = [
        c(0xc9503a),
        c(0x3f6fb0),
        c(0xe8c65a),
        c(0x4fae78),
        c(0x8a62c8),
        c(0xe8e0d0),
    ];
    for r in 0..3 {
        let sy = -29 + r * 18;
        let mut bx = 5;
        let mut i = 0;
        while bx < 25 {
            let bw = (3 + (hash(i, r, 3) * 3.0) as i32).min(26 - bx);
            let bh = 10 + (hash(i, r * 3, 4) * 5.0) as i32;
            let col = covers[(hash(i, r, 5) * 6.0) as usize];
            px.rect(bx, sy + 15 - bh, bw, bh, col);
            px.rect(bx, sy + 15 - bh, 1, bh, col.shade(0.2));
            px.rect(bx, sy + 17 - bh, bw, 1, col.shade(-0.3));
            bx += bw + 1;
            i += 1;
        }
        px.rect(3, sy + 15, 25, 3, WOOD);
        px.rect(3, sy + 15, 25, 1, WOOD_L);
    }
    px.rect(2, 24, 28, 4, WOOD_D.shade(-0.25));
}

/// A TV on a low stand; the screen lights up at night.
pub fn tv_stand(px: &mut Pixels, o: &mut Lit) {
    px.rect(2, 18, 28, 11, WOOD_D);
    px.rect(2, 18, 28, 2, WOOD_L);
    px.rect(4, 21, 11, 6, WOOD);
    px.rect(17, 21, 10, 6, WOOD);
    px.rect(13, 23, 1, 2, GOLD);
    px.rect(18, 23, 1, 2, GOLD);
    px.rect(27, 18, 3, 11, WOOD_D.shade(-0.2));
    px.rect(4, 2, 24, 14, c(0x22222a));
    px.rect(13, 16, 6, 2, METAL);
    if o.night {
        px.rect(6, 4, 20, 10, lit::SCREEN);
        px.rect(7, 5, 6, 2, lit::SCREEN_T);
        px.rect(15, 9, 8, 3, lit::SCREEN_T);
        o.light(16, 9, 24);
    } else {
        px.rect(6, 4, 20, 10, c(0x2a3a4a));
        px.rect(7, 5, 3, 1, c(0x5a7a90));
        px.rect(7, 6, 1, 2, c(0x5a7a90));
    }
}

/// A potted plant, its leaves rising above the tile.
pub fn plant_pot(px: &mut Pixels) {
    px.rect(9, 18, 14, 11, c(0xb4603a));
    px.rect(8, 15, 16, 4, c(0xcf7a4e));
    px.rect(8, 15, 16, 1, c(0xe8966a));
    px.rect(20, 19, 3, 10, c(0x8e4a2c));
    px.rect(10, 19, 2, 9, c(0xc87048));
    px.blob(16, 5, 11, LEAF_D, 10);
    px.blob(15, 3, 9, LEAF, 8);
    px.blob(12, 0, 4, LEAF_L, 3);
    px.rect(10, -2, 2, 2, LEAF_LL);
    px.rect(18, 6, 2, 2, LEAF_L);
    px.rect(21, 1, 2, 2, LEAF_L);
}

/// A floor lamp, its shade lit at night.
pub fn floor_lamp(px: &mut Pixels, o: &mut Lit) {
    px.rect(11, 26, 10, 3, METAL);
    px.rect(11, 26, 10, 1, METAL_L);
    px.rect(15, -12, 2, 38, c(0x4a4a56));
    px.rect(15, -12, 1, 38, c(0x6a6a76));
    for r in 0..18 {
        let hw = 5 + (4.0 * f64::from(r) / 17.0).round() as i32;
        let y = -30 + r;
        let (face, side) = if o.night {
            (lit::SHADE, lit::SHADE_D)
        } else {
            (c(0xefe2c8), c(0xd8c6a4))
        };
        px.rect(16 - hw, y, 2 * hw, 1, face);
        let third = (f64::from(hw) / 3.0).round() as i32;
        px.rect(16 + third, y, hw - third, 1, side);
    }
    px.rect(
        11,
        -30,
        10,
        1,
        if o.night { lit::SHADE } else { c(0xf8f0e0) },
    );
    if o.night {
        o.light(16, -14, 44);
    }
}

/// The rug: flat, walkable, drawn with the floor.
pub fn rug(px: &mut Pixels) {
    let (x, y, w, h) = (0, 4, 128, 120);
    let (wine, red, gold) = (c(0x7a2e3a), c(0xa8434e), c(0xc9a24a));
    px.rect(x + 1, y, w - 2, h, wine);
    px.rect(x + 5, y + 4, w - 10, h - 8, red);
    px.rect(x + 11, y + 10, w - 22, h - 20, wine);
    px.rect(x + 13, y + 12, w - 26, h - 24, gold);
    px.rect(x + 15, y + 14, w - 30, h - 28, red);
    for k in 0..4 {
        let (cx, cy) = (64, 64);
        let col = if k % 2 != 0 { red } else { gold };
        px.rect(cx - 14 + k * 2, cy - 2 - k * 2, 28 - k * 4, 4 + k * 4, col);
    }
    let mut k = 2;
    while k < w - 2 {
        px.rect(k, 1, 2, 3, c(0xe8d8b0));
        px.rect(k, 124, 2, 3, c(0xe8d8b0));
        k += 4;
    }
}

/// The blackboard on a top wall, 2 tiles wide, with chalk code and a λ.
pub fn blackboard(px: &mut Pixels) {
    px.rect(1, -26, 62, 36, c(0x5a3a22));
    px.rect(1, -26, 62, 1, c(0x7a5232));
    px.rect(4, -23, 56, 30, c(0x2f5a44));
    px.rect(57, -23, 3, 30, c(0x264a38));
    let chalk = c(0xe8efe8);
    let mut ly = -19;
    for (ind, a, b) in [(0, 12, 8), (3, 20, 6), (3, 8, 14), (0, 4, 0)] {
        px.rect(8 + ind * 2, ly, a, 2, chalk);
        if b > 0 {
            px.rect(11 + ind * 2 + a, ly, b, 2, GOLD);
        }
        ly += 6;
    }
    px.lambda(46, -18, 1, chalk);
    px.rect(2, 10, 60, 3, c(0x7a5232));
    px.rect(2, 10, 60, 1, c(0x9a6c42));
    px.rect(40, 8, 6, 2, c(0xf2f0ea));
    px.rect(49, 8, 4, 2, GOLD);
}

/// The window on a top wall: sky and hill by day, moon and stars by night.
pub fn window(px: &mut Pixels, o: &mut Lit) {
    let frame = c(0x5a3a22);
    px.rect(4, -26, 56, 38, frame);
    px.rect(4, -26, 56, 1, c(0x7a5232));
    if o.night {
        let sky = c(0x1d2a4a);
        px.rect(7, -23, 50, 32, sky);
        px.rect(7, 1, 50, 8, c(0x24384a));
        for (sx, sy) in [
            (10, -20),
            (18, -14),
            (26, -21),
            (37, -17),
            (52, -12),
            (14, -6),
            (47, -21),
            (33, -8),
        ] {
            px.rect(sx, sy, 1, 1, lit::STAR);
        }
        px.rect(42, -20, 6, 6, lit::MOON);
        px.rect(41, -19, 1, 4, lit::MOON);
        px.rect(46, -21, 2, 1, sky);
        o.light(32, -6, 22);
    } else {
        let cloud = c(0xf2fbff);
        px.rect(7, -23, 50, 32, c(0x9fd0ec));
        px.rect(7, -1, 50, 10, LEAF_L);
        px.rect(7, 4, 50, 5, LEAF);
        px.rect(12, -18, 10, 3, cloud);
        px.rect(15, -20, 5, 2, cloud);
        px.rect(40, -12, 8, 2, cloud);
    }
    px.rect(31, -23, 2, 32, frame);
    px.rect(7, -9, 50, 2, frame);
    px.rect(7, -23, 6, 32, c(0xa8434e));
    px.rect(8, -23, 1, 32, c(0xc8606a));
    px.rect(51, -23, 6, 32, c(0x7a2e3a));
    px.rect(2, 12, 60, 3, WOOD_L);
    px.rect(2, 14, 60, 1, WOOD_D);
}

/// A poster with Lambdaria's own λ.
pub fn poster(px: &mut Pixels) {
    px.rect(6, -24, 20, 28, c(0xf2e2b0));
    px.rect(6, -24, 20, 1, c(0xfff4d0));
    px.rect(24, -24, 2, 28, c(0xd8c690));
    px.rect(8, -22, 16, 4, c(0xc94a3c));
    px.lambda(11, -15, 2, c(0x7a2e1e));
    px.rect(9, 1, 14, 1, c(0xc94a3c));
    px.rect(15, -24, 2, 2, c(0xe0505a));
}

/// The soft shadows under furniture: `(x, y, w)` of a 2 px dark band, or a
/// blob for round bases.
pub fn shadow(px: &mut Pixels, x: i32, y: i32, w: i32, a: f64) {
    px.rect(x, y, w, 2, dark(a));
}
