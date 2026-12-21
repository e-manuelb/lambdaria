//! The open sea of a crossing (M4 Task 12, reference `m4-world-islands`,
//! `?screen=crossing`): a block of water tiled across the screen and
//! scrolled west under the island's ferry, which bobs in place with its
//! wake behind it. Every picture is the game's own pixel art: the water is
//! the floor of a small all-water map and the boat is the dock's ferry, so
//! the sea looks like the water around the islands, by day and by night.
//!
//! The water's glints move, so as in the world they are not in the cached
//! floor: they are drawn each frame over the tiled water (`draw_glints`),
//! with the world's own glint art (`life::top::draw_glints`).
//!
//! Pure: pixel buffers only, so the tests run on the host. The scene turns
//! them into canvases once per day or night (`scene.rs`, `SeaArt`).

use lambdaria_shared::map::{Map, ObjectKind};

use super::art::Pixels;
use super::night;
use super::objects::{self, Look};
use super::palette::NIGHT_PLAZA;
use super::scene as top_scene;
use crate::render::color::Rgba;
use crate::render::life::top::{self, Water};
use crate::render::paint::Paint;
use crate::render::rect::Rect;

/// The block of water that is tiled and scrolled: 8 × 8 tiles of water.
const WATER_MAP: &str = "legend\n~ water\nmap\n\
~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n~~~~~~~~\n";
/// The ferry on that water, as the island's dock has it; only its
/// pictures are used.
const FERRY: &str = "objects\nboat 2,3 4x2 h=38 solid variant=ferry\n";

/// Where the player stands on the deck, from the boat's top-left corner
/// (world pixels): between the cabin and the mast, as in the reference.
pub const DECK_FEET: (i32, i32) = (72, 34);
/// The boat's top-left corner from the middle of the screen (world
/// pixels): the reference's `vw / 2 - 64, vh / 2 - 24`.
pub const BOAT_FROM_CENTRE: (i32, i32) = (-64, -24);

/// The sea's pictures, by day or by night.
pub struct SeaStage {
    /// The block of water, tiled across the screen.
    pub water: Pixels,
    /// By night, the night's picture of the water, to darken the player.
    pub shade: Option<Pixels>,
    /// The boat's shadow and foam under the hull; it stays put.
    pub waterline: Pixels,
    /// The boat in each of its bobbing pictures.
    pub boat: Vec<Pixels>,
    /// The water tiles of the block, for their glints.
    pub glints: Vec<Water>,
}

/// The block of water, with the ferry on it if `ferry`.
fn sea_map(ferry: bool) -> Map {
    let text = if ferry {
        format!("{WATER_MAP}{FERRY}")
    } else {
        WATER_MAP.to_string()
    };
    // Book ch. 9 (errors): the text is fixed and tested, so a parse error
    // here is a bug in this file, never the player's input.
    Map::parse(&text).expect("the sea map is valid")
}

/// Draws the sea's pictures, by day or by night.
pub fn stage(night: bool) -> SeaStage {
    // The water alone, so the floor has no waterline baked in and can
    // scroll; the ferry's pictures are drawn on their own.
    let water_map = sea_map(false);
    let water = top_scene::stage(&water_map, false, night, None);
    let map = sea_map(true);
    let boat = map
        .objects()
        .iter()
        .find(|o| o.kind == ObjectKind::Boat)
        .map(|o| Look::of(&map, o));
    let (waterline, pictures) = match boat {
        Some(look) => {
            let mut under = objects::render(&look, night).under;
            if night {
                night::apply(&mut under, &[], NIGHT_PLAZA);
            }
            let pictures = look
                .frames()
                .iter()
                .filter_map(|frame| {
                    let layers = objects::render(frame, night);
                    let mut upper = layers.upper?;
                    if night {
                        night::apply(&mut upper, &layers.lights, NIGHT_PLAZA);
                    }
                    Some(upper)
                })
                .collect();
            (under, pictures)
        }
        None => (Pixels::new(1, 1, (0, 0)), Vec::new()),
    };
    SeaStage {
        water: water.floor,
        shade: water.shade,
        waterline,
        boat: pictures,
        glints: top::water_tiles(&water_map, false),
    }
}

