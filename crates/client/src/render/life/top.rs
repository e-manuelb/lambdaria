//! The layer of life on the top-down map (spec 11, ADR 024): chimney
//! smoke, trees swaying one pixel at a time, the fountain's jets and
//! ripples, water glints, butterflies by day and fireflies at night, and
//! the night itself, faded in and out around the hour.
//!
//! Where each thing is drawn:
//! - **Swaying trees and the fountain** are pictures drawn once per frame
//!   of their animation (`topdown::scene`); a frame only picks one
//!   (`sway`, `fountain_frame`), so they sort with the characters and cost
//!   nothing more than a still object.
//! - **Smoke, glints, butterflies and fireflies** are a few rectangles a
//!   frame, drawn here, only for what is in view.
//! - **The night** is the night picture of each thing (`topdown::night`,
//!   with its lit windows and lamps and their stepped glows) laid over the
//!   day picture with the opacity of the night factor (`Fade`). By day and
//!   in full night only one of the two is drawn.
//!
//! Nothing here touches the browser.

use std::f64::consts::TAU;

use lambdaria_shared::map::Map;

use super::night::{fade_in_out, night_factor};
use super::pool::Kind;
use super::{Life, near};
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::rect::Rect;
use crate::render::topdown::TILE;
use crate::render::topdown::art::{INK, hash};
use crate::render::topdown::floors::{self, Floor, GLINTS};
use crate::render::topdown::palette::{NIGHT_PLAZA, NIGHT_ROOM, WATER_D, WATER_L};

/// How the day and the night pictures are laid at one hour.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fade {
    /// How much night it is, `0.0..=1.0` (`night::night_factor`): centred
    /// on 19:00 and 06:00, with an eased hour-long fade.
    pub night: f64,
}

impl Fade {
    pub fn at(hour: f64) -> Fade {
        Fade {
            night: night_factor(hour),
        }
    }

    /// Whether it is night more than day: the one rule for everything that
    /// is either light or dark (the sea, the battle's stage, the theme of
    /// the interface).
    pub fn is_night(&self) -> bool {
        self.night >= 0.5
    }

    /// How opaque the day pictures are drawn, or `None` in full night,
    /// when the night pictures cover them completely.
    pub fn day_alpha(&self) -> Option<f64> {
        (self.night < 1.0).then_some(1.0)
    }

    /// How opaque the night pictures (lit windows and lamps, their glows,
    /// the dusky tint) are laid over the day ones, or `None` by day, when
    /// they are not drawn at all.
    pub fn night_alpha(&self) -> Option<f64> {
        (self.night > 0.0).then_some(self.night)
    }
}

/// What colour `c` turns into at night factor `night` with the scene's
/// `tint`: multiplied by the tint, as the night pass does with every
/// picture away from a light (`topdown::night`), `night` of the way. For
/// what is drawn each frame (smoke, glints, butterflies), so it darkens
/// with the pictures under it.
pub fn at_night(c: Rgba, tint: Rgba, night: f64) -> Rgba {
    let times = |v: u8, t: u8| (f64::from(v) * f64::from(t) / 255.0).round() as u8;
    let dark = Rgba {
        r: times(c.r, tint.r),
        g: times(c.g, tint.g),
        b: times(c.b, tint.b),
        a: c.a,
    };
    c.mix(dark, night)
}

/// The night tint of the plaza, or of a room.
pub fn tint(interior: bool) -> Rgba {
    if interior { NIGHT_ROOM } else { NIGHT_PLAZA }
}

/// How long a tree holds each step of its sway, in milliseconds.
pub const SWAY_STEP_MS: f64 = 650.0;

/// How far the canopy of the tree on `tile` is moved at `now`, in whole
/// pixels: in place, one right, in place, one left, a step each
/// (the reference's `tree`). Each tree has its own phase.
pub fn sway(now: f64, (x, y): (i32, i32)) -> i32 {
    let phase = hash(x, y, 9) * 4000.0;
    let step = ((now + phase) / SWAY_STEP_MS).floor() as i64;
    // Book ch. 6 (match): the four steps of the cycle, by the remainder.
    match step.rem_euclid(4) {
        1 => 1,
        3 => -1,
        _ => 0,
    }
}

