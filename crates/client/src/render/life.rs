//! The layer of life (spec 11), on the isometric map: butterflies over
//! the flower beds, leaves falling from the trees, a fish jumping in the
//! lake, birds crossing the sky with their shadows on the ground, cloud
//! shadows, moving water and the night's halos. Everything is placed in
//! world pixels, the same as the tiles and the objects.
//!
//! The chimney smoke and the fountain's jets belong to their objects
//! (`solid.rs`, `props.rs`), so they are drawn in depth order with them;
//! the swaying trees are their cached pictures blitted in two slices
//! (`scene.rs`, `props::sway_split`), the canopy moved by `sway`.
//!
//! Nothing here touches the browser. `Life` decides what lives where and
//! when; the `draw_*` functions paint it on any `Paint`. Only what is in
//! the view is spawned and drawn.
//!
//! - `pool`: the particles, their fixed pool and the seeded generator.
//! - `night`: the night from the hour, its shade and lights, and the
//!   easing curves.
//! - `top`: the same layer on the top-down map of M1.6 (`?view=topdown`):
//!   smoke, swaying trees, the fountain, water glints, butterflies by day
//!   and fireflies at night, and the fade between the day and night
//!   pictures. Its butterflies and fireflies live in the same `Life`.

// Book ch. 7 (modules): `life.rs` with a `life/` folder next to it makes
// `pool`, `night` and `top` submodules of `life`.
pub mod night;
pub mod pool;
pub mod top;

use std::f64::consts::{PI, TAU};

use lambdaria_shared::map::{Map, ObjectKind, TilePos};

use self::night::fade_in_out;
use self::pool::{Kind, Particle, Pool, Rng};
use super::color::Rgba;
use super::iso::{self, Origin, Rect, TILE_H};
use super::paint::Paint;
use super::palette::Palette;
use super::solid::Wall;
use super::tiles::{self, Floor, TILE_PX, hash01};

/// The ground point of tile `(x, y)`: the middle of its diamond.
fn centre(origin: Origin, (x, y): (i32, i32)) -> (i32, i32) {
    let (cx, cy) = iso::tile_to_screen(origin, (x, y));
    (cx, cy + TILE_H / 2)
}

/// Whether the point `(x, y)` is in `view` or within `margin` pixels of it.
fn near(view: &Rect, (x, y): (i32, i32), margin: i32) -> bool {
    x > view.x - margin
        && x < view.x + view.w + margin
        && y > view.y - margin
        && y < view.y + view.h + margin
}

/// A water tile: its diamond's top corner in world pixels, whether it is
/// deep, and whether it touches land.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Water {
    pub at: (i32, i32),
    pub deep: bool,
    pub shore: bool,
    /// Its tile, for the hashes that place its ripples and sparkle.
    tile: (i32, i32),
}

/// Where the life on the map comes from, in world pixels. Found once from
/// the map; each frame only reads them.
#[derive(Debug, Clone, Default)]
pub struct Anchors {
    /// The ground points of the flower beds and flower tiles.
    pub flowers: Vec<(i32, i32)>,
    /// The ground points under the broadleaf trees (pines drop no leaves).
    pub trees: Vec<(i32, i32)>,
    pub water: Vec<Water>,
}

impl Anchors {
    /// The anchors of the top-down map, in its world pixels (tile `(x, y)`
    /// is the 32 × 32 square at `(32·x, 32·y)`): butterflies come from the
    /// flower beds, fireflies from the flower beds and every tree. The
    /// top-down water has its own glints (`top::Pond`).
    pub fn top_down(map: &Map) -> Anchors {
        let mut a = Anchors::default();
        for o in map.objects() {
            let (x, y) =
                super::topdown::tile_to_world((i32::from(o.origin.x), i32::from(o.origin.y)));
            match o.kind {
                // Over the middle of the bed.
                ObjectKind::FlowerBed => a.flowers.push((x + 16, y + 12)),
                // Around the canopy.
                ObjectKind::Tree => a.trees.push((x + 16, y)),
                _ => {}
            }
        }
        a
    }

    pub fn new(map: &Map, origin: Origin) -> Anchors {
        let mut a = Anchors::default();
        for y in 0..map.height() {
            for x in 0..map.width() {
                let at = (i32::from(x), i32::from(y));
                match tiles::floor_at(map, TilePos { x, y }, false) {
                    Some(Floor::Grass { flowers: true }) => a.flowers.push(centre(origin, at)),
                    Some(Floor::Water { deep, shore }) => a.water.push(Water {
                        at: iso::tile_to_screen(origin, at),
                        deep,
                        shore: shore.up || shore.left || shore.right || shore.down,
                        tile: at,
                    }),
                    _ => {}
                }
            }
        }
        // Butterflies come from the flower beds, leaves from the trees.
        for o in map.objects() {
            let at = centre(origin, (i32::from(o.origin.x), i32::from(o.origin.y)));
            match o.kind {
                ObjectKind::FlowerBed => a.flowers.push(at),
                ObjectKind::Tree if o.variant.as_deref() != Some("pine") => a.trees.push(at),
                _ => {}
            }
        }
        a
    }
}

