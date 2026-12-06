//! The draw order of the top-down view, back to front (spec 11): whatever
//! stands lower on the screen is drawn in front. Pure, no browser APIs, so
//! it is tested on the host.
//!
//! Seen from above, one sort key is enough: every drawable gets a
//! `DepthKey` (a screen height, then x, then a stable id) and the list is
//! sorted by it. No topological sort.

use super::rect::Rect;
use super::topdown::TILE;

/// The tiles an object stands on, in grid units: `x0..x1` by `y0..y1`
/// (the ends are not included). A 1 × 1 object on tile (2, 3) is
/// `2..3` by `3..4`.
// Book ch. 5 (structs): four named fields read better than a tuple of four
// numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Footprint {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Footprint {
    /// One tile, for the tests.
    #[cfg(test)]
    pub fn tile(x: i32, y: i32) -> Footprint {
        Footprint {
            x0: x,
            y0: y,
            x1: x + 1,
            y1: y + 1,
        }
    }
}

/// How far a seated character's key sits from its seat's bottom edge, in
/// world pixels. One pixel is the smallest step that puts the sitter on
/// the right side of its own seat, which sorts by that same edge. It is far
/// below the 16 px between the seat's edge and the feet of anyone standing
/// on the next row, so the sitter never jumps past a neighbour.
pub const SEATED_OFFSET: i32 = 1;

/// Where a seat's backrest is, seen from above (spec 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backrest {
    /// Above the seat on screen, behind the sitter (a bench whose sitter
    /// faces the camera): the sitter is drawn just in front of the seat.
    Behind,
    /// Below the seat on screen, facing the camera (a chair whose sitter
    /// faces away): the sitter is drawn just behind the seat, so the
    /// backrest covers them.
    FacingCamera,
}

/// The sort key of one drawable. Lower keys are drawn first (further back).
// Book ch. 5 (structs): named fields say what each number means.
// `derive(PartialOrd, Ord)` compares the fields in the order they are
// declared (Book appendix C, derivable traits): `y` first, then `x` to
// break ties, then `id`, so two keys are never equal and the order never
// flickers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct DepthKey {
    /// The screen height that decides depth, in world pixels.
    pub y: i32,
    /// Left to right among drawables at the same height.
    pub x: i32,
    /// A stable id, unique among everything drawn in the frame (the caller
    /// keeps object and character ids apart).
    pub id: u64,
}

impl DepthKey {
    /// An object sorts by the bottom edge of its footprint, whatever rises
    /// above it (a roof, a canopy, a lamp head).
    pub fn object(footprint: Footprint, id: u64) -> DepthKey {
        DepthKey {
            y: footprint.y1 * TILE,
            x: footprint.x0 * TILE,
            id,
        }
    }

    /// A standing or walking character sorts by its feet, in world pixels
    /// (already rounded, as it is drawn).
    pub fn character((feet_x, feet_y): (i32, i32), id: u64) -> DepthKey {
        DepthKey {
            y: feet_y,
            x: feet_x,
            id,
        }
    }

    /// A seated character sorts by its seat's bottom edge, moved by
    /// `SEATED_OFFSET` to the side of the seat the backrest asks for.
    pub fn seated(seat: Footprint, backrest: Backrest, feet_x: i32, id: u64) -> DepthKey {
        let edge = seat.y1 * TILE;
        // Book ch. 6 (match): every variant must be handled, so a new kind
        // of backrest cannot be forgotten here.
        let y = match backrest {
            Backrest::Behind => edge + SEATED_OFFSET,
            Backrest::FacingCamera => edge - SEATED_OFFSET,
        };
        DepthKey { y, x: feet_x, id }
    }
}

/// One thing to draw: its key, everything it paints (in world pixels, for
/// culling), and whatever the caller needs to draw it.
// Book ch. 10 (generics): `T` is any payload, an object or a character,
// so one sort serves both.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawn<T> {
    pub key: DepthKey,
    pub bounds: Rect,
    pub item: T,
}

