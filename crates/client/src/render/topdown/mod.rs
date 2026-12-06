//! The top-down projection of spec 11 and ADR 024: tile to screen and back,
//! and the whole-number zoom. Pure arithmetic, no browser APIs, so it is
//! tested on the host.
//!
//! Three kinds of coordinates meet here, as in `iso.rs`:
//! - **tiles**, `(x, y)` on the map;
//! - **world pixels**: tile `(x, y)` is the 32 × 32 square whose top-left
//!   corner is at `(32·x, 32·y)`;
//! - **screen pixels**, the device pixels of the canvas:
//!   `screen = (world − camera) · zoom`.
//!
//! Until Task 9 this view is chosen with `?view=topdown`; the isometric
//! view stays the default.
//!
//! The drawing of the view lives in the submodules:
//! - `art`: the pixel buffer everything is painted into, and the shared
//!   helpers (the tile hash, `blob`, the λ);
//! - `palette`: the colours of the approved references;
//! - `floors`: the floors and the room walls;
//! - `objects`: every object kind, in two layers, with `buildings`,
//!   `outdoor` and `indoor` holding the drawings;
//! - `night`: the static night of the pictures;
//! - `scene`: a scene laid out once, floor and pictures;
//! - `minimap`: the minimap seen from above;
//! - `sprite`: the square-headed characters in eight facings, and
//!   `anchor`: where their names and bubbles hang;
//! - `cache`: the browser side, the pictures as canvases.
//!
//! Every submodule but `cache` is free of browser APIs.

use crate::chat_log::WIDE_PX;

// Book ch. 7 (modules): `topdown.rs` became `topdown/mod.rs` once it had
// submodules; each line loads `topdown/<name>.rs`. `pub` lets `scene.rs`
// reach them as `render::topdown::<name>`, while `buildings`, `outdoor`
// and `indoor` stay private: only `objects` uses them.
pub mod anchor;
pub mod art;
mod buildings;
pub mod cache;
pub mod floors;
mod indoor;
pub mod minimap;
pub mod night;
pub mod objects;
mod outdoor;
pub mod palette;
pub mod scene;
pub mod sprite;

/// The side of a tile in world pixels (spec 11: drawn natively at 32 px).
pub const TILE: i32 = 32;

/// About how many tiles fit across the screen on a computer (spec 11).
pub const TILES_ACROSS_WIDE: i32 = 17;
/// About how many tiles fit across the screen on a phone (spec 11).
pub const TILES_ACROSS_PHONE: i32 = 11;

/// Which renderer draws the world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    /// The isometric view of M1.5 (ADR 018), the default until Task 9.
    #[default]
    Iso,
    /// The top-down view of spec 11 and ADR 024, behind `?view=topdown`.
    TopDown,
}

impl View {
    /// Reads `?view=topdown` from a URL query. Anything else, or no flag,
    /// is the isometric view. Unlike `?debug`, it works in release builds,
    /// so the new view can be tried on staging.
    pub fn from_query(query: &str) -> View {
        let topdown = query
            .trim_start_matches('?')
            .split('&')
            .any(|pair| pair == "view=topdown");
        if topdown { View::TopDown } else { View::Iso }
    }
}

/// Whether `?footprints` asks for the footprint overlay (Review Focus 2):
/// each object's footprint outlined and the top of its rise marked. Only
/// debug builds honour it, like `?hour=` and `?map=`.
pub fn footprints_flag(query: &str) -> bool {
    cfg!(debug_assertions)
        && query
            .trim_start_matches('?')
            .split('&')
            .any(|pair| pair == "footprints")
}

/// The world pixel of tile `(x, y)`'s top-left corner.
pub fn tile_to_world((x, y): (i32, i32)) -> (i32, i32) {
    (x * TILE, y * TILE)
}

/// The tile a world pixel lies in. `div_euclid` rounds towards minus
/// infinity, so pixel -1 is in tile -1, not tile 0.
pub fn world_to_tile((x, y): (i32, i32)) -> (i32, i32) {
    (x.div_euclid(TILE), y.div_euclid(TILE))
}

/// `screen = (world − camera) · zoom`, with `camera` the world pixel at the
/// screen's top-left corner.
pub fn world_to_screen((x, y): (i32, i32), camera: (i32, i32), zoom: i32) -> (i32, i32) {
    ((x - camera.0) * zoom, (y - camera.1) * zoom)
}

/// The world pixel under a screen pixel: the inverse of `world_to_screen`.
/// Each world pixel is a `zoom` × `zoom` square of screen pixels, and every
/// one of them maps back to it.
pub fn screen_to_world((sx, sy): (i32, i32), camera: (i32, i32), zoom: i32) -> (i32, i32) {
    (
        sx.div_euclid(zoom) + camera.0,
        sy.div_euclid(zoom) + camera.1,
    )
}

/// The tile under a screen pixel, on or off the map.
pub fn screen_to_tile(screen: (i32, i32), camera: (i32, i32), zoom: i32) -> (i32, i32) {
    world_to_tile(screen_to_world(screen, camera, zoom))
}