/// When a kind may spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    Always,
    /// While the night is less than half way in.
    Day,
    /// From half way into the night.
    Night,
}

impl When {
    /// Whether a rule with this `When` spawns at night factor `night`.
    fn allows(self, night: f64) -> bool {
        match self {
            When::Always => true,
            When::Day => night < 0.5,
            When::Night => night >= 0.5,
        }
    }
}

/// How often each kind spawns and how many of it may live at once. The
/// quotas of each rule set stay well under the pool's 40.
struct Rule {
    kind: Kind,
    quota: usize,
    /// The wait before the next spawn, in milliseconds, picked in this
    /// range.
    every_ms: (f64, f64),
    when: When,
}

/// The most rules a set may have.
const MAX_RULES: usize = 4;

/// The isometric map's life; the quotas add up to 16.
const RULES: [Rule; 4] = [
    Rule {
        kind: Kind::Butterfly,
        quota: 5,
        every_ms: (900.0, 2000.0),
        when: When::Always,
    },
    Rule {
        kind: Kind::Leaf,
        quota: 6,
        every_ms: (500.0, 1100.0),
        when: When::Always,
    },
    Rule {
        kind: Kind::Fish,
        quota: 2,
        every_ms: (1500.0, 4000.0),
        when: When::Always,
    },
    Rule {
        kind: Kind::Bird,
        quota: 3,
        every_ms: (2500.0, 7000.0),
        when: When::Always,
    },
];

/// The top-down map's life (spec 11): butterflies by day, fireflies at
/// night.
const TOP_RULES: [Rule; 2] = [
    Rule {
        kind: Kind::Butterfly,
        quota: 6,
        every_ms: (700.0, 1600.0),
        when: When::Day,
    },
    Rule {
        kind: Kind::Firefly,
        quota: 12,
        every_ms: (250.0, 700.0),
        when: When::Night,
    },
];

/// Birds cross the screen at this speed, in world pixels per millisecond.
const BIRD_SPEED: f64 = 0.066;
/// How far below a bird its shadow falls on the ground, in pixels.
const BIRD_SHADOW_DROP: f64 = 72.0;
/// The middle of a broadleaf canopy, above the tree's ground point
/// (`props::tree`).
const CANOPY_UP: f64 = 54.0;
/// Cloud shadows drift at this speed, in top-down pixels per millisecond.
const CLOUD_SPEED: f64 = 0.028;
/// How many cloud shadows cross the map.
pub const CLOUDS: usize = 3;
/// Particles are spawned only at anchors this close to the view, in world
/// pixels.
const SPAWN_MARGIN: i32 = 64;

/// The living part of the scene: its particles, where they come from, and
/// the generator that decides the rest.
pub struct Life {
    pool: Pool,
    rng: Rng,
    anchors: Anchors,
    /// What spawns, how often and when.
    rules: &'static [Rule],
    /// When each rule spawns next, in milliseconds.
    next_ms: [f64; MAX_RULES],
}

impl Life {
    pub fn new(map: &Map, origin: Origin, seed: u64) -> Life {
        Life {
            pool: Pool::new(),
            rng: Rng::new(seed),
            anchors: Anchors::new(map, origin),
            rules: &RULES,
            next_ms: [0.0; MAX_RULES],
        }
    }

    /// The life of the top-down map: butterflies by day and fireflies at
    /// night, in its world pixels.
    pub fn top_down(map: &Map, seed: u64) -> Life {
        Life {
            pool: Pool::new(),
            rng: Rng::new(seed),
            anchors: Anchors::top_down(map),
            rules: &TOP_RULES,
            next_ms: [0.0; MAX_RULES],
        }
    }

    pub fn anchors(&self) -> &Anchors {
        &self.anchors
    }

    pub fn particles(&self) -> impl Iterator<Item = &Particle> {
        self.pool.iter()
    }

    #[cfg(test)]
    pub fn pool(&self) -> &Pool {
        &self.pool
    }

    /// Drops the particles whose life is over and spawns the ones due at
    /// `now` near `view` (world pixels). Allocates nothing.
    pub fn tick(&mut self, now: f64, view: &Rect) {
        self.tick_at(now, view, 0.0);
    }