/// How long the fountain shows each of its pictures, in milliseconds.
pub const FOUNTAIN_FRAME_MS: f64 = 80.0;

/// Which of the fountain's `frames` pictures shows at `now`.
pub fn fountain_frame(now: f64, frames: usize) -> usize {
    if frames == 0 {
        return 0;
    }
    ((now / FOUNTAIN_FRAME_MS).floor() as i64).rem_euclid(frames as i64) as usize
}

/// How long the island's boat, braziers and roaster smoke show each of
/// their pictures, in milliseconds (the reference's `frameNow`).
pub const BOAT_STEP_MS: u32 = 300;
pub const FLAME_STEP_MS: u32 = 160;
pub const SMOKE_STEP_MS: u32 = 260;

/// Which of `frames` pictures shows at `now`, one every `ms` milliseconds,
/// `phase` pictures ahead (so neighbouring braziers do not flicker in
/// step).
pub fn step_frame(now: f64, ms: u32, phase: i32, frames: usize) -> usize {
    if frames == 0 || ms == 0 {
        return 0;
    }
    let step = (now / f64::from(ms)).floor() as i64 + i64::from(phase);
    step.rem_euclid(frames as i64) as usize
}

/// A water tile, and whether land lies left or right of it (where the
/// shore foam is, which the glints keep off).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Water {
    pub tile: (i32, i32),
    pub land_left: bool,
    pub land_right: bool,
}

/// Every water tile of a map, found once.
pub fn water_tiles(map: &Map, interior: bool) -> Vec<Water> {
    let land = |x, y| {
        floors::floor_at(map, x, y, interior)
            .is_some_and(|f| !matches!(f, Floor::Water | Floor::Pier))
    };
    let mut out = Vec::new();
    for y in 0..i32::from(map.height()) {
        for x in 0..i32::from(map.width()) {
            if floors::floor_at(map, x, y, interior) == Some(Floor::Water) {
                out.push(Water {
                    tile: (x, y),
                    land_left: land(x - 1, y),
                    land_right: land(x + 1, y),
                });
            }
        }
    }
    out
}

/// How long the glints hold each step of their drift, in milliseconds.
pub const GLINT_STEP_MS: f64 = 450.0;
/// How wide the shore foam is at most, which a glint keeps off.
const FOAM: i32 = 3;

/// The moving glints of the water tiles in `view` (world pixels): three a
/// tile, a light dash over a darker one, drifting right and wrapping round
/// (`floors::glint`). Darkened at night like the floor under them.
pub fn draw_glints<P: Paint>(
    out: &mut P,
    water: &[Water],
    view: &Rect,
    now: f64,
    tint: Rgba,
    night: f64,
) {
    let step = (now / GLINT_STEP_MS).floor() as i64;
    let (light, dark) = (
        at_night(WATER_L, tint, night),
        at_night(WATER_D, tint, night),
    );
    // Book ch. 13 (iterators): only the tiles that reach into the view;
    // the rest of the lake costs nothing.
    let seen = water.iter().filter(|w| {
        Rect {
            x: w.tile.0 * TILE,
            y: w.tile.1 * TILE,
            w: TILE,
            h: TILE,
        }
        .intersects(view)
    });
    out.set_alpha(1.0);
    for w in seen {
        let (sx, sy) = (w.tile.0 * TILE, w.tile.1 * TILE);
        for i in 0..GLINTS {
            let (gx, gy) = floors::glint(w.tile.0, w.tile.1, i, step);
            // Off the foam along a shore to the left or the right.
            if (w.land_left && gx < FOAM) || (w.land_right && gx + 5 > TILE - FOAM) {
                continue;
            }
            out.fill_rect(sx + gx, sy + gy, 5, 1, light);
            out.fill_rect(sx + gx + 1, sy + gy + 1, 3, 1, dark);
        }
    }
}

