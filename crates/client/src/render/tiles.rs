//! Every map tile drawn by code at 32 × 32, in the Atlas RPG style. This is
//! the Rust port of the approved reference,
//! `docs/superpowers/specs/assets/cena-32x32.html` (spec 11).
//!
//! Nothing here touches the browser: the drawing goes to any `Paint`, so the
//! tests run on the host. `cache.rs` gives it a real canvas.
//!
//! How a tile is chosen and drawn:
//! 1. `key_at` looks at a map position and its four neighbours and builds a
//!    `TileKey`: everything the picture depends on.
//! 2. `draw` paints that key. Two positions with the same key look the same,
//!    so the cache draws each key once.
//! 3. `draw_extras` adds what does not fit in one tile, once, over the whole
//!    map: chimneys rising above their roofs, and barrels and pots beside
//!    the houses.

use lambdaria_shared::map::{Map, Tile, TilePos};

use super::color::Rgba;
use super::paint::Paint;
use super::palette::Palette;

/// A tile is 32 × 32 art pixels.
pub const TILE_PX: i32 = 32;

/// How many looks each floor tile has (tuft and pebble patterns). More looks
/// mean less visible repetition and more cache entries.
pub const VARIANTS: u8 = 4;

/// The same integer hash as the Atlas `hash(x, y, s)`, giving a number in
/// `0.0..1.0`. Deterministic: the same input always gives the same output,
/// on every machine and every load.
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

/// Which look (`0..VARIANTS`) a map position gets.
pub fn variant(pos: TilePos) -> u8 {
    (hash01(i32::from(pos.x), i32::from(pos.y), 0) * f64::from(VARIANTS)) as u8
}

/// The four neighbours of a tile, `None` past the map edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Neighbors {
    pub up: Option<Tile>,
    pub down: Option<Tile>,
    pub left: Option<Tile>,
    pub right: Option<Tile>,
}

/// Everything a tile's picture depends on. Used as the cache key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub tile: Tile,
    /// The floor drawn under an object (a bench on cobblestones, a tree on
    /// grass). For floors and buildings it is the tile itself.
    pub floor: Tile,
    /// `0..VARIANTS`, from `variant`.
    pub variant: u8,
    /// Whether the column and the row are odd. Roof rows and cobblestone
    /// courses are staggered, like real tiles and stones.
    pub odd_col: bool,
    pub odd_row: bool,
    /// A front wall tile that shows a window with a flower box.
    pub window: bool,
    pub near: Neighbors,
}

/// Tiles that stand up from the ground and cast a contact shadow.
fn is_tall(t: Option<Tile>) -> bool {
    matches!(
        t,
        Some(Tile::Wall | Tile::Roof | Tile::Door | Tile::ArenaGate)
    )
}

/// Tiles that are part of a building wall.
fn is_wall_like(t: Option<Tile>) -> bool {
    matches!(t, Some(Tile::Wall | Tile::Door | Tile::ArenaGate))
}

fn is_grass(t: Option<Tile>) -> bool {
    matches!(t, Some(Tile::Grass | Tile::Flowers))
}

/// Hard floors, where grass creeps in from the edges.
fn is_hard_floor(t: Tile) -> bool {
    matches!(t, Tile::Path | Tile::Cobble | Tile::Planks)
}

/// Objects drawn on top of a floor picked from their neighbours.
fn is_object(t: Tile) -> bool {
    matches!(t, Tile::Bench | Tile::Board | Tile::Tree | Tile::Lamp)
}

/// The tile at `pos` moved by `(dx, dy)`, or `None` off the map.
fn neighbor(map: &Map, pos: TilePos, dx: i32, dy: i32) -> Option<Tile> {
    let x = u16::try_from(i32::from(pos.x) + dx).ok()?;
    let y = u16::try_from(i32::from(pos.y) + dy).ok()?;
    map.tile(TilePos { x, y })
}

/// The floor under an object: the floor most of its neighbours stand on.
/// Side neighbours count twice, corners once. Grass when none is a floor.
fn floor_under(map: &Map, pos: TilePos) -> Tile {
    // Fixed order, so a tie always picks the same floor.
    const FLOORS: [Tile; 5] = [
        Tile::Cobble,
        Tile::Path,
        Tile::Grass,
        Tile::Planks,
        Tile::Sand,
    ];
    let mut votes = [0u32; 5];
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) == (0, 0) {
                continue;
            }
            let weight = if dx == 0 || dy == 0 { 2 } else { 1 };
            // Flowers are grass with flowers: they vote for grass.
            let floor = match neighbor(map, pos, dx, dy) {
                Some(Tile::Flowers) => Some(Tile::Grass),
                other => other,
            };
            // Book ch. 13 (iterators): `position` finds the index of the
            // first floor that matches, if any.
            // Book ch. 6 (`if let`): runs the block only when the `Option`
            // is `Some`, binding the index; `None` is simply skipped.
            if let Some(i) = FLOORS.iter().position(|f| Some(*f) == floor) {
                votes[i] += weight;
            }
        }
    }
    // `max_by_key` keeps the last of equal maxima, so walk the list in
    // reverse to let the first floor in `FLOORS` win ties.
    let (best, &count) = votes
        .iter()
        .enumerate()
        .rev()
        .max_by_key(|(_, n)| **n)
        .expect("FLOORS is not empty");
    if count == 0 {
        Tile::Grass
    } else {
        FLOORS[best]
    }
}

