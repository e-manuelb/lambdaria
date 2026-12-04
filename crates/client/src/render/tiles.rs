//! The floors, drawn by code on 64 × 32 diamonds (spec 11): grass with
//! tufts, cobblestones, packed paths, planks, sand, water with foam and
//! field soil with furrows. The Rust port of `floorAt` in the approved
//! layout (`docs/superpowers/specs/assets/map-layout.html`).
//!
//! Each tile's details (which tone, where the tufts and the stones are)
//! come from a hash of its position, so the same map always looks the same
//! and nothing is random at run time. Nothing here touches the browser:
//! `cache.rs` draws the whole floor once per scene into an offscreen
//! canvas.

use lambdaria_shared::map::{Map, Tile, TilePos};

use super::color::Rgba;
use super::paint::Paint;
use super::palette::{FloorColors, Palette};
use super::solid::{Pen, bx};

/// The size of a tile in the old top-down grid. The layer of life, the
/// click markers and the "A · Compact" characters still use it until
/// Tasks 8 and 10 redraw them.
pub const TILE_PX: i32 = 32;

/// How deep the slab the map stands on is, outdoors and in a room.
const SLAB: f64 = 20.0;
const ROOM_SLAB: f64 = 12.0;

/// The same integer hash as the references' `hash(x, y, s)`, giving a
/// number in `0.0..1.0`. Deterministic: the same input always gives the
/// same output, on every machine and every load.
pub fn hash01(x: i32, y: i32, s: i32) -> f64 {
    // Book ch. 3 (integer overflow): the hash is meant to overflow, so the
    // `wrapping_*` methods say so; a plain `*` would panic in debug builds.
    let mut h = x
        .wrapping_mul(374_761_393)
        .wrapping_add(y.wrapping_mul(668_265_263))
        .wrapping_add(s.wrapping_mul(2_147_483_647));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    let h = (h ^ ((h as u32) >> 16) as i32) as u32;
    f64::from(h) / 4_294_967_296.0
}

/// Picks one of `tones` for a value from `hash01`: the references split
/// `0..1` the same way (above 0.6, above 0.3, the rest).
fn pick<const N: usize>(tones: &[Rgba; N], v: f64) -> Rgba {
    let i = match N {
        3 if v > 0.6 => 0,
        3 if v > 0.3 => 1,
        3 => 2,
        _ => ((v * N as f64) as usize).min(N - 1),
    };
    tones[i]
}

/// Which sides of a water tile touch land, where the foam is.
// Book ch. 5 (structs): `Default` gives a shore with no land on any side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Shore {
    /// `y − 1`, the upper right edge on screen.
    pub up: bool,
    /// `x + 1`, the lower right edge.
    pub right: bool,
    /// `y + 1`, the lower left edge.
    pub down: bool,
    /// `x − 1`, the upper left edge.
    pub left: bool,
}

/// What one floor tile looks like: its kind plus what its neighbours change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Floor {
    Grass {
        flowers: bool,
    },
    Path,
    Cobble,
    Sand,
    Water {
        deep: bool,
        shore: Shore,
    },
    /// Outdoor planks (the pier); `Room` is a room's floor.
    Planks,
    Room,
    Soil,
}

/// The floor at `pos`, or `None` off the map or for the old M1 looks that
/// are no floor (no map uses them any more). `room` picks the indoor
/// planks.
pub fn floor_at(map: &Map, pos: TilePos, room: bool) -> Option<Floor> {
    // Book ch. 13 (closures): `tile_at` captures `map` and `pos` and turns
    // an offset into the tile there, `None` past the edge.
    let tile_at = |dx: i32, dy: i32| {
        let x = u16::try_from(i32::from(pos.x) + dx).ok()?;
        let y = u16::try_from(i32::from(pos.y) + dy).ok()?;
        map.tile(TilePos { x, y })
    };
    let land = |dx, dy| matches!(tile_at(dx, dy), Some(t) if t.walkable() && t != Tile::Planks);
    let floor = match map.tile(pos)? {
        Tile::Grass => Floor::Grass { flowers: false },
        Tile::Flowers => Floor::Grass { flowers: true },
        Tile::Path => Floor::Path,
        Tile::Cobble => Floor::Cobble,
        Tile::Sand => Floor::Sand,
        Tile::Soil => Floor::Soil,
        Tile::Planks if room => Floor::Room,
        Tile::Planks => Floor::Planks,
        Tile::Water => {
            // Deep where no land is within two tiles.
            let deep = (-2..=2).all(|dy| (-2..=2).all(|dx| !land(dx, dy)));
            Floor::Water {
                deep,
                shore: Shore {
                    up: land(0, -1),
                    right: land(1, 0),
                    down: land(0, 1),
                    left: land(-1, 0),
                },
            }
        }
        Tile::Wall
        | Tile::Roof
        | Tile::Door
        | Tile::ArenaGate
        | Tile::Bench
        | Tile::Board
        | Tile::Tree
        | Tile::Lamp => return None,
    };
    Some(floor)
}

