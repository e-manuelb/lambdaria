//! The floors of spec 11, seen from above, 32 × 32 pixels per tile: grass
//! with tufts and the odd flower, cobblestones in offset rows, dirt paths
//! with pebbles, sand, the pier's planks, the room's plank floor and water
//! with foam along the shore (its moving glints are drawn each frame by
//! the layer of life, `life::top`). Grass creeps over the edges of
//! paths and cobbles, so no border is a straight line.
//!
//! Ported from the approved references: `floorTile` of
//! `docs/superpowers/specs/assets/top-down-maps.html` (M1.6 Task 2), and
//! the odd flower and the side foam of `top-down-village.html`. Every
//! variant comes from the tile hash (`art::hash`), so a tile looks the same
//! on every load. Also the study room's walls, which lie outside the map's
//! tiles (maps sheet, "interior wall rule").

use lambdaria_shared::map::{Map, ObjectKind, Tile, TilePos};

use super::TILE;
use super::art::{Pixels, hash, pick};
use super::island::wall_banner;
use super::palette::*;
use crate::render::rect::Rect;

const T: i32 = TILE;

/// The thin side walls of a room, the bottom wall band, and the two rows
/// of the top wall's face, in pixels (maps sheet).
pub const SIDE_WALL: i32 = 8;
pub const BOTTOM_WALL: i32 = 24;
pub const TOP_WALL: i32 = 2 * T;

/// What a tile is drawn as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Floor {
    Grass,
    Cobble,
    Path,
    Sand,
    Water,
    /// Planks outdoors: the pier over the water.
    Pier,
    /// Planks indoors: the room's floor.
    Planks,
    /// Field soil in ridges and furrows (the islands' coffee fields).
    Soil,
    /// Stone slabs (the boss arena).
    Stone,
}

/// The floor of tile `(x, y)`, or `None` off the map.
pub fn floor_at(map: &Map, x: i32, y: i32, interior: bool) -> Option<Floor> {
    let pos = TilePos {
        x: u16::try_from(x).ok()?,
        y: u16::try_from(y).ok()?,
    };
    // Book ch. 6 (match): the map's tile kinds become the few floors drawn
    // top-down; the old M1 kinds (walls, roofs and the like, only in test
    // fixtures) fall back to grass.
    Some(match map.tile(pos)? {
        Tile::Path => Floor::Path,
        Tile::Soil => Floor::Soil,
        Tile::Stone => Floor::Stone,
        Tile::Cobble => Floor::Cobble,
        Tile::Sand => Floor::Sand,
        Tile::Water => Floor::Water,
        Tile::Planks if interior => Floor::Planks,
        Tile::Planks => Floor::Pier,
        _ => Floor::Grass,
    })
}

/// A tile's variant number in `0.0..1.0` for one choice (`salt`): where
/// a tuft goes, which colour a stone is. Only depends on the tile and the
/// salt, never on the frame or the load.
pub fn tile_variant(x: i32, y: i32, salt: i32) -> f64 {
    hash(x, y, salt)
}

/// Which sides of a path, cobble or soil tile the grass creeps over: one bit per
/// side with grass next to it (1 up, 2 right, 4 down, 8 left). `0` for any
/// other floor.
pub fn grass_edge_mask(map: &Map, x: i32, y: i32, interior: bool) -> u8 {
    if !matches!(
        floor_at(map, x, y, interior),
        Some(Floor::Path | Floor::Cobble | Floor::Soil)
    ) {
        return 0;
    }
    // Book ch. 13 (iterators): `filter` keeps the grassy sides, `fold` ORs
    // their bits together.
    [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)]
        .into_iter()
        .filter(|&(dx, dy, _)| floor_at(map, x + dx, y + dy, interior) == Some(Floor::Grass))
        .fold(0, |bits, (_, _, bit)| bits | bit)
}

/// The world rectangle the floor picture covers: the map, and for a room
/// also its walls and a dark margin around them (maps sheet: 40 px at the
/// sides, 96 above, 64 below).
pub fn frame(map: &Map, interior: bool) -> Rect {
    let (w, h) = (i32::from(map.width()) * T, i32::from(map.height()) * T);
    if interior {
        Rect {
            x: -40,
            y: -96,
            w: w + 80,
            h: h + 96 + 64,
        }
    } else {
        Rect { x: 0, y: 0, w, h }
    }
}