    /// `tick` at night factor `night` (`night::night_factor`), so the rules
    /// that only run by day or by night know which it is.
    pub fn tick_at(&mut self, now: f64, view: &Rect, night: f64) {
        self.pool.expire(now);
        // The rules are `'static`: copying the reference out of `self`
        // leaves `self` free to change inside the loop.
        let rules = self.rules;
        for (i, rule) in rules.iter().enumerate() {
            if now < self.next_ms[i] || !rule.when.allows(night) {
                continue;
            }
            self.next_ms[i] = now + self.rng.range(rule.every_ms.0, rule.every_ms.1);
            if self.pool.count(rule.kind) < rule.quota {
                self.spawn_one(rule.kind, now, view);
            }
        }
    }

    fn spawn_one(&mut self, kind: Kind, now: f64, view: &Rect) {
        let a = &self.anchors;
        let (at, life_ms) = match kind {
            Kind::Butterfly => (
                pick(&mut self.rng, a.flowers.iter().copied(), view),
                self.rng.range(9000.0, 15000.0),
            ),
            Kind::Leaf => (
                pick(&mut self.rng, a.trees.iter().copied(), view),
                self.rng.range(2600.0, 3200.0),
            ),
            // Fireflies drift a little way off a tree or a flower bed.
            Kind::Firefly => {
                let around = a.trees.iter().chain(&a.flowers).copied();
                let at = pick(&mut self.rng, around, view).map(|(x, y)| {
                    let dx = self.rng.range(-20.0, 20.0) as i32;
                    let dy = self.rng.range(-8.0, 24.0) as i32;
                    (x + dx, y + dy)
                });
                (at, self.rng.range(6000.0, 10000.0))
            }
            // Fish jump in open water, away from the shore foam.
            Kind::Fish => {
                let open = a
                    .water
                    .iter()
                    .filter(|w| !w.shore)
                    .map(|w| (w.at.0, w.at.1 + TILE_H / 2));
                (pick(&mut self.rng, open, view), 700.0)
            }
            Kind::Bird => {
                // In from the left edge of the view, at some height in its
                // upper part, across to the right edge.
                let low = f64::from((view.h / 2).max(48));
                let p = Particle {
                    kind,
                    x: f64::from(view.x - 24),
                    y: f64::from(view.y) + self.rng.range(24.0, low),
                    born_ms: now,
                    life_ms: f64::from(view.w + 48) / BIRD_SPEED,
                    var: self.rng.unit(),
                };
                self.pool.spawn(p);
                return;
            }
        };
        if let Some((x, y)) = at {
            let p = Particle {
                kind,
                x: f64::from(x),
                y: f64::from(y),
                born_ms: now,
                life_ms,
                var: self.rng.unit(),
            };
            self.pool.spawn(p);
        }
    }
}

/// A random point among `points` that is near the view, if any.
// Book ch. 13 (iterators): `impl Iterator + Clone` lets the function walk
// the same filtered list twice, once to count and once to pick, without
// collecting it into a new vector.
fn pick(
    rng: &mut Rng,
    points: impl Iterator<Item = (i32, i32)> + Clone,
    view: &Rect,
) -> Option<(i32, i32)> {
    let mut seen = points.filter(|p| near(view, *p, SPAWN_MARGIN));
    let n = seen.clone().count();
    if n == 0 {
        return None;
    }
    seen.nth(rng.below(n))
}

/// Draws an `(x, y, w, h)` rectangle in world pixels from floats, rounded
/// to whole pixels so everything stays on the pixel grid.
fn rect<P: Paint>(out: &mut P, x: f64, y: f64, w: i32, h: i32, c: Rgba) {
    out.fill_rect(x.round() as i32, y.round() as i32, w, h, c);
}

/// What lies on the ground and the water, drawn before the objects and
/// players: the jumping fish and the birds' shadows. `view` culls them.
pub fn draw_low<P: Paint>(out: &mut P, life: &Life, view: &Rect, now: f64, pal: &Palette) {
    let c = &pal.life;
    for p in life.particles() {
        match p.kind {
            Kind::Fish if near(view, (p.x as i32, p.y as i32), 32) => {
                out.set_alpha(1.0);
                let a = p.age(now);
                // Book ch. 3 (arithmetic): an arc, `sin` of half a turn
                // goes 0 → 1 → 0 as the fish leaps up and falls back.
                let x = p.x - 10.0 + a * 20.0;
                let y = p.y - (a * PI).sin() * 14.0;
                rect(out, x, y, 5, 3, c.fish);
                rect(out, x - 2.0, y - 1.0, 2, 2, c.fish);
                if a > 0.85 {
                    rect(out, p.x + 8.0, p.y, 2, 1, c.sparkle);
                    rect(out, p.x + 12.0, p.y - 1.0, 2, 1, c.sparkle);
                }
            }
            Kind::Bird => {
                let (x, y, _) = bird(p, now);
                let (sx, sy) = (x + 10.0, y + BIRD_SHADOW_DROP);
                if near(view, (sx as i32, sy as i32), 16) {
                    out.set_alpha(1.0);
                    rect(out, sx - 5.0, sy, 10, 2, c.bird_shadow);
                }
            }
            _ => {}
        }
    }
    out.set_alpha(1.0);
}