/// How many puffs rise from a chimney at once.
const PUFFS: i32 = 5;
/// How long a puff takes to rise and fade, in milliseconds.
const PUFF_MS: f64 = 2600.0;
/// The smoke's colour, a pale grey.
const SMOKE: Rgba = Rgba::hex(0xe8e8ec);

/// How far through its rise puff `i` of the chimney at `c` is at `now`,
/// `0.0..1.0`; the puffs follow each other a fifth of a rise apart.
fn puff_age(c: (i32, i32), i: i32, now: f64) -> f64 {
    let phase = hash(c.0, c.1, 0) * 1000.0;
    let lag = f64::from(i) * PUFF_MS / f64::from(PUFFS);
    (now + phase + lag).rem_euclid(PUFF_MS) / PUFF_MS
}

/// Puff `i` of the chimney at `(x, y)` at `age`: its square's top-left
/// corner, side and opacity (the reference's smoke). It grows from 4 to 12
/// pixels across in whole steps as it rises 46 pixels, drifts right and
/// fades out.
pub fn puff((x, y): (i32, i32), i: i32, age: f64) -> (i32, i32, i32, f64) {
    let r = 2 + (age * 4.0).round() as i32;
    let px = (f64::from(x) + (age * 5.0 + f64::from(i)).sin() * 4.0 + age * 10.0).round() as i32;
    let py = (f64::from(y) - age * 46.0).round() as i32;
    (px - r, py - r, 2 * r, 0.55 * (1.0 - age))
}

/// The smoke of the chimneys near `view`.
pub fn draw_smoke<P: Paint>(
    out: &mut P,
    chimneys: &[(i32, i32)],
    view: &Rect,
    now: f64,
    tint: Rgba,
    night: f64,
) {
    let color = at_night(SMOKE, tint, night);
    // The smoke rises about 52 pixels and drifts 14 to the right: a
    // chimney further than that from the view shows none.
    for &c in chimneys
        .iter()
        .filter(|&&(x, y)| near(view, (x, y - 26), 60))
    {
        for i in 0..PUFFS {
            let (x, y, side, alpha) = puff(c, i, puff_age(c, i, now));
            out.set_alpha(alpha);
            out.fill_rect(x, y, side, side, color);
        }
    }
    out.set_alpha(1.0);
}

/// The butterflies' wing colours (the reference's), and the fireflies'.
const WINGS: [Rgba; 3] = [
    Rgba::hex(0xf2f0ea),
    Rgba::hex(0xf2c14a),
    Rgba::hex(0xe86ab0),
];
const FIREFLY: Rgba = Rgba::hex(0xf8f0a0);

/// Where a butterfly is at `now`: fluttering round its flower bed.
fn butterfly_at(x: f64, y: f64, var: f64, now: f64) -> (i32, i32) {
    let ph = var * TAU;
    let bx = x + (now / 700.0 + ph).sin() * 20.0;
    let by = y - 10.0 + (now / 430.0 + ph).sin() * 8.0;
    (bx.round() as i32, by.round() as i32)
}

/// Where a firefly is at `now`, drifting slowly, and whether it is lit:
/// it glows two beats out of three.
pub fn firefly_at(x: f64, y: f64, var: f64, now: f64) -> ((i32, i32), bool) {
    let ph = var * TAU;
    let fx = x + (now / 1300.0 + ph).sin() * 14.0;
    let fy = y + (now / 1700.0 + 2.0 * ph).cos() * 10.0;
    let lit = (now / 400.0 + var * 10.0) as i64 % 3 != 0;
    ((fx.round() as i32, fy.round() as i32), lit)
}

/// A firefly's stepped glow around its 2 × 2 body at `(x, y)`: two
/// rounded steps of a faint warm light, then the body itself.
fn firefly_glow<P: Paint>(out: &mut P, (x, y): (i32, i32), alpha: f64) {
    let faint = FIREFLY.alpha(36);
    let mid = FIREFLY.alpha(72);
    out.set_alpha(alpha);
    out.fill_rect(x - 4, y - 2, 10, 6, faint);
    out.fill_rect(x - 2, y - 4, 6, 10, faint);
    out.fill_rect(x - 2, y - 1, 6, 4, mid);
    out.fill_rect(x - 1, y - 2, 4, 6, mid);
    out.fill_rect(x, y, 2, 2, FIREFLY);
}