/// The key for the tile at `pos`, or `None` off the map.
pub fn key_at(map: &Map, pos: TilePos) -> Option<TileKey> {
    let tile = map.tile(pos)?;
    let near = Neighbors {
        up: neighbor(map, pos, 0, -1),
        down: neighbor(map, pos, 0, 1),
        left: neighbor(map, pos, -1, 0),
        right: neighbor(map, pos, 1, 0),
    };
    let floor = if is_object(tile) {
        floor_under(map, pos)
    } else {
        tile
    };
    // A window on every other front wall tile (the ones facing the plaza),
    // never right next to a door or the gate, as on the reference houses.
    let front_wall = tile == Tile::Wall && near.down.is_some() && !is_tall(near.down);
    let next_to_door = matches!(near.left, Some(Tile::Door | Tile::ArenaGate))
        || matches!(near.right, Some(Tile::Door | Tile::ArenaGate));
    let window = front_wall && !next_to_door && pos.x % 2 == 1;
    Some(TileKey {
        tile,
        floor,
        variant: variant(pos),
        odd_col: pos.x % 2 == 1,
        odd_row: pos.y % 2 == 1,
        window,
        near,
    })
}

/// Whether the roof tile at `pos` carries its house's chimney: one per
/// house, on the top edge of the roof, second tile from the right end.
pub fn has_chimney(map: &Map, pos: TilePos) -> bool {
    map.tile(pos) == Some(Tile::Roof)
        && neighbor(map, pos, 0, -1) != Some(Tile::Roof)
        && neighbor(map, pos, 1, 0) == Some(Tile::Roof)
        && neighbor(map, pos, 2, 0) != Some(Tile::Roof)
}

/// A small static decoration on the grass in front of a house.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decor {
    Barrel,
    /// A clay pot with a flowering plant.
    Pot,
}

/// The decoration at `pos`, if any: on some grass right below a house wall,
/// as in the reference's `enfeite(...)`.
pub fn decor_at(map: &Map, pos: TilePos) -> Option<Decor> {
    let grass = is_grass(map.tile(pos));
    let below_wall = is_wall_like(neighbor(map, pos, 0, -1));
    if !(grass && below_wall) {
        return None;
    }
    let q = hash01(i32::from(pos.x), i32::from(pos.y), 61);
    if q > 0.75 {
        Some(Decor::Barrel)
    } else if q > 0.45 {
        Some(Decor::Pot)
    } else {
        None
    }
}

/// Draws what spills over tile edges, over a map already drawn tile by
/// tile: the chimneys, which rise above their roof into the tile above, and
/// the barrels and pots. Coordinates are art pixels on the whole map.
pub fn draw_extras<P: Paint>(out: &mut P, map: &Map, pal: &Palette) {
    for y in 0..map.height() {
        for x in 0..map.width() {
            let pos = TilePos { x, y };
            let origin = (i32::from(x) * TILE_PX, i32::from(y) * TILE_PX);
            let mut at = At { out, origin };
            if has_chimney(map, pos) {
                at.chimney(pal);
            }
            match decor_at(map, pos) {
                Some(Decor::Barrel) => at.barrel(pal),
                Some(Decor::Pot) => at.pot(pal),
                None => {}
            }
        }
    }
}

/// Draws at a tile's corner on the whole map, without clipping, in the
/// 16-pixel grid of the reference (one unit is 2 × 2 art pixels).
struct At<'a, P: Paint> {
    out: &'a mut P,
    origin: (i32, i32),
}

impl<P: Paint> At<'_, P> {
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        let (ox, oy) = self.origin;
        self.out.fill_rect(ox + 2 * x, oy + 2 * y, 2 * w, 2 * h, c);
    }

    /// The brick chimney of `chamine(...)`: it stands on the roof's top
    /// edge and rises ten art pixels above it. Smoke comes out of its top
    /// (see `life.rs`).
    fn chimney(&mut self, pal: &Palette) {
        let d = pal.detail;
        self.r(9, -4, 5, 8, d.chimney);
        self.r(10, -4, 3, 7, d.chimney_lit);
        self.r(8, -5, 7, 2, d.chimney_cap);
        self.r(10, -1, 3, 1, d.chimney);
    }

    fn barrel(&mut self, pal: &Palette) {
        let d = pal.detail;
        self.r(3, 4, 7, 9, d.barrel_dark);
        self.r(4, 4, 5, 9, pal.wood);
        self.r(4, 6, 5, 1, d.barrel_hoop);
        self.r(4, 10, 5, 1, d.barrel_hoop);
        self.r(5, 5, 1, 7, d.barrel_lit);
        self.r(4, 3, 5, 1, d.barrel_lid);
    }

    fn pot(&mut self, pal: &Palette) {
        let d = pal.detail;
        self.r(9, 7, 5, 5, d.pot);
        self.r(10, 7, 3, 4, d.pot_lit);
        self.r(8, 6, 7, 1, d.pot_rim);
        self.r(10, 3, 1, 3, d.stem);
        self.r(12, 2, 1, 4, d.leaf);
        self.r(9, 4, 1, 2, d.leaf);
        self.r(11, 1, 2, 2, d.petal_red);
    }
}

