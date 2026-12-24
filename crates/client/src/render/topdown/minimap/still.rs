//! The still part of the minimap: the floors, buildings, trees and
//! furniture of a map at 6 pixels per tile. Everything comes from the
//! map's own tiles and objects, so a new map needs no drawing of its own.
//!
//! A room has its walls around it, with the window, the board and the
//! banners on the back one, in a margin of `PAD` pixels. On an open map
//! the margin is only ground, and the view never reaches it.

use lambdaria_shared::map::{Map, Object, ObjectKind, Tile, TilePos};

use super::TILE;
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::palette::{Palette, minimap_night};
use crate::render::topdown::art::Pixels;
use crate::render::topdown::buildings::is_building;
use crate::render::topdown::palette::{self as top, Tint, island, mini};

/// The margin around the map, for a room's walls.
pub const PAD: i32 = 10;

/// One rectangle of a drawing: left, top, width, height and colour, from
/// the top-left corner of the object's first tile.
type Bit = (i32, i32, i32, i32, Rgba);

/// Draws in the hour's light, from a corner that moves with each thing
/// drawn.
// Book ch. 10 (generics and traits): any surface that is `Paint` works:
// `Pixels` in the game, the `Recorder` in the tests.
struct Brush<'a, P> {
    out: &'a mut P,
    night: bool,
    corner: (i32, i32),
}

impl<P: Paint> Brush<'_, P> {
    /// Moves the corner to a tile's top-left pixel.
    fn go(&mut self, x: u16, y: u16) {
        self.corner = (i32::from(x) * TILE, i32::from(y) * TILE);
    }

    /// Fills a rectangle, darker by night.
    fn fill(&mut self, (x, y, w, h, color): Bit) {
        let color = if self.night {
            minimap_night(color)
        } else {
            color
        };
        self.bright((x, y, w, h, color));
    }

    /// Fills a rectangle in its own colour, by night too: a lit window, a
    /// flame, a door that leads somewhere.
    fn bright(&mut self, (x, y, w, h, color): Bit) {
        let (cx, cy) = self.corner;
        self.out.fill_rect(cx + x, cy + y, w, h, color);
    }

    fn all(&mut self, bits: &[Bit]) {
        for bit in bits {
            self.fill(*bit);
        }
    }

    /// A flat box with an edge of one pixel.
    fn slab(&mut self, (x, y, w, h): (i32, i32, i32, i32), edge: Rgba, face: Rgba) {
        self.fill((x, y, w, h, edge));
        self.fill((x + 1, y + 1, w - 2, h - 2, face));
    }
}

/// The still picture of `map`, ready to copy from, margin included. On a
/// generic island, `biome` gives the grass and the `variant=biome` roofs
/// their track's colours.
pub fn picture(map: &Map, pal: &Palette, night: bool, biome: Option<Tint>) -> Pixels {
    let mut out = blank(map);
    draw(&mut out, map, pal, night, biome);
    out
}

/// The picture by day without the object `skip`: the tests compare the two.
#[cfg(test)]
pub fn picture_without(skip: &Object, map: &Map, pal: &Palette, biome: Option<Tint>) -> Pixels {
    let mut out = blank(map);
    // Book ch. 15 (references): `ptr::eq` asks whether both are the same
    // object, not whether two of them look the same.
    let rest = map.objects().iter().filter(|o| !std::ptr::eq(*o, skip));
    draw_with(&mut out, map, rest, pal, false, biome);
    out
}

fn blank(map: &Map) -> Pixels {
    let side = |tiles: u16| i32::from(tiles) * TILE + 2 * PAD;
    Pixels::new(side(map.width()), side(map.height()), (PAD, PAD))
}

fn brush<P: Paint>(out: &mut P, night: bool) -> Brush<'_, P> {
    Brush {
        out,
        night,
        corner: (0, 0),
    }
}

/// What lies around the map, also past the still picture: an island's sea,
/// or the dark around a room.
pub fn ground(map: &Map, pal: &Palette, night: bool) -> Rgba {
    let color = match map.tile(TilePos { x: 0, y: 0 }) {
        Some(Tile::Water) => pal.minimap.water,
        _ => pal.minimap.void,
    };
    if night { minimap_night(color) } else { color }
}

/// Paints the still picture, with the map's first pixel at `(0, 0)`: the
/// floors, what lies flat on them, the buildings, then what stands.
pub fn draw<P: Paint>(out: &mut P, map: &Map, pal: &Palette, night: bool, biome: Option<Tint>) {
    draw_with(out, map, map.objects().iter(), pal, night, biome);
}

