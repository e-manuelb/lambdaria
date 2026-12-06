//! The plaza's objects seen from above: trees, lamp posts, the fountain,
//! benches, fences, flower beds, the signpost and the notice board. Each is
//! one front drawing on its tile; only canopies and lamp heads rise above
//! it. Ported from the "plaza" part of the approved object sheet
//! (`docs/superpowers/specs/assets/top-down-objects.html`, M1.6 Task 1).

use lambdaria_shared::map::Facing;

use super::art::{Pixels, dark, hash};
use super::objects::Lit;
use super::palette::*;
use crate::render::color::Rgba;

const fn c(rgb: u32) -> Rgba {
    Rgba::hex(rgb)
}

/// The soft shadow under a tree, `r` pixels across.
pub fn tree_under(px: &mut Pixels, r: i32) {
    px.blob(16, 28, r, dark(0.2), 3);
}

/// A broadleaf tree: the trunk on the tile, the round canopy above it,
/// moved `sway` whole pixels sideways (the layer of life: -1, 0 or 1).
/// The trunk stays put.
pub fn tree_round(px: &mut Pixels, sway: i32) {
    px.rect(13, 10, 7, 19, c(0x7a4e2c));
    px.rect(17, 10, 3, 19, c(0x5e3a20));
    px.rect(14, 12, 1, 13, c(0x946038));
    px.rect(11, 26, 3, 3, c(0x7a4e2c));
    px.rect(19, 26, 3, 3, c(0x5e3a20));
    let s = sway;
    px.blob(16 + s, -1, 14, LEAF_D, 13);
    px.blob(15 + s, -3, 12, LEAF, 11);
    px.blob(11 + s, -7, 7, LEAF_L, 5);
    px.blob(22 + s, 2, 5, LEAF_L, 4);
    px.blob(9 + s, -9, 3, LEAF_LL, 2);
    for i in 0..9 {
        let x = 7 + s + (hash(1, 2, i + 20) * 17.0) as i32;
        let y = -9 + (hash(1, 2, i + 40) * 16.0) as i32;
        px.rect(x, y, 2, 2, if i % 2 != 0 { LEAF_LL } else { LEAF_D });
    }
}

/// A pine: four tiers, the dark side on the right, moved `sway` whole
/// pixels sideways like the round tree's canopy.
pub fn tree_pine(px: &mut Pixels, sway: i32) {
    px.rect(14, 16, 5, 13, c(0x7a4e2c));
    px.rect(17, 16, 2, 13, c(0x5e3a20));
    let mid = 16 + sway;
    for k in 0..4 {
        let (hw, top) = (5 + k * 3, -22 + k * 9);
        for r in 0..10 {
            let w = (f64::from(hw * r) / 9.0).round() as i32;
            let y = top + r;
            px.rect(mid - w, y, 2 * w + 1, 1, if r < 2 { LEAF_L } else { LEAF });
            let third = (f64::from(w) / 3.0).ceil() as i32;
            px.rect(mid + third, y, w - third + 1, 1, LEAF_D);
            if r > 1 && w > 2 {
                px.rect(mid - w, y, 2, 1, LEAF_L);
            }
            if r == 9 {
                px.rect(mid - w, y, 2 * w + 1, 1, LEAF_D);
            }
        }
    }
}

/// A lamp post: base, pole, and the head that lights up at night.
pub fn lamp_post(px: &mut Pixels, o: &mut Lit) {
    px.rect(10, 23, 12, 6, METAL);
    px.rect(10, 23, 12, 1, METAL_L);
    px.rect(19, 24, 3, 5, METAL_D);
    px.rect(14, -16, 4, 39, METAL);
    px.rect(14, -16, 1, 39, METAL_L);
    px.rect(17, -16, 1, 39, METAL_D);
    px.rect(9, -30, 14, 14, METAL_D);
    if o.night {
        px.rect(11, -28, 10, 10, lit::LAMP);
        px.rect(12, -27, 4, 3, lit::LAMP_T);
        o.light(16, -23, 56);
    } else {
        px.rect(11, -28, 10, 10, c(0xcfe4ea));
        px.rect(12, -27, 2, 4, c(0xf4fbfd));
        px.rect(18, -28, 3, 10, c(0xa8c4cc));
    }
    px.rect(8, -33, 16, 3, METAL);
    px.rect(8, -33, 16, 1, METAL_L);
    px.rect(14, -36, 4, 3, METAL);
}