/// Where a bird is at `now`, and whether its wings are up.
fn bird(p: &Particle, now: f64) -> (f64, f64, bool) {
    let x = p.x + (now - p.born_ms) * BIRD_SPEED;
    let y = p.y + (now / 500.0 + p.var * TAU).sin() * 6.0;
    let up = (now / 160.0 + p.var * 10.0) as i64 % 2 == 1;
    (x, y, up)
}

/// A bird's wings as a V, seen from below and a little behind, in
/// `(dx, dy)` steps from its body; each step is a 2 × 1 stroke mirrored
/// on both sides. Wings up: a deep V. Wings down: a flat, open one.
const WINGS_UP: [(i32, i32); 4] = [(1, -1), (3, -2), (5, -3), (7, -4)];
const WINGS_DOWN: [(i32, i32); 4] = [(1, -1), (3, -1), (5, -1), (7, 0)];

/// What flies or falls above everything, drawn over the objects and the
/// players: falling leaves, butterflies and the birds.
pub fn draw_high<P: Paint>(out: &mut P, life: &Life, view: &Rect, now: f64, pal: &Palette) {
    let c = &pal.life;
    for p in life.particles() {
        let a = p.age(now);
        let ph = p.var * TAU;
        match p.kind {
            Kind::Leaf => {
                // From the canopy down to the ground under it.
                let x = p.x - 12.0 + p.var * 24.0 + (a * 9.0 + ph).sin() * 6.0;
                let y = p.y - CANOPY_UP + a * CANOPY_UP;
                if near(view, (x as i32, y as i32), 8) {
                    out.set_alpha(fade_in_out(a, 0.05, 0.15));
                    rect(out, x, y, 3, 2, c.leaves[usize::from(p.var < 0.5)]);
                }
            }
            Kind::Butterfly => {
                let x = p.x + (now / 700.0 + ph).sin() * 20.0;
                let y = p.y - 16.0 + (now / 430.0 + ph).sin() * 8.0;
                if near(view, (x as i32, y as i32), 8) {
                    out.set_alpha(fade_in_out(a, 0.1, 0.1));
                    let open = (now / 120.0 + p.var * 10.0) as i64 % 2 == 1;
                    let wing = if open { 3 } else { 1 };
                    let color = c.wings[(p.var * 3.0) as usize % 3];
                    rect(out, x - f64::from(wing), y, wing, 3, color);
                    rect(out, x + 1.0, y, wing, 3, color);
                    rect(out, x, y, 1, 3, pal.ink);
                }
            }
            Kind::Bird => {
                let (x, y, up) = bird(p, now);
                if near(view, (x as i32, y as i32), 16) {
                    out.set_alpha(1.0);
                    let (x, y) = (x.round() as i32, y.round() as i32);
                    out.fill_rect(x - 1, y, 2, 2, c.bird);
                    let wings = if up { &WINGS_UP } else { &WINGS_DOWN };
                    for &(dx, dy) in wings {
                        out.fill_rect(x + dx, y + dy, 2, 1, c.bird);
                        out.fill_rect(x - dx - 2, y + dy, 2, 1, c.bird);
                    }
                }
            }
            // Fireflies only fly on the top-down map (`top.rs`).
            Kind::Fish | Kind::Firefly => {}
        }
    }
    out.set_alpha(1.0);
}