/// Paints the floors of `map` and `objects` on them.
fn draw_with<'a, P: Paint>(
    out: &mut P,
    map: &Map,
    objects: impl Iterator<Item = &'a Object>,
    pal: &Palette,
    night: bool,
    biome: Option<Tint>,
) {
    let mut b = brush(out, night);
    draw_floor(&mut b, map, pal, biome);
    // Book ch. 13 (iterators): `partition` splits the objects in two lists
    // in one walk.
    let (flat, standing): (Vec<&Object>, Vec<&Object>) = objects.partition(|o| is_flat(o.kind));
    let (buildings, standing): (Vec<&Object>, Vec<&Object>) =
        standing.into_iter().partition(|o| is_building(o.kind));
    for o in flat {
        draw_object(&mut b, o, pal, biome);
    }
    for o in buildings {
        draw_building(&mut b, o, pal, biome);
    }
    for o in standing {
        draw_object(&mut b, o, pal, biome);
    }
}

/// Whether an object lies on the floor, under everything that stands.
fn is_flat(kind: ObjectKind) -> bool {
    matches!(
        kind,
        ObjectKind::Rug | ObjectKind::DryingFloor | ObjectKind::FloorMark | ObjectKind::Dais
    )
}

fn draw_floor<P: Paint>(b: &mut Brush<'_, P>, map: &Map, pal: &Palette, biome: Option<Tint>) {
    let (w, h) = (i32::from(map.width()), i32::from(map.height()));
    let (w, h) = (w * TILE, h * TILE);
    b.corner = (0, 0);
    b.bright((
        -PAD,
        -PAD,
        w + 2 * PAD,
        h + 2 * PAD,
        ground(map, pal, b.night),
    ));
    // A map with no arrival tile is a room behind a door.
    if map.spawn().is_none() {
        b.fill((-2, -PAD, w + 4, h + PAD + 2, top::ROOM_TRIM));
        b.fill((0, 1 - PAD, w, PAD - 1, top::ROOM_WALL));
        b.fill((0, -1, w, 1, top::ROOM_PANEL));
    }
    for y in 0..map.height() {
        for x in 0..map.width() {
            b.go(x, y);
            draw_tile(b, map, TilePos { x, y }, pal, biome);
        }
    }
}

/// One tile of the floor, with a mark here and there. The marks come from
/// the tile's own place, so they never move.
fn draw_tile<P: Paint>(
    b: &mut Brush<'_, P>,
    map: &Map,
    at: TilePos,
    pal: &Palette,
    biome: Option<Tint>,
) {
    let m = &pal.minimap;
    let (x, y) = (i32::from(at.x), i32::from(at.y));
    let mut flat = |color| b.fill((0, 0, TILE, TILE, color));
    match map.tile(at) {
        Some(Tile::Path) => flat(m.path),
        Some(Tile::Cobble) if (x + y) % 2 == 1 => flat(mini::COBBLE_D),
        Some(Tile::Cobble) => flat(m.cobble),
        Some(Tile::Stone) if (x + y) % 2 == 1 => flat(mini::SLAB_D),
        Some(Tile::Stone) => flat(m.stone),
        Some(Tile::Sand) => flat(m.sand),
        Some(Tile::Soil) => {
            flat(m.soil);
            b.fill((0, 5, TILE, 1, mini::FURROW));
        }
        Some(Tile::Planks) => {
            flat(m.planks);
            b.fill((0, 2, TILE, 1, mini::PLANK_LINE));
        }
        Some(Tile::Water) => {
            flat(m.water);
            if (x * 5 + y * 3) % 9 == 0 {
                b.fill((1, 2, 4, 1, mini::WAVE));
            }
            let above = at.y.checked_sub(1).map(|y| TilePos { y, ..at });
            if above.and_then(|p| map.tile(p)) == Some(Tile::Sand) {
                b.fill((0, 0, TILE, 1, mini::FOAM));
            }
        }
        // Grass, and the floors that no map has yet.
        _ => {
            let (grass, tuft) = biome.map_or((m.grass, mini::TUFT), |t| (t.grass[1], t.grass[3]));
            flat(grass);
            if (x * 73 + y * 151) % 11 == 0 {
                b.fill((2, 2, 2, 1, tuft));
            }
        }
    }
}