/// Draws `key` into a 32 × 32 square at the origin of `out`.
// Book ch. 10 (generics with trait bounds): `P: Paint` accepts any surface;
// the compiler makes one copy of this function per surface type.
pub fn draw<P: Paint>(out: &mut P, key: &TileKey, pal: &Palette) {
    let mut b = Brush::new(out, key);
    if is_object(key.tile) {
        b.floor(key.floor, pal);
        b.contact_shadows();
        b.object(key.tile, pal);
    } else {
        b.floor(key.tile, pal);
        if is_hard_floor(key.tile) {
            b.grass_creep(pal);
        }
        if key.tile.walkable() || key.tile == Tile::Water {
            b.contact_shadows();
        }
    }
}

/// Draws with the reference's two pixel sizes: `r` works in the 16-pixel
/// grid of the Atlas tiles (each unit is 2 × 2 art pixels) and `px` adds the
/// fine 1-pixel detail of the 32 px version. Everything is clipped to the
/// tile.
struct Brush<'a, P: Paint> {
    out: &'a mut P,
    key: &'a TileKey,
    /// Moves everything down, in art pixels (lamps and trees sit a little
    /// lower so their tops stay inside the tile).
    dy: i32,
    /// Fake coordinates for the hash, one pair per variant, so each variant
    /// gets its own pattern of tufts and pebbles.
    seed: (i32, i32),
}

// Book ch. 10 (lifetimes): `'a` says the brush only borrows `out` and `key`;
// it cannot outlive either of them.
impl<'a, P: Paint> Brush<'a, P> {
    fn new(out: &'a mut P, key: &'a TileKey) -> Self {
        let v = i32::from(key.variant);
        Brush {
            out,
            key,
            dy: 0,
            seed: (16 * (5 * v + 1), 16 * (3 * v + 2)),
        }
    }

    /// A rectangle in art pixels, clipped to the tile.
    fn px(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        let y = y + self.dy;
        let (x0, y0) = (x.max(0), y.max(0));
        let (x1, y1) = ((x + w).min(TILE_PX), (y + h).min(TILE_PX));
        if x1 > x0 && y1 > y0 {
            self.out.fill_rect(x0, y0, x1 - x0, y1 - y0, c);
        }
    }