/// The moving part of the water in `view`: short ripples that drift
/// across each diamond, and the odd sparkle. The still water, its depth
/// and the shore foam are in the cached floor (`tiles.rs`).
pub fn draw_water<P: Paint>(out: &mut P, anchors: &Anchors, view: &Rect, now: f64, pal: &Palette) {
    // Book ch. 13 (closures): `seen` captures `view` and is reused by each
    // pass below as an iterator filter.
    let seen = |w: &&Water| {
        Rect {
            x: w.at.0 - iso::TILE_W / 2,
            y: w.at.1,
            w: iso::TILE_W,
            h: TILE_H,
        }
        .intersects(view)
    };
    let shift = now / 90.0;
    // One colour per pass, so the canvas changes its fill style only a few
    // times a frame.
    for deep in [false, true] {
        let light = pal.floor.water[usize::from(deep)].shade(0.24);
        for w in anchors.water.iter().filter(seen).filter(|w| w.deep == deep) {
            let (tx, ty) = w.tile;
            for i in 0..2 {
                // A row of the diamond, away from its corners, and the
                // half width the diamond has there, less a margin.
                let row = 8 + (hash01(tx, ty, i) * 16.0) as i32;
                let half = 32 - 2 * (row - 16).abs() - 8;
                let span = f64::from(2 * half - 6).max(1.0);
                let drift = (shift + hash01(ty, tx, i) * span).rem_euclid(span);
                let x = w.at.0 - half + drift as i32;
                out.fill_rect(x, w.at.1 + row, 6, 1, light);
            }
        }
    }
    for w in anchors.water.iter().filter(seen) {
        let (tx, ty) = w.tile;
        // Each tile sparkles for one 80 ms beat out of every forty.
        let beat = (now / 80.0 + hash01(tx, ty, 5) * 40.0) as i64;
        if beat % 40 == 0 {
            let dx = (hash01(tx, ty, 6) * 24.0) as i32 - 12;
            let dy = (hash01(ty, tx, 6) * 8.0) as i32 + 12;
            out.fill_rect(w.at.0 + dx, w.at.1 + dy, 2, 1, pal.life.sparkle);
        }
    }
}

/// How far a tree's canopy sways at `now`, in whole pixels (-1, 0 or 1),
/// each tree in its own phase from where it stands.
pub fn sway(now: f64, (x, y): (i32, i32)) -> i32 {
    let phase = hash01(x, y, 9) * TAU;
    (now / 900.0 + phase).sin().round() as i32
}

/// Where a disc's rows are cut: no cut, or along a wall's slope.
#[derive(Debug, Clone, Copy)]
enum Cut {
    None,
    /// Only what lies on or below the line through `(0, -up)` (relative
    /// to the centre) parallel to `wall`'s edges on screen.
    Wall {
        wall: Wall,
        up: i32,
    },
}

/// A filled disc of radius `r` centred on `(cx, cy)`, in rows two pixels
/// tall, minus whatever lies above the `cut`.
fn disc<P: Paint>(out: &mut P, cx: i32, cy: i32, r: i32, cut: Cut, c: Rgba) {
    for y in (-r..r).step_by(2) {
        // The row's middle, so the disc is symmetric top to bottom.
        let mid = f64::from(y) + 1.0;
        let half = (f64::from(r * r) - mid * mid).max(0.0).sqrt();
        // Book ch. 3 (arithmetic): round to an even width, so the disc keeps
        // to the two-pixel grid.
        let half = (half / 2.0).round() as i32 * 2;
        let (mut left, mut right) = (-half, half);
        // A wall's edge climbs one pixel every two across, so row `y` meets
        // the cut line `2 (y + up)` pixels from the middle: the front wall's
        // line rises to the left, the side wall's to the right.
        match cut {
            Cut::None => {}
            Cut::Wall {
                wall: Wall::Front,
                up,
            } => right = right.min(2 * (y + up)),
            Cut::Wall {
                wall: Wall::Side,
                up,
            } => left = left.max(-2 * (y + up)),
        }
        if right > left {
            out.fill_rect(cx + left, cy + y, right - left, 2, c);
        }
    }
}

/// How many stacked discs make a glow.
const GLOW_STEPS: i32 = 5;

/// A soft round glow: discs from large to small, each in the faint `c`,
/// so the colour builds up towards the centre in pixel-art steps. Each
/// smaller disc is cut two pixels lower than the one before, so a cut
/// glow fades in below its cut instead of ending on a hard edge.
fn glow_cut<P: Paint>(out: &mut P, cx: i32, cy: i32, r: i32, cut: Cut, c: Rgba) {
    for k in 0..GLOW_STEPS {
        let cut = match cut {
            Cut::None => Cut::None,
            Cut::Wall { wall, up } => Cut::Wall {
                wall,
                up: up - 2 * k,
            },
        };
        disc(out, cx, cy, r * (GLOW_STEPS - k) / GLOW_STEPS, cut, c);
    }
}

/// A whole soft round glow.
pub fn glow<P: Paint>(out: &mut P, cx: i32, cy: i32, r: i32, c: Rgba) {
    glow_cut(out, cx, cy, r, Cut::None, c);
}

/// The three soft blobs of a cloud shadow: `(x, y, radius)` in top-down
/// pixels; the ground transform lays them flat on the diamonds.
const CLOUD_BLOBS: [(i32, i32, i32); 3] = [(0, 12, 68), (60, 0, 80), (124, 16, 60)];

/// The size of the cloud-shadow sprite, and where its blobs' origin is.
pub const CLOUD_SIZE: (i32, i32) = (252, 160);
const CLOUD_ORIGIN: (i32, i32) = (68, 80);