/// A detail's position inside tile `(x, y)`: a hashed point of the tile, as
/// a screen point of the pen.
fn spot<P: Paint>(pen: &Pen<P>, (x, y): (i32, i32), i: i32, salt: i32) -> (f64, f64) {
    let (fx, fy) = (f64::from(x), f64::from(y));
    pen.w(
        fx + hash01(x, y, i + salt),
        fy + hash01(y, x, i + salt + 10),
        0.0,
    )
}

/// Draws one floor tile at grid `(x, y)` of the pen.
pub fn draw_floor<P: Paint>(pen: &mut Pen<P>, (x, y): (i32, i32), floor: Floor, pal: &Palette) {
    let f: &FloorColors = &pal.floor;
    let (fx, fy) = (f64::from(x), f64::from(y));
    let h = |s: i32| hash01(x, y, s);
    // Book ch. 6 (match): one arm per floor; the compiler checks none is
    // forgotten.
    match floor {
        Floor::Grass { flowers } => {
            // The tone changes in patches of 3 × 3 tiles, not per tile.
            pen.tile(
                fx,
                fy,
                pick(&f.grass, hash01(x.div_euclid(3), y.div_euclid(3), 8)),
            );
            for i in 0..7 {
                let (px, py) = spot(pen, (x, y), i, 10);
                pen.rect(px, py - 2.0, 1, 3, f.tuft[(i % 2) as usize]);
            }
            if flowers || h(7) > 0.86 {
                for (i, (a, b)) in [(0.3, 0.4), (0.6, 0.5), (0.45, 0.7)]
                    .into_iter()
                    .enumerate()
                {
                    let (px, py) = pen.w(fx + a, fy + b, 0.0);
                    pen.rect(px, py - 2.0, 1, 4, f.stem);
                    pen.rect(px - 1.0, py - 4.0, 3, 3, f.petals[i]);
                }
            }
        }
        Floor::Path => {
            pen.tile(fx, fy, pick(&f.path, h(5)));
            for i in 0..6 {
                let (px, py) = spot(pen, (x, y), i, 70);
                pen.rect(px, py, 2, 1, f.path_speck[(i % 2) as usize]);
            }
        }
        Floor::Cobble => {
            pen.tile(fx, fy, f.mortar);
            // Nine stones, three by three, each a small diamond with a lit
            // upper edge.
            for i in 0..3 {
                for j in 0..3 {
                    let a = fx + f64::from(i) / 3.0 + 0.03;
                    let b = fy + f64::from(j) / 3.0 + 0.03;
                    let v = hash01(x * 3 + i, y * 3 + j, 1);
                    let s = 0.27;
                    let pts = [
                        pen.w(a, b, 0.0),
                        pen.w(a + s, b, 0.0),
                        pen.w(a + s, b + s, 0.0),
                        pen.w(a, b + s, 0.0),
                    ];
                    pen.poly(&pts, pick(&f.stones, v));
                    pen.line(pts[0], pts[1], f.stone_edge);
                }
            }
        }
        Floor::Sand => {
            pen.tile(fx, fy, pick(&f.sand, h(6)));
            for i in 0..4 {
                let (px, py) = spot(pen, (x, y), i, 50);
                pen.rect(px, py, 2, 1, f.sand_speck);
            }
        }
        Floor::Water { deep, shore } => {
            pen.tile(fx, fy, f.water[usize::from(deep)]);
            for i in 0..3 {
                let (px, py) = spot(pen, (x, y), i, 30);
                pen.rect(px, py, 5, 1, f.glint);
            }
            foam(pen, (fx, fy), shore, f.foam);
        }
        Floor::Planks => {
            pen.tile(fx, fy, f.planks[(y.rem_euclid(2)) as usize]);
            seams(pen, (fx, fy), f.plank_seam);
            let (a, b) = (pen.w(fx, fy, 0.0), pen.w(fx + 1.0, fy, 0.0));
            pen.line(a, b, f.plank_edge);
        }
        Floor::Room => {
            pen.tile(fx, fy, f.room_planks[((x + y).rem_euclid(2)) as usize]);
            seams(pen, (fx, fy), f.room_seam);
            // The board ends, staggered from row to row.
            for k in 0..4 {
                let s = f64::from((x * 3 + y * 5 + k * 2).rem_euclid(4)) / 4.0 + 0.12;
                let kf = f64::from(k) / 4.0;
                let (a, b) = (
                    pen.w(fx + s, fy + kf, 0.0),
                    pen.w(fx + s, fy + kf + 0.25, 0.0),
                );
                pen.line(a, b, f.room_joint);
            }
            let (a, b) = (pen.w(fx, fy, 0.0), pen.w(fx + 1.0, fy, 0.0));
            pen.line(a, b, f.room_edge);
        }
        Floor::Soil => {
            pen.tile(fx, fy, pick(&f.soil, h(4)));
            // Furrows along x: a dark groove with a lit ridge behind it.
            for k in 0..4 {
                let yy = fy + (f64::from(k) + 0.5) / 4.0;
                let (a, b) = (pen.w(fx + 0.04, yy, 0.0), pen.w(fx + 0.96, yy, 0.0));
                pen.line(a, b, f.furrow);
                let (a, b) = (
                    pen.w(fx + 0.04, yy - 0.06, 0.0),
                    pen.w(fx + 0.96, yy - 0.06, 0.0),
                );
                pen.line(a, b, f.ridge);
            }
        }
    }
}

