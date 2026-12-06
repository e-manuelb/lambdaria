//! The buildings seen from above: a roof of shingle rows over a front wall
//! with windows, a door and a stone base, on a walkable stone porch (the
//! footprint's last row). Ported from `drawBuilding`, `porch` and `bwin`
//! of the approved object sheet
//! (`docs/superpowers/specs/assets/top-down-objects.html`, M1.6 Task 1).

use lambdaria_shared::map::ObjectKind;

use super::TILE;
use super::art::{INK, Pixels, dark, hash, light};
use super::objects::Lit;
use super::palette::{STONE, WALL, WOOD, WOOD_D, WOOD_L, lit, roof};
use crate::render::color::Rgba;

const T: i32 = TILE;

const fn c(rgb: u32) -> Rgba {
    Rgba::hex(rgb)
}

/// Which of the buildings it is, for the parts only one of them has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Which {
    Academy,
    Cafe,
    Arena,
    Library,
    House,
}

/// One building's measures and colours (the `bdef` calls of the sheet).
struct Building {
    which: Which,
    /// Footprint in tiles, and the door's column on the porch.
    w: i32,
    h: i32,
    door: i32,
    roof: Rgba,
    wall: Rgba,
    /// A stone wall (the arena) instead of plaster.
    stone: bool,
    wall_h: i32,
    /// The windows' centres, and their top below the wall's top.
    wins: &'static [i32],
    win_y: i32,
    chimney: Option<i32>,
    door_h: i32,
    door_col: Rgba,
}

impl Building {
    /// The building for `kind`, with its door on column `door` of the
    /// porch when the map says so.
    fn of(kind: ObjectKind, variant: Option<&str>, door: Option<i32>) -> Option<Building> {
        let roof = roof(kind, variant)?;
        let plain = |which, w, h, door_at, wall_h, wins, chimney| Building {
            which,
            w,
            h,
            door: door.unwrap_or(door_at),
            roof,
            wall: WALL,
            stone: false,
            wall_h,
            wins,
            win_y: 14,
            chimney,
            door_h: 30,
            door_col: c(0x8a5530),
        };
        // Book ch. 6 (match): one arm per building kind; anything else has
        // no roof colour and never gets here.
        Some(match kind {
            ObjectKind::BuildingStudyRoom => {
                plain(Which::Academy, 5, 5, 2, 50, &[30, 130], Some(118))
            }
            ObjectKind::BuildingCafe => Building {
                wall: c(0xf3e9d6),
                win_y: 22,
                door_col: c(0x3f7fb6),
                ..plain(Which::Cafe, 4, 5, 2, 54, &[30, 104], Some(18))
            },
            ObjectKind::BuildingArena => Building {
                wall: c(0xd8d0c2),
                stone: true,
                door_h: 38,
                door_col: c(0x6b3a2a),
                ..plain(Which::Arena, 8, 6, 3, 62, &[], None)
            },
            ObjectKind::BuildingLibrary => Building {
                wall: c(0xebe0cc),
                ..plain(Which::Library, 5, 5, 2, 52, &[24, 50, 110, 136], None)
            },
            _ => Building {
                win_y: 12,
                ..plain(Which::House, 3, 4, 1, 44, &[19, 77], Some(64))
            },
        })
    }
}

/// Whether `kind` is a building (roof, wall and porch).
pub fn is_building(kind: ObjectKind) -> bool {
    roof(kind, None).is_some()
}

/// The porch: the flat stone row in front of the wall, with the door mat.
pub fn under(px: &mut Pixels, kind: ObjectKind, variant: Option<&str>, door: Option<i32>) {
    let Some(b) = Building::of(kind, variant, door) else {
        return;
    };
    let (w, py) = (b.w * T, (b.h - 1) * T);
    px.rect(1, py, w - 2, T - 2, c(0x8a7f70));
    for r in 0..3 {
        let off = (r % 2) * 6;
        let mut sx = 1 - off;
        while sx < w - 1 {
            let (x0, x1) = (sx.max(1), (sx + 11).min(w - 1));
            if x1 > x0 {
                let col = STONE[(hash(sx + b.w * 50, r + b.h * 7, 7) * 4.0) as usize];
                px.rect(x0, py + 1 + r * 10, x1 - x0, 9, col);
                px.rect(x0, py + 1 + r * 10, x1 - x0, 1, col.shade(0.16));
                px.rect(x0, py + 9 + r * 10, x1 - x0, 1, col.shade(-0.13));
            }
            sx += 12;
        }
    }
    px.rect(1, py, w - 2, 3, dark(0.22));
    let dx = b.door * T;
    px.rect(dx + 5, py + 4, 22, 14, c(0x6a3a3a));
    px.rect(dx + 7, py + 6, 18, 10, c(0x8a4a44));
    for k in 0..4 {
        px.rect(dx + 9 + k * 4, py + 7, 2, 8, c(0x9a5a50));
    }
}