/// A building: the roof with its stripes over the front wall, with its
/// windows and door, then the porch.
fn draw_building<P: Paint>(b: &mut Brush<'_, P>, o: &Object, pal: &Palette, biome: Option<Tint>) {
    /// The front wall under the roof, in pixels.
    const FRONT: i32 = 9;
    let variant = o.variant.as_deref();
    let roof = match biome {
        Some(tint) if variant == Some("biome") => tint.roof_of(o.kind),
        _ => top::roof(o.kind, variant).unwrap_or(mini::METAL),
    };
    let w = i32::from(o.width) * TILE;
    let rows = o.porch.map_or(o.depth, |porch| porch - o.origin.y);
    let walls = i32::from(rows) * TILE;
    let roof_h = walls - FRONT;
    b.go(o.origin.x, o.origin.y);
    if o.porch.is_some() {
        b.fill((0, walls, w, TILE, pal.minimap.cobble));
    }
    b.fill((-1, -1, w + 2, walls + 2, mini::OUTLINE));
    b.fill((0, 0, w, roof_h, roof));
    // Book ch. 13 (iterators): one stripe every four rows of the roof.
    for y in (3..roof_h).step_by(4) {
        b.fill((0, y, w, 1, roof.shade(-0.22)));
    }
    b.fill((0, 0, w, 1, roof.shade(0.3)));
    b.fill((0, roof_h, w, FRONT, mini::FRONT));
    // The door's left side, from the building's.
    let door = o.door.as_ref().map(|d| {
        let x = (i32::from(d.at.x) - i32::from(o.origin.x)) * TILE;
        (x, d.link.is_some())
    });
    for x in (2..=w - 5).step_by(7) {
        if door.is_some_and(|(door, _)| x + 4 > door && x < door + TILE) {
            continue;
        }
        let window = |color| (x, walls - 7, 4, 4, color);
        if b.night {
            b.bright(window(mini::LIGHT));
        } else {
            b.fill(window(mini::GLASS));
        }
    }
    match door {
        Some((x, true)) => draw_linked_door(b, (x, walls), pal),
        Some((x, false)) => b.fill((x + 1, walls - 7, 4, 7, mini::DOOR)),
        None => {}
    }
}

/// A door that leads somewhere, standing on `(x, foot)`: a cyan leaf in an
/// ink frame, as bright by night as by day.
fn draw_linked_door<P: Paint>(b: &mut Brush<'_, P>, (x, foot): (i32, i32), pal: &Palette) {
    b.bright((x, foot - 8, TILE, 8, pal.ink));
    b.bright((x + 1, foot - 7, 4, 7, pal.minimap.door));
}

