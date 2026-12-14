//! The buildings seen from above: a roof of shingle rows over a front wall
//! with windows, a door and a stone base, on a walkable stone porch (the
//! footprint's last row). Ported from `drawBuilding`, `porch` and `bwin`
//! of the approved object sheet
//! (`docs/superpowers/specs/assets/top-down-objects.html`, M1.6 Task 1).
//!
//! The islands (M4) add the clay-roofed study room and houses, the JVM
//! arena and the roaster shed: the same drawing with other measures, plus
//! the parts only they have (`m4-art.js` of the `m4-world-islands`
//! reference).

use lambdaria_shared::map::ObjectKind;

use super::TILE;
use super::art::{INK, Pixels, dark, hash, light};
use super::island::sack;
use super::objects::Lit;
use super::palette::{
    METAL, METAL_D, METAL_L, STONE, Tint, WALL, WOOD, WOOD_D, WOOD_L, island, lit, roof, tint,
};
use crate::render::color::Rgba;
use lambdaria_shared::content::Track;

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
    /// The JVM island's arena (`building_arena variant=jvm`).
    ArenaJvm,
    /// The roaster shed of the JVM island's drying yard.
    Roaster,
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
    /// Pantile ridges over the shingles: the islands' clay roofs.
    clay: bool,
    /// Which of the roaster's smoke pictures, `0..SMOKE_FRAMES`.
    smoke: u8,
    /// The colour of the λ on the study room's sign.
    lambda: Rgba,
}

