//! Which part of the map is on screen. Pure arithmetic, no browser APIs, so
//! it is tested on the host.
//!
//! Three kinds of coordinates meet here:
//! - **tiles**, a `TilePos` on the map;
//! - **art pixels**, 32 per tile, the pixels the tiles are drawn in;
//! - **screen pixels**, the device pixels of the canvas. One art pixel is a
//!   `scale` × `scale` square of screen pixels.

use lambdaria_shared::map::TilePos;

use super::tiles::TILE_PX;

/// On the short side of the screen, at least this many tiles are visible.
/// Ten tiles across a phone held upright keeps the plaza readable and the
/// characters big enough to tell apart: a 360 pt wide phone at 3 device
/// pixels per point (1080 px) gets scale 3, where twelve tiles would give 2.
const MIN_TILES_ON_SHORT_SIDE: u32 = 10;

/// The largest whole number of screen pixels per art pixel that still shows
/// `MIN_TILES_ON_SHORT_SIDE` tiles. Never less than 1.
///
/// Whole numbers keep every art pixel the same size on screen; a scale of
/// 2.5 would make some pixels 2 wide and others 3.
pub fn pick_scale(screen_w: u32, screen_h: u32) -> u32 {
    let short = screen_w.min(screen_h);
    (short / (MIN_TILES_ON_SHORT_SIDE * TILE_PX as u32)).max(1)
}

/// The view of the map: the art pixel at the top-left corner of the screen,
/// and the scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Camera {
    /// Art pixel at the left edge of the screen. Negative when the map is
    /// narrower than the screen and is centred.
    pub x: i32,
    pub y: i32,
    /// Screen pixels per art pixel.
    pub scale: i32,
    /// Map size in tiles, to tell when a screen point is off the map.
    map_w: u16,
    map_h: u16,
}

impl Camera {
    /// A camera centred on `focus` (in art pixels), but never showing past
    /// the map edges. On an axis where the whole map fits on screen, the map
    /// is centred instead.
    pub fn follow(
        focus: (i32, i32),
        (map_w, map_h): (u16, u16),
        (screen_w, screen_h): (i32, i32),
        scale: i32,
    ) -> Camera {
        // The screen size in art pixels, rounded up so the last partial art
        // pixel at the edge is still covered.
        let view_w = (screen_w + scale - 1) / scale;
        let view_h = (screen_h + scale - 1) / scale;
        Camera {
            x: axis(focus.0, i32::from(map_w) * TILE_PX, view_w),
            y: axis(focus.1, i32::from(map_h) * TILE_PX, view_h),
            scale,
            map_w,
            map_h,
        }
    }

    /// The screen pixel of the top-left corner of a tile: the inverse of
    /// `screen_to_tile`, which the round-trip test checks.
    #[cfg(test)]
    pub fn tile_to_screen(&self, t: TilePos) -> (i32, i32) {
        (
            (i32::from(t.x) * TILE_PX - self.x) * self.scale,
            (i32::from(t.y) * TILE_PX - self.y) * self.scale,
        )
    }

    /// The tile cell under a screen pixel, on or off the map: off the map
    /// it may be negative or past the edge.
    pub fn screen_to_cell(&self, sx: i32, sy: i32) -> (i32, i32) {
        // `div_euclid` rounds towards minus infinity, so a point just left of
        // the map (-1) lands on tile -1 and not on tile 0.
        (
            (sx.div_euclid(self.scale) + self.x).div_euclid(TILE_PX),
            (sy.div_euclid(self.scale) + self.y).div_euclid(TILE_PX),
        )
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

/// The camera position on one axis: centred on `focus` and kept inside
/// `0..=map - view`, or centring the map when it is smaller than the view.
fn axis(focus: i32, map: i32, view: i32) -> i32 {
    if map <= view {
        -(view - map) / 2
    } else {
        (focus - view / 2).clamp(0, map - view)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The plaza: 40 × 30 tiles, so 1280 × 960 art pixels.
    const MAP: (u16, u16) = (40, 30);

    #[test]
    fn camera_clamps_to_edges() {
        // A phone-sized screen at scale 3: 130 × 280 art pixels.
        let screen = (390, 840);
        let cam = Camera::follow((0, 0), MAP, screen, 3);
        assert_eq!((cam.x, cam.y), (0, 0), "top-left corner");

        let cam = Camera::follow((1280, 960), MAP, screen, 3);
        assert_eq!((cam.x, cam.y), (1280 - 130, 960 - 280), "bottom-right");

        let cam = Camera::follow((640, 480), MAP, screen, 3);
        assert_eq!((cam.x, cam.y), (640 - 65, 480 - 140), "centred inside");

        // A screen wider than the map: the map is centred, with the same
        // empty margin on both sides.
        let cam = Camera::follow((0, 480), MAP, (1480, 600), 1);
        assert_eq!(cam.x, -100);
        assert!(cam.y >= 0 && cam.y <= 960 - 600);
    }

    #[test]
    fn screen_to_tile_round_trip() {
        for scale in [1, 2, 3, 5] {
            let cam = Camera::follow((700, 333), MAP, (1170, 2532), scale);
            for y in 0..MAP.1 {
                for x in 0..MAP.0 {
                    let tile = TilePos { x, y };
                    let (sx, sy) = cam.tile_to_screen(tile);
                    // The top-left and bottom-right screen pixels of the tile.
                    let last = TILE_PX * scale - 1;
                    assert_eq!(cam.screen_to_tile(sx, sy), Some(tile));
                    assert_eq!(cam.screen_to_tile(sx + last, sy + last), Some(tile));
                }
            }
        }
    }

    #[test]
    fn screen_outside_the_map_is_no_tile() {
        let cam = Camera::follow((0, 0), MAP, (1480, 1000), 1);
        // The map is centred: it starts 100 screen pixels from the left and
        // 20 from the top.
        assert_eq!(cam.screen_to_tile(99, 50), None);
        assert_eq!(cam.screen_to_tile(100, 19), None);
        assert_eq!(cam.screen_to_tile(100, 20), Some(TilePos { x: 0, y: 0 }));
        assert_eq!(cam.screen_to_tile(100 + 1280, 50), None);
        assert_eq!(cam.screen_to_tile(100, 20 + 960), None);
    }

    #[test]
    fn scale_is_whole_and_at_least_one() {
        // Ten tiles are 320 art pixels, so the scale is the short side
        // divided by 320, rounded down.
        assert_eq!(pick_scale(100, 100), 1);
        // A 360 × 800 phone at device pixel ratio 3: 1080 / 320 = 3.
        assert_eq!(pick_scale(1080, 2400), 3);
        // A 375 × 667 phone at device pixel ratio 2: 750 / 320 = 2.
        assert_eq!(pick_scale(750, 1334), 2);
        // A phone held upright, 1170 device pixels wide: 3.
        assert_eq!(pick_scale(1170, 2532), 3);
        // A 1440 × 900 desktop at device pixel ratio 2: 1800 / 320 = 5.
        assert_eq!(pick_scale(2880, 1800), 5);
    }
}