/// A window on the front wall, lit at night, with its flower box.
fn window(px: &mut Pixels, o: &mut Lit, cx: i32, wy: i32) {
    let wx = cx - 8;
    px.rect(wx - 2, wy - 2, 20, 20, WOOD_D);
    if o.night {
        px.rect(wx, wy, 16, 16, lit::WIN);
        px.rect(wx, wy, 16, 2, lit::WIN_T);
        o.light(cx, wy + 8, 24);
    } else {
        let glint = c(0xd8f0fb);
        px.rect(wx, wy, 16, 16, c(0x7fb6d2));
        px.rect(wx + 9, wy + 9, 7, 7, c(0x6aa2c0));
        px.rect(wx + 1, wy + 1, 3, 1, glint);
        px.rect(wx + 1, wy + 2, 1, 2, glint);
    }
    px.rect(wx + 7, wy, 2, 16, WOOD_D);
    px.rect(wx, wy + 7, 16, 2, WOOD_D);
    px.rect(wx - 2, wy + 18, 20, 3, WOOD);
    px.rect(wx - 2, wy + 18, 20, 1, WOOD_L);
    let flowers = [c(0xe0505a), c(0xf2c14a), c(0xe86ab0), c(0xf2f0ea)];
    for k in 0..4 {
        px.rect(
            wx + k * 4 + 1,
            wy + 16,
            3,
            2,
            flowers[((k + cx) % 4) as usize],
        );
    }
}

/// A small cream plate with a dark rim, for a sign over the door.
fn sign_plate(px: &mut Pixels, x: i32, y: i32, w: i32, h: i32) {
    px.rect(x - 1, y - 1, w + 2, h + 2, INK);
    px.rect(x, y, w, h, c(0xf2e2b0));
    px.rect(x, y + h - 1, w, 1, c(0xd8c690));
}