/// What the camera keeps on screen: the map, and for a room its walls
/// too (maps sheet: 64 px above, 8 at the sides, 24 below).
pub fn camera_bounds(map: &Map, interior: bool) -> Rect {
    let (w, h) = (i32::from(map.width()) * T, i32::from(map.height()) * T);
    if interior {
        Rect {
            x: -SIDE_WALL,
            y: -TOP_WALL,
            w: w + 2 * SIDE_WALL,
            h: h + TOP_WALL + BOTTOM_WALL,
        }
    } else {
        Rect { x: 0, y: 0, w, h }
    }
}

/// Every tile of the map, and a room's walls, in a buffer covering
/// `frame(map, interior)` in world pixels.
pub fn draw_floor(map: &Map, interior: bool) -> Pixels {
    let f = frame(map, interior);
    // The margin around a room's walls stays transparent: the canvas under
    // it is already filled with VOID, and a filled margin would be tinted
    // by the night pass into a second, lighter dark around the room.
    let mut px = Pixels::new(f.w, f.h, (-f.x, -f.y));
    for y in 0..i32::from(map.height()) {
        for x in 0..i32::from(map.width()) {
            draw_tile(&mut px, map, x, y, interior);
        }
    }
    if interior {
        draw_room_walls(&mut px, map);
    }
    px
}

/// One tile at its world place (`floorTile` of the maps sheet).
pub fn draw_tile(px: &mut Pixels, map: &Map, x: i32, y: i32, interior: bool) {
    let Some(floor) = floor_at(map, x, y, interior) else {
        return;
    };
    let (sx, sy) = (x * T, y * T);
    let at = |dx: i32, dy: i32| floor_at(map, x + dx, y + dy, interior);
    match floor {
        Floor::Grass => grass(px, sx, sy, x, y),
        Floor::Planks => planks(px, sx, sy, x, y),
        Floor::Pier => {
            // Planks across the walking direction, dark edges on the water.
            px.rect(sx, sy, T, T, WOOD);
            for k in (0..T).step_by(6) {
                px.rect(sx, sy + k, T, 1, WOOD_D);
                px.rect(sx, sy + k + 1, T, 1, WOOD_L);
                if tile_variant(x, y, k) < 0.5 {
                    px.rect(sx + 4 + pick(x, y, k + 9, 22), sy + k + 3, 1, 1, KNOT);
                }
            }
            if at(-1, 0) == Some(Floor::Water) {
                px.rect(sx, sy, 4, T, WOOD_D);
                px.rect(sx, sy, 1, T, WOOD_L);
            }
            if at(1, 0) == Some(Floor::Water) {
                px.rect(sx + T - 4, sy, 4, T, WOOD_D);
                px.rect(sx + T - 1, sy, 1, T, WOOD_D.shade(-0.2));
            }
        }
        Floor::Cobble => cobble(px, sx, sy, y),
        Floor::Path => {
            px.rect(sx, sy, T, T, DIRT);
            for i in 0..14 {
                let col = if i % 3 != 0 { DIRT_D } else { DIRT_L };
                px.rect(
                    sx + pick(x, y, i, 31),
                    sy + pick(x, y, i + 40, 31),
                    2,
                    1,
                    col,
                );
            }
            if tile_variant(x, y, 9) < 0.4 {
                let (bx, by) = (sx + 4 + pick(x, y, 10, 22), sy + 4 + pick(x, y, 11, 22));
                px.rect(bx, by, 3, 2, PEBBLE);
                px.rect(bx, by, 1, 1, PEBBLE_L);
            }
        }
        Floor::Sand => {
            px.rect(sx, sy, T, T, SAND);
            for i in 0..18 {
                let col = if i % 3 != 0 { SAND_D } else { SAND_L };
                px.rect(
                    sx + pick(x, y, i + 3, 31),
                    sy + pick(x, y, i + 60, 31),
                    1,
                    1,
                    col,
                );
            }
            if tile_variant(x, y, 19) < 0.25 {
                let (bx, by) = (sx + 5 + pick(x, y, 20, 20), sy + 5 + pick(x, y, 21, 20));
                px.rect(bx, by, 3, 1, SHELL);
                px.rect(bx + 1, by - 1, 1, 1, SHELL);
            }
        }
        Floor::Water => water(px, sx, sy, x, y, &at),
        Floor::Soil => soil(px, sx, sy, x, y),
        Floor::Stone => stone(px, sx, sy, x, y),
    }
    let mask = grass_edge_mask(map, x, y, interior);
    if mask != 0 {
        creep(px, sx, sy, x, y, mask);
    }
}