/// The fountain: a round stone basin with water and a central column,
/// with its two ripples at `phase` (`0.0..1.0`) of their cycle: each ring
/// grows from 5 to 19 pixels and starts again, half a cycle after the
/// other. At phase 0 they are the still picture of the object sheet
/// (12 and 19).
pub fn fountain(px: &mut Pixels, phase: f64) {
    px.blob(32, 39, 28, c(0xa39a8c), 22);
    px.blob(32, 36, 28, c(0xc9bea9), 22);
    px.blob(31, 35, 26, c(0xd8cfbd), 20);
    px.blob(32, 37, 23, c(0x8d8476), 17);
    px.blob(32, 38, 22, WATER, 16);
    for r in 0..2 {
        let mut grow = phase + 0.5 * f64::from(1 + r);
        if grow > 1.0 {
            grow -= 1.0;
        }
        let rr = (5.0 + 14.0 * grow).round();
        for a in 0..14 {
            let an = f64::from(a) / 14.0 * std::f64::consts::PI * 2.0;
            let x = (32.0 + an.cos() * rr).round() as i32;
            let y = (40.0 + an.sin() * rr * 0.62).round() as i32;
            px.rect(x, y, 2, 1, WATER_L);
        }
    }
    px.rect(29, 10, 7, 27, c(0xbdb19d));
    px.rect(29, 10, 2, 27, c(0xd3c8b4));
    px.rect(34, 10, 2, 27, c(0x9a8f7e));
    px.blob(32, 10, 9, c(0xc9bea9), 4);
    px.blob(31, 9, 8, c(0xd8cfbd), 3);
    px.blob(32, 10, 6, WATER, 2);
}

/// The fountain's two jets, an effect drawn over the outline: a drop every
/// tenth of each arc, every third one white, moved `phase` (`0.0..1.0`) of
/// the way along three drops, so the water seems to flow out of the spout
/// and the white drops are back in step when the cycle starts again. At
/// phase 0 they are the still picture of the object sheet.
pub fn fountain_jets(px: &mut Pixels, phase: f64) {
    for side in [-1, 1] {
        for i in -2i32..10 {
            let t = (f64::from(i) + 3.0 * phase) / 10.0;
            if !(0.1..1.0).contains(&t) {
                continue;
            }
            let x = (32.0 + f64::from(side) * 17.0 * t).round() as i32;
            let y = (4.0 + 28.0 * t - 80.0 * t * (1.0 - t)).round() as i32;
            let col = if i.rem_euclid(3) != 0 {
                c(0xcfeffd)
            } else {
                c(0xffffff)
            };
            px.rect(x - i32::from(side < 0), y, 2, 2, col);
        }
    }
}

/// A bench in each of its four facings, the backrest behind whoever sits.
pub fn bench(px: &mut Pixels, f: Facing) {
    let (m, wd, w, wl) = (METAL, WOOD_D, WOOD, WOOD_L);
    let wdd = WOOD_D.shade(-0.18);
    // Book ch. 6 (match): each facing is its own drawing, never a mirrored
    // copy, so the light stays at the top left.
    match f {
        // Backrest at the top; whoever sits faces down.
        Facing::Sw => {
            px.rect(2, -5, 28, 9, wd);
            px.rect(3, -4, 26, 3, wl);
            px.rect(3, 0, 26, 3, w);
            px.rect(27, -4, 2, 7, wdd);
            px.rect(5, 4, 3, 8, m);
            px.rect(24, 4, 3, 8, m);
            px.rect(1, 11, 30, 12, wd);
            px.rect(2, 12, 28, 4, wl);
            px.rect(2, 16, 28, 1, wd);
            px.rect(2, 17, 28, 3, w);
            px.rect(1, 20, 30, 3, wdd);
            px.rect(4, 23, 3, 6, m);
            px.rect(25, 23, 3, 6, METAL_D);
        }
        // Backrest at the bottom, in front of whoever sits; faces up.
        Facing::Ne => {
            px.rect(1, 3, 30, 10, wd);
            px.rect(2, 4, 28, 3, wl);
            px.rect(2, 8, 28, 3, w);
            px.rect(2, 13, 28, 12, wd);
            px.rect(3, 14, 26, 4, w);
            px.rect(3, 19, 26, 4, w);
            px.rect(2, 13, 28, 1, wl);
            px.rect(27, 14, 2, 10, wdd);
            px.rect(4, 25, 3, 4, m);
            px.rect(25, 25, 3, 4, METAL_D);
        }
        // Faces right, backrest on the left.
        Facing::Se => {
            px.rect(2, -4, 8, 30, wd);
            px.rect(3, -3, 3, 28, wl);
            px.rect(6, -3, 3, 28, w);
            px.rect(9, 2, 21, 23, wd);
            px.rect(10, 3, 5, 20, wl);
            px.rect(16, 3, 5, 20, w);
            px.rect(22, 3, 5, 20, w);
            px.rect(27, 2, 3, 23, wdd);
            px.rect(3, 26, 3, 3, m);
            px.rect(11, 25, 3, 4, m);
            px.rect(25, 25, 3, 4, METAL_D);
        }
        // Faces left, backrest on the right (drawn, not mirrored).
        Facing::Nw => {
            px.rect(2, 2, 21, 23, wd);
            px.rect(3, 3, 5, 20, wl);
            px.rect(9, 3, 5, 20, w);
            px.rect(15, 3, 5, 20, w);
            px.rect(2, 2, 21, 1, wl);
            px.rect(22, -4, 8, 30, wd);
            px.rect(23, -3, 3, 28, w);
            px.rect(26, -3, 3, 28, wdd);
            px.rect(4, 25, 3, 4, m);
            px.rect(18, 25, 3, 4, m);
            px.rect(26, 26, 3, 3, METAL_D);
        }
    }
}

