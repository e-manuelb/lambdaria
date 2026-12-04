//! The isometric projection of spec 12.4: grid tiles to screen pixels and
//! back. Pure arithmetic, no browser APIs, so it is tested on the host.
//!
//! Each tile is a 2:1 diamond, 64 × 32 pixels, drawn at 1:1. "Screen" here
//! means world pixels: the camera (`camera.rs`) then picks which of them are
//! on the canvas. The origin `(ox, oy)` is where the top corner of tile
//! (0, 0) lands.

/// Width of a tile's diamond, in pixels.
pub const TILE_W: i32 = 64;
/// Height of a tile's diamond, in pixels.
pub const TILE_H: i32 = 32;
const HALF_W: i32 = TILE_W / 2;
const HALF_H: i32 = TILE_H / 2;

/// Where the top corner of tile (0, 0) is drawn, in world pixels.
// Book ch. 5 (structs): a named pair instead of a bare `(i32, i32)`, so the
// origin cannot be mixed up with a tile or a mouse position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Origin {
    pub x: i32,
    pub y: i32,
}

/// A rectangle in world pixels: `x..x + w` across, `y..y + h` down.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    /// Whether the two rectangles share at least one pixel.
    pub fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && other.x < self.x + self.w
            && self.y < other.y + other.h
            && other.y < self.y + self.h
    }
}

/// The top corner of tile `(x, y)`: `(ox + (x − y)·32, oy + (x + y)·16)`.
pub fn tile_to_screen(o: Origin, (x, y): (i32, i32)) -> (i32, i32) {
    (o.x + (x - y) * HALF_W, o.y + (x + y) * HALF_H)
}

/// The same projection for a point between tiles, such as a walking
/// character: `(2.5, 3.0)` is halfway from tile (2, 3) to tile (3, 3).
/// The caller rounds the result to whole pixels.
pub fn point_to_screen(o: Origin, (x, y): (f64, f64)) -> (f64, f64) {
    (
        f64::from(o.x) + (x - y) * f64::from(HALF_W),
        f64::from(o.y) + (x + y) * f64::from(HALF_H),
    )
}

/// The tile whose diamond holds the pixel `(mx, my)`, on or off the map.
///
/// Spec 12.4 writes it with fractions: `a = (mx − ox)/32`,
/// `b = (my − oy)/16`, tile = `(⌊(a + b)/2⌋, ⌊(b − a)/2⌋)`. Multiplying
/// through by 64 gives the same result in whole numbers, with no rounding
/// error: `⌊(dx + 2·dy)/64⌋` and `⌊(2·dy − dx)/64⌋`.
pub fn screen_to_tile(o: Origin, (mx, my): (i32, i32)) -> (i32, i32) {
    let (dx, dy) = (mx - o.x, my - o.y);
    // `div_euclid` rounds towards minus infinity (the `⌊⌋` of the spec), so
    // a pixel just left of tile 0 lands on tile -1, not on tile 0. Plain `/`
    // would round -0.5 up to 0.
    (
        (dx + 2 * dy).div_euclid(TILE_W),
        (2 * dy - dx).div_euclid(TILE_W),
    )
}

/// The bounding box of a `w` × `h` tile map's diamond: the map's corners
/// are the top of tile (0, 0), the right of (w − 1, 0), the bottom of
/// (w − 1, h − 1) and the left of (0, h − 1).
pub fn map_bounds(o: Origin, (w, h): (u16, u16)) -> Rect {
    let (w, h) = (i32::from(w), i32::from(h));
    // The top corners of the tiles just past the map's edges give its
    // left, right and bottom points.
    let (left, _) = tile_to_screen(o, (0, h));
    let (right, _) = tile_to_screen(o, (w, 0));
    let (_, bottom) = tile_to_screen(o, (w, h));
    Rect {
        x: left,
        y: o.y,
        w: right - left,
        h: bottom - o.y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Book ch. 11 (tests): `#[test]` functions run with `cargo test`; each
    // `assert_eq!` stops the test with both values printed when they differ.
    #[test]
    fn tile_to_screen_matches_spec() {
        let o = Origin { x: 100, y: 40 };
        assert_eq!(tile_to_screen(o, (0, 0)), (100, 40));
        // One step along x goes right and down; one along y, left and down.
        assert_eq!(tile_to_screen(o, (1, 0)), (132, 56));
        assert_eq!(tile_to_screen(o, (0, 1)), (68, 56));
        assert_eq!(tile_to_screen(o, (3, 5)), (100 - 64, 40 + 128));
        assert_eq!(tile_to_screen(o, (-2, 1)), (100 - 96, 40 - 16));
        // The fractional version agrees on whole tiles, and halfway between
        // two tiles is halfway between their corners.
        assert_eq!(point_to_screen(o, (3.0, 5.0)), (36.0, 168.0));
        assert_eq!(point_to_screen(o, (0.5, 0.0)), (116.0, 48.0));
    }

    #[test]
    fn screen_to_tile_round_trip() {
        for o in [Origin::default(), Origin { x: 13, y: -7 }] {
            for ty in -3..6 {
                for tx in -3..6 {
                    let (cx, cy) = tile_to_screen(o, (tx, ty));
                    let mut mine = 0;
                    // Every pixel of the diamond's bounding box.
                    for py in cy..cy + TILE_H {
                        for px in cx - HALF_W..cx + HALF_W {
                            let got = screen_to_tile(o, (px, py));
                            // A pixel is the point at its top-left corner,
                            // as a click's floored position is. Strictly
                            // inside the diamond, it must be this tile.
                            let ex = f64::from(px - cx);
                            let ey = f64::from(py - cy - HALF_H);
                            let inside =
                                ex.abs() / f64::from(HALF_W) + ey.abs() / f64::from(HALF_H) < 1.0;
                            if inside {
                                assert_eq!(got, (tx, ty), "pixel {px},{py} of {tx},{ty}");
                            }
                            if got == (tx, ty) {
                                mine += 1;
                            } else {
                                // The box's corners belong to the four tiles
                                // that touch this one's sides.
                                let (gx, gy) = got;
                                assert_eq!((gx - tx).abs() + (gy - ty).abs(), 1);
                            }
                        }
                    }
                    // The diamonds tile the plane: half the box is this one.
                    assert_eq!(mine, TILE_W * TILE_H / 2);
                }
            }
        }
    }

    #[test]
    fn screen_to_tile_matches_the_spec_fractions() {
        let o = Origin { x: 640, y: 0 };
        for my in -40..80 {
            for mx in 560..720 {
                let a = f64::from(mx - o.x) / 32.0;
                let b = f64::from(my - o.y) / 16.0;
                let spec = (
                    ((a + b) / 2.0).floor() as i32,
                    ((b - a) / 2.0).floor() as i32,
                );
                assert_eq!(screen_to_tile(o, (mx, my)), spec);
            }
        }
    }

    #[test]
    fn map_bounds_hold_every_corner() {
        let o = Origin { x: 10, y: 20 };
        let r = map_bounds(o, (4, 3));
        assert_eq!(
            r,
            Rect {
                x: 10 - 96,
                y: 20,
                w: 7 * 32,
                h: 7 * 16
            }
        );
        // The right corner of tile (3, 0) and the bottom of tile (3, 2).
        let (rx, _) = tile_to_screen(o, (3, 0));
        assert_eq!(rx + HALF_W, r.x + r.w);
        let (_, by) = tile_to_screen(o, (3, 2));
        assert_eq!(by + TILE_H, r.y + r.h);
    }
}