/// Screen pixels per world pixel, a whole number so every pixel of the art
/// is the same size on screen (spec 11). Never below 1.
///
/// The rule: the viewport is a phone when it is narrower than `WIDE_PX`
/// (700 CSS pixels, the same breakpoint as the HUD and the chat panel).
/// A phone aims at `TILES_ACROSS_PHONE` (11) tiles across, a wider screen
/// at `TILES_ACROSS_WIDE` (17). The zoom is the whole number nearest to
/// `device width / (target · 32)`, where the device width is
/// `css_width · dpr`. For example: a 1000 px computer at dpr 1 gets zoom 2
/// (15.6 tiles); a 390 px phone at dpr 3 gets zoom 3 (12.2 tiles).
pub fn pick_zoom(css_width: f64, dpr: f64) -> i32 {
    if !css_width.is_finite() || !dpr.is_finite() || css_width <= 0.0 || dpr <= 0.0 {
        return 1;
    }
    let target = if css_width < WIDE_PX {
        TILES_ACROSS_PHONE
    } else {
        TILES_ACROSS_WIDE
    };
    let device_width = css_width * dpr;
    let zoom = (device_width / f64::from(target * TILE)).round();
    // `as` saturates for huge values; `max(1)` keeps tiny screens at 1.
    (zoom as i32).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many tiles fit across a viewport at the zoom `pick_zoom` gives.
    fn tiles_across(css_width: f64, dpr: f64) -> f64 {
        css_width * dpr / f64::from(pick_zoom(css_width, dpr) * TILE)
    }

    // Book ch. 11 (tests): `#[test]` marks a function `cargo test` runs;
    // `assert_eq!` fails the test with both values when they differ.
    #[test]
    fn tile_to_screen_round_trip() {
        // Tiles on both sides of zero, a camera off the grid, every zoom
        // the game may use.
        for zoom in 1..=4 {
            for camera in [(0, 0), (-45, 17), (1000, -3)] {
                for tile in [(0, 0), (3, 7), (-1, -1), (-5, 2), (39, 29)] {
                    let world = tile_to_world(tile);
                    let (sx, sy) = world_to_screen(world, camera, zoom);
                    // Every screen pixel of the tile maps back to it.
                    for dy in 0..TILE * zoom {
                        for dx in 0..TILE * zoom {
                            assert_eq!(
                                screen_to_tile((sx + dx, sy + dy), camera, zoom),
                                tile,
                                "zoom {zoom}, camera {camera:?}, pixel ({dx}, {dy})"
                            );
                        }
                    }
                    // And the pixels just outside belong to the neighbours.
                    assert_eq!(
                        screen_to_tile((sx - 1, sy - 1), camera, zoom),
                        (tile.0 - 1, tile.1 - 1)
                    );
                    assert_eq!(
                        screen_to_tile((sx + TILE * zoom, sy + TILE * zoom), camera, zoom),
                        (tile.0 + 1, tile.1 + 1)
                    );
                }
            }
        }
    }

    #[test]
    fn zoom_targets_17_and_11_tiles() {
        // Computers: within one zoom step of 17 tiles across.
        for (w, dpr) in [(1000.0, 1.0), (1280.0, 1.0), (1440.0, 2.0), (1920.0, 1.0)] {
            let n = tiles_across(w, dpr);
            assert!((12.0..=24.0).contains(&n), "{w} px at dpr {dpr}: {n} tiles");
        }
        assert_eq!(pick_zoom(1000.0, 1.0), 2);
        // Phones: about 11 tiles across.
        for (w, dpr) in [(390.0, 3.0), (360.0, 3.0), (390.0, 2.0), (414.0, 2.0)] {
            let n = tiles_across(w, dpr);
            assert!((9.0..=14.0).contains(&n), "{w} px at dpr {dpr}: {n} tiles");
        }
        assert_eq!(pick_zoom(390.0, 3.0), 3);
        assert_eq!(pick_zoom(360.0, 3.0), 3);
        // The breakpoint is the HUD's: 699 px is a phone, 700 px is not.
        assert_eq!(pick_zoom(699.0, 2.0), 4);
        assert_eq!(pick_zoom(700.0, 2.0), 3);
    }

    #[test]
    fn zoom_never_below_one() {
        assert_eq!(pick_zoom(100.0, 1.0), 1);
        assert_eq!(pick_zoom(320.0, 0.5), 1);
        assert_eq!(pick_zoom(0.0, 1.0), 1);
        assert_eq!(pick_zoom(-5.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, f64::NAN), 1);
        assert_eq!(pick_zoom(f64::INFINITY, 1.0), 1);
    }

    #[test]
    fn view_flag_from_query() {
        assert_eq!(View::from_query(""), View::Iso);
        assert_eq!(View::from_query("?debug"), View::Iso);
        assert_eq!(View::from_query("?view=topdown"), View::TopDown);
        assert_eq!(View::from_query("?hour=22&view=topdown"), View::TopDown);
        assert_eq!(View::from_query("?view=iso"), View::Iso);
        assert_eq!(View::from_query("?view=topdownx"), View::Iso);
    }
}