/// The butterflies (fading out as night comes) and the fireflies (fading
/// in) of `life` near `view`.
pub fn draw_flyers<P: Paint>(
    out: &mut P,
    life: &Life,
    view: &Rect,
    now: f64,
    tint: Rgba,
    night: f64,
) {
    for p in life.particles() {
        let a = p.age(now);
        match p.kind {
            Kind::Butterfly if night < 1.0 => {
                let (x, y) = butterfly_at(p.x, p.y, p.var, now);
                if !near(view, (x, y), 8) {
                    continue;
                }
                out.set_alpha(fade_in_out(a, 0.1, 0.1) * (1.0 - night));
                // The wings beat: apart, then together.
                let f = (now / 120.0) as i64 % 2 == 1;
                let f = i32::from(f);
                let wing = at_night(WINGS[(p.var * 3.0) as usize % 3], tint, night);
                out.fill_rect(x - 2 + f, y, 2, 2, wing);
                out.fill_rect(x + 1 - f, y, 2, 2, wing);
                out.fill_rect(x, y + 1, 1, 2, INK);
            }
            Kind::Firefly if night > 0.0 => {
                let (at, lit) = firefly_at(p.x, p.y, p.var, now);
                if lit && near(view, at, 8) {
                    firefly_glow(out, at, fade_in_out(a, 0.15, 0.15) * night);
                }
            }
            _ => {}
        }
    }
    out.set_alpha(1.0);
}

/// The moving part of a top-down scene, kept between frames: the
/// butterflies and fireflies, and the water tiles for the glints.
pub struct TopLife {
    pub life: Life,
    pub water: Vec<Water>,
}

