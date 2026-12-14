//! The drawing surface of the top-down art: a plain RGBA pixel buffer the
//! floors and objects are painted into, pixel by pixel, exactly as the
//! approved references paint their canvases. Pure Rust, no browser APIs:
//! the tests measure the very pixels the game shows, and `cache.rs` hands
//! the finished buffers to the browser once.
//!
//! Also the few helpers every drawing shares, ported from the references
//! (`docs/superpowers/specs/assets/top-down-objects.html`): the tile hash,
//! the elliptic `blob` and the λ glyph.

use crate::render::color::Rgba;
use crate::render::paint::Paint;

/// The dark ink of every outline (the references' `INK`).
pub const INK: Rgba = Rgba::hex(0x1d1a24);

/// Black at opacity `a` (`0.0..=1.0`): the references' soft shadows,
/// `rgba(0,0,0,.2)`.
pub fn dark(a: f64) -> Rgba {
    Rgba::BLACK.alpha((a * 255.0).round() as u8)
}

/// White at opacity `a`, for the light edge of a roof.
pub fn light(a: f64) -> Rgba {
    Rgba::WHITE.alpha((a * 255.0).round() as u8)
}

/// The references' tile hash: a number in `0.0..1.0` that only depends on
/// `(x, y, s)`, so every variant (a tuft, a pebble, a stone's colour) is
/// the same on every load and every machine.
///
/// It is a bit-exact port of the JavaScript, including where JavaScript
/// multiplies in floating point before cutting to 32 bits, so the game
/// draws the very tufts and stones of the approved pictures.
pub fn hash(x: i32, y: i32, s: i32) -> f64 {
    // `| 0` in JavaScript keeps the low 32 bits of an exact integer:
    // `as i32` on an `i64` does the same.
    let sum =
        i64::from(x) * 374_761_393 + i64::from(y) * 668_265_263 + i64::from(s) * 2_147_483_647;
    let h = sum as i32;
    let h = h ^ ((h as u32 >> 13) as i32);
    // This product can pass 2^53, where a double drops its low bits; the
    // reference cuts that rounded double to 32 bits, so we do too.
    let p = f64::from(h) * 1_274_126_177.0;
    let h = p.rem_euclid(4_294_967_296.0) as u32 as i32;
    let h = (h ^ ((h as u32 >> 16) as i32)) as u32;
    f64::from(h) / 4_294_967_296.0
}

/// `hash(..) * n | 0`: a whole number in `0..n`.
pub fn pick(x: i32, y: i32, s: i32, n: i32) -> i32 {
    (hash(x, y, s) * f64::from(n)) as i32
}

/// A light source drawn into a picture: where it shines (in the picture's
/// own pixels) and how far. The night pass (`night.rs`) cuts the dark
/// around it in steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Light {
    pub x: i32,
    pub y: i32,
    pub r: i32,
}

/// An RGBA buffer, 4 bytes per pixel, row by row: the layout the browser's
/// `ImageData` takes as it is. Drawing uses local coordinates, shifted by
/// an origin, so an object is drawn around its footprint's top-left corner
/// (`0, 0`) even when its roof rises above it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pixels {
    pub w: i32,
    pub h: i32,
    /// The buffer pixel that local `(0, 0)` falls on.
    pub ox: i32,
    pub oy: i32,
    data: Vec<u8>,
}

impl Pixels {
    /// A transparent `w` × `h` buffer whose local `(0, 0)` is at buffer
    /// pixel `(ox, oy)`.
    pub fn new(w: i32, h: i32, (ox, oy): (i32, i32)) -> Pixels {
        let (w, h) = (w.max(0), h.max(0));
        Pixels {
            w,
            h,
            ox,
            oy,
            data: vec![0; (w * h * 4) as usize],
        }
    }

    /// The bytes, ready for `ImageData`.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The byte index of buffer pixel `(bx, by)`, or `None` outside.
    fn index(&self, bx: i32, by: i32) -> Option<usize> {
        ((0..self.w).contains(&bx) && (0..self.h).contains(&by))
            .then(|| ((by * self.w + bx) * 4) as usize)
    }

    /// The colour at local `(x, y)`; transparent outside the buffer.
    pub fn get(&self, x: i32, y: i32) -> Rgba {
        self.get_buf(x + self.ox, y + self.oy)
    }

    /// The colour at buffer pixel `(bx, by)`.
    pub fn get_buf(&self, bx: i32, by: i32) -> Rgba {
        match self.index(bx, by) {
            Some(i) => Rgba {
                r: self.data[i],
                g: self.data[i + 1],
                b: self.data[i + 2],
                a: self.data[i + 3],
            },
            None => Rgba::BLACK.alpha(0),
        }
    }

