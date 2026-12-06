//! The layer of life (spec 11): butterflies by day and fireflies at night
//! over the flower beds and the trees, everything placed in world pixels,
//! the same as the tiles and the objects.
//!
//! Nothing here touches the browser. `Life` decides what lives where and
//! when; only what is near the view is spawned.
//!
//! - `pool`: the particles, their fixed pool and the seeded generator.
//! - `night`: the night factor from the hour, the easing curves, and the
//!   debug `?hour=`.
//! - `top`: how the layer is drawn on the top-down map: smoke, swaying
//!   trees, the fountain, water glints, the butterflies and fireflies of
//!   `Life`, and the fade between the day and night pictures.

// Book ch. 7 (modules): `life.rs` with a `life/` folder next to it makes
// `pool`, `night` and `top` submodules of `life`.
pub mod night;
pub mod pool;
pub mod top;

use lambdaria_shared::map::{Map, ObjectKind};

use self::pool::{Kind, Particle, Pool, Rng};
use super::rect::Rect;
use super::topdown;

/// Whether the point `(x, y)` is in `view` or within `margin` pixels of it.
fn near(view: &Rect, (x, y): (i32, i32), margin: i32) -> bool {
    x > view.x - margin
        && x < view.x + view.w + margin
        && y > view.y - margin
        && y < view.y + view.h + margin
}

/// Where the life on the map comes from, in world pixels. Found once from
/// the map; each frame only reads them.
#[derive(Debug, Clone, Default)]
pub struct Anchors {
    /// Over the middle of each flower bed.
    pub flowers: Vec<(i32, i32)>,
    /// Around each tree's canopy.
    pub trees: Vec<(i32, i32)>,
}

impl Anchors {
    /// The anchors of a map, in its world pixels (tile `(x, y)` is the
    /// 32 × 32 square at `(32·x, 32·y)`): butterflies come from the flower
    /// beds, fireflies from the flower beds and every tree. The water has
    /// its own glints (`top::Pond`).
    pub fn new(map: &Map) -> Anchors {
        let mut a = Anchors::default();
        for o in map.objects() {
            let (x, y) = topdown::tile_to_world((i32::from(o.origin.x), i32::from(o.origin.y)));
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
}

/// When a kind may spawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    /// While the night is less than half way in.
    Day,
    /// From half way into the night.
    Night,
}

impl When {
    /// Whether a rule with this `When` spawns at night factor `night`.
    fn allows(self, night: f64) -> bool {
        match self {
            When::Day => night < 0.5,
            When::Night => night >= 0.5,
        }
    }
}

/// How often each kind spawns and how many of it may live at once. The
/// quotas stay well under the pool's 40.
struct Rule {
    kind: Kind,
    quota: usize,
    /// The wait before the next spawn, in milliseconds, picked in this
    /// range.
    every_ms: (f64, f64),
    when: When,
}

/// The map's life (spec 11): butterflies by day, fireflies at night.
const RULES: [Rule; 2] = [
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

/// Particles are spawned only at anchors this close to the view, in world
/// pixels.
const SPAWN_MARGIN: i32 = 64;

/// The living part of the scene: its particles, where they come from, and
/// the generator that decides the rest.
pub struct Life {
    pool: Pool,
    rng: Rng,
    anchors: Anchors,
    /// When each rule spawns next, in milliseconds.
    next_ms: [f64; RULES.len()],
}

impl Life {
    /// The life of `map`, in its world pixels, from a seed.
    pub fn new(map: &Map, seed: u64) -> Life {
        Life {
            pool: Pool::new(),
            rng: Rng::new(seed),
            anchors: Anchors::new(map),
            next_ms: [0.0; RULES.len()],
        }
    }

    pub fn particles(&self) -> impl Iterator<Item = &Particle> {
        self.pool.iter()
    }

    #[cfg(test)]
    pub fn pool(&self) -> &Pool {
        &self.pool
    }

    /// Drops the particles whose life is over and spawns the ones due at
    /// `now` near `view` (world pixels), at night factor `night`
    /// (`night::night_factor`), so the rules that only run by day or by
    /// night know which it is. Allocates nothing.
    pub fn tick_at(&mut self, now: f64, view: &Rect, night: f64) {
        self.pool.expire(now);
        for (i, rule) in RULES.iter().enumerate() {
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

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::map::plaza;

    /// The whole plaza in view, so every anchor can spawn.
    fn whole_map() -> Rect {
        let map = plaza();
        Rect {
            x: 0,
            y: 0,
            w: i32::from(map.width()) * topdown::TILE,
            h: i32::from(map.height()) * topdown::TILE,
        }
    }

    /// Runs `Life` for `ms` milliseconds at 60 frames a second.
    fn run(life: &mut Life, ms: f64, view: &Rect, night: f64) {
        let mut t = 0.0;
        while t < ms {
            life.tick_at(t, view, night);
            t += 1000.0 / 60.0;
        }
    }

    #[test]
    fn spawn_is_seeded() {
        let snapshot = |seed: u64| {
            let mut life = Life::new(plaza(), seed);
            run(&mut life, 20_000.0, &whole_map(), 0.0);
            life.particles().copied().collect::<Vec<_>>()
        };
        let a = snapshot(42);
        assert!(!a.is_empty());
        assert_eq!(a, snapshot(42), "same seed, same particles");
        assert_ne!(a, snapshot(43), "another seed, other particles");
    }

    #[test]
    fn life_stays_within_budget_and_spawns_every_kind() {
        let mut life = Life::new(plaza(), 7);
        let cap = life.pool().capacity();
        let mut seen = Vec::new();
        let mut t = 0.0;
        // Half a minute by day, then half a minute at night.
        while t < 60_000.0 {
            let night = if t < 30_000.0 { 0.0 } else { 1.0 };
            life.tick_at(t, &whole_map(), night);
            assert!(life.pool().len() <= pool::CAPACITY);
            for p in life.particles() {
                if !seen.contains(&p.kind) {
                    seen.push(p.kind);
                }
            }
            t += 1000.0 / 60.0;
        }
        assert_eq!(life.pool().capacity(), cap, "the pool never grew");
        for kind in [Kind::Butterfly, Kind::Firefly] {
            assert!(seen.contains(&kind), "{kind:?}");
        }
    }

    #[test]
    fn nothing_spawns_far_from_the_view() {
        let mut life = Life::new(plaza(), 1);
        let far = Rect {
            x: -100_000,
            y: -100_000,
            w: 128,
            h: 64,
        };
        run(&mut life, 30_000.0, &far, 0.0);
        assert_eq!(life.particles().count(), 0);
    }

    #[test]
    fn plaza_has_anchors_for_life() {
        let a = Anchors::new(plaza());
        assert!(!a.flowers.is_empty(), "the flower beds");
        assert!(!a.trees.is_empty());
    }
}