impl TopLife {
    /// The life of `map`; a room has no sky, so no butterflies, fireflies
    /// or water there.
    pub fn new(map: &Map, interior: bool, seed: u64) -> TopLife {
        TopLife {
            life: Life::new(map, seed),
            water: if interior {
                Vec::new()
            } else {
                water_tiles(map, interior)
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use crate::render::topdown::art::{Light, Pixels};
    use crate::render::topdown::palette::WALL;
    use crate::render::topdown::scene::{Anim, stage};
    use crate::render::topdown::{night as pass, objects};
    use lambdaria_shared::map::{ObjectKind, plaza};

    /// The whole plaza, in top-down world pixels.
    fn whole_plaza() -> Rect {
        let map = plaza();
        Rect {
            x: 0,
            y: 0,
            w: i32::from(map.width()) * TILE,
            h: i32::from(map.height()) * TILE,
        }
    }

    /// A view far from everything on the map.
    const FAR: Rect = Rect {
        x: -100_000,
        y: -100_000,
        w: 1000,
        h: 800,
    };

    /// Runs `life` for `ms` milliseconds at 60 frames a second.
    fn run(life: &mut Life, from: f64, ms: f64, view: &Rect, night: f64) {
        let mut t = from;
        while t < from + ms {
            life.tick_at(t, view, night);
            t += 1000.0 / 60.0;
        }
    }

    #[test]
    fn night_factor_curve() {
        // Centred on the hour: full day at noon,
        // full night at 23:00, half way on 19:00 and 06:00 themselves.
        assert_eq!(Fade::at(12.0).night, 0.0);
        assert_eq!(Fade::at(23.0).night, 1.0);
        assert_eq!(Fade::at(19.0).night, 0.5);
        assert_eq!(Fade::at(6.0).night, 0.5);
        assert_eq!(Fade::at(18.5).night, 0.0);
        assert_eq!(Fade::at(19.5).night, 1.0);
        // The night pictures fade in over the day ones along that curve,
        // without a jump: one minute never changes them by more than a few
        // percent.
        let minute = 1.0 / 60.0;
        let mut h = 18.0;
        while h < 20.0 {
            let (a, b) = (Fade::at(h), Fade::at(h + minute));
            let alpha = |f: Fade| f.night_alpha().unwrap_or(0.0);
            assert!((alpha(b) - alpha(a)).abs() < 0.03, "{h}");
            assert!(alpha(b) >= alpha(a), "dusk only darkens: {h}");
            h += minute;
        }
        // Half way through dusk, the day pictures are still under the
        // night ones at half strength.
        let dusk = Fade::at(19.0);
        assert_eq!(dusk.day_alpha(), Some(1.0));
        assert_eq!(dusk.night_alpha(), Some(0.5));
    }

    #[test]
    fn lights_on_only_at_night() {
        // By day the night pictures, the only ones with lit windows and
        // lamps and their glows, are not drawn at all.
        for hour in [7.0, 9.0, 12.0, 15.0, 18.0, 18.5, 6.5] {
            let f = Fade::at(hour);
            assert_eq!(f.night_alpha(), None, "{hour}");
            assert_eq!(f.day_alpha(), Some(1.0), "{hour}");
        }
        // In full night only the night pictures are drawn, fully.
        for hour in [20.0, 23.0, 0.0, 3.0, 5.0] {
            let f = Fade::at(hour);
            assert_eq!(f.night_alpha(), Some(1.0), "{hour}");
            assert_eq!(f.day_alpha(), None, "{hour}");
        }
        // And the lights themselves are only in the night pictures.
        let lamp = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == ObjectKind::LampPost)
            .expect("a lamp");
        let look = objects::Look::of(plaza(), lamp);
        assert!(objects::render(&look, false).lights.is_empty());
        assert!(!objects::render(&look, true).lights.is_empty());
        // Fireflies are not drawn by day, butterflies not in full night.
        let mut life = Life::new(plaza(), 9);
        let view = whole_plaza();
        run(&mut life, 0.0, 30_000.0, &view, 1.0);
        assert!(life.particles().any(|p| p.kind == Kind::Firefly));
        assert!(life.particles().all(|p| p.kind == Kind::Firefly));
        let mut rec = Recorder::default();
        draw_flyers(&mut rec, &life, &view, 30_000.0, NIGHT_PLAZA, 0.0);
        assert!(rec.rects.is_empty(), "no fireflies by day");
        draw_flyers(&mut rec, &life, &view, 30_000.0, NIGHT_PLAZA, 1.0);
        assert!(rec.rects.iter().any(|r| r.color == FIREFLY));
    }

    #[test]
    fn animated_culled_offscreen() {
        let map = plaza();
        let pond = water_tiles(map, false);
        assert!(!pond.is_empty(), "the plaza has a lake");
        let s = stage(map, false, false, None);
        assert!(!s.smoke.is_empty(), "the houses have chimneys");
        let mut life = Life::new(map, 4);
        let view = whole_plaza();
        run(&mut life, 0.0, 20_000.0, &view, 0.0);
        assert!(life.particles().any(|p| p.kind == Kind::Butterfly));
        let draw_all = |view: &Rect, rec: &mut Recorder, now: f64| {
            draw_glints(rec, &pond, view, now, NIGHT_PLAZA, 0.0);
            draw_smoke(rec, &s.smoke, view, now, NIGHT_PLAZA, 0.0);
            draw_flyers(rec, &life, view, now, NIGHT_PLAZA, 0.0);
        };
        // Far from the map: nothing at all is drawn, at any time.
        let mut rec = Recorder::default();
        for now in [20_000.0, 20_450.0, 21_300.0] {
            draw_all(&FAR, &mut rec, now);
        }
        assert!(rec.rects.is_empty(), "{:?}", rec.rects.first());
        // In view: every kind is drawn.
        draw_all(&view, &mut rec, 20_000.0);
        assert!(rec.rects.iter().any(|r| r.color == WATER_L));
        assert!(rec.rects.iter().any(|r| r.color == SMOKE));
        assert!(rec.rects.iter().any(|r| r.color == INK), "a butterfly");
        // A view on the lake alone draws only the lake's glints: each one
        // inside a tile the view reaches.
        let w = pond[pond.len() / 2].tile;
        let small = Rect {
            x: w.0 * TILE,
            y: w.1 * TILE,
            w: TILE,
            h: TILE,
        };
        let mut rec = Recorder::default();
        draw_glints(&mut rec, &pond, &small, 0.0, NIGHT_PLAZA, 0.0);
        assert!(!rec.rects.is_empty());
        assert!(rec.rects.iter().all(|r| {
            let grown = Rect {
                x: small.x - TILE,
                y: small.y - TILE,
                w: 3 * TILE,
                h: 3 * TILE,
            };
            grown.intersects(&Rect {
                x: r.x,
                y: r.y,
                w: r.w,
                h: r.h,
            })
        }));
        // Only what the view keeps is spawned: a view far away spawns no
        // butterflies or fireflies.
        let mut far = Life::new(map, 4);
        run(&mut far, 0.0, 20_000.0, &FAR, 0.0);
        run(&mut far, 20_000.0, 20_000.0, &FAR, 1.0);
        assert_eq!(far.particles().count(), 0);
        // The swaying trees and the fountain are pieces of the scene: they
        // reach a frame only through the cull of the drawn list
        // (`order::cull_and_sort_into`), with bounds that hold every frame.
        let moving: Vec<_> = s.placed.iter().filter(|p| p.anim != Anim::Still).collect();
        assert!(moving.iter().any(|p| matches!(p.anim, Anim::Sway { .. })));
        assert!(moving.iter().any(|p| p.anim == Anim::Cycle));
        for p in moving {
            assert!(!p.bounds.intersects(&FAR));
            for f in &p.frames {
                let pic = &s.pictures[f.picture];
                let inside = f.at.0 >= p.bounds.x
                    && f.at.1 >= p.bounds.y
                    && f.at.0 + pic.w <= p.bounds.x + p.bounds.w
                    && f.at.1 + pic.h <= p.bounds.y + p.bounds.h;
                assert!(inside, "{p:?}");
            }
        }
    }

    #[test]
    fn sway_moves_whole_pixels() {
        let tile = (7, 3);
        let mut seen = [false; 3];
        let mut last = sway(0.0, tile);
        let mut changes = 0;
        // Ten seconds at 60 frames a second.
        for i in 0..600 {
            let now = f64::from(i) * 1000.0 / 60.0;
            let s = sway(now, tile);
            assert!((-1..=1).contains(&s), "{s}");
            seen[(s + 1) as usize] = true;
            // One pixel at a time, never a jump from one side to the other.
            assert!((s - last).abs() <= 1, "{last} -> {s} at {now}");
            if s != last {
                changes += 1;
            }
            last = s;
        }
        assert_eq!(seen, [true; 3]);
        // A step every 650 ms: about 15 in ten seconds, not one a frame.
        assert!((13..=17).contains(&changes), "{changes}");
        // Each tree in its own phase.
        let a: Vec<i32> = (0..20)
            .map(|i| sway(f64::from(i) * 300.0, (0, 0)))
            .collect();
        let b: Vec<i32> = (0..20)
            .map(|i| sway(f64::from(i) * 300.0, (5, 9)))
            .collect();
        assert_ne!(a, b);
        // The tree's pictures: the canopy moved by whole pixels, the trunk
        // still. The left and right pictures are the still one shifted.
        let tree = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == ObjectKind::Tree && o.variant.as_deref() != Some("pine"))
            .expect("a round tree");
        let frames = objects::Look::of(plaza(), tree).frames();
        assert_eq!(
            frames.iter().map(|l| l.sway).collect::<Vec<_>>(),
            [-1, 0, 1]
        );
        let pics: Vec<Pixels> = frames
            .iter()
            .map(|l| objects::render(l, false).upper.expect("a tree stands"))
            .collect();
        let still = &pics[1];
        for (pic, dx) in [(&pics[0], -1), (&pics[2], 1)] {
            // A canopy row, high above the trunk, is the still one moved.
            for x in 0..32 {
                assert_eq!(pic.get(x + dx, -8), still.get(x, -8), "canopy {dx}");
            }
            // The trunk's foot does not move.
            for x in 0..32 {
                assert_eq!(pic.get(x, 27), still.get(x, 27), "trunk {dx}");
            }
        }
        // Every frame stays on its footprint, beside and below.
        for pic in &pics {
            let (x, _, w, _) = pic.drawn_bounds().expect("drawn");
            assert!(x >= 0 && x + w <= TILE, "{x} {w}");
        }
    }

    #[test]
    fn cream_walls_stay_warm_at_night() {
        // The night tint is multiplied, and it is a warm grey: a cream
        // wall goes darker but never bluer than it is red (board row 19).
        let dark = at_night(WALL, NIGHT_PLAZA, 1.0);
        assert!(dark.luma() < WALL.luma() * 0.65, "{dark:?}");
        assert!(dark.r >= dark.b, "{dark:?}");
        assert!(dark.r >= dark.g, "{dark:?}");
        let room = at_night(WALL, NIGHT_ROOM, 1.0);
        assert!(room.r >= room.b, "{room:?}");
        assert_eq!(at_night(WALL, NIGHT_PLAZA, 0.0), WALL, "untouched by day");
        // The same colour the night pass gives a wall pixel away from any
        // light, so what moves matches the pictures under it.
        let mut px = Pixels::new(4, 4, (0, 0));
        px.rect(0, 0, 4, 4, WALL);
        let far_light = [Light {
            x: 900,
            y: 900,
            r: 10,
        }];
        pass::apply(&mut px, &far_light, NIGHT_PLAZA);
        assert_eq!(px.get(1, 1), dark);
        // Half way through dusk, half way there.
        let half = at_night(WALL, NIGHT_PLAZA, 0.5);
        assert!(half.luma() < WALL.luma() && half.luma() > dark.luma());
    }

    #[test]
    fn fountain_cycles_and_smoke_rises() {
        // The fountain's pictures come round in turn.
        let n = usize::from(objects::FOUNTAIN_FRAMES);
        let frames: Vec<usize> = (0..2 * n)
            .map(|i| fountain_frame(i as f64 * FOUNTAIN_FRAME_MS, n))
            .collect();
        assert_eq!(frames[..n], (0..n).collect::<Vec<_>>()[..]);
        assert_eq!(frames[n..], frames[..n]);
        // Its pictures differ (the jets and ripples move), and frame 0 is
        // the still picture of the object sheet.
        let fountain = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == ObjectKind::Fountain)
            .expect("the fountain");
        let look = objects::Look::of(plaza(), fountain);
        let pics: Vec<Pixels> = look
            .frames()
            .iter()
            .map(|l| objects::render(l, false).upper.expect("stands"))
            .collect();
        assert_eq!(pics.len(), n);
        assert_eq!(pics[0], objects::render(&look, false).upper.unwrap());
        assert_ne!(pics[0], pics[n / 2]);
        // A puff rises, grows by whole pixels and fades.
        let chimney = (400, 300);
        let mut last = puff(chimney, 0, 0.0);
        for k in 1..=20 {
            let now = puff(chimney, 0, f64::from(k) / 21.0);
            let (_, y, side, alpha) = now;
            assert!(y < last.1, "rises");
            assert!(side >= last.2 && side % 2 == 0 && (4..=12).contains(&side));
            assert!(alpha < last.3 && alpha > 0.0, "fades");
            last = now;
        }
        // The puffs of a chimney are spread over the rise.
        let mut ages: Vec<f64> = (0..PUFFS).map(|i| puff_age(chimney, i, 777.0)).collect();
        ages.sort_by(f64::total_cmp);
        for pair in ages.windows(2) {
            assert!((pair[1] - pair[0] - 0.2).abs() < 1e-9, "{ages:?}");
        }
    }
}
