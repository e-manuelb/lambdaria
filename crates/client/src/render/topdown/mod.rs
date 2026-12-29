//! The top-down projection of spec 11 and ADR 024: tile to screen and back,
//! and the whole-number zoom. Pure arithmetic, no browser APIs, so it is
//! tested on the host.
//!
//! Three kinds of coordinates meet here:
//! - **tiles**, `(x, y)` on the map;
//! - **world pixels**: tile `(x, y)` is the 32 × 32 square whose top-left
//!   corner is at `(32·x, 32·y)`;
//! - **screen pixels**, the device pixels of the canvas:
//!   `screen = (world − camera) · zoom`.
//!
//! It is the only view since M1.6 Task 9: no URL flag picks it.
//!
//! The drawing of the view lives in the submodules:
//! - `art`: the pixel buffer everything is painted into, and the shared
//!   helpers (the tile hash, `blob`, the λ);
//! - `palette`: the colours of the approved references;
//! - `floors`: the floors and the room walls;
//! - `objects`: every object kind, in two layers, with `buildings`,
//!   `outdoor`, `indoor` and `island` holding the drawings;
//! - `night`: the static night of the pictures;
//! - `scene`: a scene laid out once, floor and pictures;
//! - `minimap`: the minimap seen from above;
//! - `sprite`: the square-headed characters in eight facings, and
//!   `anchor`: where their names and bubbles hang;
//! - `cache`: the browser side, the pictures as canvases.
//!
//! Every submodule but `cache` and `shot` is free of browser APIs.

use super::rect::Rect;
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
mod island;
pub mod markers;
pub mod minimap;
pub mod night;
pub mod objects;
mod outdoor;
pub mod palette;
pub mod scene;
pub mod sea;
pub mod shot;
pub mod sprite;

/// The side of a tile in world pixels (spec 11: drawn natively at 32 px).
pub const TILE: i32 = 32;

/// How big a tile looks on a computer, in CSS pixels (spec 11): about 48,
/// whatever the screen's pixel density. Thinking in tile size rather than
/// tile count keeps big and Retina screens from blowing the tiles up.
pub const TILE_CSS_WIDE: i32 = 48;
/// The fewest tiles a computer shows down the screen (spec 11): a short
/// window zooms out rather than show a thin strip of the world.
pub const MIN_TILES_DOWN: i32 = 10;
/// The most tiles a computer shows across the screen (spec 11): the
/// plaza's width, so a huge screen never shows black past its sides.
pub const MAX_TILES_ACROSS: i32 = 40;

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

/// The zoom `?zoom=N` forces (1 to 8), in debug builds only: the whole
/// island on one screen for the overview shots.
pub fn zoom_override(query: &str) -> Option<i32> {
    if !cfg!(debug_assertions) {
        return None;
    }
    query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("zoom="))
        .and_then(|v| v.parse::<i32>().ok())
        .filter(|z| (1..=8).contains(z))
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
/// screen's top-left corner. The game lets the canvas transform do it;
/// the tests check the inverse against it.
#[cfg(test)]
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
/// The rule thinks in how big a tile looks, in CSS pixels. The viewport is
/// a phone when it is narrower than `WIDE_PX` (700 CSS pixels, the same
/// breakpoint as the HUD and the chat panel).
/// - A phone shows a tile at 32 CSS pixels: the zoom is the dpr, rounded.
/// - A computer shows a tile at about `TILE_CSS_WIDE` (48) CSS pixels:
///   the zoom is `dpr · 48 / 32`, rounded; then lowered until at least
///   `MIN_TILES_DOWN` (10) tiles fit down, and raised until at most
///   `MAX_TILES_ACROSS` (40) fit across, which wins over the 10 down.
///
/// The canvas is `css_width · dpr` by `css_height · dpr` device pixels.
/// For example: a 1440 × 900 window at dpr 2 gets zoom 3 (30 × 18.8
/// tiles); a 2560 × 1440 one at dpr 2 hits the 40-tile cap at zoom 4; a
/// 390 px phone at dpr 3 gets zoom 3 (12.2 tiles across).
pub fn pick_zoom(css_width: f64, css_height: f64, dpr: f64) -> i32 {
    // Book ch. 13 (closures): `usable` is a small function written inline,
    // used on all three inputs.
    let usable = |v: f64| v.is_finite() && v > 0.0;
    if !usable(css_width) || !usable(css_height) || !usable(dpr) {
        return 1;
    }
    // Book ch. 3 (data types): `as i32` truncates toward zero (and
    // saturates on huge values), so each value is rounded, floored or
    // ceiled as an `f64` first.
    if css_width < WIDE_PX {
        return (dpr.round() as i32).max(1);
    }
    let tile = f64::from(TILE);
    let (device_w, device_h) = (css_width * dpr, css_height * dpr);
    let mut zoom = (dpr * f64::from(TILE_CSS_WIDE) / tile).round() as i32;
    let tallest = (device_h / (f64::from(MIN_TILES_DOWN) * tile)).floor() as i32;
    zoom = zoom.min(tallest);
    let smallest = (device_w / (f64::from(MAX_TILES_ACROSS) * tile)).ceil() as i32;
    zoom = zoom.max(smallest);
    zoom.max(1)
}

