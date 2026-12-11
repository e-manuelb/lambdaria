//! The open sea of a crossing (M4 Task 12, reference `m4-world-islands`,
//! `?screen=crossing`): a block of water tiled across the screen and
//! scrolled west under the island's ferry, which bobs in place with its
//! wake behind it. Every picture is the game's own pixel art: the water is
//! the floor of a small all-water map and the boat is the dock's ferry, so
//! the sea looks like the water around the islands, by day and by night.
//!
//! Pure: pixel buffers only, so the tests run on the host. The scene turns
//! them into canvases once per day or night (`scene.rs`, `SeaArt`).

use lambdaria_shared::map::{Map, ObjectKind};

use super::art::Pixels;
use super::night;
use super::objects::{self, Look};
use super::palette::NIGHT_PLAZA;
use super::scene as top_scene;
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
    let water = top_scene::stage(&sea_map(false), false, night);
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
    use crate::render::topdown::TILE;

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