/// The building's standing part: wall, windows, door, roof and chimney.
pub fn draw(
    px: &mut Pixels,
    o: &mut Lit,
    kind: ObjectKind,
    variant: Option<&str>,
    door: Option<i32>,
) {
    let Some(b) = Building::of(kind, variant, door) else {
        return;
    };
    let w = b.w * T;
    let py = (b.h - 1) * T;
    let wh = b.wall_h;
    let wt = py - wh;
    let (rt, rb) = (2, wt + 6);
    let wall = b.wall;
    // The front wall.
    px.rect(4, wt, w - 8, wh, wall);
    if b.stone {
        let mut r = 0;
        while r * 8 < wh - 6 {
            let off = (r % 2) * 8;
            let mut sx = 4 - off;
            while sx < w - 4 {
                px.rect(sx.max(4), wt + r * 8 + 7, 1, 1, wall.shade(-0.18));
                sx += 16;
            }
            px.rect(4, wt + r * 8 + 7, w - 8, 1, wall.shade(-0.1));
            r += 1;
        }
    } else {
        for i in 0..w {
            let x = 6 + (hash(b.w * 9 + i, b.h, 1) * f64::from(w - 14)) as i32;
            let y = wt + 10 + (hash(b.w, i * 7, 2) * f64::from(wh - 18)) as i32;
            px.rect(x, y, 2, 1, wall.shade(-0.06));
        }
    }
    px.rect(w - 14, wt, 6, wh, wall.shade(-0.1));
    px.rect(4, wt, 4, wh, WOOD);
    px.rect(4, wt, 1, wh, WOOD_L);
    px.rect(w - 8, wt, 4, wh, WOOD_D);
    px.rect(4, wt + 6, w - 8, 3, WOOD_D);
    // The stone base.
    let mut i = 0;
    while i * 10 < w - 8 {
        let x0 = 4 + i * 10;
        let bw = 9.min(w - 4 - x0);
        let col = if i % 2 != 0 { c(0xa39a8c) } else { c(0x968d80) };
        px.rect(x0, py - 6, bw, 6, col);
        px.rect(x0, py - 6, bw, 1, c(0xb8afa2));
        i += 1;
    }
    extra_wall(px, o, b.which, py, wt);
    for &cx in b.wins {
        window(px, o, cx, wt + b.win_y);
    }
    // The door, on the wall right above the porch's door tile.
    let (dx, dh) = (b.door * T + 7, b.door_h);
    px.rect(dx - 2, py - dh - 2, 22, dh + 2, WOOD_D);
    px.rect(dx, py - dh, 18, dh, b.door_col);
    for k in 1..4 {
        let x = dx + (f64::from(k) * 4.5).round() as i32;
        px.rect(x, py - dh, 1, dh, b.door_col.shade(-0.2));
    }
    px.rect(dx, py - dh, 18, 1, b.door_col.shade(0.2));
    px.rect(dx + 13, py - 15, 2, 2, c(0xf2c14a));
    if o.night {
        o.light(dx + 9, py - dh - 4, 16);
    }
    sign(px, b.which, dx + 9, py - dh - 2, wt);
    // The roof: rows of shingles, every other row shifted.
    let roof = b.roof;
    let (r_d, r_l) = (roof.shade(-0.22), roof.shade(0.16));
    px.rect(1, rt, w - 2, rb - rt, r_d);
    let (mut row, mut yy) = (0, rt + 4);
    while yy < rb - 4 {
        let off = (row % 2) * 5;
        let mut xx = 1 - off;
        while xx < w - 1 {
            let (x0, x1) = (xx.max(1), (xx + 9).min(w - 1));
            if x1 > x0 {
                let col = if hash(xx + b.w * 31, yy, 3) < 0.15 {
                    roof.shade(-0.08)
                } else {
                    roof
                };
                px.rect(x0, yy, x1 - x0, 5, col);
                px.rect(x0, yy, x1 - x0, 1, r_l);
                px.rect(x0, yy + 4, x1 - x0, 1, r_d);
            }
            xx += 10;
        }
        row += 1;
        yy += 6;
    }
    px.rect(1, rt, w - 2, 4, roof.shade(-0.32));
    px.rect(1, rt, w - 2, 1, r_l);
    px.rect(w - 7, rt, 6, rb - rt, dark(0.16));
    px.rect(1, rt, 3, rb - rt, light(0.10));
    px.rect(1, rb - 4, w - 2, 4, roof.shade(-0.35));
    px.rect(4, rb, w - 8, 3, dark(0.18));
    if b.which == Which::Arena {
        let mut x = 8;
        while x < w - 8 {
            px.rect(x, rt + 2, 12, 8, c(0x7a3430));
            px.rect(x, rt + 2, 12, 2, c(0xb85a52));
            x += 24;
        }
    }
    if let Some(cx) = b.chimney {
        px.rect(cx, rt - 12, 12, 24, c(0x8a4a36));
        px.rect(cx + 9, rt - 12, 3, 24, c(0x6e3626));
        for k in 0..4 {
            px.rect(cx + (k % 2) * 4, rt - 9 + k * 5, 7, 1, c(0x6e3626));
        }
        px.rect(cx - 2, rt - 15, 16, 4, c(0x5a5a5a));
        px.rect(cx - 2, rt - 15, 16, 1, c(0x7a7a7a));
        o.smoke(cx + 6, rt - 15);
    }
}

