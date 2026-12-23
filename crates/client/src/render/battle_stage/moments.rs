//! What the battle's stage shows at each instant: pure functions of the
//! moment and of the time since it began. Everything moves in steps, never
//! eased, like the rest of the pixel art.

use crate::render::boss::{self, Frame, Pose};

/// What is happening on the stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Moment {
    /// Nobody acts.
    #[default]
    Idle,
    /// The far side attacks: a blow flies at the target.
    Attack,
    /// A right answer: the far side flashes white and steps back.
    Right,
    /// A wrong answer: the target turns red and shakes.
    Wrong,
    /// The far side has lost.
    Defeated,
    /// The far side has won: the near side fades.
    Victorious,
}

impl Moment {
    /// Every moment, for the tests and the debug sheet.
    #[cfg(any(test, debug_assertions))]
    pub const ALL: [Moment; 6] = [
        Moment::Idle,
        Moment::Attack,
        Moment::Right,
        Moment::Wrong,
        Moment::Defeated,
        Moment::Victorious,
    ];

    /// How the far side holds itself.
    fn pose(self) -> Pose {
        match self {
            Moment::Idle | Moment::Wrong => Pose::Idle,
            Moment::Attack => Pose::Attack,
            Moment::Right => Pose::Hit,
            Moment::Defeated => Pose::Defeated,
            Moment::Victorious => Pose::Victorious,
        }
    }
}

/// How many steps the blow takes to reach its target.
pub const BLOW_STEPS: u8 = 8;
/// When the blow leaves (the attack's second frame) and how long each of
/// its steps shows. The last step, with its sparks, stays longer.
const BLOW_AFTER_MS: f64 = 260.0;
const BLOW_STEP_MS: f64 = 60.0;
const BLOW_LANDED_MS: f64 = 240.0;
/// When the blow is gone.
const BLOW_OVER_MS: f64 = BLOW_AFTER_MS + BLOW_STEPS as f64 * BLOW_STEP_MS + BLOW_LANDED_MS;
/// The knock-back of a player on the far side, in art pixels, step by step:
/// the boss's own (`boss::frame_at`), whose picture already has it.
const BACK: [i32; 3] = [1, 2, 1];
const BACK_STEP_MS: f64 = 110.0;
/// The target's shake, in art pixels. It ends where it began.
const SHAKE: [i32; 6] = [-2, 2, -2, 1, -1, 0];
const SHAKE_STEP_MS: f64 = 80.0;
/// When the boss's fall is over (`boss::frame_at`, three frames).
const FALLEN_MS: f64 = 640.0;

/// The stage at one instant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shown {
    /// The boss's frame.
    pub far: Frame,
    /// A player on the far side: all white, and how many art pixels back.
    pub flash: bool,
    pub back: i32,
    /// How many steps the blow has gone, `1..=BLOW_STEPS`.
    pub blow: Option<u8>,
    /// The target is hurt, this many art pixels from its place.
    pub hurt: Option<i32>,
    /// Whoever lost is faded. A boss falls instead.
    pub far_faded: bool,
    pub near_faded: bool,
    /// Whether a later instant looks different, so the screen must ask the
    /// browser for another frame. Always `false` under reduced motion.
    pub moving: bool,
}

/// What `moment`, begun at `since`, shows at `now` (milliseconds). `boss`
/// is whether the far side is one: a boss breathes, a player stands still.
/// `still` is reduced motion: how the moment ends, at once.
/// A time that is not finite shows the end too: it would never pass, and the
/// screen would ask for frames for ever.
pub fn shown(moment: Moment, boss: bool, since: f64, now: f64, still: bool) -> Shown {
    let still = still || !since.is_finite() || !now.is_finite();
    // A moment that has not begun yet shows its start.
    let t = if still { 0.0 } else { (now - since).max(0.0) };
    let far = if moment == Moment::Attack && !still && t < BLOW_OVER_MS {
        // The boss's own attack is over before the blow lands. Here its arm
        // stays up and its mouth open until the blow is gone.
        Frame::still(Pose::Attack, u8::from(t >= BLOW_AFTER_MS))
    } else {
        boss::frame_at(moment.pose(), since, now, still)
    };
    let settled = Shown {
        far,
        flash: false,
        back: 0,
        blow: None,
        hurt: None,
        far_faded: moment == Moment::Defeated && !boss,
        near_faded: moment == Moment::Victorious,
        moving: false,
    };
    if still {
        return settled;
    }
    // Book ch. 5 (struct update syntax): each arm names only what differs.
    let playing = match moment {
        Moment::Attack => Shown {
            blow: blow_step(t),
            moving: t < BLOW_OVER_MS,
            ..settled
        },
        Moment::Right => {
            let back = step(&BACK, t, BACK_STEP_MS);
            Shown {
                flash: t < BACK_STEP_MS,
                back: back.unwrap_or(0),
                moving: back.is_some(),
                ..settled
            }
        }
        Moment::Wrong => {
            let hurt = step(&SHAKE, t, SHAKE_STEP_MS);
            Shown {
                hurt,
                moving: hurt.is_some(),
                ..settled
            }
        }
        Moment::Defeated => Shown {
            moving: boss && t < FALLEN_MS,
            ..settled
        },
        Moment::Idle | Moment::Victorious => settled,
    };
    Shown {
        // A boss that still stands never stops breathing.
        moving: playing.moving || (boss && moment != Moment::Defeated),
        ..playing
    }
}

