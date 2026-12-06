//! Which part of the isometric world is on screen. Pure arithmetic, no
//! browser APIs, so it is tested on the host.
//!
//! Three kinds of coordinates meet here:
//! - **tiles**, a `TilePos` on the map;
//! - **world pixels**, where `iso.rs` puts each tile's diamond, 64 × 32;
//! - **screen pixels**, the device pixels of the canvas. One world pixel is
//!   a `scale` × `scale` square of screen pixels.
//!
//! The camera always sits on a whole world pixel (spec 11, ADR 018): if it
//! moved by fractions, the scenery would shimmer against the player.
//!
//! `TopDownCamera` is the same idea for the top-down view of spec 11 and
//! ADR 024 (`topdown.rs`), behind `?view=topdown` until Task 9.

use lambdaria_shared::map::TilePos;

use super::iso::{self, Origin, Rect};
use super::topdown::{self, TILE};

/// Screen pixels per world pixel for a device pixel ratio. The tiles are
/// drawn at 1:1 (spec 11): one world pixel is one CSS pixel, which is
/// `dpr` device pixels, rounded to a whole number so every pixel of the art
/// is the same size on screen. Never less than 1.
pub fn pick_scale(dpr: f64) -> i32 {
    if dpr.is_finite() {
        (dpr.round() as i32).max(1)
    } else {
        1
    }
}

/// The view of the world: the world pixel at the top-left corner of the
/// screen, how many world pixels it shows, and the scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Camera {
    /// World pixel at the left edge of the screen.
    pub x: i32,
    /// World pixel at the top edge of the screen.
    pub y: i32,
    /// The screen's size in world pixels (rounded up).
    pub w: i32,
    pub h: i32,
    /// Screen pixels per world pixel.
    pub scale: i32,
    /// Where tile (0, 0) is in the world, and the map size in tiles, to
    /// turn a screen point back into a tile.
    origin: Origin,
    map_w: u16,
    map_h: u16,
}

impl Camera {
    /// A camera centred on `focus` (in world pixels, maybe fractional while
    /// the player walks), but never showing past the map's diamond's
    /// bounding box. On an axis where the whole map fits on screen, the map
    /// is centred instead.
    pub fn follow(
        focus: (f64, f64),
        origin: Origin,
        (map_w, map_h): (u16, u16),
        (screen_w, screen_h): (i32, i32),
        scale: i32,
    ) -> Camera {
        let scale = scale.max(1);
        // The screen size in world pixels, rounded up so the last partial
        // pixel at the edge is still covered.
        let w = (screen_w + scale - 1) / scale;
        let h = (screen_h + scale - 1) / scale;
        let bounds = iso::map_bounds(origin, (map_w, map_h));
        Camera {
            x: axis(focus.0, bounds.x, bounds.w, w),
            y: axis(focus.1, bounds.y, bounds.h, h),
            w,
            h,
            scale,
            origin,
            map_w,
            map_h,
        }
    }

    /// This camera, framed for a strip at the top of the screen (above the
    /// phone's chat sheet), now covering the whole screen, `screen_h`
    /// pixels tall: the player stays in the middle of the strip, and the
    /// scene still draws under the sheet.
    pub fn reach_down(self, screen_h: i32) -> Camera {
        // Book ch. 5 (struct update syntax): `..self` copies every field
        // not named here.
        Camera {
            h: ((screen_h + self.scale - 1) / self.scale).max(self.h),
            ..self
        }
    }

    /// The part of the world on screen, in world pixels.
    pub fn view(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }

    /// Where tile (0, 0) is in the world.
    pub fn origin(&self) -> Origin {
        self.origin
    }

    /// The world pixel under a screen pixel.
    pub fn screen_to_world(&self, sx: i32, sy: i32) -> (i32, i32) {
        // `div_euclid` rounds towards minus infinity, like the projection.
        (
            sx.div_euclid(self.scale) + self.x,
            sy.div_euclid(self.scale) + self.y,
        )
    }

    /// The tile cell under a screen pixel, on or off the map: off the map
    /// it may be negative or past the edge.
    pub fn screen_to_cell(&self, sx: i32, sy: i32) -> (i32, i32) {
        iso::screen_to_tile(self.origin, self.screen_to_world(sx, sy))
    }

    /// The tile under a screen pixel, or `None` off the map.
    pub fn screen_to_tile(&self, sx: i32, sy: i32) -> Option<TilePos> {
        let (tx, ty) = self.screen_to_cell(sx, sy);
        // Book ch. 9 (errors): `try_from` refuses negative or too large
        // values, and `.ok()?` turns that refusal into `None`.
        let x = u16::try_from(tx).ok()?;
        let y = u16::try_from(ty).ok()?;
        (x < self.map_w && y < self.map_h).then_some(TilePos { x, y })
    }
}