    /// Replaces buffer pixel `(bx, by)`, with no blending.
    pub fn set_buf(&mut self, bx: i32, by: i32, c: Rgba) {
        if let Some(i) = self.index(bx, by) {
            self.data[i..i + 4].copy_from_slice(&[c.r, c.g, c.b, c.a]);
        }
    }

    /// Lays colour `c` over buffer pixel `(bx, by)` ("source-over", the
    /// canvas default): opaque colours replace, translucent ones mix.
    pub fn blend_buf(&mut self, bx: i32, by: i32, c: Rgba) {
        if c.a == 0 {
            return;
        }
        if c.a == 255 {
            self.set_buf(bx, by, c);
            return;
        }
        let under = self.get_buf(bx, by);
        let sa = f64::from(c.a) / 255.0;
        let da = f64::from(under.a) / 255.0;
        let oa = sa + da * (1.0 - sa);
        let mix = |s: u8, d: u8| {
            let v = (f64::from(s) * sa + f64::from(d) * da * (1.0 - sa)) / oa;
            v.round().clamp(0.0, 255.0) as u8
        };
        self.set_buf(
            bx,
            by,
            Rgba {
                r: mix(c.r, under.r),
                g: mix(c.g, under.g),
                b: mix(c.b, under.b),
                a: (oa * 255.0).round() as u8,
            },
        );
    }

    /// Swaps colours exactly (`recolor` of the islands reference): every
    /// drawn pixel whose red, green and blue are those of a `from` takes
    /// its `to`'s, keeping its own opacity. The biome tint of the generic
    /// island (M4 Task 17) is such a list of swaps.
    pub fn swap(&mut self, swaps: &[(Rgba, Rgba)]) {
        if swaps.is_empty() {
            return;
        }
        // Book ch. 8 (vectors and slices): `as_chunks_mut` views the bytes
        // as an array of `[u8; 4]`, one per pixel, changed in place.
        let (pixels, _) = self.data.as_chunks_mut::<4>();
        for px in pixels {
            if px[3] == 0 {
                continue;
            }
            let found = swaps
                .iter()
                .find(|(from, _)| [from.r, from.g, from.b] == px[..3]);
            if let Some((_, to)) = found {
                px[..3].copy_from_slice(&[to.r, to.g, to.b]);
            }
        }
    }

    /// Fills a rectangle in local coordinates (the references' `R`).
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        let x0 = (x + self.ox).max(0);
        let y0 = (y + self.oy).max(0);
        let x1 = (x + w + self.ox).min(self.w);
        let y1 = (y + h + self.oy).min(self.h);
        for by in y0..y1 {
            for bx in x0..x1 {
                self.blend_buf(bx, by, c);
            }
        }
    }

    /// An ellipse made of one rectangle per row (the references' `blob`):
    /// `r` across, `ry` up and down (`0` means round).
    pub fn blob(&mut self, cx: i32, cy: i32, r: i32, c: Rgba, ry: i32) {
        for (x, y, w) in blob_rows(cx, cy, r, ry) {
            self.rect(x, y, w, 1, c);
        }
    }

    /// The λ of Lambdaria, 5 × 7 cells of `s` pixels.
    pub fn lambda(&mut self, x: i32, y: i32, s: i32, c: Rgba) {
        const ROWS: [&str; 7] = [
            "11000", "01000", "01000", "00100", "01100", "10010", "10001",
        ];
        for (ry, row) in (0..).zip(ROWS) {
            for (rx, bit) in (0..).zip(row.bytes()) {
                if bit == b'1' {
                    self.rect(x + rx * s, y + ry * s, s, s, c);
                }
            }
        }
    }

    /// The closed dark outline of the references: every transparent pixel
    /// that touches a drawn one (left, right, above, below) turns `INK`,
    /// but only inside the footprint's columns `0..w` and above its bottom
    /// edge `h` (local pixels), so the outline never leaves the footprint.
    pub fn outline(&mut self, w: i32, h: i32) {
        let before = self.clone();
        let on = |bx: i32, by: i32| before.get_buf(bx, by).a > 0;
        let (x0, x1) = (self.ox.max(0), (self.ox + w).min(self.w));
        let y1 = (self.oy + h).min(self.h);
        for by in 0..y1 {
            for bx in x0..x1 {
                if on(bx, by) {
                    continue;
                }
                if on(bx - 1, by) || on(bx + 1, by) || on(bx, by - 1) || on(bx, by + 1) {
                    self.set_buf(bx, by, INK);
                }
            }
        }
    }

    /// Lays `other` over this buffer with its local `(0, 0)` on local
    /// `(x, y)` here.
    pub fn draw(&mut self, other: &Pixels, x: i32, y: i32) {
        for by in 0..other.h {
            for bx in 0..other.w {
                let c = other.get_buf(bx, by);
                self.blend_buf(bx - other.ox + x + self.ox, by - other.oy + y + self.oy, c);
            }
        }
    }

    /// The smallest buffer rectangle holding every drawn pixel, as
    /// `(x, y, w, h)` in local coordinates; `None` if nothing is drawn.
    pub fn drawn_bounds(&self) -> Option<(i32, i32, i32, i32)> {
        let mut b: Option<(i32, i32, i32, i32)> = None;
        for by in 0..self.h {
            for bx in 0..self.w {
                if self.get_buf(bx, by).a == 0 {
                    continue;
                }
                let (x, y) = (bx - self.ox, by - self.oy);
                b = Some(match b {
                    None => (x, y, x, y),
                    Some((x0, y0, x1, y1)) => (x0.min(x), y0.min(y), x1.max(x), y1.max(y)),
                });
            }
        }
        b.map(|(x0, y0, x1, y1)| (x0, y0, x1 - x0 + 1, y1 - y0 + 1))
    }

    /// A copy of the local rectangle `(x, y, w, h)`, with the same local
    /// coordinates.
    pub fn crop(&self, (x, y, w, h): (i32, i32, i32, i32)) -> Pixels {
        let mut out = Pixels::new(w, h, (-x, -y));
        for by in 0..h {
            for bx in 0..w {
                out.set_buf(bx, by, self.get(x + bx, y + by));
            }
        }
        out
    }
}