    /// A rectangle in the 16-pixel grid of the Atlas tiles.
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        self.px(2 * x, 2 * y, 2 * w, 2 * h, c);
    }

    /// The reference's `hash(X + a, Y + b, s)` for this variant.
    fn h(&self, a: i32, b: i32, s: i32) -> f64 {
        hash01(self.seed.0 + a, self.seed.1 + b, s)
    }

    /// The reference's `hash(Y, X, s)`: the same seed, swapped.
    fn hs(&self, s: i32) -> f64 {
        hash01(self.seed.1, self.seed.0, s)
    }

    /// `floor(hash * n)`, for picking a position in `0..n`.
    fn pick(q: f64, n: i32) -> i32 {
        (q * f64::from(n)) as i32
    }

    // ---------- floors ----------

    fn floor(&mut self, tile: Tile, pal: &Palette) {
        match tile {
            Tile::Grass => self.grass(pal, self.key.variant == VARIANTS - 1),
            Tile::Flowers => self.flowers(pal),
            Tile::Path => self.path(pal),
            Tile::Cobble => self.cobble(pal),
            Tile::Planks => self.dock(pal),
            Tile::Sand => self.sand(pal),
            Tile::Water => self.water(pal),
            Tile::Wall => self.wall(pal),
            Tile::Roof => self.roof(pal),
            Tile::Door => {
                self.wall(pal);
                self.door(pal);
            }
            Tile::ArenaGate => {
                self.wall(pal);
                self.gate(pal);
            }
            // Objects never come here: `draw` passes their floor instead.
            Tile::Bench | Tile::Board | Tile::Tree | Tile::Lamp => self.grass(pal, false),
        }
    }

    /// Grass with tufts, a few lighter and darker patches, the odd pebble,
    /// and fine blades on top. `lush` grass has twice the tufts.
    fn grass(&mut self, pal: &Palette, lush: bool) {
        let g = pal.region.grass;
        self.r(0, 0, 16, 16, g);
        for j in 0..4 {
            for i in 0..4 {
                let q = self.h(i * 4, j * 4, 11);
                if q < 0.2 {
                    self.r(i * 4, j * 4, 4, 4, g.shade(-0.05));
                } else if q > 0.88 {
                    self.r(i * 4, j * 4, 4, 4, g.shade(0.05));
                }
            }
        }
        let tufts = if lush { 6 } else { 3 };
        for i in 0..tufts {
            let x = 1 + Self::pick(self.h(0, 0, i + 1), 12);
            let y = 3 + Self::pick(self.hs(i + 7), 11);
            self.r(x, y, 1, 2, g.shade(-0.2));
            self.r(x + 1, y - 1, 1, 3, g.shade(-0.13));
            self.r(x + 2, y, 1, 2, g.shade(-0.2));
            self.r(x + 1, y - 1, 1, 1, g.shade(0.2));
        }
        let q = self.h(0, 0, 99);
        if q > 0.9 {
            let x = 3 + Self::pick(q, 8);
            self.r(x, 10, 3, 1, pal.detail.pebble);
            self.r(x, 9, 2, 1, pal.detail.pebble_lit);
        }
        // The 32 px detail: thin single-pixel blades.
        for i in 0..10 {
            let x = Self::pick(self.h(0, 0, i + 90), 30);
            let y = 2 + Self::pick(self.hs(i + 91), 28);
            self.px(x, y, 1, 2, g.shade(-0.2));
            self.px(x, y - 1, 1, 1, g.shade(0.22));
        }
    }

    /// Grass with small flowers: red, cream and pink, each with a stem.
    fn flowers(&mut self, pal: &Palette) {
        self.grass(pal, false);
        let g = pal.region.grass;
        let colors = [pal.region.accent, pal.light, pal.detail.petal_pink];
        let first = Self::pick(self.h(0, 0, 0), 3);
        let count = if self.key.variant == VARIANTS - 1 {
            5
        } else {
            3
        };
        for i in 0..count {
            let x = 2 + Self::pick(self.h(0, 0, i), 11);
            let y = 3 + Self::pick(self.hs(i + 3), 9);
            let petal = colors[((i + first) % 3) as usize];
            self.r(x, y + 2, 1, 3, g.shade(-0.3));
            self.r(x + 1, y + 3, 1, 1, g.shade(-0.1));
            self.r(x - 1, y, 3, 1, petal);
            self.r(x, y - 1, 1, 3, petal);
            self.r(x, y, 1, 1, pal.detail.yellow);
        }
    }

    /// Packed earth with darker patches, pebbles, and a dark rim where it
    /// meets grass.
    fn path(&mut self, pal: &Palette) {
        let a = pal.region.path;
        let (dark, edge) = (a.shade(-0.1), a.shade(-0.18));
        self.r(0, 0, 16, 16, a);
        let q = self.h(0, 0, 0);
        if q > 0.5 {
            self.r(2, 3, 4, 3, dark);
        } else {
            self.r(9, 9, 5, 3, dark);
        }
        if q > 0.75 {
            self.r(11, 2, 2, 2, dark);
        }
        let near = self.key.near;
        if is_grass(near.up) {
            self.r(0, 0, 16, 1, edge);
        }
        if is_grass(near.down) {
            self.r(0, 15, 16, 1, edge);
        }
        if is_grass(near.left) {
            self.r(0, 0, 1, 16, edge);
        }
        if is_grass(near.right) {
            self.r(15, 0, 1, 16, edge);
        }
        for i in 0..4 {
            let x = 1 + Self::pick(self.h(0, 0, i + 20), 14);
            let y = 1 + Self::pick(self.hs(i + 21), 14);
            let c = if i % 2 == 1 {
                a.shade(0.2)
            } else {
                a.shade(-0.22)
            };
            self.r(x, y, 1, 1, c);
        }
        // The 32 px detail: small stones with a lit corner.
        for i in 0..6 {
            let x = 1 + Self::pick(self.h(0, 0, i + 70), 28);
            let y = 1 + Self::pick(self.hs(i + 71), 28);
            self.px(x, y, 2, 2, a.shade(-0.18));
            self.px(x, y, 1, 1, a.shade(0.25));
        }
    }

    /// Cobblestones in staggered courses. Each stone has a lit top, a dark
    /// bottom and its own tone, and some have moss.
    fn cobble(&mut self, pal: &Palette) {
        let a = pal.wall_dark.mix(pal.region.metal, 0.35);
        let joint = a.shade(-0.34);
        self.r(0, 0, 16, 16, joint);
        let offset = if self.key.odd_row { 4 } else { 0 };
        for row in 0..2 {
            for k in -1..2 {
                let sx = k * 8 + offset + row * 4;
                let sy = row * 8;
                let (x0, x1) = ((sx + 1).max(0), (sx + 8).min(16));
                if x1 - x0 < 1 {
                    continue;
                }
                let tone = a.shade((self.h(sx, sy, 5) - 0.5) * 0.18);
                self.r(x0, sy + 1, x1 - x0, 6, tone);
                self.r(x0, sy + 1, x1 - x0, 1, tone.shade(0.2));
                self.r(x0, sy + 6, x1 - x0, 1, tone.shade(-0.18));
                if x0 == sx + 1 {
                    self.r(x0, sy + 1, 1, 1, joint);
                    self.r(x0, sy + 6, 1, 1, joint);
                }
                if x1 == sx + 8 {
                    self.r(x1 - 1, sy + 1, 1, 1, joint);
                    self.r(x1 - 1, sy + 6, 1, 1, joint);
                }
                if self.h(sx, sy, 9) > 0.72 {
                    self.r(x0 + 1, sy + 5, 2, 1, tone.mix(pal.region.nature, 0.55));
                }
            }
        }
    }

    /// Planks running out over the water.
    fn dock(&mut self, pal: &Palette) {
        let a = pal.wood;
        self.r(0, 0, 16, 16, a);
        for i in (0..16).step_by(4) {
            self.r(i, 0, 1, 16, a.shade(-0.2));
        }
        self.r(2, 1, 3, 1, a.shade(0.1));
        // The 32 px detail: a nail at each end of every plank.
        for i in 0..4 {
            self.px(8 * i + 4, 2, 1, 1, pal.ink.alpha(140));
            self.px(8 * i + 4, 29, 1, 1, pal.ink.alpha(140));
        }
    }

    /// Light sand with a few darker grains. A plain stand-in until the
    /// isometric floors are drawn.
    fn sand(&mut self, pal: &Palette) {
        let a = pal.region.ground;
        self.r(0, 0, 16, 16, a);
        for j in 0..4 {
            for i in 0..4 {
                if self.h(i * 4, j * 4, 23) > 0.7 {
                    self.r(i * 4 + 1, j * 4 + 2, 1, 1, a.shade(-0.15));
                }
            }
        }
    }

    /// Still water with a dark rim along the shore. The ripples, the foam
    /// and the sparkles move, so the layer of life draws them every frame
    /// (`life::draw_water`).
    fn water(&mut self, pal: &Palette) {
        let a = pal.region.water;
        self.r(0, 0, 16, 16, a);
        // Land is anything but water and the dock, which stands over water.
        let land = |t: Option<Tile>| matches!(t, Some(t) if t != Tile::Water && t != Tile::Planks);
        let rim = a.shade(-0.32);
        let near = self.key.near;
        if land(near.up) {
            self.r(0, 0, 16, 2, rim);
        }
        if land(near.left) {
            self.r(0, 0, 2, 16, rim);
        }
        if land(near.right) {
            self.r(14, 0, 2, 16, rim);
        }
    }

    /// Grass creeping over the edges of hard floors: short blades of grass
    /// colour on every side that touches grass.
    fn grass_creep(&mut self, pal: &Palette) {
        let g = pal.region.grass;
        let near = self.key.near;
        for i in (0..16).step_by(2) {
            if is_grass(near.up) && self.h(i, 0, 31) > 0.45 {
                let h = 1 + Self::pick(self.h(i, 0, 32), 3);
                self.r(i, 0, 1, h, g);
            }
            if is_grass(near.down) && self.h(i, 0, 33) > 0.45 {
                let h = 1 + Self::pick(self.h(i, 0, 34), 2);
                self.r(i, 16 - h, 1, h, g);
            }
            if is_grass(near.left) && self.h(0, i, 35) > 0.45 {
                let w = 1 + Self::pick(self.h(0, i, 36), 2);
                self.r(0, i, w, 1, g);
            }
            if is_grass(near.right) && self.h(0, i, 37) > 0.45 {
                let w = 1 + Self::pick(self.h(0, i, 38), 2);
                self.r(16 - w, i, w, 1, g);
            }
        }
    }

    /// The soft shadow a wall or roof casts on the ground just below it and
    /// just to its right.
    fn contact_shadows(&mut self) {
        let near = self.key.near;
        if is_tall(near.up) {
            self.r(0, 0, 16, 3, Rgba::BLACK.alpha(51));
            self.r(0, 3, 16, 2, Rgba::BLACK.alpha(20));
        }
        if is_tall(near.left) {
            self.r(0, 0, 2, 16, Rgba::BLACK.alpha(31));
        }
    }

    // ---------- buildings ----------

    /// Plaster wall with specks and a darker base. A window with a flower
    /// box on front walls (`key.window`).
    fn wall(&mut self, pal: &Palette) {
        let a = pal.region.wall;
        let near = self.key.near;
        let outside = |t: Option<Tile>| !is_wall_like(t) && t != Some(Tile::Roof);
        self.r(0, 0, 16, 16, a);
        if self.key.window {
            self.window(pal);
        } else {
            for i in 0..8 {
                let x = Self::pick(self.h(0, 0, i + 20), 30);
                let y = Self::pick(self.hs(i + 21), 26);
                self.px(x, y, 2, 1, a.shade(-0.07));
            }
            self.px(0, 28, 32, 2, a.shade(-0.18));
        }
        if outside(near.down) {
            self.r(0, 13, 16, 3, pal.wall_dark);
            self.r(0, 15, 16, 1, pal.ink);
        }
        if outside(near.left) {
            self.r(0, 0, 2, 16, pal.ink);
        }
        if outside(near.right) {
            self.r(14, 0, 2, 16, pal.ink);
        }
    }

    /// A four-pane window with shutters and a flower box under it.
    fn window(&mut self, pal: &Palette) {
        let frame = pal.region.metal.shade(-0.1);
        let glass = pal.region.water.shade(0.15);
        self.r(3, 3, 10, 8, frame);
        self.r(4, 4, 8, 6, glass);
        self.r(4, 4, 3, 2, glass.shade(0.5));
        self.r(7, 4, 1, 6, frame);
        self.r(4, 6, 8, 1, frame);
        self.r(4, 4, 1, 6, Rgba::BLACK.alpha(31));
        self.r(8, 4, 1, 1, Rgba::WHITE.alpha(178));
        self.r(9, 5, 1, 1, Rgba::WHITE.alpha(128));
        self.r(3, 11, 10, 1, pal.region.wall.shade(0.15));
        self.r(3, 12, 10, 1, Rgba::BLACK.alpha(38));
        // The 32 px detail: shutters and the flower box.
        let d = pal.detail;
        let (shutter, hinge) = (d.shutter, d.hinge);
        self.px(8, 8, 3, 12, shutter);
        self.px(21, 8, 3, 12, shutter);
        self.px(8, 8, 3, 1, hinge);
        self.px(21, 8, 3, 1, hinge);
        self.px(7, 21, 18, 3, d.flower_box);
        let petals = [d.petal_red, d.yellow, d.petal_pink];
        for (i, petal) in (0..5).zip(petals.iter().cycle()) {
            self.px(8 + i * 3, 19, 2, 2, *petal);
            self.px(9 + i * 3, 20, 1, 1, d.stem);
        }
    }

    /// Roof tiles drawn one by one in staggered rows, with an eave shadow at
    /// the edges. The chimney is drawn over the map later (`draw_extras`),
    /// so it can rise above the roof.
    fn roof(&mut self, pal: &Palette) {
        let a = pal.region.roof;
        let near = self.key.near;
        let (dark, lit) = (a.shade(-0.2), a.shade(0.18));
        self.r(0, 0, 16, 16, a);
        let y0 = if self.key.odd_row { 2 } else { 0 };
        for i in (0..16).step_by(4) {
            self.r(0, i + y0, 16, 1, dark);
            let x = if (i / 4 + i32::from(self.key.odd_col)) % 2 == 1 {
                3
            } else {
                9
            };
            self.r(x, i + y0 + 1, 1, 3, dark);
        }
        for i in (1..16).step_by(4) {
            self.r(2, i + y0, 12, 1, Rgba::WHITE.alpha(20));
        }
        let q = self.h(0, 0, 0);
        if q > 0.82 {
            self.r(3 + Self::pick(q, 8), 6, 2, 1, a.mix(pal.region.nature, 0.5));
        }
        // The 32 px detail: each roof tile with its own lit top and dark side.
        for row in (0..32).step_by(8) {
            for x in ((row / 8) % 2 * 4..32).step_by(8) {
                self.px(x, row + 1, 1, 6, a.shade(-0.25));
                self.px(x + 1, row + 1, 5, 1, a.shade(0.2));
            }
        }
        let outside = |t: Option<Tile>| t != Some(Tile::Roof);
        if outside(near.up) {
            self.r(0, 0, 16, 2, pal.ink);
            self.r(0, 2, 16, 1, lit);
        }
        if outside(near.left) {
            self.r(0, 0, 2, 16, pal.ink);
        }
        if outside(near.right) {
            self.r(14, 0, 2, 16, pal.ink);
        }
        if outside(near.down) {
            let over_wall = is_wall_like(near.down);
            self.r(0, 14, 16, 2, if over_wall { dark } else { pal.ink });
        }
    }

    /// A plank door with a knob and a step, set into the wall.
    fn door(&mut self, pal: &Palette) {
        let d = pal.wood;
        self.r(3, 1, 10, 15, pal.ink);
        self.r(4, 2, 8, 14, d);
        self.r(5, 3, 6, 1, d.shade(0.15));
        self.r(5, 9, 6, 1, d.shade(-0.2));
        self.r(10, 9, 1, 2, pal.light);
        self.r(2, 15, 12, 1, pal.region.ground.shade(-0.25));
        // The 32 px detail: the planks, a brass knob and the step.
        for i in 0..4 {
            self.px(10 + i * 4, 5, 1, 26, d.shade(-0.25));
        }
        self.px(20, 18, 2, 2, pal.detail.yellow);
        self.px(6, 30, 20, 2, pal.region.ground.shade(-0.15));
    }

    /// The closed iron gate of the Duel Arena (decoration in M1).
    fn gate(&mut self, pal: &Palette) {
        let a = pal.region.metal.shade(-0.1);
        let (dark, lit) = (a.shade(-0.35), a.shade(0.3));
        self.r(0, 1, 16, 2, a);
        self.r(0, 13, 16, 2, a);
        self.r(0, 1, 16, 1, lit);
        for i in (1..16).step_by(3) {
            self.r(i, 1, 1, 14, if i % 2 == 1 { a } else { dark });
        }
        self.r(6, 6, 4, 4, pal.light);
        self.r(7, 7, 2, 2, pal.ink);
        self.r(7, 9, 2, 1, pal.ink);
    }

    // ---------- objects ----------

    fn object(&mut self, tile: Tile, pal: &Palette) {
        match tile {
            Tile::Bench => self.bench(pal),
            Tile::Board => self.board(pal),
            Tile::Tree => self.tree(pal),
            Tile::Lamp => self.lamp(pal),
            _ => {}
        }
    }

    fn bench(&mut self, pal: &Palette) {
        let a = pal.wood;
        self.r(1, 12, 14, 3, Rgba::BLACK.alpha(46));
        self.r(1, 5, 14, 3, a);
        self.r(1, 9, 14, 2, a);
        self.r(1, 5, 14, 1, a.shade(0.18));
        self.r(2, 11, 2, 3, a.shade(-0.3));
        self.r(12, 11, 2, 3, a.shade(-0.3));
    }

    /// The notice board, with lines of writing and a red pin.
    fn board(&mut self, pal: &Palette) {
        let a = pal.wood;
        let (lit, dark) = (a.shade(0.25), a.shade(-0.35));
        self.r(4, 14, 8, 2, Rgba::BLACK.alpha(46));
        self.r(7, 9, 2, 6, dark);
        self.r(1, 2, 14, 8, dark);
        self.r(2, 3, 12, 6, lit);
        self.r(4, 4, 8, 1, dark);
        self.r(4, 6, 6, 1, dark);
        self.r(11, 6, 2, 1, pal.region.accent);
    }

    /// A round tree with an outline, light from above, and sometimes fruit.
    fn tree(&mut self, pal: &Palette) {
        let n = pal.region.nature;
        let (hi, mid, lo, outline) = (n.shade(0.32), n.shade(0.12), n.shade(-0.25), n.shade(-0.58));
        let trunk = pal.wood.shade(-0.15);
        self.dy = 2;
        self.r(2, 13, 13, 3, Rgba::BLACK.alpha(56));
        self.r(4, 12, 9, 1, Rgba::BLACK.alpha(56));
        self.r(6, 10, 4, 6, outline);
        self.r(7, 10, 2, 6, trunk);
        self.r(7, 12, 1, 2, trunk.shade(0.25));
        const ROWS: [(i32, i32); 11] = [
            (5, 11),
            (3, 13),
            (2, 14),
            (1, 15),
            (1, 15),
            (1, 15),
            (1, 15),
            (1, 15),
            (2, 14),
            (2, 14),
            (4, 12),
        ];
        // Book ch. 13 (iterators): `zip` pairs each row of the crown with
        // its y, so the loop needs no index arithmetic.
        for (y, &(a0, a1)) in (0..).zip(ROWS.iter()) {
            self.r(a0 - 1, y, a1 - a0 + 2, 1, outline);
            let c = if y < 3 {
                mid
            } else if y > 7 {
                lo
            } else {
                n
            };
            self.r(a0, y, a1 - a0, 1, c);
        }
        self.r(5, -1, 6, 1, outline);
        for (x, y, w, h) in [
            (4, 2, 3, 2),
            (6, 1, 2, 1),
            (3, 4, 2, 2),
            (9, 3, 2, 1),
            (10, 5, 2, 2),
        ] {
            self.r(x, y, w, h, hi);
        }
        for i in 0..7 {
            let q = self.h(0, 0, i + 40);
            let x = 2 + Self::pick(q, 11);
            let y = 2 + Self::pick(self.hs(i + 41), 8);
            self.r(x, y, 1, 1, if q > 0.5 { lo } else { hi });
        }
        if self.h(0, 0, 0) > 0.7 {
            let fruit = pal.region.accent;
            self.r(5, 6, 2, 2, fruit);
            self.r(5, 6, 1, 1, fruit.shade(0.5));
            self.r(10, 4, 2, 2, fruit);
        }
        // The 32 px detail: single leaves catching the light or in shade.
        for i in 0..14 {
            let x = 4 + Self::pick(self.h(0, 0, i + 300), 24);
            let y = 2 + Self::pick(self.hs(i + 301), 16);
            self.px(
                x,
                y,
                2,
                1,
                if i % 3 == 0 {
                    n.shade(-0.3)
                } else {
                    n.shade(0.38)
                },
            );
        }
        self.dy = 0;
    }

    /// A street lamp. Its glass glows a little by day; the night light comes
    /// with the layer of life (Task 8).
    fn lamp(&mut self, pal: &Palette) {
        let m = pal.region.metal.shade(-0.2);
        let ink = pal.ink;
        self.dy = 4;
        self.r(4, 14, 9, 2, Rgba::BLACK.alpha(56));
        self.r(6, 5, 4, 10, ink);
        self.r(7, 5, 2, 10, m);
        self.r(7, 6, 1, 8, m.shade(0.3));
        self.r(5, 13, 6, 3, ink);
        self.r(6, 13, 4, 2, m);
        self.r(4, 0, 8, 7, ink);
        self.r(5, 1, 6, 5, m);
        self.r(6, 2, 4, 3, pal.detail.lamp_glow.mix(pal.light, 0.85));
        self.r(6, 2, 1, 1, Rgba::WHITE);
        self.r(3, -1, 10, 1, ink);
        self.r(7, -2, 2, 1, ink);
        self.dy = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use crate::render::stand_in::display_map;
    use lambdaria_shared::map::{plaza, spawn_of};

    /// The plaza as drawn: objects shown as M1 tiles.
    fn shown() -> Map {
        display_map(plaza())
    }
    use std::collections::HashSet;

    fn plaza_keys() -> Vec<TileKey> {
        let map = &shown();
        let mut keys = Vec::new();
        for y in 0..map.height() {
            for x in 0..map.width() {
                keys.push(key_at(map, TilePos { x, y }).expect("inside the map"));
            }
        }
        keys
    }

    #[test]
    fn tile_variant_is_deterministic() {
        let map = &shown();
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos { x, y };
                let v = variant(pos);
                assert!(v < VARIANTS);
                assert_eq!(v, variant(pos), "{pos:?}");
                assert_eq!(key_at(map, pos), key_at(map, pos), "{pos:?}");
            }
        }
        // And it really varies: every variant shows up on the plaza.
        let seen: HashSet<u8> = plaza_keys().iter().map(|k| k.variant).collect();
        assert_eq!(seen.len(), usize::from(VARIANTS));
    }

    #[test]
    fn hash_is_in_unit_range_and_stable() {
        for (x, y, s) in [(0, 0, 0), (-5, 7, 3), (i32::MAX, i32::MIN, 99)] {
            let h = hash01(x, y, s);
            assert!((0.0..1.0).contains(&h));
            assert_eq!(h, hash01(x, y, s));
        }
        assert_ne!(hash01(1, 2, 3), hash01(2, 1, 3));
    }

    #[test]
    fn every_plaza_tile_covers_its_square_first() {
        // The first rectangle of every tile is the opaque full square, so no
        // old pixels show through when it is drawn into the cache.
        let pal = Palette::plaza();
        for key in plaza_keys() {
            let mut rec = Recorder::default();
            draw(&mut rec, &key, &pal);
            let first = rec.rects[0];
            assert_eq!(
                (first.x, first.y, first.w, first.h),
                (0, 0, 32, 32),
                "{key:?}"
            );
            assert_eq!(first.color.a, 255, "{key:?}");
            for r in &rec.rects {
                assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= 32 && r.y + r.h <= 32);
            }
        }
    }

    #[test]
    fn plaza_has_windows_doors_and_shadows() {
        let keys = plaza_keys();
        assert!(keys.iter().any(|k| k.window), "a front wall with a window");
        assert!(keys.iter().any(|k| k.tile == Tile::Door));
        // Contact shadow: a walkable tile right under a wall.
        assert!(keys.iter().any(|k| k.tile.walkable() && is_tall(k.near.up)));
    }

    #[test]
    fn windows_only_on_front_walls_away_from_doors() {
        for k in plaza_keys().iter().filter(|k| k.window) {
            assert_eq!(k.tile, Tile::Wall);
            assert!(!is_tall(k.near.down), "{k:?}");
            assert_ne!(k.near.left, Some(Tile::Door));
            assert_ne!(k.near.right, Some(Tile::Door));
        }
    }

    #[test]
    fn objects_stand_on_the_floor_around_them() {
        let map = &shown();
        // The benches of the plaza stand on cobblestones, and every tree
        // (and every fence, shown as a hedge) on a floor picked from its
        // neighbours.
        let keys = plaza_keys();
        assert!(
            keys.iter()
                .filter(|k| k.tile == Tile::Bench)
                .all(|k| k.floor == Tile::Cobble)
        );
        for k in keys.iter().filter(|k| k.tile == Tile::Tree) {
            assert!(k.floor.walkable() && !is_object(k.floor), "{k:?}");
        }
        // Floors stand on themselves.
        let spawn = key_at(map, spawn_of(map)).expect("spawn is on the map");
        assert_eq!(spawn.floor, spawn.tile);
    }

    #[test]
    fn chimneys_rise_above_their_roof() {
        let map = &shown();
        let pal = Palette::plaza();
        let mut chimneys = 0;
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos { x, y };
                if !has_chimney(map, pos) {
                    continue;
                }
                chimneys += 1;
                // The tile above is open sky over the roof, not more roof.
                assert_ne!(neighbor(map, pos, 0, -1), Some(Tile::Roof));
                let mut rec = Recorder::default();
                At {
                    out: &mut rec,
                    origin: (0, 0),
                }
                .chimney(&pal);
                let top = rec.rects.iter().map(|r| r.y).min().expect("drawn");
                assert_eq!(top, -10, "ten art pixels above the roof edge");
            }
        }
        assert_eq!(chimneys, 7, "one per building");
    }

    #[test]
    fn barrels_and_pots_stand_by_the_houses() {
        let map = &shown();
        let mut found = Vec::new();
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos { x, y };
                if let Some(d) = decor_at(map, pos) {
                    assert!(is_grass(map.tile(pos)));
                    assert!(is_wall_like(neighbor(map, pos, 0, -1)), "{pos:?}");
                    found.push(d);
                }
            }
        }
        // The plaza's buildings have a porch row in front of their walls
        // (ADR 019), so there may be none there; a long wall over grass
        // shows both kinds.
        let row = "W".repeat(40);
        let text = format!(
            "legend\n. grass\n@ grass spawn\nW wall\nmap\n{row}\n@{}\n",
            ".".repeat(39)
        );
        let wall = Map::parse(&text).unwrap();
        let decor: Vec<Decor> = (0..40)
            .filter_map(|x| decor_at(&wall, TilePos { x, y: 1 }))
            .collect();
        assert!(decor.contains(&Decor::Barrel));
        assert!(decor.contains(&Decor::Pot));
        // Drawn into the map once: all inside the map.
        let mut rec = Recorder::default();
        draw_extras(&mut rec, map, &Palette::plaza());
        let (w, h) = (i32::from(map.width()) * 32, i32::from(map.height()) * 32);
        assert!(
            rec.rects
                .iter()
                .all(|r| r.x >= 0 && r.y >= 0 && r.x + r.w <= w && r.y + r.h <= h)
        );
    }

    #[test]
    fn same_key_same_picture() {
        let pal = Palette::plaza();
        let key = plaza_keys()[0];
        let (mut a, mut b) = (Recorder::default(), Recorder::default());
        draw(&mut a, &key, &pal);
        draw(&mut b, &key, &pal);
        assert_eq!(a.rects, b.rects);
    }

    /// Writes the whole plaza as a picture (PPM, a plain image format) to
    /// `target/plaza.ppm`, for comparing with the reference in a review.
    /// The browser only ever shows part of the map, so this is the one way
    /// to see it all at once.
    ///   cargo test -p lambdaria-client write_plaza_picture -- --ignored
    #[test]
    #[ignore = "writes target/plaza.ppm; run it only for a visual review"]
    fn write_plaza_picture() {
        let map = &shown();
        let pal = Palette::plaza();
        let (w, h) = (
            usize::from(map.width()) * 32,
            usize::from(map.height()) * 32,
        );
        let mut pixels = vec![[0u8; 3]; w * h];
        for y in 0..map.height() {
            for x in 0..map.width() {
                let key = key_at(map, TilePos { x, y }).expect("inside the map");
                let mut rec = Recorder::default();
                draw(&mut rec, &key, &pal);
                let (ox, oy) = (usize::from(x) * 32, usize::from(y) * 32);
                for r in rec.rects {
                    let alpha = f64::from(r.color.a) / 255.0;
                    let src = [r.color.r, r.color.g, r.color.b];
                    for py in r.y..r.y + r.h {
                        for px in r.x..r.x + r.w {
                            let i = (oy + py as usize) * w + ox + px as usize;
                            for c in 0..3 {
                                let old = f64::from(pixels[i][c]);
                                let new = f64::from(src[c]);
                                pixels[i][c] = (old + (new - old) * alpha).round() as u8;
                            }
                        }
                    }
                }
            }
        }
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        out.extend(pixels.iter().flatten());
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/plaza.ppm");
        std::fs::write(path, out).expect("write plaza.ppm");
    }
}