/// What only one building has on its wall: the academy's extra windows,
/// the café's awnings, the arena's slits, columns and banners, the
/// library's pilasters.
fn extra_wall(px: &mut Pixels, o: &mut Lit, which: Which, py: i32, wt: i32) {
    match which {
        Which::Academy => {
            window(px, o, 56, wt + 14);
            window(px, o, 104, wt + 14);
        }
        Which::Cafe => {
            for (x0, x1) in [(10, 52), (86, 120)] {
                for x in x0..x1 {
                    let stripe = ((x - x0) >> 2) % 2 == 1;
                    let top = if stripe { c(0xf2ede2) } else { c(0xc94a3c) };
                    px.rect(x, wt + 10, 1, 8, top);
                    if (x - x0) % 8 < 6 {
                        let edge = if stripe { c(0xd8d0c0) } else { c(0xa83a30) };
                        px.rect(x, wt + 18, 1, 2, edge);
                    }
                }
                px.rect(x0, wt + 10, x1 - x0, 1, c(0xe8786a));
                px.rect(x1 - 3, wt + 10, 3, 10, dark(0.18));
            }
        }
        Which::Arena => {
            for sx in [22, 70, 160, 208, 234] {
                px.rect(sx - 1, wt + 16, 6, 20, c(0x8a8070));
                if o.night {
                    px.rect(sx, wt + 17, 4, 18, lit::SLIT);
                    o.light(sx + 2, wt + 26, 16);
                } else {
                    px.rect(sx, wt + 17, 4, 18, c(0x2a2630));
                }
            }
            for cx in [88, 130] {
                px.rect(cx, wt + 9, 10, 47, c(0xe8e2d6));
                px.rect(cx, wt + 9, 3, 47, c(0xf6f2ea));
                px.rect(cx + 7, wt + 9, 3, 47, c(0xb8b0a2));
                px.rect(cx - 2, wt + 9, 14, 4, c(0xc8c0b2));
                px.rect(cx - 2, py - 10, 14, 4, c(0xc8c0b2));
            }
            let (red, gold) = (c(0xa8343a), c(0xe8c65a));
            for bx in [40, 176] {
                px.rect(bx - 2, wt + 10, 22, 3, WOOD_D);
                px.rect(bx, wt + 13, 18, 30, red);
                px.rect(bx, wt + 13, 2, 30, c(0xc8464c));
                px.rect(bx + 16, wt + 13, 2, 30, c(0x7a2228));
                for k in 0..3 {
                    px.rect(bx + k * 6, wt + 43, 6, 3 - (k % 2), red);
                }
                px.rect(bx, wt + 13, 18, 1, gold);
                px.rect(bx + 2, wt + 40, 14, 1, gold);
                for i in 0..9 {
                    px.rect(bx + 4 + i, wt + 20 + i * 2, 2, 2, gold);
                    px.rect(bx + 12 - i, wt + 20 + i * 2, 2, 2, gold);
                }
            }
        }
        Which::Library => {
            for cx in [64, 92] {
                px.rect(cx, wt + 9, 6, 37, c(0xf6efe2));
                px.rect(cx + 4, wt + 9, 2, 37, c(0xc8bea8));
                px.rect(cx - 1, wt + 9, 8, 2, c(0xd8cebc));
            }
        }
        Which::House => {}
    }
}

/// The sign over the door: a λ, a cup, an open book, or the arena's lintel.
fn sign(px: &mut Pixels, which: Which, cx: i32, top: i32, wt: i32) {
    match which {
        Which::Academy => {
            sign_plate(px, cx - 12, wt + 11, 24, 11);
            px.lambda(cx - 2, wt + 13, 1, c(0x7a2e1e));
        }
        Which::Cafe => {
            sign_plate(px, cx - 9, wt + 11, 18, 12);
            let (cup, steam) = (c(0xf2f0ea), c(0xc8c0b4));
            px.rect(cx - 5, wt + 15, 8, 6, cup);
            px.rect(cx - 5, wt + 15, 8, 1, c(0x7a4a2e));
            px.rect(cx + 3, wt + 16, 2, 3, cup);
            px.rect(cx - 6, wt + 21, 10, 1, steam);
            px.rect(cx - 3, wt + 12, 1, 2, steam);
            px.rect(cx, wt + 12, 1, 2, steam);
        }
        Which::Arena => {
            px.rect(cx - 13, top - 4, 26, 4, c(0xc8c0b2));
            px.rect(cx - 13, top - 4, 26, 1, c(0xe8e2d6));
        }
        Which::Library => {
            sign_plate(px, cx - 10, wt + 11, 20, 11);
            let (cover, page) = (c(0x3f6fb0), c(0xf2efe6));
            px.rect(cx - 7, wt + 13, 7, 7, cover);
            px.rect(cx, wt + 13, 7, 7, cover);
            px.rect(cx - 6, wt + 14, 5, 5, page);
            px.rect(cx + 1, wt + 14, 5, 5, page);
            px.rect(cx, wt + 13, 1, 7, c(0x2a4a80));
        }
        Which::House => {}
    }
}