/// The view of the top-down world: the world pixel at the screen's top-left
/// corner, how many world pixels it shows, and the whole-number zoom from
/// `topdown::pick_zoom`.
///
/// The player's position is rounded to a whole world pixel once, in
/// `round_focus`; the camera is placed from that rounded position, and
/// every character is drawn through `place`, from its position rounded the
/// same way. So camera and characters sit on whole screen pixels and the
/// player never jitters against the scenery (spec 11). No easing.
// Book ch. 5 (structs): a struct of its own, so the isometric `Camera`
// above stays exactly as it was. The top-down drawing (Task 5) uses it;
// `place` and `screen_to_tile` wait for the top-down input (Task 7).
#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopDownCamera {
    /// World pixel at the left edge of the screen.
    pub x: i32,
    /// World pixel at the top edge of the screen.
    pub y: i32,
    /// The screen's size in world pixels (rounded up).
    pub w: i32,
    pub h: i32,
    /// Screen pixels per world pixel.
    pub zoom: i32,
    /// The map size in tiles, to tell on-map tiles from off-map ones.
    map_w: u16,
    map_h: u16,
}

/// A position in world pixels (maybe fractional while walking), rounded to
/// the whole world pixel it is drawn on. The one rounding the camera and
/// the characters share.
#[allow(dead_code)]
pub fn round_focus((x, y): (f64, f64)) -> (i32, i32) {
    (x.round() as i32, y.round() as i32)
}

#[allow(dead_code)]
impl TopDownCamera {
    /// A camera centred on `focus` (the player, in world pixels), but never
    /// showing past the map's edges. On an axis where the whole map fits on
    /// screen, the map is centred instead.
    pub fn follow(
        focus: (f64, f64),
        (map_w, map_h): (u16, u16),
        screen: (i32, i32),
        zoom: i32,
    ) -> TopDownCamera {
        let bounds = Rect {
            x: 0,
            y: 0,
            w: i32::from(map_w) * TILE,
            h: i32::from(map_h) * TILE,
        };
        TopDownCamera::follow_in(focus, bounds, (map_w, map_h), screen, zoom)
    }

    /// Like `follow`, but kept inside `bounds` (world pixels) instead of
    /// the map's tiles: a room's camera also shows its walls, which lie
    /// outside the map (maps sheet, wall rule).
    pub fn follow_in(
        focus: (f64, f64),
        bounds: Rect,
        (map_w, map_h): (u16, u16),
        (screen_w, screen_h): (i32, i32),
        zoom: i32,
    ) -> TopDownCamera {
        let zoom = zoom.max(1);
        let w = (screen_w + zoom - 1) / zoom;
        let h = (screen_h + zoom - 1) / zoom;
        let (fx, fy) = round_focus(focus);
        TopDownCamera {
            x: axis(f64::from(fx), bounds.x, bounds.w, w),
            y: axis(f64::from(fy), bounds.y, bounds.h, h),
            w,
            h,
            zoom,
            map_w,
            map_h,
        }
    }

    /// The part of the world on screen, in world pixels, for culling.
    pub fn view(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            w: self.w,
            h: self.h,
        }
    }

    /// The screen pixel where a character at `pos` (world pixels) is drawn:
    /// rounded by `round_focus`, like the camera.
    pub fn place(&self, pos: (f64, f64)) -> (i32, i32) {
        topdown::world_to_screen(round_focus(pos), (self.x, self.y), self.zoom)
    }

    /// The tile under a screen pixel, or `None` off the map.
    pub fn screen_to_tile(&self, sx: i32, sy: i32) -> Option<TilePos> {
        let (tx, ty) = topdown::screen_to_tile((sx, sy), (self.x, self.y), self.zoom);
        let x = u16::try_from(tx).ok()?;
        let y = u16::try_from(ty).ok()?;
        (x < self.map_w && y < self.map_h).then_some(TilePos { x, y })
    }

    /// The tile cell under a screen pixel, on or off the map, for the
    /// "can't go there" marker of a click beside the map.
    pub fn screen_to_cell(&self, sx: i32, sy: i32) -> (i32, i32) {
        topdown::screen_to_tile((sx, sy), (self.x, self.y), self.zoom)
    }
}