/// Grass: speckles, a few tufts, and now and then a flower.
fn grass(px: &mut Pixels, sx: i32, sy: i32, x: i32, y: i32) {
    px.rect(sx, sy, T, T, GRASS);
    for i in 0..16 {
        let col = if i % 3 != 0 { GRASS_D } else { GRASS_L };
        px.rect(
            sx + pick(x, y, i, 31),
            sy + pick(x, y, i + 40, 31),
            2,
            1,
            col,
        );
    }
    for i in 0..3 {
        if tile_variant(x, y, 100 + i) < 0.5 {
            let (tx, ty) = (
                sx + 2 + pick(x, y, 110 + i, 26),
                sy + 3 + pick(x, y, 120 + i, 24),
            );
            px.rect(tx, ty + 2, 1, 2, GRASS_T);
            px.rect(tx + 1, ty + 1, 1, 3, GRASS_T);
            px.rect(tx + 2, ty + 2, 1, 2, GRASS_T);
            px.rect(tx + 1, ty, 1, 1, GRASS_L);
        }
    }
    // The odd flower (`top-down-village.html`; spec 11).
    if tile_variant(x, y, 200) < 0.07 {
        let (fx, fy) = (sx + 6 + pick(x, y, 201, 18), sy + 6 + pick(x, y, 202, 18));
        let col = FLOWERS[pick(x, y, 203, 4) as usize];
        px.rect(fx, fy + 3, 1, 3, GRASS_T);
        px.rect(fx - 1, fy, 3, 3, col);
        px.rect(fx, fy + 1, 1, 1, GOLD);
    }
}

/// The room's floor boards: four rows, joints staggered every 64 px.
fn planks(px: &mut Pixels, sx: i32, sy: i32, x: i32, y: i32) {
    px.rect(sx, sy, T, T, FLOOR);
    for r in 0..4 {
        let gy = y * 4 + r;
        px.rect(sx, sy + r * 8, T, 1, FLOOR_L);
        px.rect(sx, sy + r * 8 + 7, T, 1, FLOOR_D);
        let joint = (gy * 23).rem_euclid(64);
        for e in [joint, joint + 64] {
            let ex = e - (x * T).rem_euclid(64);
            if (0..T).contains(&ex) {
                px.rect(sx + ex, sy + r * 8, 1, 8, FLOOR_D);
            }
        }
        if tile_variant(x, gy, 4) < 0.3 {
            px.rect(
                sx + pick(x, gy, 5, 28),
                sy + r * 8 + 3,
                2,
                1,
                FLOOR.shade(-0.1),
            );
        }
    }
}

/// Cobblestones in rows of 8 px, every other row shifted by half a stone.
fn cobble(px: &mut Pixels, sx: i32, sy: i32, y: i32) {
    px.rect(sx, sy, T, T, MORTAR);
    for r in 0..4 {
        let gy = y * 4 + r;
        let off = (gy % 2) * 4;
        let mut stone = (sx + off).div_euclid(8) * 8 - off;
        while stone < sx + T {
            let x0 = stone.max(sx);
            let x1 = (stone + 7).min(sx + T);
            if x1 > x0 {
                let col = STONE[pick(stone, gy, 7, 4) as usize];
                px.rect(x0, sy + r * 8, x1 - x0, 7, col);
                px.rect(x0, sy + r * 8, x1 - x0, 1, col.shade(0.16));
                px.rect(x0, sy + r * 8 + 6, x1 - x0, 1, col.shade(-0.13));
            }
            stone += 8;
        }
    }
}