/// The rows of a `blob`: `(x, y, width)` for each row from top to bottom.
pub fn blob_rows(cx: i32, cy: i32, r: i32, ry: i32) -> impl Iterator<Item = (i32, i32, i32)> {
    let ry = if ry == 0 { r } else { ry };
    // Book ch. 13 (closures): `move` copies `cx`, `cy`, `r` and `ry` into the
    // closure, so the iterator can outlive this call.
    (-ry..=ry).map(move |dy| {
        let k = 1.0 - f64::from(dy * dy) / f64::from(ry * ry);
        let w = (f64::from(r) * k.max(0.0).sqrt()).floor() as i32;
        (cx - w, cy + dy, 2 * w + 1)
    })
}

// Book ch. 10 (traits): the shared `Paint` trait lets code written for the
// canvas (the minimap, the tests' `Recorder`) also paint into a buffer.
impl Paint for Pixels {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.rect(x, y, w, h, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_matches_the_reference() {
        // Values printed by the reference's JavaScript `hash`.
        for ((x, y, s), want) in [
            ((3, 7, 0), 260_807_307u32),
            ((-5, 2, 40), 27_887_401),
            ((1300, 900, 310), 294_003_590),
            ((1, 2, 20), 4_080_034_096),
            ((0, 0, 0), 0),
            ((39, 39, 203), 2_632_786_157),
        ] {
            assert_eq!(
                (hash(x, y, s) * 4_294_967_296.0) as u32,
                want,
                "{x},{y},{s}"
            );
        }
    }

    #[test]
    fn swap_changes_exact_colours_only() {
        let (from, to) = (Rgba::hex(0x7aa84c), Rgba::hex(0x7a6a58));
        let mut p = Pixels::new(4, 1, (0, 0));
        p.rect(0, 0, 1, 1, from);
        p.rect(1, 0, 1, 1, Rgba::hex(0x7aa84d));
        p.set_buf(2, 0, from.alpha(128));
        p.swap(&[(from, to)]);
        assert_eq!(p.get(0, 0), to);
        assert_eq!(p.get(1, 0), Rgba::hex(0x7aa84d), "one step off: kept");
        assert_eq!(p.get(2, 0), to.alpha(128), "its own opacity");
        assert_eq!(p.get(3, 0).a, 0, "nothing drawn stays nothing");
    }

    #[test]
    fn translucent_colours_mix() {
        let mut p = Pixels::new(2, 1, (0, 0));
        p.rect(0, 0, 2, 1, Rgba::hex(0xffffff));
        p.rect(0, 0, 1, 1, dark(0.5));
        assert_eq!(p.get(0, 0), Rgba::hex(0x7f7f7f));
        assert_eq!(p.get(1, 0), Rgba::WHITE);
    }

    #[test]
    fn outline_stays_in_the_footprint() {
        // A 2 × 2 dot in a 1-tile-wide footprint of 4 px, at its right edge.
        let mut p = Pixels::new(8, 8, (2, 2));
        p.rect(2, 1, 2, 2, Rgba::WHITE);
        p.outline(4, 4);
        assert_eq!(p.get(1, 1), INK, "left of the dot");
        assert_eq!(p.get(4, 1).a, 0, "right of the footprint: no outline");
        assert_eq!(p.get(2, 0), INK, "above");
    }
}