/// The zoom inside a room: `pick_zoom`'s `rule`, raised so the room with
/// its walls (`bounds`, world pixels) fills the `free` part of the screen
/// (device pixels, the canvas minus a phone's chat sheet) instead of
/// floating small in black. The largest whole zoom at which the room still
/// fits on both axes; never below `rule`.
pub fn room_zoom(rule: i32, (free_w, free_h): (i32, i32), bounds: Rect) -> i32 {
    if bounds.w <= 0 || bounds.h <= 0 {
        return rule;
    }
    // Integer division rounds down: the room fits at this zoom.
    let fit = (free_w / bounds.w).min(free_h / bounds.h);
    rule.max(fit)
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn zoom_follows_the_tile_size_table() {
        // Book ch. 11 (tests): a table-driven test. Each row is one case
        // (CSS width, CSS height, dpr, expected zoom), the rows of the
        // camera brief; the loop checks them all and the message names the
        // failing row.
        let table = [
            // Computers: a tile looks about 48 CSS px...
            (1280.0, 612.0, 2.0, 3),
            (1440.0, 900.0, 2.0, 3),
            (1000.0, 800.0, 2.0, 3),
            (1280.0, 800.0, 1.0, 2),
            (1000.0, 800.0, 1.0, 2),
            // ...but never more than 40 tiles across.
            (2560.0, 1440.0, 2.0, 4),
            (2560.0, 1440.0, 1.0, 2),
            (1920.0, 1080.0, 1.0, 2),
            // Phones: a tile looks 32 CSS px.
            (390.0, 844.0, 3.0, 3),
            (375.0, 667.0, 2.0, 2),
            (360.0, 800.0, 3.0, 3),
        ];
        for (w, h, dpr, zoom) in table {
            assert_eq!(pick_zoom(w, h, dpr), zoom, "{w}×{h} at dpr {dpr}");
        }
    }

    #[test]
    fn zoom_edge_cases() {
        // The breakpoint is the HUD's: 699 px is a phone, 700 px is not.
        assert_eq!(pick_zoom(699.0, 900.0, 2.0), 2);
        assert_eq!(pick_zoom(700.0, 900.0, 2.0), 3);
        assert_eq!(pick_zoom(699.0, 900.0, 1.0), 1);
        assert_eq!(pick_zoom(700.0, 900.0, 1.0), 2);
        // Fractional dpr on a computer: 1.25 · 1.5 = 1.875 and
        // 1.5 · 1.5 = 2.25 both round to 2.
        assert_eq!(pick_zoom(1280.0, 800.0, 1.25), 2);
        assert_eq!(pick_zoom(1280.0, 800.0, 1.5), 2);
        // A short window keeps at least 10 tiles down: 500 px at dpr 2 is
        // 1000 device px, room for zoom 3 only below 10 tiles.
        assert_eq!(pick_zoom(1280.0, 500.0, 2.0), 3);
        assert_eq!(pick_zoom(1280.0, 450.0, 2.0), 2);
        // Very short: the 10-tile rule would ask for zoom 0; 1 is the floor.
        assert_eq!(pick_zoom(1280.0, 200.0, 1.0), 1);
        // A very wide screen is capped at 40 tiles across, even when that
        // shows fewer than 10 tiles down.
        assert_eq!(pick_zoom(3840.0, 400.0, 1.0), 3);
        assert_eq!(pick_zoom(5120.0, 2880.0, 1.0), 4);
        for (w, h, dpr) in [
            (2560.0, 1440.0, 2.0),
            (5120.0, 2880.0, 1.0),
            (3840.0, 400.0, 1.0),
        ] {
            let across = w * dpr / f64::from(pick_zoom(w, h, dpr) * TILE);
            assert!(across <= 40.0, "{w}×{h} at dpr {dpr}: {across} tiles");
        }
    }

    #[test]
    fn zoom_never_below_one() {
        assert_eq!(pick_zoom(100.0, 100.0, 1.0), 1);
        assert_eq!(pick_zoom(320.0, 480.0, 0.4), 1);
        assert_eq!(pick_zoom(0.0, 800.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, 0.0, 1.0), 1);
        assert_eq!(pick_zoom(-5.0, 800.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, -800.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, 800.0, 0.0), 1);
        assert_eq!(pick_zoom(1000.0, 800.0, -2.0), 1);
        assert_eq!(pick_zoom(1000.0, 800.0, f64::NAN), 1);
        assert_eq!(pick_zoom(f64::NAN, 800.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, f64::NAN, 1.0), 1);
        assert_eq!(pick_zoom(f64::INFINITY, 800.0, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, f64::INFINITY, 1.0), 1);
        assert_eq!(pick_zoom(1000.0, 800.0, f64::INFINITY), 1);
    }

    /// A room 10 × 8 tiles inside, with walls: 384 × 352 world pixels.
    const ROOM: Rect = Rect {
        x: -32,
        y: -64,
        w: 384,
        h: 352,
    };

    #[test]
    fn room_zoom_fills_the_screen_with_the_room() {
        // The rule gives 3, but the room fits 1440 / 384 = 3 across and
        // 1100 / 352 = 3 down: 3 stays.
        assert_eq!(room_zoom(3, (1440, 1100), ROOM), 3);
        // A big screen: the rule's 2 would float the room in black; it
        // fits 2560 / 384 = 6 across but 1440 / 352 = 4 down, so 4.
        assert_eq!(room_zoom(2, (2560, 1440), ROOM), 4);
        // A phone whose free height (above the chat sheet) is the limit.
        assert_eq!(room_zoom(3, (1170, 1300), ROOM), 3);
        // Never below the rule, even when the room does not fit.
        assert_eq!(room_zoom(3, (600, 400), ROOM), 3);
        // A degenerate room or screen keeps the rule's zoom.
        let empty = Rect { w: 0, h: 0, ..ROOM };
        assert_eq!(room_zoom(2, (1000, 800), empty), 2);
        assert_eq!(room_zoom(2, (0, 0), ROOM), 2);
    }
}