impl Building {
    /// The building for `kind`, with its door on column `door` of the
    /// porch when the map says so.
    fn of(plan: &Plan) -> Option<Building> {
        let Plan {
            kind,
            variant,
            door,
            smoke,
            tint: island_tint,
        } = *plan;
        let biome = variant == Some("biome");
        // A `variant=biome` building takes its roof from the island's
        // tint (the core's when none is given, as in the reference).
        let biome_tint = island_tint.unwrap_or_else(|| tint(Track::Core));
        let general = roof(kind, variant)?;
        let roof = if biome {
            biome_tint.roof_of(kind)
        } else {
            general
        };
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
            clay: false,
            smoke,
            lambda: c(0x7a2e1e),
        };
        let clay = variant.is_some_and(|v| v.starts_with("clay"));
        // Book ch. 6 (match): one arm per building kind; anything else has
        // no roof colour and never gets here.
        // The biome buildings of the generic island (`biomeDef` of the
        // reference): the plain study room and house with a lighter wall,
        // and the JVM arena's drawing.
        let biome_wall = c(0xefe6d6);
        Some(match kind {
            ObjectKind::BuildingStudyRoom if biome => Building {
                wall: biome_wall,
                lambda: roof.shade(-0.3),
                ..plain(Which::Academy, 5, 5, 2, 50, &[30, 130], Some(118))
            },
            ObjectKind::BuildingArena if biome => Building {
                wall: c(0xd2ccc4),
                stone: true,
                door_h: 44,
                door_col: island::GATE,
                ..plain(Which::ArenaJvm, 8, 6, 3, 70, &[], None)
            },
            ObjectKind::HouseSmall if biome => Building {
                wall: biome_wall,
                win_y: 12,
                ..plain(Which::House, 3, 4, 1, 44, &[19, 77], Some(64))
            },
            ObjectKind::BuildingStudyRoom if clay => Building {
                wall: island::CLAY_WALL,
                clay,
                ..plain(Which::Academy, 5, 5, 2, 50, &[30, 130], Some(118))
            },
            ObjectKind::BuildingArena if variant == Some("jvm") => Building {
                wall: island::ARENA_WALL,
                stone: true,
                door_h: 44,
                door_col: island::GATE,
                ..plain(Which::ArenaJvm, 8, 6, 3, 70, &[], None)
            },
            ObjectKind::HouseSmall if clay => Building {
                wall: island::CLAY_WALL,
                win_y: 12,
                clay,
                ..plain(Which::House, 3, 4, 1, 44, &[19, 77], Some(64))
            },
            ObjectKind::RoasterShed => Building {
                wall: island::ROASTER_WALL,
                door_h: 26,
                door_col: island::ROASTER_DOOR,
                clay: true,
                ..plain(Which::Roaster, 3, 3, 1, 36, &[], Some(70))
            },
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

/// How a building is drawn: its kind, its variant, the door's column on
/// the porch, and the roaster's smoke picture.
// Book ch. 5 (structs): the things `under` and `draw` need, named
// together instead of passed as loose arguments. The `'a` (ch. 10,
// lifetimes) says the variant's text is borrowed from the look it came
// from, and lives as long as it. `Copy` (ch. 4): every field is, the
// borrowed `&str` too, so `Building::of` can take the fields out of it.
#[derive(Clone, Copy)]
pub struct Plan<'a> {
    pub kind: ObjectKind,
    pub variant: Option<&'a str>,
    pub door: Option<i32>,
    pub smoke: u8,
    /// The island's biome tint, for a `variant=biome` building's roof.
    pub tint: Option<Tint>,
}

/// The porch: the flat stone row in front of the wall, with the door mat.
pub fn under(px: &mut Pixels, plan: &Plan) {
    let Some(b) = Building::of(plan) else {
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
pub fn draw(px: &mut Pixels, o: &mut Lit, plan: &Plan) {
    let Some(b) = Building::of(plan) else {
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
    sign(px, &b, dx + 9, py - dh - 2, wt);
    // The roof is drawn over the wall's top edge.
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
    roof_extra(px, &b, rt, rb);
    if let Some(cx) = b.chimney {
        px.rect(cx, rt - 12, 12, 24, c(0x8a4a36));
        px.rect(cx + 9, rt - 12, 3, 24, c(0x6e3626));
        for k in 0..4 {
            px.rect(cx + (k % 2) * 4, rt - 9 + k * 5, 7, 1, c(0x6e3626));
        }
        px.rect(cx - 2, rt - 15, 16, 4, c(0x5a5a5a));
        px.rect(cx - 2, rt - 15, 16, 1, c(0x7a7a7a));
        // The roaster's smoke is part of its pictures; the other chimneys
        // smoke in the layer of life.
        if b.which != Which::Roaster {
            o.smoke(cx + 6, rt - 15);
        }
    }
}

/// What only some roofs have: the plaza arena's red merlons, the JVM
/// arena's slate ones, the clay roofs' pantile ridges and the roaster's
/// smoke.
fn roof_extra(px: &mut Pixels, b: &Building, rt: i32, rb: i32) {
    let w = b.w * T;
    if b.clay {
        // Book ch. 13 (iterators): `step_by` walks the ridges 8 px apart.
        for x in (6..w - 6).step_by(8) {
            px.rect(x, rt + 4, 2, rb - rt - 8, b.roof.shade(0.2));
            px.rect(x + 6, rt + 4, 1, rb - rt - 8, b.roof.shade(-0.28));
        }
    }
    match b.which {
        Which::Arena => {
            for x in (8..w - 8).step_by(24) {
                px.rect(x, rt + 2, 12, 8, c(0x7a3430));
                px.rect(x, rt + 2, 12, 2, c(0xb85a52));
            }
        }
        Which::ArenaJvm => {
            for x in (6..).step_by(20).take_while(|x| x + 12 <= w - 2) {
                px.rect(x, rt - 5, 12, 8, island::MERLON);
                px.rect(x, rt - 5, 12, 2, island::MERLON_L);
                px.rect(x + 10, rt - 3, 2, 6, island::WALL_SIDE_FACE);
            }
        }
        Which::Roaster => {
            // Three puffs climbing from the chimney, a pixel a picture
            // (`SMOKE` of the reference): offset across, height and size.
            const PUFFS: [[(i32, i32, i32); 3]; 3] = [
                [(0, -6, 6), (3, -13, 7), (-1, -21, 8)],
                [(1, -7, 6), (4, -14, 7), (0, -22, 8)],
                [(0, -8, 6), (2, -15, 7), (1, -23, 8)],
            ];
            for (x, y, size) in PUFFS[usize::from(b.smoke) % PUFFS.len()] {
                let half = size >> 1;
                let (cx, cy) = (75 + x + half, rt - 12 + y);
                px.blob(cx, cy, half + 1, island::SMOKE, half);
                px.blob(cx - 1, cy - 1, half, island::SMOKE_L, half - 1);
            }
        }
        Which::Academy | Which::Cafe | Which::Library | Which::House => {}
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
        Which::ArenaJvm => {
            // A plinth of blocks along the wall's foot.
            let w = 8 * T;
            for (i, x0) in (0..).zip((4..w - 4).step_by(16)) {
                let bw = 15.min(w - 4 - x0);
                px.rect(x0, py - 16, bw, 10, island::PLINTH[i % 2]);
                px.rect(x0, py - 16, bw, 1, island::PLINTH_L);
                px.rect(x0 + bw - 1, py - 16, 1, 10, island::SLAB_D);
            }
            // Arrow slits, lit from inside at night.
            for sx in [20, 56, 196, 230] {
                px.rect(sx - 1, wt + 18, 6, 22, island::SLIT_FRAME);
                if o.night {
                    px.rect(sx, wt + 19, 4, 20, lit::SLIT);
                    o.light(sx + 2, wt + 28, 16);
                } else {
                    px.rect(sx, wt + 19, 4, 20, island::SLIT_DARK);
                }
            }
            for bx in [70, 168] {
                banner(px, bx, wt + 9);
            }
            for tx in [94, 156] {
                sconce(px, o, tx, wt + 34);
            }
        }
        Which::Roaster => {
            // The roaster drum seen through a wide window: a dark mouth
            // with the fire glowing under it, and a sack by the wall.
            px.rect(54, wt + 10, 30, 18, WOOD_D);
            px.rect(56, wt + 12, 26, 14, island::DRUM_MOUTH);
            px.rect(58, wt + 13, 22, 8, island::DRUM);
            px.rect(58, wt + 13, 22, 1, island::DRUM_L);
            px.rect(66, wt + 15, 6, 4, island::DRUM_D);
            px.rect(58, wt + 22, 22, 3, island::FLAME);
            px.rect(61, wt + 23, 16, 2, lit::SLIT);
            if o.night {
                o.light(69, wt + 23, 22);
            }
            sack(px, 8, py - 22, 12, 14);
        }
        Which::House => {}
    }
}

/// A banner in the island's colours hanging from a rod, with a stepped
/// diamond (`bannerOut` of the reference).
fn banner(px: &mut Pixels, x: i32, y: i32) {
    px.rect(x - 2, y, 22, 3, WOOD_D);
    px.rect(x, y + 3, 18, 34, island::BANNER);
    px.rect(x, y + 3, 2, 34, island::BANNER_L);
    px.rect(x + 16, y + 3, 2, 34, island::BANNER_D);
    px.rect(x, y + 3, 18, 1, island::ACCENT);
    px.rect(x + 2, y + 33, 14, 1, island::ACCENT);
    px.rect(x, y + 37, 6, 3, island::BANNER);
    px.rect(x + 12, y + 37, 6, 3, island::BANNER_D);
    for i in 0..5 {
        px.rect(x + 9 - i, y + 11 + i, 2 * i + 1, 1, island::ACCENT);
        px.rect(x + 9 - i, y + 21 - i, 2 * i + 1, 1, island::ACCENT);
    }
    px.rect(x + 8, y + 16, 3, 1, island::BANNER);
}

/// A wall torch: an iron cup with a flame, which lights the wall at night.
fn sconce(px: &mut Pixels, o: &mut Lit, x: i32, y: i32) {
    px.rect(x, y, 4, 9, METAL);
    px.rect(x, y, 1, 9, METAL_L);
    px.rect(x - 2, y - 2, 8, 3, METAL_D);
    px.rect(x - 1, y - 9, 6, 7, island::FLAME);
    px.rect(x, y - 8, 4, 6, lit::SLIT);
    px.rect(x + 1, y - 6, 2, 4, lit::LAMP_T);
    if o.night {
        o.light(x + 2, y - 5, 26);
    }
}

/// The sign over the door: a λ, a cup, an open book, or the arena's lintel.
fn sign(px: &mut Pixels, b: &Building, cx: i32, top: i32, wt: i32) {
    match b.which {
        Which::Academy => {
            sign_plate(px, cx - 12, wt + 11, 24, 11);
            px.lambda(cx - 2, wt + 13, 1, b.lambda);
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
        Which::ArenaJvm => {
            // A heavy double door with iron bands, studs and two rings,
            // under a stone arch.
            let (x0, y0, h) = (cx - 15, top + 2, 44);
            px.rect(x0 - 3, y0 - 8, 36, 8, island::ARCH);
            px.rect(x0 - 3, y0 - 8, 36, 1, island::ARCH_L);
            for k in [6, 14, 22] {
                px.rect(x0 - 3 + k, y0 - 8, 1, 8, island::SLIT_FRAME);
            }
            px.rect(x0 - 2, y0 - 1, 34, h + 1, WOOD_D);
            px.rect(x0, y0, 30, h, island::GATE);
            for k in 1..6 {
                px.rect(x0 + k * 5, y0, 1, h, island::GATE_PLANK);
            }
            px.rect(x0 + 14, y0, 2, h, island::GATE_SPLIT);
            for by in [6, 22, 36] {
                px.rect(x0, y0 + by, 30, 3, METAL);
                px.rect(x0, y0 + by, 30, 1, METAL_L);
                for k in (2..30).step_by(5) {
                    px.rect(x0 + k, y0 + by + 1, 1, 1, island::STUD);
                }
            }
            for rx in [9, 18] {
                px.rect(x0 + rx, y0 + 27, 4, 4, METAL_D);
                px.rect(x0 + rx + 1, y0 + 28, 2, 2, METAL_D);
            }
        }
        Which::House | Which::Roaster => {}
    }
}