/// Field soil (`soilTile` of the M4 reference): four ridges a tile, each a
/// light crest over a dark furrow, with clods here and there.
fn soil(px: &mut Pixels, sx: i32, sy: i32, x: i32, y: i32) {
    px.rect(sx, sy, T, T, island::SOIL);
    for r in 0..4 {
        let (yy, gy) = (sy + r * 8, y * 4 + r);
        px.rect(sx, yy, T, 3, island::SOIL_RIDGE);
        px.rect(sx, yy, T, 1, island::SOIL_RIDGE_L);
        px.rect(sx, yy + 5, T, 2, island::SOIL_FURROW);
        px.rect(sx, yy + 7, T, 1, island::SOIL_FURROW_D);
        for i in 0..3 {
            if tile_variant(x, gy, i) < 0.55 {
                px.rect(
                    sx + pick(x, gy, i + 9, 29),
                    yy + 3,
                    2,
                    1,
                    island::SOIL_FURROW_D,
                );
            }
        }
        if tile_variant(x, gy, 20) < 0.25 {
            px.rect(
                sx + 3 + pick(x, gy, 21, 24),
                yy + 1,
                1,
                1,
                island::SOIL_CLOD,
            );
        }
    }
}

/// Stone slabs (`stoneTile` of the M4 reference): two rows of 16 px slabs a
/// tile, every other row shifted by half a slab, each lit on its top and
/// left edges and shaded on the others.
fn stone(px: &mut Pixels, sx: i32, sy: i32, x: i32, y: i32) {
    px.rect(sx, sy, T, T, island::SLAB_JOINT);
    for r in 0..2 {
        let gy = y * 2 + r;
        let off = (gy % 2) * 8;
        let top = sy + r * 16;
        let mut slab = -off;
        while slab < T {
            let (x0, x1) = (slab.max(0), (slab + 15).min(T));
            if x1 > x0 {
                let k = hash((x * T + slab + 64).div_euclid(16), gy, 3);
                let col = if k < 0.33 {
                    island::SLAB
                } else if k < 0.66 {
                    island::SLAB.shade(0.05)
                } else {
                    island::SLAB.shade(-0.05)
                };
                px.rect(sx + x0, top, x1 - x0, 15, col);
                px.rect(sx + x0, top, x1 - x0, 1, island::SLAB_L);
                if slab >= 0 {
                    px.rect(sx + x0, top, 1, 15, island::SLAB_L);
                }
                if slab + 15 <= T {
                    px.rect(sx + x1 - 1, top + 1, 1, 14, island::SLAB_D);
                }
                px.rect(sx + x0, top + 14, x1 - x0, 1, island::SLAB_D);
                if k > 0.72 && x1 - x0 > 8 {
                    px.rect(sx + x0 + 4, top + 6, 2, 1, island::SLAB_D);
                }
            }
            slab += 16;
        }
    }
}

/// How many glints each water tile has.
pub const GLINTS: i32 = 3;

/// Where glint `i` of water tile `(x, y)` is, from the tile's top-left
/// corner, after `step` steps of drift: each glint drifts right by `i + 1`
/// pixels a step and wraps round inside the tile (the reference's
/// `drawWater`). The glints move, so the layer of life draws them every
/// frame (`life::top::draw_glints`); the cached floor has none.
pub fn glint(x: i32, y: i32, i: i32, step: i64) -> (i32, i32) {
    let start = tile_variant(x, y, i + 300) * 28.0;
    let drift = (step % 26) as f64 * f64::from(i + 1);
    let gx = ((start + drift) % 26.0) as i32;
    let gy = 4 + i * 10 + pick(x, y, i + 310, 4);
    (gx, gy)
}

/// Water, and foam on every side that meets the shore. Its glints are
/// drawn by the layer of life, so they can move.
fn water(
    px: &mut Pixels,
    sx: i32,
    sy: i32,
    x: i32,
    y: i32,
    at: &dyn Fn(i32, i32) -> Option<Floor>,
) {
    px.rect(sx, sy, T, T, WATER);
    let land = |dx, dy| at(dx, dy).is_some_and(|f| !matches!(f, Floor::Water | Floor::Pier));
    for j in (0..T).step_by(4) {
        let wave = 2 + (j / 4 + x).rem_euclid(2);
        let side = 2 + (j / 4 + y).rem_euclid(2);
        if land(0, -1) {
            px.rect(sx + j, sy, 4, wave, FOAM);
        }
        if land(0, 1) {
            px.rect(sx + j, sy + T - wave, 4, wave, FOAM);
        }
        if land(-1, 0) {
            px.rect(sx, sy + j, side, 4, FOAM);
        }
        if land(1, 0) {
            px.rect(sx + T - side, sy + j, side, 4, FOAM);
        }
    }
}