/// Three seams across a tile of planks, along x.
fn seams<P: Paint>(pen: &mut Pen<P>, (fx, fy): (f64, f64), c: Rgba) {
    for k in 1..4 {
        let yy = fy + f64::from(k) / 4.0;
        let (a, b) = (pen.w(fx, yy, 0.0), pen.w(fx + 1.0, yy, 0.0));
        pen.line(a, b, c);
    }
}

/// Foam along each edge of a water tile that touches land: a line just
/// inside the edge and a broken one a little further in.
fn foam<P: Paint>(pen: &mut Pen<P>, (fx, fy): (f64, f64), shore: Shore, c: Rgba) {
    let edges = [
        (shore.up, (fx, fy), (fx + 1.0, fy), 1.0),
        (shore.left, (fx, fy), (fx, fy + 1.0), 1.0),
        (shore.right, (fx + 1.0, fy), (fx + 1.0, fy + 1.0), -1.0),
        (shore.down, (fx, fy + 1.0), (fx + 1.0, fy + 1.0), -1.0),
    ];
    for (land, a, b, inward) in edges {
        if !land {
            continue;
        }
        let (a, b) = (pen.w(a.0, a.1, 0.0), pen.w(b.0, b.1, 0.0));
        pen.line((a.0, a.1 + inward), (b.0, b.1 + inward), c);
        for i in (2..30).step_by(5) {
            let t = f64::from(i) / 32.0;
            let (px, py) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + 3.0 * inward);
            pen.rect(px, py, 2, 1, c);
        }
    }
}