/// The camera position on one axis: `focus` rounded to a whole pixel and
/// put in the middle of the view, kept inside `lo..=lo + size - view`; or
/// the map centred when it is smaller than the view.
fn axis(focus: f64, lo: i32, size: i32, view: i32) -> i32 {
    if size <= view {
        lo - (view - size) / 2
    } else {
        // Rounding the focus first, then subtracting whole numbers, keeps
        // the player on the same screen pixel while it walks.
        (focus.round() as i32 - view / 2).clamp(lo, lo + size - view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 40 × 30 map (the M1 plaza's size). Its diamond's box is 2240 ×
    /// 1120 world pixels, from x = -960 to 1280 with the origin at (0, 0).
    const MAP: (u16, u16) = (40, 30);
    const O: Origin = Origin { x: 0, y: 0 };

    #[test]
    fn camera_is_whole_pixels() {
        // A walk in small, uneven steps, away from the map edges.
        let mut fx = 100.0;
        let mut fy = 500.0;
        for _ in 0..300 {
            let cam = Camera::follow((fx, fy), O, MAP, (1000, 800), 1);
            // The player, drawn at its focus rounded to a whole pixel, stays
            // on the same screen pixel: the middle of the view.
            assert_eq!(fx.round() as i32 - cam.x, 500, "focus x {fx}");
            assert_eq!(fy.round() as i32 - cam.y, 400, "focus y {fy}");
            fx += 0.37;
            fy += 0.18;
        }
        // At scale 3 a world pixel is 3 screen pixels, and the camera still
        // moves by whole world pixels.
        let cam = Camera::follow((10.4, 600.6), O, MAP, (1170, 2532), 3);
        assert_eq!((cam.w, cam.h), (390, 844));
        assert_eq!((cam.x, cam.y), (10 - 195, 601 - 422));
        assert_eq!(cam.screen_to_world(0, 0), (cam.x, cam.y));
        assert_eq!(cam.screen_to_world(2, 5), (cam.x, cam.y + 1));
    }

    #[test]
    fn camera_centres_the_player_above_the_chat_sheet() {
        // A 390 × 844 phone with a 340 px sheet: the player sits in the
        // middle of the 504 px above it, and the view still fills the
        // screen.
        let cam = Camera::follow((0.0, 560.0), O, MAP, (390, 844 - 340), 1).reach_down(844);
        assert_eq!(560 - cam.y, (844 - 340) / 2);
        assert_eq!(cam.h, 844);
        let full = Camera::follow((0.0, 560.0), O, MAP, (390, 844), 1);
        assert_eq!((cam.x, cam.w), (full.x, full.w));
    }

    #[test]
    fn camera_clamps_to_bounds() {
        let screen = (390, 844);
        // Past the top-left corner of the box.
        let cam = Camera::follow((-5000.0, -5000.0), O, MAP, screen, 1);
        assert_eq!((cam.x, cam.y), (-960, 0));
        // Past the bottom-right corner.
        let cam = Camera::follow((9000.0, 9000.0), O, MAP, screen, 1);
        assert_eq!((cam.x, cam.y), (1280 - 390, 1120 - 844));
        // Inside, the focus is in the middle.
        let cam = Camera::follow((0.0, 560.0), O, MAP, screen, 1);
        assert_eq!((cam.x, cam.y), (-195, 560 - 422));

        // A screen larger than a small map on both axes: the map is centred,
        // with the same margin on both sides.
        let small = (4, 4);
        // Box: x -128..128, y 0..128.
        let cam = Camera::follow((0.0, 0.0), O, small, (1000, 800), 1);
        assert_eq!((cam.x, cam.y), (-128 - 372, -336));
        assert_eq!(cam.screen_to_tile(500, 336), Some(TilePos { x: 0, y: 0 }));
    }

    #[test]
    fn screen_to_tile_through_the_camera() {
        let cam = Camera::follow((300.0, 500.0), O, MAP, (1000, 800), 2);
        for (x, y) in [(0, 0), (5, 9), (39, 29), (39, 0), (0, 29)] {
            let (cx, cy) = iso::tile_to_screen(O, (x, y));
            // A pixel just below the top corner, in screen pixels.
            let (sx, sy) = ((cx - cam.x) * 2, (cy + 1 - cam.y) * 2);
            let want = TilePos {
                x: x as u16,
                y: y as u16,
            };
            if (0..1000).contains(&sx) && (0..800).contains(&sy) {
                assert_eq!(cam.screen_to_tile(sx, sy), Some(want));
            }
        }
        // Above the top corner of tile (0, 0) is off the map.
        let cam = Camera::follow((0.0, 0.0), O, MAP, (1000, 800), 1);
        let (sx, sy) = (0 - cam.x, -1 - cam.y);
        assert_eq!(cam.screen_to_cell(sx, sy), (-1, -1));
        assert_eq!(cam.screen_to_tile(sx, sy), None);
    }

    #[test]
    fn scale_is_whole_and_at_least_one() {
        assert_eq!(pick_scale(1.0), 1);
        assert_eq!(pick_scale(2.0), 2);
        assert_eq!(pick_scale(2.625), 3);
        assert_eq!(pick_scale(0.5), 1);
        assert_eq!(pick_scale(f64::NAN), 1);
    }
}

/// The top-down camera's tests, in a module of their own: the isometric
/// tests above already use some of the same names.
// Book ch. 11 (tests): `#[cfg(test)]` compiles this module only for
// `cargo test`, and `use super::*` brings in the items under test.
#[cfg(test)]
mod topdown_tests {
    use super::*;

    /// A 40 × 30 map: 1280 × 960 world pixels.
    const MAP: (u16, u16) = (40, 30);

    #[test]
    fn camera_and_player_share_rounding() {
        // A walk in small, uneven steps, diagonally, away from the edges of
        // a large map, at the zooms of a computer and of a phone.
        let big = (100, 100);
        for (screen, zoom) in [((1000, 800), 2), ((1170, 2532), 3)] {
            let mut pos = (1000.0, 1000.0);
            for _ in 0..200 {
                let cam = TopDownCamera::follow(pos, big, screen, zoom);
                let (px, py) = cam.place(pos);
                // The player stays on the same whole screen pixel, the
                // middle of the view, as the camera moves under it.
                assert_eq!((px, py), (cam.w / 2 * zoom, cam.h / 2 * zoom), "{pos:?}");
                // The camera moves by whole world pixels, so the scenery
                // lands on whole multiples of the zoom, like the player.
                let (tx, ty) = topdown::world_to_screen((0, 0), (cam.x, cam.y), zoom);
                assert_eq!((tx % zoom, ty % zoom), (0, 0));
                assert_eq!((px % zoom, py % zoom), (0, 0));
                pos.0 += 0.37;
                pos.1 += 0.37;
            }
        }
        // Another character, rounded the same way, keeps a whole-pixel
        // distance to the player.
        let cam = TopDownCamera::follow((500.4, 400.6), MAP, (1000, 800), 2);
        let player = cam.place((500.4, 400.6));
        let other = cam.place((532.4, 400.6));
        assert_eq!(other.0 - player.0, 32 * 2);
        assert_eq!(other.1, player.1);
    }

    #[test]
    fn camera_clamps_to_bounds() {
        // A 1000 × 800 screen at zoom 2 shows 500 × 400 world pixels.
        let screen = (1000, 800);
        let cam = TopDownCamera::follow((-500.0, -500.0), MAP, screen, 2);
        assert_eq!((cam.x, cam.y), (0, 0));
        let cam = TopDownCamera::follow((9000.0, 9000.0), MAP, screen, 2);
        assert_eq!((cam.x, cam.y), (1280 - 500, 960 - 400));
        // Inside, the player is in the middle.
        let cam = TopDownCamera::follow((640.0, 480.0), MAP, screen, 2);
        assert_eq!((cam.x, cam.y), (640 - 250, 480 - 200));
        assert_eq!(
            cam.view(),
            Rect {
                x: 390,
                y: 280,
                w: 500,
                h: 400
            }
        );

        // A map smaller than the view on both axes is centred, with the
        // same margin on both sides, wherever the player is.
        let small = (8, 6); // 256 × 192 world pixels.
        for focus in [(0.0, 0.0), (250.0, 190.0)] {
            let cam = TopDownCamera::follow(focus, small, screen, 2);
            assert_eq!((cam.x, cam.y), (-(500 - 256) / 2, -(400 - 192) / 2));
        }
        // Tile (0, 0) is then under the margin's end, and off the map is
        // `None`.
        let cam = TopDownCamera::follow((0.0, 0.0), small, screen, 2);
        let (sx, sy) = ((0 - cam.x) * 2, (0 - cam.y) * 2);
        assert_eq!(cam.screen_to_tile(sx, sy), Some(TilePos { x: 0, y: 0 }));
        assert_eq!(cam.screen_to_tile(sx - 1, sy), None);
        assert_eq!(
            cam.screen_to_tile(sx + 8 * 32 * 2 - 1, sy + 6 * 32 * 2 - 1),
            Some(TilePos { x: 7, y: 5 })
        );
        assert_eq!(cam.screen_to_tile(sx + 8 * 32 * 2, sy), None);
    }
}