/// The value of `steps` showing at `t`, each for `each` milliseconds;
/// `None` once they are over.
fn step(steps: &[i32], t: f64, each: f64) -> Option<i32> {
    // A float too big for the integer becomes its largest value, which is
    // past the end, so `get` answers `None`.
    steps.get((t / each) as usize).copied()
}

/// How far the blow has gone at `t`.
fn blow_step(t: f64) -> Option<u8> {
    let flying = t - BLOW_AFTER_MS;
    let landed = f64::from(BLOW_STEPS) * BLOW_STEP_MS;
    if !(0.0..landed + BLOW_LANDED_MS).contains(&flying) {
        return None;
    }
    Some(((flying / BLOW_STEP_MS) as u8 + 1).min(BLOW_STEPS))
}

/// One square of the blow: its centre and side, in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Block {
    pub x: f64,
    pub y: f64,
    pub size: f64,
}

/// The fewest squares the whole blow has. Not fewer than its steps, so
/// each step adds one.
pub const BLOCK_LEAST: usize = BLOW_STEPS as usize + 1;
/// And the most, whatever the stage's size.
const BLOCK_MOST: usize = 64;

/// The squares of the blow after `step` steps along `path`: evenly apart
/// and growing, the first at the start, the last exactly at the end.
pub fn blow(path: [(f64, f64); 4], phone: bool, step: u8) -> Vec<Block> {
    const SAMPLES: usize = 100;
    let points: Vec<(f64, f64)> = (0..=SAMPLES)
        .map(|i| on_curve(path, i as f64 / SAMPLES as f64))
        .collect();
    // How long the way is up to each point. Book ch. 13 (iterators):
    // `windows(2)` pairs each point with the next, `scan` keeps the sum.
    let lengths: Vec<f64> = std::iter::once(0.0)
        .chain(points.windows(2).scan(0.0, |sum, p| {
            *sum += (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
            Some(*sum)
        }))
        .collect();
    let total = lengths[SAMPLES];
    let (apart, small, growth) = if phone {
        (17.0, 4.0, 7.0)
    } else {
        (28.0, 6.0, 10.0)
    };
    let last = ((total / apart).round() as usize + 1).clamp(BLOCK_LEAST, BLOCK_MOST) - 1;
    let step = usize::from(step.min(BLOW_STEPS));
    if step == 0 {
        return Vec::new();
    }
    let reached = last * step / usize::from(BLOW_STEPS);
    (0..=reached)
        .map(|j| {
            let part = j as f64 / last as f64;
            // The first point at least this far along the way.
            let i = lengths.partition_point(|&l| l < total * part);
            // The two ends are the path's own, free of rounding.
            let (x, y) = if j == last { path[3] } else { points[i] };
            Block {
                x,
                y,
                size: (small + part * growth).round(),
            }
        })
        .collect()
}

/// The side of a spark, in CSS pixels.
pub const SPARK: f64 = 5.0;

/// The top-left corners of the four sparks around the `end` of a blow that
/// has landed: around the body of somebody alone, who is hit from the right,
/// or over the head of one of a group, who is hit from above.
pub fn sparks(end: (f64, f64), alone: bool) -> [(f64, f64); 4] {
    let around = if alone {
        [(-2.0, -18.0), (14.0, -12.0), (16.0, 8.0), (2.0, 18.0)]
    } else {
        [(-18.0, 0.0), (-12.0, -12.0), (13.0, -12.0), (19.0, 0.0)]
    };
    // Book ch. 3 (arrays): `map` on an array gives an array, still of four.
    around.map(|(dx, dy)| (end.0 + dx, end.1 + dy))
}

/// The point a fraction `t` along the curve that starts at the first
/// point, ends at the last and is pulled by the two between.
fn on_curve([a, b, c, d]: [(f64, f64); 4], t: f64) -> (f64, f64) {
    let u = 1.0 - t;
    let mix = |a: f64, b: f64, c: f64, d: f64| {
        u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
    };
    (mix(a.0, b.0, c.0, d.0), mix(a.1, b.1, c.1, d.1))
}