/// The top-left corners of the blocks of water (`size` world pixels each)
/// that cover `view` once the sea has run `shift` pixels west: the tiling
/// the water and its glints share.
pub fn blocks(view: &Rect, shift: i32, (bw, bh): (i32, i32)) -> Vec<(i32, i32)> {
    let (bw, bh) = (bw.max(1), bh.max(1));
    let x0 = view.x - view.x.rem_euclid(bw) - scroll(shift, bw);
    let y0 = view.y - view.y.rem_euclid(bh);
    let mut out = Vec::new();
    for y in (y0..view.y + view.h).step_by(bh as usize) {
        for x in (x0..view.x + view.w).step_by(bw as usize) {
            out.push((x, y));
        }
    }
    out
}

/// A `Paint` that moves everything drawn by `(dx, dy)`: a block's glints,
/// drawn by the world's code as if the block were at the origin, land
/// where the block lies on screen.
// Book ch. 10 (generics and traits): `Moved` wraps any `Paint` and is a
// `Paint` itself, so `top::draw_glints` draws through it unchanged.
struct Moved<'a, P: Paint> {
    out: &'a mut P,
    dx: i32,
    dy: i32,
}

impl<P: Paint> Paint for Moved<'_, P> {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        self.out.fill_rect(x + self.dx, y + self.dy, w, h, color);
    }

    fn set_alpha(&mut self, alpha: f64) {
        self.out.set_alpha(alpha);
    }
}

/// The glints of the sea over `view`, on every block of water the view
/// reaches, run `shift` pixels west with the water. `clock` is the time
/// they drift by (0 keeps them still); `night` darkens them like the
/// water under them.
pub fn draw_glints<P: Paint>(
    out: &mut P,
    water: &[Water],
    view: &Rect,
    shift: i32,
    clock: f64,
    night: f64,
) {
    let block = (8 * super::TILE, 8 * super::TILE);
    for (bx, by) in blocks(view, shift, block) {
        // The view as seen from this block's corner.
        let local = Rect {
            x: view.x - bx,
            y: view.y - by,
            w: view.w,
            h: view.h,
        };
        let mut moved = Moved {
            out: &mut *out,
            dx: bx,
            dy: by,
        };
        top::draw_glints(&mut moved, water, &local, clock, NIGHT_PLAZA, night);
    }
}

/// How far the tiled water is moved left at `shift` pixels run, for a
/// block `period` pixels wide: the tiling repeats, so the shift wraps.
pub fn scroll(shift: i32, period: i32) -> i32 {
    shift.rem_euclid(period.max(1))
}