/// The whole floor of a map: every tile, the pier's edges and posts over
/// the water, and the side of the slab the map stands on.
pub fn draw_ground<P: Paint>(pen: &mut Pen<P>, map: &Map, room: bool, pal: &Palette) {
    let (w, h) = (i32::from(map.width()), i32::from(map.height()));
    let floor = |x: i32, y: i32| {
        let p = TilePos {
            x: u16::try_from(x).ok()?,
            y: u16::try_from(y).ok()?,
        };
        floor_at(map, p, room)
    };
    let is_water = |x, y| matches!(floor(x, y), Some(Floor::Water { .. }));
    for y in 0..h {
        for x in 0..w {
            if let Some(f) = floor(x, y) {
                draw_floor(pen, (x, y), f, pal);
            }
        }
    }
    let c = &pal.objects;
    for y in 0..h {
        for x in 0..w {
            if floor(x, y) != Some(Floor::Planks) {
                continue;
            }
            let (fx, fy) = (f64::from(x), f64::from(y));
            if is_water(x + 1, y) {
                pen.face_x(fx + 1.0, (fy, fy + 1.0), (-5.0, 0.0), c.bark);
                pen.prism(
                    bx(fx + 0.9, fy + 0.45, fx + 1.0, fy + 0.55, -14.0, 0.0),
                    c.wood_deep,
                    None,
                );
            }
            if is_water(x, y + 1) {
                pen.face_y((fx, fx + 1.0), fy + 1.0, (-5.0, 0.0), c.door);
                pen.prism(
                    bx(fx + 0.45, fy + 0.9, fx + 0.55, fy + 1.0, -14.0, 0.0),
                    c.wood_deep,
                    None,
                );
            }
        }
    }
    let f = &pal.floor;
    let (slab, earth) = if room {
        (ROOM_SLAB, f.slab_room)
    } else {
        (SLAB, f.slab_earth)
    };
    let side = |x, y| if is_water(x, y) { f.slab_water } else { earth };
    for x in 0..w {
        let fx = f64::from(x);
        pen.face_y((fx, fx + 1.0), f64::from(h), (-slab, 0.0), side(x, h - 1));
    }
    for y in 0..h {
        let fy = f64::from(y);
        pen.face_x(
            f64::from(w),
            (fy, fy + 1.0),
            (-slab, 0.0),
            side(w - 1, y).scale(0.78),
        );
    }
}

/// How far below the map's bottom corner the slab reaches, in pixels.
pub fn slab_depth(room: bool) -> i32 {
    if room { ROOM_SLAB as i32 } else { SLAB as i32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::plaza;

    fn drawn(x: i32, y: i32, floor: Floor) -> Recorder {
        let mut rec = Recorder::default();
        let mut pen = Pen::new(&mut rec, (0, 0));
        draw_floor(&mut pen, (x, y), floor, &Palette::plaza());
        rec
    }

    #[test]
    fn tile_variant_is_deterministic() {
        // The hash is the references' one: fixed values, every run.
        assert_eq!(hash01(3, 7, 0), hash01(3, 7, 0));
        assert!((0.0..1.0).contains(&hash01(-5, 12, 99)));
        let grass = Floor::Grass { flowers: false };
        for floor in [grass, Floor::Path, Floor::Cobble, Floor::Sand, Floor::Soil] {
            // The same tile drawn twice is the same picture...
            assert_eq!(drawn(4, 9, floor).rects, drawn(4, 9, floor).rects);
            // ...and its neighbours vary: not every tile looks alike. Each
            // picture is taken relative to its own tile's top corner.
            let look = |x: i32| -> Vec<(i32, i32, i32, i32, Rgba)> {
                let (ox, oy) = ((x - 9) * 32, (x + 9) * 16);
                drawn(x, 9, floor)
                    .rects
                    .iter()
                    .map(|r| (r.x - ox, r.y - oy, r.w, r.h, r.color))
                    .collect()
            };
            let first = look(0);
            assert!((1..6).any(|x| look(x) != first), "{floor:?} never varies");
        }
    }

    #[test]
    fn plaza_floors_are_all_drawn() {
        let map = plaza();
        for y in 0..map.height() {
            for x in 0..map.width() {
                assert!(floor_at(map, TilePos { x, y }, false).is_some(), "{x},{y}");
            }
        }
        // The shore has foam; the open sea is deep.
        let shore = floor_at(map, TilePos { x: 5, y: 33 }, false);
        assert!(matches!(
            shore,
            Some(Floor::Water {
                shore: Shore { up: true, .. },
                deep: false
            })
        ));
        let sea = floor_at(map, TilePos { x: 5, y: 38 }, false);
        assert!(matches!(sea, Some(Floor::Water { deep: true, .. })));
    }

    #[test]
    fn a_tile_stays_near_its_diamond() {
        // Details may spill a few pixels over the edge (a tuft, a glint),
        // never a whole tile.
        for floor in [
            Floor::Grass { flowers: true },
            Floor::Cobble,
            Floor::Water {
                deep: false,
                shore: Shore {
                    up: true,
                    right: true,
                    down: true,
                    left: true,
                },
            },
            Floor::Room,
            Floor::Soil,
        ] {
            for r in drawn(2, 2, floor).rects {
                // Tile (2, 2) spans x -32..32 and y 64..96.
                assert!(r.x >= -32 - 6 && r.x + r.w <= 32 + 6, "{floor:?} {r:?}");
                assert!(r.y >= 64 - 6 && r.y + r.h <= 96 + 6, "{floor:?} {r:?}");
            }
        }
    }
}