/// One cloud shadow, for the sprite cache.
pub fn draw_cloud<P: Paint>(out: &mut P, pal: &Palette) {
    for (x, y, r) in CLOUD_BLOBS {
        glow(
            out,
            CLOUD_ORIGIN.0 + x,
            CLOUD_ORIGIN.1 + y,
            r,
            pal.life.cloud_shadow,
        );
    }
}

/// Where each cloud shadow's sprite corner is at `now`, on a map `map_w` ×
/// `map_h` top-down pixels (`TILE_PX` a tile). They drift and wrap
/// around, spread over the height of the map.
pub fn clouds(now: f64, (map_w, map_h): (i32, i32)) -> [(f64, f64); CLOUDS] {
    let (cw, ch) = (f64::from(CLOUD_SIZE.0), f64::from(CLOUD_SIZE.1));
    let lap = f64::from(map_w) + cw;
    // Book ch. 13 (closures): `std::array::from_fn` builds the array by
    // calling the closure with each index.
    std::array::from_fn(|i| {
        let i = i as f64;
        let x = (now * CLOUD_SPEED + i * lap / CLOUDS as f64).rem_euclid(lap) - cw;
        let y = (f64::from(map_h) - ch) * (0.1 + 0.4 * i);
        (x, y)
    })
}

/// A map's size in the top-down pixels the cloud shadows move in.
pub fn cloud_map(map: &Map) -> (i32, i32) {
    (
        i32::from(map.width()) * TILE_PX,
        i32::from(map.height()) * TILE_PX,
    )
}

/// The lamp halo's radius, in pixels. Its sprite is twice that across.
pub const LAMP_HALO_R: i32 = 56;

/// The night halo around a lamp, for the sprite cache.
pub fn draw_lamp_halo<P: Paint>(out: &mut P, pal: &Palette) {
    let r = LAMP_HALO_R;
    glow(out, r, r, r, pal.life.lamp_halo);
}

/// The halo around a lit window, in its own sprite `2 r` square, centred
/// on the pane.
pub const WINDOW_HALO_R: i32 = 22;
/// How far the window's top frame is above the pane's middle (`solid.rs`:
/// the frame's top is 12 px under the wall top, the pane's middle 26).
pub const WINDOW_FRAME_UP: i32 = 14;
/// Where the window halo is cut, measured straight up from the pane's
/// middle: two pixels below the window's top frame, so it never lights
/// the eave or the roof just above (board row 82). The light falls on the
/// wall and the ground below.
pub const WINDOW_HALO_UP: i32 = WINDOW_FRAME_UP - 2;