/// Grass blades over the edges `mask` names (see `grass_edge_mask`).
fn creep(px: &mut Pixels, sx: i32, sy: i32, x: i32, y: i32, mask: u8) {
    for (bit, dx, dy) in [(1u8, 0, -1), (4, 0, 1), (8, -1, 0), (2, 1, 0)] {
        if mask & bit == 0 {
            continue;
        }
        for i in (0..T).step_by(2) {
            let len = 1 + pick(x * 3 + i, y * 5 + dx + dy * 2, 31, 3);
            match (dx, dy) {
                (0, -1) => px.rect(sx + i, sy, 2, len, GRASS),
                (0, _) => px.rect(sx + i, sy + T - len, 2, len, GRASS),
                (-1, _) => px.rect(sx, sy + i, len, 2, GRASS),
                _ => px.rect(sx + T - len, sy + i, len, 2, GRASS),
            }
        }
    }
}

/// One tile of the top wall's face (`wallTile`): `upper` has the dark
/// cornice, the lower one the wainscot.
fn wall_tile(px: &mut Pixels, sx: i32, sy: i32, upper: bool) {
    px.rect(sx, sy, T, T, ROOM_WALL);
    for k in (0..T).step_by(8) {
        px.rect(sx + k + 3, sy, 2, T, ROOM_WALL_STRIPE);
    }
    if upper {
        px.rect(sx, sy, T, 5, ROOM_TRIM);
    } else {
        px.rect(sx, sy + 6, T, 3, ROOM_RAIL);
        px.rect(sx, sy + 9, T, 20, ROOM_PANEL);
        for k in (0..T).step_by(16) {
            px.rect(sx + k + 2, sy + 12, 12, 14, ROOM_PANEL_D);
            px.rect(sx + k + 2, sy + 12, 12, 1, ROOM_PANEL_L);
        }
        px.rect(sx, sy + 29, T, 3, ROOM_TRIM);
    }
}

/// The room's walls, outside its tiles (`drawRoomWalls`): the top wall's
/// face two rows tall, thin side walls, and the bottom band with a gap of
/// floor under the door on the last row.
pub fn draw_room_walls(px: &mut Pixels, map: &Map) {
    if stone_floored(map) {
        draw_stone_walls(px, map);
        return;
    }
    let (w, h) = (i32::from(map.width()) * T, i32::from(map.height()) * T);
    let tall = h + TOP_WALL + BOTTOM_WALL;
    for x in (0..w).step_by(T as usize) {
        wall_tile(px, x, -2 * T, true);
        wall_tile(px, x, -T, false);
    }
    px.rect(-SIDE_WALL, -2 * T, 3, tall, ROOM_SIDE);
    px.rect(-5, -2 * T, 5, tall, ROOM_SIDE_FACE);
    px.rect(-5, -2 * T, 1, tall, ROOM_SIDE_EDGE);
    px.rect(w, -2 * T, 5, tall, ROOM_SIDE_FACE);
    px.rect(w + 4, -2 * T, 1, tall, ROOM_SIDE_EDGE);
    px.rect(w + 5, -2 * T, 3, tall, ROOM_SIDE);
    let band = w + 2 * SIDE_WALL;
    px.rect(-SIDE_WALL, h, band, BOTTOM_WALL, ROOM_SIDE);
    px.rect(-SIDE_WALL, h, band, 6, ROOM_SIDE_FACE);
    px.rect(-SIDE_WALL, h, band, 1, ROOM_SIDE_EDGE);
    let last = map.height().saturating_sub(1);
    let door = map
        .objects()
        .iter()
        .find(|o| o.kind == ObjectKind::DoorInterior && o.origin.y == last);
    if let Some(door) = door {
        let dx = i32::from(door.origin.x);
        // The plank floor goes on under the door, clipped to the band.
        let mut gap = Pixels::new(T, T, (-dx * T, -h));
        planks(&mut gap, dx * T, h, dx, i32::from(map.height()));
        px.draw(&gap.crop((dx * T, h, T, BOTTOM_WALL)), 0, 0);
        px.rect(dx * T - 1, h, 1, BOTTOM_WALL, ROOM_SIDE_FACE);
        px.rect(dx * T + T, h, 1, BOTTOM_WALL, ROOM_SIDE_FACE);
    }
}