/// The shadow under a bench.
pub fn bench_under(px: &mut Pixels) {
    px.rect(2, 26, 28, 3, dark(0.16));
}

/// A fence piece; its rails reach the sides that have a fence next to it.
pub fn fence(px: &mut Pixels, left: bool, right: bool) {
    let x0 = if left {
        0
    } else if right {
        13
    } else {
        5
    };
    let x1 = if right {
        32
    } else if left {
        19
    } else {
        27
    };
    px.rect(x0, 10, x1 - x0, 4, WOOD_D);
    px.rect(x0, 10, x1 - x0, 1, WOOD_L);
    px.rect(x0, 19, x1 - x0, 4, WOOD_D);
    px.rect(x0, 19, x1 - x0, 1, WOOD_L);
    px.rect(13, 3, 6, 25, WOOD);
    px.rect(13, 3, 2, 25, WOOD_L);
    px.rect(17, 3, 2, 25, WOOD_D);
    px.rect(13, 3, 6, 1, WOOD_EDGE);
}

/// The shadow under a fence piece.
pub fn fence_under(px: &mut Pixels, left: bool, right: bool) {
    let x0 = if left { 0 } else { 5 };
    let x1 = if right { 32 } else { 27 };
    px.rect(x0, 27, x1 - x0, 2, dark(0.15));
}

/// A wooden planter with five flowers, all inside the tile.
pub fn flower_bed(px: &mut Pixels) {
    px.rect(2, 14, 28, 14, WOOD_D);
    px.rect(2, 14, 28, 1, WOOD_L);
    px.rect(4, 15, 24, 6, c(0x6e4c32));
    px.rect(2, 21, 28, 1, WOOD_L);
    px.rect(2, 22, 28, 5, WOOD);
    px.rect(26, 15, 4, 13, WOOD_D.shade(-0.15));
    let cols = [
        c(0xe0505a),
        c(0xf2c14a),
        c(0xe86ab0),
        c(0xf2f0ea),
        c(0x8a62c8),
    ];
    for (i, col) in (0..).zip(cols) {
        let (x, y) = (5 + i * 5, 6 + (i % 2) * 3);
        px.rect(x + 1, y + 3, 1, 15 - y - 3 + 6, LEAF_D);
        px.rect(x + 2, y + 6, 2, 2, LEAF_L);
        px.rect(x, y, 3, 3, col);
        px.rect(x + 1, y + 1, 1, 1, GOLD);
    }
}

/// A signpost; the direction text is a translated label, not drawn.
pub fn signpost(px: &mut Pixels) {
    px.rect(14, 12, 4, 17, WOOD_D);
    px.rect(14, 12, 1, 17, WOOD);
    px.rect(2, 3, 23, 11, WOOD_L);
    for k in 0..5 {
        px.rect(25 + k, 3 + k, 1, 11 - 2 * k, WOOD_L);
    }
    px.rect(2, 3, 23, 1, WOOD_EDGE);
    px.rect(2, 12, 26, 2, WOOD);
    px.rect(5, 6, 14, 1, WOOD_D);
    px.rect(5, 9, 10, 1, WOOD_D);
}

/// The notice board, its notes colour blocks (no text).
pub fn notice_board(px: &mut Pixels) {
    let post = WOOD_D.shade(-0.15);
    px.rect(4, 18, 3, 11, WOOD_D);
    px.rect(25, 18, 3, 11, post);
    px.rect(1, 2, 30, 3, WOOD);
    px.rect(1, 2, 30, 1, WOOD_L);
    px.rect(2, 5, 28, 16, WOOD_D);
    px.rect(4, 7, 24, 12, c(0xc9a26e));
    px.rect(27, 5, 3, 16, post);
    px.rect(6, 8, 7, 6, PAPER);
    px.rect(15, 9, 6, 8, c(0xf2e2b0));
    px.rect(22, 8, 5, 5, c(0xa8d8f0));
    px.rect(7, 15, 6, 3, c(0xf2c0d0));
    px.rect(9, 8, 1, 1, c(0xe0505a));
    px.rect(17, 9, 1, 1, c(0x3f6fb0));
    px.rect(24, 8, 1, 1, c(0xe0505a));
    px.rect(7, 10, 5, 1, LINE);
    px.rect(7, 12, 4, 1, LINE);
    px.rect(16, 11, 4, 1, LINE);
    px.rect(16, 13, 4, 1, LINE);
}