/// The halo of a window on `wall`. It is cut along the wall's slope, the
/// same as the window's top frame and the eave above it, so the cut
/// follows the wall and never shows as a level line.
pub fn draw_window_halo<P: Paint>(out: &mut P, wall: Wall, pal: &Palette) {
    let r = WINDOW_HALO_R;
    let cut = Cut::Wall {
        wall,
        up: WINDOW_HALO_UP,
    };
    glow_cut(out, r, r, r, cut, pal.life.window_halo);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::cache;
    use crate::render::depth;
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::{Map, plaza};

    fn shown() -> Map {
        plaza().clone()
    }

    /// The whole plaza in view, so every anchor can spawn.
    fn whole_map() -> Rect {
        let map = &shown();
        iso::map_bounds(Origin::default(), (map.width(), map.height()))
    }

    /// Runs `Life` for `ms` milliseconds at 60 frames a second.
    fn run(life: &mut Life, ms: f64, view: &Rect) {
        let mut t = 0.0;
        while t < ms {
            life.tick(t, view);
            t += 1000.0 / 60.0;
        }
    }

    #[test]
    fn spawn_is_seeded() {
        let map = &shown();
        let snapshot = |seed: u64| {
            let mut life = Life::new(map, Origin::default(), seed);
            run(&mut life, 20_000.0, &whole_map());
            life.particles().copied().collect::<Vec<_>>()
        };
        let a = snapshot(42);
        assert!(!a.is_empty());
        assert_eq!(a, snapshot(42), "same seed, same particles");
        assert_ne!(a, snapshot(43), "another seed, other particles");
    }

    #[test]
    fn life_stays_within_budget_and_spawns_every_kind() {
        let map = &shown();
        let mut life = Life::new(map, Origin::default(), 7);
        let cap = life.pool().capacity();
        let mut seen = Vec::new();
        let mut t = 0.0;
        while t < 60_000.0 {
            life.tick(t, &whole_map());
            assert!(life.pool().len() <= pool::CAPACITY);
            for p in life.particles() {
                if !seen.contains(&p.kind) {
                    seen.push(p.kind);
                }
            }
            t += 1000.0 / 60.0;
        }
        assert_eq!(life.pool().capacity(), cap, "the pool never grew");
        for kind in [Kind::Butterfly, Kind::Leaf, Kind::Fish, Kind::Bird] {
            assert!(seen.contains(&kind), "{kind:?}");
        }
    }

    #[test]
    fn nothing_spawns_far_from_the_view() {
        let map = &shown();
        let mut life = Life::new(map, Origin::default(), 1);
        // A small view on open water, far from trees and flowers: only
        // fish and birds may come.
        let w = life
            .anchors()
            .water
            .iter()
            .find(|w| w.deep)
            .copied()
            .unwrap();
        let view = Rect {
            x: w.at.0 - 64,
            y: w.at.1 - 16,
            w: 128,
            h: 64,
        };
        run(&mut life, 30_000.0, &view);
        assert!(
            life.particles()
                .all(|p| matches!(p.kind, Kind::Fish | Kind::Bird))
        );
    }

    #[test]
    fn plaza_has_anchors_for_life() {
        let a = Anchors::new(&shown(), Origin::default());
        assert!(!a.flowers.is_empty(), "the flower beds");
        assert!(!a.trees.is_empty());
        assert!(a.water.iter().any(|w| w.shore), "a shore");
        assert!(a.water.iter().any(|w| !w.shore), "open water");
    }

    #[test]
    fn ripples_move_with_time_and_stay_on_their_diamond() {
        let a = Anchors::new(&shown(), Origin::default());
        let pal = Palette::plaza();
        let view = whole_map();
        let draw = |t: f64| {
            let mut rec = Recorder::default();
            draw_water(&mut rec, &a, &view, t, &pal);
            rec.rects
        };
        assert_ne!(draw(0.0), draw(200.0));
        assert_eq!(draw(0.0), draw(0.0));
        // Each ripple lies inside its own tile's diamond.
        for w in &a.water {
            let r = Rect {
                x: w.at.0 - 32,
                y: w.at.1,
                w: 64,
                h: 32,
            };
            let mut rec = Recorder::default();
            draw_water(
                &mut rec,
                &Anchors {
                    water: vec![*w],
                    ..Anchors::default()
                },
                &r,
                1234.0,
                &pal,
            );
            for q in &rec.rects {
                let (dx, dy) = (q.x - w.at.0, q.y - w.at.1);
                // Inside the diamond: |dx| / 32 + |dy - 16| / 16 < 1.
                for x in [dx, dx + q.w] {
                    assert!(x.abs() * 16 + (dy - 16).abs() * 32 < 32 * 16, "{q:?}");
                }
            }
        }
    }

    #[test]
    fn birds_are_a_v_of_wings() {
        let mut life = Life::new(&shown(), Origin::default(), 5);
        let view = whole_map();
        let mut t = 0.0;
        while !life.particles().any(|p| p.kind == Kind::Bird) {
            life.tick(t, &view);
            t += 100.0;
        }
        // A moment later it is well into the view.
        let t = t + 1000.0;
        let pal = Palette::plaza();
        let mut rec = Recorder::default();
        draw_high(&mut rec, &life, &view, t, &pal);
        let bird: Vec<_> = rec
            .rects
            .iter()
            .filter(|r| r.color == pal.life.bird)
            .collect();
        // Body plus four strokes on each wing, the wings mirrored and
        // rising away from the body.
        assert!(bird.len() >= 9);
        let body = bird[0];
        let tips = bird.iter().filter(|r| r.y < body.y).count();
        assert!(tips >= 6, "{bird:?}");
    }

    #[test]
    fn trees_sway_by_one_pixel() {
        let mut seen = [false; 3];
        for i in 0..200 {
            let s = sway(f64::from(i) * 50.0, (64, 32));
            assert!((-1..=1).contains(&s));
            seen[(s + 1) as usize] = true;
        }
        assert_eq!(seen, [true; 3]);
        assert_ne!(
            (0..20)
                .map(|i| sway(f64::from(i) * 100.0, (0, 0)))
                .collect::<Vec<_>>(),
            (0..20)
                .map(|i| sway(f64::from(i) * 100.0, (640, 96)))
                .collect::<Vec<_>>(),
            "each tree in its own phase"
        );
    }

    #[test]
    fn window_halo_follows_the_wall_below_the_window_top() {
        let r = WINDOW_HALO_R;
        // `rises_to`: -1 if the wall's top edge rises to the left on
        // screen (the front wall), 1 if to the right (the side wall).
        for (wall, rises_to) in [(Wall::Front, -1), (Wall::Side, 1)] {
            let mut rec = Recorder::default();
            draw_window_halo(&mut rec, wall, &Palette::plaza());
            assert!(!rec.rects.is_empty());
            // The window's top frame, relative to the pane's middle: a line
            // parallel to the wall's edges, one pixel up every two across.
            // The eave is above it, so nothing lit may be above it.
            let frame_top = |x: i32| -WINDOW_FRAME_UP - rises_to * x / 2;
            for q in &rec.rects {
                // The line falls away from the side the wall rises to, so
                // the rect's top corner on the other side is the one to check.
                let x = if rises_to < 0 { q.x + q.w - 1 } else { q.x } - r;
                assert!(q.y - r >= frame_top(x), "{wall:?}: {q:?}");
            }
            // The cut slopes with the wall: the halo reaches higher on the
            // side the wall rises to, so no level edge shows.
            let top_at = |x: i32| {
                rec.rects
                    .iter()
                    .filter(|q| x >= q.x && x < q.x + q.w)
                    .map(|q| q.y)
                    .min()
                    .expect("lit column")
            };
            let (left, right) = (top_at(r - 10), top_at(r + 10));
            let (rising, falling) = if rises_to < 0 {
                (left, right)
            } else {
                (right, left)
            };
            assert!(rising < falling, "{wall:?}: {rising} vs {falling}");
            // The glow fades in below the cut: at the cut only the faintest
            // disc, the full stack lower down.
            let covering = |x: i32, y: i32| {
                rec.rects
                    .iter()
                    .filter(|q| x >= q.x && x < q.x + q.w && y >= q.y && y < q.y + q.h)
                    .count()
            };
            // The pixel just on the rising side of the middle, at the cut.
            let mid = if rises_to < 0 { r - 1 } else { r };
            assert_eq!(covering(mid, r - WINDOW_HALO_UP), 1, "{wall:?}");
            assert_eq!(covering(r, r), GLOW_STEPS as usize, "{wall:?}");
        }
    }

    #[test]
    fn clouds_drift_and_wrap() {
        let size = (1280, 960);
        let a = clouds(0.0, size);
        let b = clouds(1000.0, size);
        assert!(b[0].0 > a[0].0, "drifts right");
        assert_eq!(a[0].1, b[0].1, "at a steady height");
        let lap = f64::from(size.0 + CLOUD_SIZE.0) / CLOUD_SPEED;
        let c = clouds(lap, size);
        assert!((c[0].0 - a[0].0).abs() < 1e-6, "comes round again");
    }

    #[test]
    fn glow_is_densest_in_the_middle() {
        let mut rec = Recorder::default();
        glow(&mut rec, 20, 20, 20, Rgba::WHITE.alpha(10));
        let covering = |x: i32, y: i32| {
            rec.rects
                .iter()
                .filter(|r| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
                .count()
        };
        assert_eq!(covering(20, 20), GLOW_STEPS as usize);
        assert!(covering(35, 20) < covering(25, 20));
        assert_eq!(covering(0, 0), 0);
    }

    #[test]
    fn animated_culled_offscreen() {
        let map = &shown();
        let origin = Origin::default();
        let life = Life::new(map, origin, 3);
        let pal = Palette::plaza();
        let far = Rect {
            x: -100_000,
            y: -100_000,
            w: 1000,
            h: 800,
        };
        // Moving water: nothing drawn for a view far from every tile.
        let mut rec = Recorder::default();
        for t in [0.0, 80.0, 4000.0] {
            draw_water(&mut rec, life.anchors(), &far, t, &pal);
        }
        assert!(rec.rects.is_empty());
        let lake = life.anchors().water[0].at;
        let near = Rect {
            x: lake.0 - 100,
            y: lake.1 - 100,
            w: 200,
            h: 200,
        };
        draw_water(&mut rec, life.anchors(), &near, 0.0, &pal);
        assert!(!rec.rects.is_empty(), "the water in view moves");
        // Animated objects (the fountain, smoking chimneys, swaying trees)
        // reach the frame only through the cull.
        let animated = || {
            let (placed, _) = cache::layout(map, origin);
            placed
                .into_iter()
                .filter(|p| p.picture.is_none() || p.effects || p.sway.is_some())
                .collect::<Vec<_>>()
        };
        let all = animated();
        assert!(all.iter().any(|p| p.picture.is_none()), "the fountain");
        assert!(all.iter().any(|p| p.effects), "a chimney");
        assert!(all.iter().any(|p| p.sway.is_some()), "a tree");
        let all = all.len();
        assert!(depth::cull(animated(), &far).is_empty());
        let whole = iso::map_bounds(origin, (map.width(), map.height()));
        let kept = depth::cull(animated(), &whole);
        assert_eq!(kept.len(), all);
    }
}