/// Only the drawables of `items` that reach into `view`, back to front,
/// into `out`. Culling comes first, so only what is on screen is sorted.
///
/// `out` is the caller's list, kept from frame to frame: it is emptied and
/// refilled in place, so once it has grown to the most drawables a frame
/// shows, a frame allocates nothing for it.
pub fn cull_and_sort_into<T>(
    items: impl IntoIterator<Item = Drawn<T>>,
    view: &Rect,
    out: &mut Vec<Drawn<T>>,
) {
    // Book ch. 8 (vectors): `clear` drops the old entries but keeps the
    // memory, and `extend` writes into it; the vector only grows when a
    // frame has more drawables than any frame before it.
    out.clear();
    // Book ch. 13 (iterators): `filter` keeps the drawables in view as
    // they pass, without building a list of the rest.
    out.extend(items.into_iter().filter(|d| d.bounds.intersects(view)));
    // Book ch. 13 (closures): the closure picks the key to sort by. The
    // keys are unique (the stable id), so the unstable sort gives the same
    // order as a stable one, and it sorts in place, with no buffer.
    out.sort_unstable_by_key(|d| d.key);
}

/// `cull_and_sort_into` into a new vector, for the tests.
#[cfg(test)]
pub fn cull_and_sort<T>(items: Vec<Drawn<T>>, view: &Rect) -> Vec<Drawn<T>> {
    let mut kept = Vec::new();
    cull_and_sort_into(items, view, &mut kept);
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A drawable with a name, standing on `footprint`, painting one tile.
    fn object(name: &'static str, footprint: Footprint, id: u64) -> Drawn<&'static str> {
        Drawn {
            key: DepthKey::object(footprint, id),
            bounds: Rect {
                x: footprint.x0 * TILE,
                y: footprint.y0 * TILE,
                w: (footprint.x1 - footprint.x0) * TILE,
                h: (footprint.y1 - footprint.y0) * TILE,
            },
            item: name,
        }
    }

    /// A character with its feet at `feet`, painting 28 × 44 above them.
    fn character(name: &'static str, feet: (i32, i32), id: u64) -> Drawn<&'static str> {
        Drawn {
            key: DepthKey::character(feet, id),
            bounds: Rect {
                x: feet.0 - 14,
                y: feet.1 - 44,
                w: 28,
                h: 44,
            },
            item: name,
        }
    }

    /// The feet of a character standing on tile `(x, y)`: the middle of the
    /// tile.
    fn feet_on(x: i32, y: i32) -> (i32, i32) {
        (x * TILE + TILE / 2, y * TILE + TILE / 2)
    }

    fn names<T: Copy>(drawn: &[Drawn<T>]) -> Vec<T> {
        drawn.iter().map(|d| d.item).collect()
    }

    const EVERYTHING: Rect = Rect {
        x: -10_000,
        y: -10_000,
        w: 20_000,
        h: 20_000,
    };

    #[test]
    fn lower_on_screen_sorts_in_front() {
        let items = vec![
            object("low tree", Footprint::tile(2, 9), 0),
            character("high player", feet_on(2, 3), 10),
            object("middle lamp", Footprint::tile(5, 6), 1),
            character("low player", feet_on(8, 12), 11),
        ];
        let order = cull_and_sort(items, &EVERYTHING);
        assert_eq!(
            names(&order),
            ["high player", "middle lamp", "low tree", "low player"]
        );
    }

    #[test]
    fn character_behind_building_sorts_behind() {
        // A 5 × 3 building on tiles x 4..9, y 2..5: its bottom edge is
        // y = 160.
        let building = Footprint {
            x0: 4,
            y0: 2,
            x1: 9,
            y1: 5,
        };
        // Walking around it: above it and beside it, the feet are higher on
        // the screen than its bottom edge, so it covers the character.
        for feet in [feet_on(6, 1), feet_on(3, 2), feet_on(9, 4), feet_on(3, 4)] {
            let items = vec![
                character("player", feet, 10),
                object("building", building, 0),
            ];
            let order = cull_and_sort(items, &EVERYTHING);
            assert_eq!(names(&order), ["player", "building"], "feet {feet:?}");
        }
        // On the row below, the character is in front.
        for feet in [feet_on(4, 5), feet_on(8, 5), feet_on(3, 5)] {
            let items = vec![
                character("player", feet, 10),
                object("building", building, 0),
            ];
            let order = cull_and_sort(items, &EVERYTHING);
            assert_eq!(names(&order), ["building", "player"], "feet {feet:?}");
        }
        // Half way between the last row beside it and the row below, the
        // feet cross the bottom edge, and the order flips there.
        let crossing = |feet_y: i32| {
            let items = vec![
                character("player", (3 * TILE + 16, feet_y), 10),
                object("building", building, 0),
            ];
            names(&cull_and_sort(items, &EVERYTHING))
        };
        assert_eq!(crossing(159), ["player", "building"]);
        assert_eq!(crossing(161), ["building", "player"]);
    }

    #[test]
    fn seated_against_backrest_offset() {
        // A 2 × 1 bench on row 6 with its backrest behind the sitter, who
        // faces the camera: the sitter is just in front of the bench.
        let bench = Footprint {
            x0: 3,
            y0: 6,
            x1: 5,
            y1: 7,
        };
        let sitter = DepthKey::seated(bench, Backrest::Behind, 3 * TILE + 16, 10);
        let bench_key = DepthKey::object(bench, 0);
        assert_eq!(sitter.y, bench_key.y + SEATED_OFFSET);
        assert!(sitter > bench_key);

        // A chair on row 6 whose backrest faces the camera; the sitter faces
        // away and is just behind the chair.
        let chair = Footprint::tile(8, 6);
        let sitter_away = DepthKey::seated(chair, Backrest::FacingCamera, 8 * TILE + 16, 11);
        let chair_key = DepthKey::object(chair, 1);
        assert_eq!(sitter_away.y, chair_key.y - SEATED_OFFSET);
        assert!(sitter_away < chair_key);

        // The offset never moves a sitter past someone standing on the row
        // above or below the seat.
        let above = DepthKey::character(feet_on(3, 5), 20);
        let below = DepthKey::character(feet_on(3, 7), 21);
        for key in [sitter, sitter_away] {
            assert!(above < key && key < below);
        }
    }

    #[test]
    fn ties_break_by_x_then_id() {
        // Three objects on the same row: left to right.
        let items = vec![
            object("right", Footprint::tile(9, 4), 0),
            object("left", Footprint::tile(1, 4), 1),
            object("middle", Footprint::tile(5, 4), 2),
        ];
        let order = cull_and_sort(items, &EVERYTHING);
        assert_eq!(names(&order), ["left", "middle", "right"]);

        // Same height and same x: the lower id first, whatever the input
        // order, so the order never flickers between frames.
        let a = character("a", feet_on(2, 2), 7);
        let b = character("b", feet_on(2, 2), 3);
        let forward = cull_and_sort(vec![a.clone(), b.clone()], &EVERYTHING);
        let backward = cull_and_sort(vec![b, a], &EVERYTHING);
        assert_eq!(names(&forward), ["b", "a"]);
        assert_eq!(names(&backward), ["b", "a"]);
    }

    #[test]
    fn culling_drops_offscreen() {
        // A view of tiles x 0..10, y 0..8.
        let view = Rect {
            x: 0,
            y: 0,
            w: 10 * TILE,
            h: 8 * TILE,
        };
        let items = vec![
            object("inside", Footprint::tile(3, 3), 0),
            object("left of it", Footprint::tile(-2, 3), 1),
            object("below it", Footprint::tile(3, 8), 2),
            object("touching the corner", Footprint::tile(9, 7), 3),
            // Feet below the view, but the head reaches into it.
            character("head in view", (5 * TILE, 8 * TILE + 20), 10),
            character("far away", feet_on(40, 40), 11),
        ];
        let order = cull_and_sort(items, &view);
        assert_eq!(
            names(&order),
            ["inside", "touching the corner", "head in view"]
        );
    }

    #[test]
    fn drawn_list_never_grows() {
        // 40 objects and 5 players, frame after frame, with the camera
        // moving: the list kept between frames is refilled in place.
        let objects: Vec<_> = (0..40)
            .map(|i| {
                let (x, y) = (i % 8, i / 8);
                let footprint = Footprint {
                    x0: x,
                    y0: y,
                    x1: x + 1,
                    y1: y + 1,
                };
                object("thing", footprint, i as u64)
            })
            .collect();
        let frame = |list: &mut Vec<Drawn<&'static str>>, view: &Rect| {
            let players = (0..5).map(|k| character("p", feet_on(k, 2), 100 + k as u64));
            cull_and_sort_into(objects.iter().cloned().chain(players), view, list);
        };
        // The first frame shows everything, so the list grows to fit.
        let mut list = Vec::new();
        frame(&mut list, &EVERYTHING);
        assert_eq!(list.len(), 45);
        let (cap, start) = (list.capacity(), list.as_ptr());
        for i in 0..300 {
            let view = Rect {
                x: (i * 3) % 300 - 40,
                y: 0,
                w: 120,
                h: 120,
            };
            frame(&mut list, if i % 50 == 0 { &EVERYTHING } else { &view });
            assert!(list.windows(2).all(|w| w[0].key < w[1].key), "sorted");
            assert_eq!(list.capacity(), cap, "no reallocation");
            assert_eq!(list.as_ptr(), start, "the same memory");
        }
    }
}