/// Whether a room is floored with stone (the boss arena): its walls are
/// stone too.
fn stone_floored(map: &Map) -> bool {
    (0..map.height())
        .any(|y| (0..map.width()).any(|x| map.tile(TilePos { x, y }) == Some(Tile::Stone)))
}

/// The interior door on a room's last row, if it has one: the bottom wall
/// band leaves a gap of floor under it.
fn bottom_door(map: &Map) -> Option<i32> {
    let last = map.height().saturating_sub(1);
    map.objects()
        .iter()
        .find(|o| o.kind == ObjectKind::DoorInterior && o.origin.y == last)
        .map(|o| i32::from(o.origin.x))
}

/// The face of the arena's stone wall, `w` pixels long: two rows of grey
/// blocks standing on local `y = 0`, with a banner over each tile that
/// starts at an `x` of `banners`. The arena's room and the battle's stage
/// (`battle_stage::room`) draw the same wall.
pub fn stone_wall(px: &mut Pixels, w: i32, banners: &[i32]) {
    for x in (0..w).step_by(T as usize) {
        for (yy, upper) in [(-2 * T, true), (-T, false)] {
            px.rect(x, yy, T, T, island::WALL_STONE);
            for r in 0..4 {
                let off = (r % 2) * 8;
                let mut block = -off;
                while block < T {
                    let (a, b) = (block.max(0), (block + 15).min(T));
                    if b > a {
                        let col =
                            island::WALL_BLOCKS[usize::from(hash(x + block, yy + r, 4) >= 0.5)];
                        px.rect(x + a, yy + r * 8, b - a, 7, col);
                        px.rect(x + a, yy + r * 8, b - a, 1, island::WALL_BLOCK_L);
                    }
                    block += 16;
                }
            }
            if upper {
                px.rect(x, yy, T, 5, island::WALL_CORNICE);
            } else {
                px.rect(x, yy + 26, T, 6, island::WALL_SKIRT);
                px.rect(x, yy + 26, T, 1, island::WALL_SKIRT_L);
            }
        }
    }
    for &x in banners {
        // As `objects::render` makes the arena's own banners: drawn on one
        // tile, outlined, and lifted one tile onto the wall.
        let mut banner = Pixels::new(T, TOP_WALL, (0, T));
        wall_banner(&mut banner);
        banner.outline(T, T);
        px.draw(&banner, x, -T);
    }
}

