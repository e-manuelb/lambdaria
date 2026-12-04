//! The layer of life (spec 11): chimney smoke, butterflies, falling leaves,
//! a jumping fish, birds with their shadows, cloud shadows, moving water,
//! and the night. The Rust port of `vida(...)` and the water of `D.agua` in
//! `docs/superpowers/specs/assets/cena-32x32.html`, at 32 px.
//!
//! Nothing here touches the browser. `Life` decides what lives where and
//! when; the `draw_*` functions paint it on any `Paint`. `scene.rs` calls
//! them every frame, and `cache.rs` draws the few glow and cloud sprites
//! once.
//!
//! - `pool`: the particles, their fixed pool and the seeded generator.
//! - `night`: the night factor from the hour, and the easing curves.

// Book ch. 7 (modules): `life.rs` with a `life/` folder next to it makes
// `pool` and `night` submodules of `life`.
pub mod night;
pub mod pool;

use std::f64::consts::{PI, TAU};

use lambdaria_shared::map::{Map, Tile, TilePos};

use self::night::fade_in_out;
use self::pool::{Kind, Particle, Pool, Rng};
use super::color::Rgba;
use super::paint::Paint;
use super::palette::Palette;
use super::tiles::{self, TILE_PX, hash01};

/// The part of the map on screen, in art pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl View {
    /// Whether the tile at `(tx, ty)` is on screen or within `margin` art
    /// pixels of it.
    pub fn sees_tile(&self, (tx, ty): (i32, i32), margin: i32) -> bool {
        let (x, y) = (tx * TILE_PX, ty * TILE_PX);
        x + TILE_PX > self.x - margin
            && x < self.x + self.w + margin
            && y + TILE_PX > self.y - margin
            && y < self.y + self.h + margin
    }
}

/// A water tile, and which of its sides touch land (where the foam is).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Water {
    pub tile: (i32, i32),
    pub up: bool,
    pub left: bool,
    pub right: bool,
    pub down: bool,
}

impl Water {
    fn shore(&self) -> bool {
        self.up || self.left || self.right || self.down
    }
}

/// Where the life on the map comes from, in tile coordinates. Found once
/// from the map; each frame only reads them.
#[derive(Debug, Clone, Default)]
pub struct Anchors {
    pub chimneys: Vec<(i32, i32)>,
    pub flowers: Vec<(i32, i32)>,
    pub trees: Vec<(i32, i32)>,
    pub lamps: Vec<(i32, i32)>,
    pub windows: Vec<(i32, i32)>,
    pub water: Vec<Water>,
}

impl Anchors {
    pub fn new(map: &Map) -> Anchors {
        let mut a = Anchors::default();
        let land = |t: Option<Tile>| matches!(t, Some(t) if t != Tile::Water && t != Tile::Planks);
        for y in 0..map.height() {
            for x in 0..map.width() {
                let pos = TilePos { x, y };
                let at = (i32::from(x), i32::from(y));
                let near = |dx: i32, dy: i32| {
                    let nx = u16::try_from(at.0 + dx).ok()?;
                    let ny = u16::try_from(at.1 + dy).ok()?;
                    map.tile(TilePos { x: nx, y: ny })
                };
                match map.tile(pos) {
                    Some(Tile::Flowers) => a.flowers.push(at),
                    Some(Tile::Tree) => a.trees.push(at),
                    Some(Tile::Lamp) => a.lamps.push(at),
                    Some(Tile::Water) => a.water.push(Water {
                        tile: at,
                        up: land(near(0, -1)),
                        left: land(near(-1, 0)),
                        right: land(near(1, 0)),
                        down: land(near(0, 1)),
                    }),
                    _ => {}
                }
                if tiles::has_chimney(map, pos) {
                    a.chimneys.push(at);
                }
                if tiles::key_at(map, pos).is_some_and(|k| k.window) {
                    a.windows.push(at);
                }
            }
        }
        a
    }
}

/// How often each kind spawns and how many of it may live at once. The
/// quotas add up to 34, under the pool's 40.
struct Rule {
    kind: Kind,
    quota: usize,
    /// The wait before the next spawn, in milliseconds, picked in this
    /// range.
    every_ms: (f64, f64),
}

const RULES: [Rule; 5] = [
    // A puff from every chimney on screen each time: about six per chimney.
    Rule {
        kind: Kind::Smoke,
        quota: 18,
        every_ms: (400.0, 470.0),
    },
    Rule {
        kind: Kind::Butterfly,
        quota: 5,
        every_ms: (900.0, 2000.0),
    },
    Rule {
        kind: Kind::Leaf,
        quota: 6,
        every_ms: (500.0, 1100.0),
    },
    Rule {
        kind: Kind::Fish,
        quota: 2,
        every_ms: (1500.0, 4000.0),
    },
    Rule {
        kind: Kind::Bird,
        quota: 3,
        every_ms: (2500.0, 7000.0),
    },
];

