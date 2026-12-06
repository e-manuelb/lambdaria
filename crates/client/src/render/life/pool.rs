//! The particles of the layer of life, a fixed pool to keep them in, and
//! the small random number generator that places them.

/// The most particles alive at once. The pool allocates room for exactly
/// this many when it is made and never more.
pub const CAPACITY: usize = 40;

/// A small, fast random number generator (SplitMix64). The same seed always
/// gives the same numbers, so the tests can replay a spawn sequence. Not for
/// anything secret.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        // Book ch. 3 (integer overflow): the mixing is meant to wrap around,
        // and the `wrapping_*` methods say so.
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number in `0.0..1.0`.
    pub fn unit(&mut self) -> f64 {
        // The top 53 bits fill an `f64`'s mantissa exactly.
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// A number in `lo..hi`.
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }

    /// An index in `0..n`; `n` must not be 0.
    pub fn below(&mut self, n: usize) -> usize {
        (self.unit() * n as f64) as usize % n
    }
}

/// What a particle is; each kind moves and looks its own way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A butterfly, by day.
    Butterfly,
    /// A firefly, at night.
    Firefly,
}

/// One particle. Its position is a function of its age, so nothing about it
/// changes after it is spawned: drawing reads it, and the pool drops it when
/// its life is over.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Particle {
    pub kind: Kind,
    /// Where it starts, in art pixels on the map.
    pub x: f64,
    pub y: f64,
    /// When it was spawned and how long it lives, in milliseconds.
    pub born_ms: f64,
    pub life_ms: f64,
    /// `0.0..1.0`, its own phase and colour, so no two look alike.
    pub var: f64,
}

impl Particle {
    /// How far through its life it is at `now`: 0 at birth, 1 at the end.
    pub fn age(&self, now: f64) -> f64 {
        ((now - self.born_ms) / self.life_ms).clamp(0.0, 1.0)
    }

    pub fn alive(&self, now: f64) -> bool {
        now < self.born_ms + self.life_ms
    }
}

/// The live particles, in room for `CAPACITY` reserved once.
#[derive(Debug)]
pub struct Pool {
    // Book ch. 8 (vectors): `with_capacity` reserves the memory up front.
    // `spawn` never pushes past that capacity and `retain` keeps it, so the
    // vector never reallocates: a dead particle's slot is simply reused.
    items: Vec<Particle>,
}

impl Default for Pool {
    fn default() -> Self {
        Pool::new()
    }
}

impl Pool {
    pub fn new() -> Pool {
        Pool {
            items: Vec::with_capacity(CAPACITY),
        }
    }

    /// Adds a particle if there is room; `false` when the pool is full.
    pub fn spawn(&mut self, p: Particle) -> bool {
        if self.items.len() < CAPACITY {
            self.items.push(p);
            true
        } else {
            false
        }
    }

    /// Drops every particle whose life is over at `now`.
    pub fn expire(&mut self, now: f64) {
        // Book ch. 13 (closures): `retain` calls the closure on each
        // particle and keeps the ones it says yes to, in place.
        self.items.retain(|p| p.alive(now));
    }

    pub fn iter(&self) -> impl Iterator<Item = &Particle> {
        self.items.iter()
    }

    /// How many live particles are of `kind`.
    pub fn count(&self, kind: Kind) -> usize {
        self.items.iter().filter(|p| p.kind == kind).count()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    #[cfg(test)]
    pub fn capacity(&self) -> usize {
        self.items.capacity()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn butterfly(born_ms: f64) -> Particle {
        Particle {
            kind: Kind::Butterfly,
            x: 0.0,
            y: 0.0,
            born_ms,
            life_ms: 1000.0,
            var: 0.5,
        }
    }

    #[test]
    fn pool_never_grows() {
        let mut pool = Pool::new();
        let cap = pool.capacity();
        let start = pool.items.as_ptr();
        assert!(cap >= CAPACITY);
        let mut accepted = 0;
        for i in 0..10 * CAPACITY {
            if pool.spawn(butterfly(i as f64)) {
                accepted += 1;
            }
            assert!(pool.len() <= CAPACITY);
        }
        assert_eq!(accepted, CAPACITY);
        assert_eq!(pool.capacity(), cap, "no reallocation");
        assert_eq!(pool.items.as_ptr(), start, "the same allocation");
    }

    #[test]
    fn particles_expire_and_are_reused() {
        let mut pool = Pool::new();
        let start = pool.items.as_ptr();
        for _ in 0..CAPACITY {
            assert!(pool.spawn(butterfly(0.0)));
        }
        assert!(!pool.spawn(butterfly(0.0)), "full");
        pool.expire(999.0);
        assert_eq!(pool.len(), CAPACITY, "still alive");
        pool.expire(1000.0);
        assert_eq!(pool.len(), 0, "all expired");
        // The freed room takes new particles, in the same memory.
        for _ in 0..CAPACITY {
            assert!(pool.spawn(butterfly(1000.0)));
        }
        assert_eq!(pool.items.as_ptr(), start);
        assert_eq!(pool.count(Kind::Butterfly), CAPACITY);
        assert_eq!(pool.count(Kind::Firefly), 0);
    }

    #[test]
    fn age_runs_from_zero_to_one() {
        let p = butterfly(500.0);
        assert_eq!(p.age(500.0), 0.0);
        assert_eq!(p.age(1000.0), 0.5);
        assert_eq!(p.age(9000.0), 1.0);
        assert!(p.alive(1499.0));
        assert!(!p.alive(1500.0));
    }

    #[test]
    fn rng_is_repeatable_and_in_range() {
        let (mut a, mut b, mut c) = (Rng::new(7), Rng::new(7), Rng::new(8));
        let xs: Vec<u64> = (0..5).map(|_| a.next_u64()).collect();
        let ys: Vec<u64> = (0..5).map(|_| b.next_u64()).collect();
        let zs: Vec<u64> = (0..5).map(|_| c.next_u64()).collect();
        assert_eq!(xs, ys);
        assert_ne!(xs, zs);
        for _ in 0..1000 {
            let u = a.unit();
            assert!((0.0..1.0).contains(&u));
            assert!(a.below(3) < 3);
            let r = a.range(2.0, 5.0);
            assert!((2.0..5.0).contains(&r));
        }
    }
}