/// The arena's stone walls (`drawStoneWalls` of the M4 reference): the
/// geometry of the study room's walls, built of grey blocks.
fn draw_stone_walls(px: &mut Pixels, map: &Map) {
    let (w, h) = (i32::from(map.width()) * T, i32::from(map.height()) * T);
    // The arena's banners are objects of its map, drawn with the others.
    stone_wall(px, w, &[]);
    let tall = h + TOP_WALL + BOTTOM_WALL;
    px.rect(-SIDE_WALL, -2 * T, 3, tall, island::WALL_SIDE);
    px.rect(-5, -2 * T, 5, tall, island::WALL_SIDE_FACE);
    px.rect(-5, -2 * T, 1, tall, island::WALL_SIDE_EDGE);
    px.rect(w, -2 * T, 5, tall, island::WALL_SIDE_FACE);
    px.rect(w + 4, -2 * T, 1, tall, island::WALL_SIDE_EDGE);
    px.rect(w + 5, -2 * T, 3, tall, island::WALL_SIDE);
    let band = w + 2 * SIDE_WALL;
    px.rect(-SIDE_WALL, h, band, BOTTOM_WALL, island::WALL_SIDE);
    px.rect(-SIDE_WALL, h, band, 6, island::WALL_SIDE_FACE);
    px.rect(-SIDE_WALL, h, band, 1, island::WALL_SIDE_EDGE);
    if let Some(dx) = bottom_door(map) {
        // The stone floor goes on under the door, clipped to the band.
        let mut gap = Pixels::new(T, T, (-dx * T, -h));
        stone(&mut gap, dx * T, h, dx, i32::from(map.height()));
        px.draw(&gap.crop((dx * T, h, T, BOTTOM_WALL)), 0, 0);
        px.rect(dx * T - 1, h, 1, BOTTOM_WALL, island::WALL_SIDE_FACE);
        px.rect(dx * T + T, h, 1, BOTTOM_WALL, island::WALL_SIDE_FACE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::map::{ARENA_JVM, ISLAND_JVM, STUDY_ROOM, maps, plaza};

    #[test]
    fn tile_variant_is_deterministic() {
        // The same tile and salt always give the same variant…
        for (x, y, s) in [(0, 0, 0), (21, 22, 7), (39, 39, 203), (5, 35, 310)] {
            let v = tile_variant(x, y, s);
            assert_eq!(v, tile_variant(x, y, s));
            assert!((0.0..1.0).contains(&v));
        }
        // …neighbouring tiles differ, so the floor does not repeat…
        let row: Vec<f64> = (0..40).map(|x| tile_variant(x, 3, 100)).collect();
        let distinct = row
            .iter()
            .enumerate()
            .filter(|(i, v)| row[..*i].iter().all(|w| w != *v))
            .count();
        assert_eq!(distinct, row.len());
        // …and the whole floor drawn twice is the same, pixel for pixel.
        let map = plaza();
        assert_eq!(draw_floor(map, false), draw_floor(map, false));
        let room = maps().get(STUDY_ROOM).expect("the study room");
        assert_eq!(draw_floor(room, true), draw_floor(room, true));
    }

    #[test]
    fn room_margin_stays_transparent_at_night() {
        // The frame's top-left corner lies outside the walls. It must stay
        // transparent, even after the night pass, so the canvas's own VOID
        // shows through and the dark around the room is one single tone.
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let mut px = draw_floor(room, true);
        assert_eq!(px.get_buf(0, 0).a, 0);
        super::super::night::apply(&mut px, &[], NIGHT_ROOM);
        assert_eq!(px.get_buf(0, 0).a, 0);
    }

    #[test]
    fn grass_edge_mask_is_deterministic() {
        let map = plaza();
        for _ in 0..2 {
            // The path tile (10, 13) runs north to south through grass: grass
            // on its left and right only.
            assert_eq!(floor_at(map, 10, 13, false), Some(Floor::Path));
            assert_eq!(grass_edge_mask(map, 10, 13, false), 2 | 8);
            // Grass and water get no creeping grass.
            assert_eq!(grass_edge_mask(map, 0, 0, false), 0);
            assert_eq!(grass_edge_mask(map, 5, 35, false), 0);
        }
        // Every tile: the same answer twice, and only grassy sides set.
        for y in -1..=i32::from(map.height()) {
            for x in -1..=i32::from(map.width()) {
                let m = grass_edge_mask(map, x, y, false);
                assert_eq!(m, grass_edge_mask(map, x, y, false));
                for (bit, dx, dy) in [(1, 0, -1), (2, 1, 0), (4, 0, 1), (8, -1, 0)] {
                    if m & bit != 0 {
                        assert_eq!(floor_at(map, x + dx, y + dy, false), Some(Floor::Grass));
                    }
                }
            }
        }
        // A room has no grass.
        let room = maps().get(STUDY_ROOM).expect("the study room");
        assert_eq!(grass_edge_mask(room, 2, 2, true), 0);
    }

    /// Every colour of tile `(x, y)` in a drawn floor.
    fn colours_of(px: &Pixels, x: i32, y: i32) -> Vec<crate::render::color::Rgba> {
        let mut seen = Vec::new();
        for dy in 0..T {
            for dx in 0..T {
                let c = px.get(x * T + dx, y * T + dy);
                if !seen.contains(&c) {
                    seen.push(c);
                }
            }
        }
        seen
    }

    #[test]
    fn stone_and_soil_drawn() {
        let island = maps().get(ISLAND_JVM).expect("the JVM island");
        let arena = maps().get(ARENA_JVM).expect("the JVM arena");
        // The coffee field (6, 7) is soil; the arena's floor is stone.
        assert_eq!(floor_at(island, 6, 7, false), Some(Floor::Soil));
        assert_eq!(floor_at(arena, 4, 4, true), Some(Floor::Stone));
        // Soil: ridges and furrows of its own colours, nothing of a path.
        let px = draw_floor(island, false);
        let soil = colours_of(&px, 7, 9);
        for c in [
            island::SOIL_RIDGE,
            island::SOIL_RIDGE_L,
            island::SOIL_FURROW,
            island::SOIL_FURROW_D,
        ] {
            assert!(soil.contains(&c), "soil lacks {c:?}");
        }
        assert!(!soil.contains(&DIRT), "soil drawn as a path");
        // Its top row is a light ridge from edge to edge.
        assert_eq!(px.get(7 * T + 16, 9 * T), island::SOIL_RIDGE_L);
        // Grass creeps over the field's edge, as over a path.
        assert_ne!(grass_edge_mask(island, 5, 9, false), 0);
        // Stone: slabs with light and dark edges on dark joints.
        let px = draw_floor(arena, true);
        let stone = colours_of(&px, 4, 4);
        for c in [island::SLAB_L, island::SLAB_D, island::SLAB_JOINT] {
            assert!(stone.contains(&c), "stone lacks {c:?}");
        }
        assert!(!stone.contains(&FLOOR), "stone drawn as planks");
        // The arena's walls are stone too, not the study room's wainscot.
        let wall = px.get(16, -2 * T + 1);
        assert_eq!(wall, island::WALL_CORNICE);
        assert_ne!(px.get(4, -T + 12), ROOM_PANEL_D);
        // The plaza and the study room keep their floors.
        assert_eq!(floor_at(plaza(), 10, 13, false), Some(Floor::Path));
        let room = maps().get(STUDY_ROOM).expect("the study room");
        assert_eq!(floor_at(room, 2, 2, true), Some(Floor::Planks));
    }

    #[test]
    fn foam_on_three_shores() {
        let island = maps().get(ISLAND_JVM).expect("the JVM island");
        let px = draw_floor(island, false);
        let water = |x, y| floor_at(island, x, y, false) == Some(Floor::Water);
        let land = |x, y| {
            floor_at(island, x, y, false).is_some_and(|f| !matches!(f, Floor::Water | Floor::Pier))
        };
        // Book ch. 13 (closures): one closure finds the first water tile
        // with land on side `(dx, dy)`, for each shore.
        let shore = |dx: i32, dy: i32| {
            (0..i32::from(island.height()))
                .flat_map(|y| (0..i32::from(island.width())).map(move |x| (x, y)))
                .find(|&(x, y)| water(x, y) && land(x + dx, y + dy))
                .expect("a shore")
        };
        // The west shore: land east of the water, foam on the water's right
        // edge. The east shore: foam on its left edge. The south shore:
        // land above the water, foam along its top edge.
        let (x, y) = shore(1, 0);
        assert_eq!(px.get(x * T + T - 1, y * T + 1), FOAM, "west shore {x},{y}");
        let (x, y) = shore(-1, 0);
        assert_eq!(px.get(x * T, y * T + 1), FOAM, "east shore {x},{y}");
        let (x, y) = shore(0, -1);
        assert_eq!(px.get(x * T + 1, y * T), FOAM, "south shore {x},{y}");
        // And open water, with no land around it, has none.
        assert!(!colours_of(&px, 0, 0).contains(&FOAM));
    }

    #[test]
    fn room_frame_holds_its_walls() {
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let (f, b) = (frame(room, true), camera_bounds(room, true));
        assert!(f.x <= b.x && f.y <= b.y && f.x + f.w >= b.x + b.w && f.y + f.h >= b.y + b.h);
        assert_eq!(camera_bounds(plaza(), false), frame(plaza(), false));
    }

    #[test]
    fn stone_wall_hangs_the_arenas_own_banner() {
        use crate::render::topdown::objects::{self, Look};
        let map = maps().get(ARENA_JVM).expect("the arena");
        let banner = map
            .objects()
            .iter()
            .find(|o| o.kind == ObjectKind::WallBanner)
            .expect("the arena has banners");
        let own = objects::render(&Look::of(map, banner), false)
            .upper
            .unwrap();
        let blank = || Pixels::new(3 * T, TOP_WALL, (0, TOP_WALL));
        let mut by_object = blank();
        stone_wall(&mut by_object, 3 * T, &[]);
        by_object.draw(&own, T, 0);
        let mut by_wall = blank();
        stone_wall(&mut by_wall, 3 * T, &[T]);
        assert_eq!(by_wall, by_object);
    }
}