/// Birds cross the screen at this speed, in art pixels per millisecond.
const BIRD_SPEED: f64 = 0.066;
/// Cloud shadows drift at this speed, in art pixels per millisecond.
const CLOUD_SPEED: f64 = 0.028;
/// How many cloud shadows cross the map.
pub const CLOUDS: usize = 3;
/// Particles are spawned only at anchors this close to the screen.
const SPAWN_MARGIN: i32 = TILE_PX;

/// The living part of the scene: its particles, where they come from, and
/// the generator that decides the rest.
pub struct Life {
    pool: Pool,
    rng: Rng,
    anchors: Anchors,
    /// When each rule of `RULES` spawns next, in milliseconds.
    next_ms: [f64; RULES.len()],
}

impl Life {
    pub fn new(map: &Map, seed: u64) -> Life {
        Life {
            pool: Pool::new(),
            rng: Rng::new(seed),
            anchors: Anchors::new(map),
            next_ms: [0.0; RULES.len()],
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
    /// `now` near `view`. Allocates nothing.
    pub fn tick(&mut self, now: f64, view: View) {
        self.pool.expire(now);
        for (i, rule) in RULES.iter().enumerate() {
            if now < self.next_ms[i] {
                continue;
            }
            self.next_ms[i] = now + self.rng.range(rule.every_ms.0, rule.every_ms.1);
            if rule.kind == Kind::Smoke {
                self.spawn_smoke(now, view, rule.quota);
            } else if self.pool.count(rule.kind) < rule.quota {
                self.spawn_one(rule.kind, now, view);
            }
        }
    }

    /// One puff from each chimney on screen.
    fn spawn_smoke(&mut self, now: f64, view: View, quota: usize) {
        for i in 0..self.anchors.chimneys.len() {
            let (tx, ty) = self.anchors.chimneys[i];
            if !view.sees_tile((tx, ty - 2), SPAWN_MARGIN) || self.pool.count(Kind::Smoke) >= quota
            {
                continue;
            }
            let p = Particle {
                kind: Kind::Smoke,
                x: f64::from(tx * TILE_PX),
                y: f64::from(ty * TILE_PX),
                born_ms: now,
                life_ms: self.rng.range(2400.0, 2800.0),
                var: self.rng.unit(),
            };
            self.pool.spawn(p);
        }
    }

    fn spawn_one(&mut self, kind: Kind, now: f64, view: View) {
        let a = &self.anchors;
        let (tile, life_ms) = match kind {
            Kind::Butterfly => (
                pick(&mut self.rng, a.flowers.iter().copied(), view),
                self.rng.range(9000.0, 15000.0),
            ),
            Kind::Leaf => (
                pick(&mut self.rng, a.trees.iter().copied(), view),
                self.rng.range(2600.0, 3200.0),
            ),
            // Fish jump in open water, away from the shore foam.
            Kind::Fish => {
                let open = a.water.iter().filter(|w| !w.shore()).map(|w| w.tile);
                (pick(&mut self.rng, open, view), 700.0)
            }
            Kind::Bird => {
                // In from the left edge of the screen, at some height in its
                // upper part, across to the right edge.
                let low = f64::from((view.h * 3 / 5).max(48));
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
            Kind::Smoke => return,
        };
        if let Some((tx, ty)) = tile {
            let p = Particle {
                kind,
                x: f64::from(tx * TILE_PX),
                y: f64::from(ty * TILE_PX),
                born_ms: now,
                life_ms,
                var: self.rng.unit(),
            };
            self.pool.spawn(p);
        }
    }
}

/// A random tile among `tiles` that is near the screen, if any.
// Book ch. 13 (iterators): `impl Iterator + Clone` lets the function walk
// the same filtered list twice, once to count and once to pick, without
// collecting it into a new vector.
fn pick(
    rng: &mut Rng,
    tiles: impl Iterator<Item = (i32, i32)> + Clone,
    view: View,
) -> Option<(i32, i32)> {
    let mut seen = tiles.filter(|t| view.sees_tile(*t, SPAWN_MARGIN));
    let n = seen.clone().count();
    if n == 0 {
        return None;
    }
    seen.nth(rng.below(n))
}

/// Draws an `(x, y, w, h)` rectangle in art pixels from floats, rounded to
/// whole pixels so everything stays on the pixel grid.
fn rect<P: Paint>(out: &mut P, x: f64, y: f64, w: f64, h: f64, c: Rgba) {
    let (x, y) = (x.round() as i32, y.round() as i32);
    out.fill_rect(x, y, w.round() as i32, h.round() as i32, c);
}

/// The particles that live near the ground, drawn under the players:
/// falling leaves, the jumping fish, butterflies and the birds' shadows.
pub fn draw_low<P: Paint>(out: &mut P, life: &Life, now: f64, pal: &Palette) {
    let c = &pal.life;
    for p in life.particles() {
        let a = p.age(now);
        let ph = p.var * TAU;
        match p.kind {
            Kind::Leaf => {
                out.set_alpha(fade_in_out(a, 0.05, 0.15));
                let x = p.x + 12.0 + (a * 9.0 + ph).sin() * 8.0;
                let y = p.y + 12.0 + a * 28.0;
                rect(out, x, y, 4.0, 2.0, c.leaves[usize::from(p.var < 0.5)]);
            }
            Kind::Fish => {
                out.set_alpha(1.0);
                // Book ch. 3 (arithmetic): an arc, `sin` of half a turn
                // goes 0 → 1 → 0 as the fish leaps up and falls back.
                let x = p.x + 6.0 + a * 20.0;
                let y = p.y + 18.0 - (a * PI).sin() * 18.0;
                rect(out, x, y, 6.0, 4.0, c.fish);
                rect(out, x - 2.0, y, 2.0, 2.0, c.fish);
                if a > 0.85 {
                    rect(out, p.x + 24.0, p.y + 18.0, 2.0, 2.0, c.sparkle);
                    rect(out, p.x + 30.0, p.y + 16.0, 2.0, 2.0, c.sparkle);
                }
            }
            Kind::Butterfly => {
                out.set_alpha(fade_in_out(a, 0.1, 0.1));
                let x = p.x + 16.0 + (now / 700.0 + ph).sin() * 20.0;
                let y = p.y + 8.0 + (now / 430.0 + ph).sin() * 12.0;
                let open = (now / 120.0 + p.var * 10.0) as i64 % 2 == 1;
                let wing = if open { 4.0 } else { 2.0 };
                let color = c.wings[(p.var * 3.0) as usize % 3];
                rect(out, x - wing, y, wing, 4.0, color);
                rect(out, x + 2.0, y, wing, 4.0, color);
                rect(out, x, y, 2.0, 4.0, pal.ink);
            }
            Kind::Bird => {
                out.set_alpha(1.0);
                let (x, y, _) = bird(p, now);
                // The shadow falls well below and a little to the side, flat
                // on the ground.
                let (sx, sy) = (x + 12.0, y + 56.0);
                rect(out, sx - 6.0, sy, 12.0, 2.0, c.bird_shadow);
            }
            Kind::Smoke => {}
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

/// The particles above everything on the ground, drawn over the players:
/// chimney smoke and the birds.
pub fn draw_high<P: Paint>(out: &mut P, life: &Life, now: f64, pal: &Palette) {
    for p in life.particles() {
        let a = p.age(now);
        match p.kind {
            Kind::Smoke => {
                // Rises from the chimney top, drifts right as it goes, grows
                // and thins out.
                out.set_alpha(0.55 * (1.0 - a) * fade_in_out(a, 0.08, 0.0));
                let x = p.x + 22.0 + (a * 6.0 + p.var * TAU).sin() * 6.0 + a * 12.0;
                let y = p.y - 12.0 - a * 52.0;
                let r = 3.0 + a * 7.0;
                rect(out, x - r, y - r, 2.0 * r, 2.0 * r, pal.life.smoke);
            }
            Kind::Bird => {
                out.set_alpha(1.0);
                let (x, y, up) = bird(p, now);
                let lift = if up { 2.0 } else { 0.0 };
                rect(out, x - 6.0, y - lift, 4.0, 2.0, pal.ink);
                rect(out, x - 2.0, y, 4.0, 2.0, pal.ink);
                rect(out, x + 2.0, y - lift, 4.0, 2.0, pal.ink);
            }
            _ => {}
        }
    }
    out.set_alpha(1.0);
}

/// The moving part of the water on screen: ripples that drift with time,
/// the shore foam breathing in and out, and the odd sparkle. The still
/// water and its dark rim are in the cached tiles.
pub fn draw_water<P: Paint>(out: &mut P, anchors: &Anchors, view: View, now: f64, pal: &Palette) {
    let a = pal.region.water;
    let (light, dark, foam) = (a.shade(0.24), a.shade(-0.12), a.shade(0.62));
    // Everything below is in the 16-pixel grid of the reference: one unit
    // is two art pixels.
    let r = |out: &mut P, (tx, ty): (i32, i32), x: i32, y: i32, w: i32, h: i32, c: Rgba| {
        out.fill_rect(tx * TILE_PX + 2 * x, ty * TILE_PX + 2 * y, 2 * w, 2 * h, c);
    };
    let shift = (now / 140.0) as i32;
    // Book ch. 13 (closures): `on_screen` captures `view` and is reused by
    // each pass below as an iterator filter.
    let on_screen = |w: &&Water| view.sees_tile(w.tile, 0);
    // One colour per pass, so the canvas changes its fill style only a few
    // times a frame.
    for w in anchors.water.iter().filter(on_screen) {
        for i in 0..3 {
            let x = ripple_x(w.tile, i, shift);
            r(out, w.tile, x, 3 + i * 5, 3.min(16 - x), 1, light);
        }
    }
    for w in anchors.water.iter().filter(on_screen) {
        for i in 0..3 {
            let x = ripple_x(w.tile, i, shift);
            r(out, w.tile, (x + 3) % 16, 4 + i * 5, 2, 1, dark);
        }
    }
    for w in anchors.water.iter().filter(on_screen).filter(|w| w.shore()) {
        let (tx, ty) = w.tile;
        // The foam is one unit wide, two while it swells.
        let phase = now / 520.0 + f64::from(tx) * 4.96 + f64::from(ty) * 2.72;
        let s = i32::from(phase.sin() > 0.0);
        if w.up {
            r(out, w.tile, 0, 2, 16, 1 + s, foam);
            for i in (0..16).step_by(3) {
                if hash01(tx * 16 + i, ty, 2) > 0.5 {
                    r(out, w.tile, i, 3 + s, 1, 1, foam);
                }
            }
        }
        if w.left {
            r(out, w.tile, 2, 0, 1 + s, 16, foam);
        }
        if w.right {
            r(out, w.tile, 13 - s, 0, 1 + s, 16, foam);
        }
        if w.down {
            r(out, w.tile, 0, 15 - s, 16, 1 + s, foam);
        }
    }
    for w in anchors.water.iter().filter(on_screen) {
        let (tx, ty) = w.tile;
        // Each tile sparkles for one 80 ms beat out of every fifty.
        let beat = (now / 80.0 + hash01(tx, ty, 0) * 50.0) as i64;
        if beat % 50 == 0 {
            let x = (hash01(tx, ty, 3) * 12.0) as i32;
            let y = (hash01(ty, tx, 3) * 12.0) as i32;
            r(out, w.tile, x, y, 2, 1, pal.life.sparkle);
        }
    }
}

/// The x of ripple `i` on a water tile, in reference units, `shift` units
/// along its drift.
fn ripple_x((tx, ty): (i32, i32), i: i32, shift: i32) -> i32 {
    ((hash01(tx, ty, i) * 16.0) as i32 + shift + i * 5).rem_euclid(16)
}

/// A filled disc of radius `r` centred on `(cx, cy)`, in rows two art
/// pixels tall like the rest of the art.
pub fn disc<P: Paint>(out: &mut P, cx: i32, cy: i32, r: i32, c: Rgba) {
    for y in (-r..r).step_by(2) {
        // The row's middle, so the disc is symmetric top to bottom.
        let mid = f64::from(y) + 1.0;
        let half = (f64::from(r * r) - mid * mid).max(0.0).sqrt();
        // Book ch. 3 (arithmetic): round to an even width, so the disc keeps
        // to the two-pixel grid.
        let half = (half / 2.0).round() as i32 * 2;
        if half > 0 {
            out.fill_rect(cx - half, cy + y, 2 * half, 2, c);
        }
    }
}

/// How many stacked discs make a glow.
const GLOW_STEPS: i32 = 5;

/// A soft round glow: discs from large to small, each in the faint `c`, so
/// the colour builds up towards the centre in pixel-art steps.
pub fn glow<P: Paint>(out: &mut P, cx: i32, cy: i32, r: i32, c: Rgba) {
    for k in 0..GLOW_STEPS {
        disc(out, cx, cy, r * (GLOW_STEPS - k) / GLOW_STEPS, c);
    }
}

/// The three soft blobs of a cloud shadow: `(x, y, radius)` in art pixels,
/// from the reference's clouds at 32 px.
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
/// `map_h` art pixels. They drift right and wrap around, spread over the
/// height of the map.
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

/// The lamp halo's radius, in art pixels. Its sprite is twice that across.
pub const LAMP_HALO_R: i32 = 40;
/// The centre of a lamp's glass inside its tile.
pub const LAMP_GLASS: (i32, i32) = (16, 11);

/// The night halo around a lamp, for the sprite cache.
pub fn draw_lamp_halo<P: Paint>(out: &mut P, pal: &Palette) {
    glow(
        out,
        LAMP_HALO_R,
        LAMP_HALO_R,
        LAMP_HALO_R,
        pal.life.lamp_halo,
    );
}

/// The halo around a lit window, in its own sprite.
pub const WINDOW_HALO_R: i32 = 22;
/// The centre of a window's glass inside its wall tile.
pub const WINDOW_GLASS: (i32, i32) = (16, 14);

pub fn draw_window_halo<P: Paint>(out: &mut P, pal: &Palette) {
    glow(
        out,
        WINDOW_HALO_R,
        WINDOW_HALO_R,
        WINDOW_HALO_R,
        pal.life.window_halo,
    );
}

/// The four panes of a window, lit warm from inside, at their place in a
/// 32 × 32 wall tile (the glass of `tiles.rs`, between its frame bars).
pub fn draw_window_panes<P: Paint>(out: &mut P, pal: &Palette) {
    let (lit, core) = (pal.life.window_lit, pal.life.window_lit_core);
    for (x, y, w, h) in [(8, 8, 6, 4), (16, 8, 8, 4), (8, 14, 6, 6), (16, 14, 8, 6)] {
        out.fill_rect(x, y, w, h, lit);
    }
    // Brighter low in the room, where the lamp inside would be.
    out.fill_rect(10, 16, 4, 4, core);
    out.fill_rect(16, 16, 6, 4, core);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use crate::render::stand_in::display_map;
    use lambdaria_shared::map::{Map, plaza};

    /// The plaza as drawn: objects shown as M1 tiles (see `scene.rs`).
    fn shown() -> Map {
        display_map(plaza())
    }

    /// The whole plaza on screen, so every anchor can spawn.
    fn whole_map() -> View {
        let map = &shown();
        View {
            x: 0,
            y: 0,
            w: i32::from(map.width()) * TILE_PX,
            h: i32::from(map.height()) * TILE_PX,
        }
    }

    /// Runs `Life` for `ms` milliseconds at 60 frames a second.
    fn run(life: &mut Life, ms: f64, view: View) {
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
            let mut life = Life::new(map, seed);
            run(&mut life, 20_000.0, whole_map());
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
        let mut life = Life::new(map, 7);
        let cap = life.pool().capacity();
        let mut seen = Vec::new();
        let mut t = 0.0;
        while t < 60_000.0 {
            life.tick(t, whole_map());
            assert!(life.pool().len() <= pool::CAPACITY);
            for p in life.particles() {
                if !seen.contains(&p.kind) {
                    seen.push(p.kind);
                }
            }
            t += 1000.0 / 60.0;
        }
        assert_eq!(life.pool().capacity(), cap, "the pool never grew");
        for kind in [
            Kind::Smoke,
            Kind::Butterfly,
            Kind::Leaf,
            Kind::Fish,
            Kind::Bird,
        ] {
            assert!(seen.contains(&kind), "{kind:?}");
        }
    }

    #[test]
    fn nothing_spawns_far_from_the_screen() {
        let map = &shown();
        let mut life = Life::new(map, 1);
        // A small view on the open water, far from chimneys, trees and
        // flowers: only fish and birds may come.
        let view = View {
            x: 8 * TILE_PX,
            y: 35 * TILE_PX,
            w: 4 * TILE_PX,
            h: 2 * TILE_PX,
        };
        run(&mut life, 30_000.0, view);
        assert!(
            life.particles()
                .all(|p| matches!(p.kind, Kind::Fish | Kind::Bird))
        );
    }

    #[test]
    fn plaza_has_anchors_for_life() {
        let a = Anchors::new(&shown());
        assert_eq!(a.chimneys.len(), 7, "one per building");
        assert!(!a.flowers.is_empty());
        assert!(!a.trees.is_empty());
        assert!(!a.lamps.is_empty());
        assert!(!a.windows.is_empty());
        assert!(a.water.iter().any(|w| w.up), "a shore");
        assert!(a.water.iter().any(|w| !w.shore()), "open water");
    }

    #[test]
    fn ripples_move_with_time() {
        let a = Anchors::new(&shown());
        let pal = Palette::plaza();
        let view = whole_map();
        let draw = |t: f64| {
            let mut rec = Recorder::default();
            draw_water(&mut rec, &a, view, t, &pal);
            rec.rects
        };
        assert_ne!(draw(0.0), draw(140.0));
        assert_eq!(draw(0.0), draw(0.0));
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
}