/// Every object that is not a building.
fn draw_object<P: Paint>(b: &mut Brush<'_, P>, o: &Object, pal: &Palette, biome: Option<Tint>) {
    use ObjectKind as K;
    use mini::*;
    b.go(o.origin.x, o.origin.y);
    let (w, h) = (i32::from(o.width) * TILE, i32::from(o.depth) * TILE);
    // Book ch. 6 (match): every kind is named, so a new kind does not
    // compile until it says how the minimap shows it.
    match o.kind {
        // Drawn before, by `draw_building`.
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingLibrary
        | K::BuildingArena
        | K::HouseSmall
        | K::RoasterShed => {}
        // Outdoors.
        K::Tree if o.variant.as_deref() == Some("pine") => b.all(&[
            (2, 4, 2, 2, TRUNK),
            (2, -1, 2, 2, PINE),
            (1, 1, 4, 2, PINE),
            (0, 3, 6, 2, PINE),
        ]),
        K::Tree => b.all(&[
            (2, 4, 2, 2, TRUNK),
            (1, -1, 4, 6, LEAF),
            (0, 0, 6, 4, LEAF),
            (1, 0, 2, 2, LEAF_L),
        ]),
        K::LampPost => {
            b.all(&[(2, 1, 2, 5, IRON), (1, 0, 4, 2, IRON), (2, 1, 2, 2, SHADE)]);
            draw_lamp_light(b);
        }
        K::Fountain => {
            b.slab((0, 0, w, h), STONE_D, STONE_L);
            b.fill((2, 2, w - 4, h - 4, pal.minimap.water));
            b.fill((w / 2 - 1, h / 2 - 1, 2, 2, FOAM));
        }
        K::Bench => b.all(&[
            (0, 1, 6, 3, WOOD),
            (0, 4, 1, 2, WOOD_D),
            (5, 4, 1, 2, WOOD_D),
        ]),
        K::Fence => b.all(&[(0, 2, 6, 1, FENCE), (2, 0, 2, 5, FENCE)]),
        K::FlowerBed => b.all(&[
            (0, 1, 6, 4, LEAF),
            (1, 1, 2, 2, PETAL),
            (3, 3, 2, 2, POLLEN),
        ]),
        K::Signpost | K::NoticeBoard | K::PortSign => b.all(&[
            (0, 0, 6, 4, BOARD),
            (1, 1, 4, 2, PAPER),
            (2, 4, 2, 2, WOOD_D),
        ]),
        K::Barrel => b.all(&[(1, 0, 4, 6, CASK), (1, 2, 4, 1, OUTLINE)]),
        K::CoffeeBush => b.all(&[
            (0, 0, 6, 5, COFFEE),
            (1, 1, 1, 1, CHERRY),
            (4, 2, 1, 1, CHERRY),
            (2, 3, 1, 1, CHERRY),
        ]),
        K::SackPile => b.all(&[
            (1, 0, 4, 3, JUTE),
            (0, 2, 6, 4, JUTE),
            (0, 5, 6, 1, JUTE_D),
            (2, 2, 2, 1, JUTE_D),
        ]),
        K::DryingFloor => {
            b.slab((0, 0, w, h), JUTE, BEANS);
            for y in (3..h - 1).step_by(3) {
                b.fill((1, y, w - 2, 1, BEANS_L));
            }
        }
        K::Boat => b.all(&[
            (0, 3, w, 6, HULL),
            (2, 9, w - 4, 2, CASK),
            (11, -10, 1, 13, WOOD_D),
            (12, -9, 7, 8, SAIL),
        ]),
        // Indoors.
        K::DoorInterior => {
            if o.door.as_ref().is_some_and(|d| d.link.is_some()) {
                draw_linked_door(b, (0, h), pal);
            } else {
                b.fill((1, h - 7, 4, 7, DOOR));
            }
        }
        K::DeskStudy => b.all(&[
            (0, 1, 6, 4, WOOD),
            (0, 5, 6, 1, WOOD_D),
            (2, 2, 3, 2, PAPER),
        ]),
        K::DeskComputer => b.all(&[
            (0, 1, 6, 4, WOOD),
            (0, 5, 6, 1, WOOD_D),
            (1, -1, 4, 4, METAL),
            (2, 0, 2, 2, GLASS),
        ]),
        K::TableStudy => {
            b.fill((0, 0, w, h - 1, WOOD));
            b.fill((0, h - 1, w, 1, WOOD_D));
        }
        K::ChairWood => b.all(&[(1, 1, 4, 4, CUSHION), (1, 5, 4, 1, WOOD_D)]),
        K::ChairOffice => b.all(&[(1, 1, 4, 4, METAL), (2, 5, 2, 1, OUTLINE)]),
        K::Sofa => {
            b.fill((0, 0, w, h, SOFA_D));
            b.fill((1, 2, w - 2, h - 3, SOFA));
        }
        K::Bookshelf => b.all(&[
            (0, -2, 6, 8, SHELF),
            (1, -1, 1, 2, PETAL),
            (2, -1, 2, 2, GLASS),
            (4, -1, 1, 2, POLLEN),
            (1, 2, 2, 2, LEAF_L),
            (3, 2, 2, 2, PAPER),
        ]),
        K::TvStand => b.all(&[(0, 4, 6, 2, WOOD), (0, 0, 6, 4, METAL), (1, 1, 4, 2, GLASS)]),
        K::PlantPot => b.all(&[(1, 3, 4, 3, CASK), (0, 0, 6, 3, LEAF), (1, 0, 2, 1, LEAF_L)]),
        K::FloorLamp => {
            b.all(&[(2, 2, 1, 4, IRON), (1, 5, 3, 1, IRON), (1, 0, 4, 2, SHADE)]);
            draw_lamp_light(b);
        }
        K::Rug => {
            b.slab((1, 1, w - 2, h - 2), RUG_D, RUG);
            b.slab((4, 4, w - 8, h - 8), PAPER, RUG);
        }
        // On a room's back wall, which stands over the map's first row.
        K::Blackboard => b.slab((1, -8, w - 2, 6), WOOD_D, CHALKBOARD),
        K::Window => {
            b.slab((1, -8, w - 2, 6), WOOD_D, GLASS);
            b.fill((w / 2, -8, 1, 6, WOOD_D));
        }
        K::Poster => b.all(&[(1, -8, 4, 6, PAPER), (2, -7, 2, 3, CUSHION)]),
        K::WallBanner => {
            let (cloth, trim) =
                biome.map_or((island::BANNER, island::ACCENT), |t| (t.banner, t.accent));
            b.all(&[
                (1, -8, 4, 7, cloth),
                (1, -9, 4, 1, trim),
                (2, -6, 2, 2, trim),
            ]);
        }
        // The arena: the boss stands on the dais, and the mark on the floor
        // starts the battle.
        K::Dais => {
            b.slab((0, 0, w, h), pal.ink, DAIS_D);
            b.slab((2, 1, w - 4, h - 3), DAIS_L, DAIS);
        }
        K::FloorMark => {
            b.slab((0, 0, w, h), RING, RING);
            b.slab((1, 1, w - 2, h - 2), RING, pal.minimap.stone);
        }
        K::Brazier => {
            b.fill((1, 2, 4, 4, IRON));
            b.bright((1, 0, 4, 3, FLAME));
            b.bright((2, 1, 2, 2, LIGHT_CORE));
        }
    }
}

/// A lamp's light: only by night, on top of the lamp.
fn draw_lamp_light<P: Paint>(b: &mut Brush<'_, P>) {
    if b.night {
        b.bright((1, 0, 4, 4, mini::LIGHT));
    }
}