/// The foam of the wake, in pixels from the boat's top-left corner: two
/// arms spreading behind the stern, whiter near the boat, stepped by the
/// sea's run `shift` (0 with reduced motion), then the churn under the
/// stern. Each foam mark is `(rect, shade)` with shade 0 (white) to 2
/// (palest blue). `room` is how far the screen goes left of the boat.
pub fn wake(shift: i32, room: i32) -> Vec<(Rect, u8)> {
    let mut foam = Vec::new();
    let step = shift / 3;
    let mut k = 2;
    while k < room.clamp(0, 220) + 10 {
        let shade = (k / 60).min(2) as u8;
        let spread = k * 32 / 100;
        if (k / 3 + step) % 4 != 3 {
            for y in [30 - spread, 56 + spread] {
                foam.push((
                    Rect {
                        x: 2 - k,
                        y,
                        w: 2,
                        h: 1,
                    },
                    shade,
                ));
            }
        }
        k += 3;
    }
    // The churn: a fixed scatter of short marks just behind the stern.
    for i in 0..26_i32 {
        let x = -2 - (i * 17 + 5) % 26;
        let y = 34 + (i * 11 + 3) % 18;
        foam.push((
            Rect {
                x,
                y,
                w: 2 + i % 2,
                h: 1,
            },
            if i % 3 == 0 { 0 } else { 1 },
        ));
    }
    foam
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use crate::render::topdown::TILE;
    use crate::render::topdown::palette::WATER_L;

    #[test]
    fn the_sea_is_open_water_with_the_ferry_in_four_pictures() {
        let day = stage(false);
        assert_eq!(day.water.w, 8 * TILE);
        assert_eq!(day.boat.len(), 4, "the ferry bobs in 4 pictures");
        assert!(day.shade.is_none());
        assert!(day.waterline.drawn_bounds().is_some());
        let night = stage(true);
        assert!(night.shade.is_some());
        assert_ne!(day.water.data(), night.water.data(), "darker by night");
    }

    /// The glints' light dashes drawn over `view` at `shift`, as `(x, y)`.
    fn light_dashes(view: &Rect, shift: i32, night: f64) -> Vec<(i32, i32)> {
        let sea = stage(night > 0.0);
        let mut rec = Recorder::default();
        draw_glints(&mut rec, &sea.glints, view, shift, 0.0, night);
        rec.rects
            .iter()
            .filter(|r| r.w == 5)
            .map(|r| (r.x, r.y))
            .collect()
    }

    #[test]
    fn the_glints_cover_the_whole_visible_sea() {
        // A view that does not start on a block's corner.
        let view = Rect {
            x: -500,
            y: -400,
            w: 1000,
            h: 800,
        };
        let dashes = light_dashes(&view, 0, 0.0);
        // Every water tile the view reaches has a glint in it.
        let (tx0, ty0) = (view.x.div_euclid(TILE), view.y.div_euclid(TILE));
        let (tx1, ty1) = (
            (view.x + view.w - 1).div_euclid(TILE),
            (view.y + view.h - 1).div_euclid(TILE),
        );
        for ty in ty0..=ty1 {
            for tx in tx0..=tx1 {
                assert!(
                    dashes
                        .iter()
                        .any(|&(x, y)| x.div_euclid(TILE) == tx && y.div_euclid(TILE) == ty),
                    "no glint on tile {tx},{ty}"
                );
            }
        }
        // In the light colour by day, darker by night.
        let mut rec = Recorder::default();
        draw_glints(&mut rec, &stage(false).glints, &view, 0, 0.0, 0.0);
        assert!(rec.rects.iter().any(|r| r.color == WATER_L));
        let mut rec = Recorder::default();
        draw_glints(&mut rec, &stage(true).glints, &view, 0, 0.0, 1.0);
        assert!(!rec.rects.is_empty());
        assert!(rec.rects.iter().all(|r| r.color != WATER_L));
    }

    #[test]
    fn the_glints_run_west_with_the_water() {
        let view = Rect {
            x: -500,
            y: -400,
            w: 1000,
            h: 800,
        };
        let still = light_dashes(&view, 0, 0.0);
        let moved = light_dashes(&view, 5, 0.0);
        assert_ne!(still, moved);
        // Away from the view's edges, each glint is the same one 5 pixels
        // further west: the glints go with the tiled water.
        let inside = |&(x, _): &(i32, i32)| x > view.x + 2 * TILE && x < view.x + view.w - 2 * TILE;
        for d in moved.iter().filter(|d| inside(d)) {
            assert!(still.contains(&(d.0 + 5, d.1)), "{d:?}");
        }
        // A whole block run is the same picture again.
        assert_eq!(
            light_dashes(&view, 8 * TILE, 0.0),
            light_dashes(&view, 0, 0.0)
        );
    }

    #[test]
    fn the_sea_scrolls_and_wraps() {
        assert_eq!(scroll(0, 256), 0);
        assert_eq!(scroll(300, 256), 44);
        assert_eq!(scroll(-1, 256), 255);
    }

    #[test]
    fn the_wake_stays_behind_the_stern_and_moves_with_the_sea() {
        let still = wake(0, 200);
        assert!(still.iter().all(|(r, _)| r.x < 6), "behind the stern");
        assert!(still.iter().any(|(_, s)| *s == 2), "fading far behind");
        assert_ne!(wake(0, 200), wake(3, 200), "the gaps run along");
        assert_eq!(wake(12, 200), wake(0, 200), "a full step repeats");
    }
}
