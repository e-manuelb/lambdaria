//! The static night of the top-down pictures (`nightPass` of the approved
//! object and maps sheets): every colour is multiplied by a dusky tint,
//! except around each light, where the dark is cut away in three steps;
//! the lit colours (windows, lamps, screens, stars) keep their colour; and
//! a faint warm glow is added around each light.
//!
//! It runs once per picture, when the night art is made, never per frame.
//! The night fades in and out by laying these pictures over the day ones
//! (`life::top::Fade`).

use super::art::{Light, Pixels, blob_rows};
use super::palette::{GLOW, lit};
use crate::render::color::Rgba;

/// The three steps of dark cut around a light: radius factor, and how much
/// of the dark each one takes away.
const RINGS: [(f64, f64); 3] = [(1.0, 0.35), (0.72, 0.5), (0.45, 0.8)];
/// How strong the warm glow is.
const GLOW_ALPHA: f64 = 0.07;

/// How much of the tint each pixel of `px` gets, `0.0..=1.0`, after the
/// rings of every light are cut away.
fn darkness(px: &Pixels, lights: &[Light]) -> Vec<f64> {
    let mut dark = vec![1.0; (px.w * px.h) as usize];
    for l in lights {
        for (m, a) in RINGS {
            let r = (f64::from(l.r) * m).round() as i32;
            let ry = (f64::from(l.r) * m * 0.8).round() as i32;
            for (x, y, w) in blob_rows(l.x, l.y, r, ry) {
                let by = y + px.oy;
                if !(0..px.h).contains(&by) {
                    continue;
                }
                let x0 = (x + px.ox).max(0);
                let x1 = (x + w + px.ox).min(px.w);
                for bx in x0..x1 {
                    dark[(by * px.w + bx) as usize] *= 1.0 - a;
                }
            }
        }
    }
    dark
}

/// One channel multiplied by the tint, `k` of the way.
fn tinted(v: u8, tint: u8, k: f64) -> u8 {
    let f = 1.0 - k + k * f64::from(tint) / 255.0;
    (f64::from(v) * f).round().clamp(0.0, 255.0) as u8
}

/// Whether a colour is one of the lit colours the night leaves alone.
fn is_lit(c: Rgba) -> bool {
    lit::ALL.iter().any(|l| (l.r, l.g, l.b) == (c.r, c.g, c.b))
}

/// Turns the drawn pixels of `px` to night, with `lights` (in `px`'s local
/// pixels) and the scene's `tint`. Transparent pixels stay transparent.
pub fn apply(px: &mut Pixels, lights: &[Light], tint: Rgba) {
    let dark = darkness(px, lights);
    for by in 0..px.h {
        for bx in 0..px.w {
            let c = px.get_buf(bx, by);
            if c.a == 0 || is_lit(c) {
                continue;
            }
            let k = dark[(by * px.w + bx) as usize];
            px.set_buf(
                bx,
                by,
                Rgba {
                    r: tinted(c.r, tint.r, k),
                    g: tinted(c.g, tint.g, k),
                    b: tinted(c.b, tint.b, k),
                    a: c.a,
                },
            );
        }
    }
    // The warm glow, added (`lighter`) over everything drawn.
    let add = |v: u8, g: u8| {
        (f64::from(v) + GLOW_ALPHA * f64::from(g))
            .round()
            .min(255.0) as u8
    };
    for l in lights {
        let r = (f64::from(l.r) * 0.6).round() as i32;
        let ry = (f64::from(l.r) * 0.48).round() as i32;
        for (x, y, w) in blob_rows(l.x, l.y, r, ry) {
            for x in x..x + w {
                let (bx, by) = (x + px.ox, y + px.oy);
                let c = px.get_buf(bx, by);
                if c.a == 0 {
                    continue;
                }
                let glow = Rgba {
                    r: add(c.r, GLOW.r),
                    g: add(c.g, GLOW.g),
                    b: add(c.b, GLOW.b),
                    a: c.a,
                };
                px.set_buf(bx, by, glow);
            }
        }
    }
}

/// The night as a picture of its own, the same size and place as `like`:
/// each pixel is the colour a white pixel there turns into. Laid over a
/// character with "multiply", it darkens the character as the night pass
/// darkens the floor under it.
pub fn factor(like: &Pixels, lights: &[Light], tint: Rgba) -> Pixels {
    let mut out = Pixels::new(like.w, like.h, (like.ox, like.oy));
    let dark = darkness(&out, lights);
    for by in 0..out.h {
        for bx in 0..out.w {
            let k = dark[(by * out.w + bx) as usize];
            let c = Rgba {
                r: tinted(255, tint.r, k),
                g: tinted(255, tint.g, k),
                b: tinted(255, tint.b, k),
                a: 255,
            };
            out.set_buf(bx, by, c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::topdown::palette::NIGHT_PLAZA;

    #[test]
    fn night_darkens_but_lights_cut_the_dark() {
        let mut px = Pixels::new(200, 40, (0, 0));
        px.rect(0, 0, 200, 40, Rgba::WHITE);
        px.rect(100, 20, 1, 1, lit::LAMP);
        apply(
            &mut px,
            &[Light {
                x: 20,
                y: 20,
                r: 20,
            }],
            NIGHT_PLAZA,
        );
        // Far from the light: the tint itself.
        assert_eq!(px.get(190, 20), NIGHT_PLAZA);
        // Under the light: brighter than the tint.
        assert!(px.get(20, 20).luma() > NIGHT_PLAZA.luma());
        // A lit colour is kept.
        assert_eq!(px.get(100, 20), lit::LAMP);
        // The factor picture agrees with the pass on a white floor.
        let f = factor(
            &px,
            &[Light {
                x: 20,
                y: 20,
                r: 20,
            }],
            NIGHT_PLAZA,
        );
        assert_eq!(f.get(190, 20), NIGHT_PLAZA);
    }
}
