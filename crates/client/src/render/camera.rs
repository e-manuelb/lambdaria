//! Which part of the top-down world is on screen (spec 11, ADR 024). Pure
//! arithmetic, no browser APIs, so it is tested on the host.
//!
//! Three kinds of coordinates meet here, as in `topdown/mod.rs`:
//! - **tiles**, a `TilePos` on the map;
//! - **world pixels**: tile `(x, y)` is the 32 × 32 square at `(32·x, 32·y)`;
//! - **screen pixels**, the device pixels of the canvas. One world pixel is
//!   a `zoom` × `zoom` square of screen pixels.
//!
//! The camera always sits on a whole world pixel: if it moved by
//! fractions, the scenery would shimmer against the player.

use lambdaria_shared::map::TilePos;

use super::rect::Rect;
use super::topdown;
#[cfg(test)]
use super::topdown::TILE;

/// Screen pixels per CSS pixel for a device pixel ratio, rounded to a
/// whole number so every pixel of the art is the same size on screen.
/// Never less than 1. The player card's portrait draws its character at
/// 1:1 with it.
pub fn pick_scale(dpr: f64) -> i32 {
    if dpr.is_finite() {
        (dpr.round() as i32).max(1)
    } else {
        1
    }
}

/// The view of the top-down world: the world pixel at the screen's top-left
/// corner, how many world pixels it shows, and the whole-number zoom from
/// `topdown::pick_zoom` (a tile about 48 CSS px on a computer, 32 on a
/// phone), raised in rooms by `topdown::room_zoom`.
///
/// The player's position is rounded to a whole world pixel once, in
/// `round_focus`; the camera is placed from that rounded position, and
/// every character is drawn through `place`, from its position rounded the
/// same way. So camera and characters sit on whole screen pixels and the
/// player never jitters against the scenery (spec 11). No easing.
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
    pub zoom: i32,
    /// The map size in tiles, to tell on-map tiles from off-map ones.
    map_w: u16,
    map_h: u16,
}

/// A position in world pixels (maybe fractional while walking), rounded to
/// the whole world pixel it is drawn on. The one rounding the camera and
/// the characters share.
pub fn round_focus((x, y): (f64, f64)) -> (i32, i32) {
    (x.round() as i32, y.round() as i32)
}

impl Camera {
    /// A camera centred on `focus` (the player, in world pixels), but never
    /// showing past the map's edges. On an axis where the whole map fits on
    /// screen, the map is centred instead. The game keeps a room's
    /// camera inside its walls (`follow_in`); the tests use this form.
    #[cfg(test)]
    pub fn follow(
        focus: (f64, f64),
        (map_w, map_h): (u16, u16),
        screen: (i32, i32),
        zoom: i32,
    ) -> Camera {
        let bounds = Rect {
            x: 0,
            y: 0,
            w: i32::from(map_w) * TILE,
            h: i32::from(map_h) * TILE,
        };
        Camera::follow_in(focus, bounds, (map_w, map_h), screen, zoom)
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
    ) -> Camera {
        let zoom = zoom.max(1);
        let w = (screen_w + zoom - 1) / zoom;
        let h = (screen_h + zoom - 1) / zoom;
        let (fx, fy) = round_focus(focus);
        Camera {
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
    /// rounded by `round_focus`, like the camera. The game reads each
    /// character's pixel-locked position (`World::drawn_px`); the tests
    /// check the rounding through this.
    #[cfg(test)]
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

/// The top-down camera's tests.
// Book ch. 11 (tests): `#[cfg(test)]` compiles this module only for
// `cargo test`, and `use super::*` brings in the items under test.
#[cfg(test)]
mod tests {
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
                let cam = Camera::follow(pos, big, screen, zoom);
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
        let cam = Camera::follow((500.4, 400.6), MAP, (1000, 800), 2);
        let player = cam.place((500.4, 400.6));
        let other = cam.place((532.4, 400.6));
        assert_eq!(other.0 - player.0, 32 * 2);
        assert_eq!(other.1, player.1);
    }

    #[test]
    fn camera_clamps_to_bounds() {
        // A 1000 × 800 screen at zoom 2 shows 500 × 400 world pixels.
        let screen = (1000, 800);
        let cam = Camera::follow((-500.0, -500.0), MAP, screen, 2);
        assert_eq!((cam.x, cam.y), (0, 0));
        let cam = Camera::follow((9000.0, 9000.0), MAP, screen, 2);
        assert_eq!((cam.x, cam.y), (1280 - 500, 960 - 400));
        // Inside, the player is in the middle.
        let cam = Camera::follow((640.0, 480.0), MAP, screen, 2);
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
            let cam = Camera::follow(focus, small, screen, 2);
            assert_eq!((cam.x, cam.y), (-(500 - 256) / 2, -(400 - 192) / 2));
        }
        // Tile (0, 0) is then under the margin's end, and off the map is
        // `None`.
        let cam = Camera::follow((0.0, 0.0), small, screen, 2);
        let (sx, sy) = ((0 - cam.x) * 2, (0 - cam.y) * 2);
        assert_eq!(cam.screen_to_tile(sx, sy), Some(TilePos { x: 0, y: 0 }));
        assert_eq!(cam.screen_to_tile(sx - 1, sy), None);
        assert_eq!(
            cam.screen_to_tile(sx + 8 * 32 * 2 - 1, sy + 6 * 32 * 2 - 1),
            Some(TilePos { x: 7, y: 5 })
        );
        assert_eq!(cam.screen_to_tile(sx + 8 * 32 * 2, sy), None);
    }

    #[test]
    fn plaza_at_the_tile_cap_is_centred_across() {
        // A 2560 × 1440 screen at dpr 2 gets zoom 4 (`pick_zoom`'s 40-tile
        // cap): the 40-tile plaza fills the width exactly, wherever the
        // player is, while the camera still follows down.
        let plaza = (40, 40);
        let screen = (5120, 2880);
        let zoom = topdown::pick_zoom(2560.0, 1440.0, 2.0);
        assert_eq!(zoom, 4);
        let top = Camera::follow((10.0, 10.0), plaza, screen, zoom);
        let bottom = Camera::follow((1270.0, 1270.0), plaza, screen, zoom);
        assert_eq!((top.x, top.w, bottom.x), (0, 1280, 0));
        assert!(top.y < bottom.y);
        // A screen just wider than the plaza shows the same margin of
        // black on both sides, not all on one.
        let cam = Camera::follow((10.0, 640.0), plaza, (5200, 2880), zoom);
        assert_eq!(cam.x, -(1300 - 1280) / 2);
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
