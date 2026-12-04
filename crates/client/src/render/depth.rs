//! The order to draw things in, back to front, from their footprints on the
//! grid (ADR 018). Pure, no browser APIs, so it is tested on the host.
//!
//! A single sort key (say, screen y) gets long objects wrong: a 1 × 8 fence
//! is in front of a character on one side and behind one on the other side,
//! whatever its key. So each drawable carries a footprint box, and the
//! order is a topological sort of "A is behind B" between boxes, with a
//! numeric key used only to break ties.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::iso::Rect;

/// The tiles a drawable stands on, in grid units: `x0..x1` by `y0..y1`
/// (the ends are not included). A 1 × 1 object on tile (2, 3) is
/// `2..3` by `3..4`.
// Book ch. 5 (structs): four named fields read better than a tuple of four
// numbers when the rule below compares `x1` of one box with `x0` of another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Footprint {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Footprint {
    /// One tile. Only the tests need it until objects arrive (Task 4).
    #[cfg(test)]
    pub fn tile(x: i32, y: i32) -> Footprint {
        Footprint {
            x0: x,
            y0: y,
            x1: x + 1,
            y1: y + 1,
        }
    }

    /// The box under a point of the grid. On a tile it is that tile; for a
    /// walking character between two tiles, say at `(2.5, 3.0)`, it covers
    /// both tiles it is between, (2, 3) and (3, 3).
    pub fn at(x: f64, y: f64) -> Footprint {
        Footprint {
            x0: x.floor() as i32,
            y0: y.floor() as i32,
            x1: x.ceil() as i32 + 1,
            y1: y.ceil() as i32 + 1,
        }
    }

    /// A is behind B when A ends before B starts on either grid axis: then
    /// B is nearer the bottom of the screen on that axis.
    pub fn is_behind(&self, other: &Footprint) -> bool {
        self.x1 <= other.x0 || self.y1 <= other.y0
    }
}

/// Anything drawn in the world and ordered by depth: an object or a
/// character.
// Book ch. 10 (traits): the sort below works for any type that can answer
// these three questions, so objects (Task 4) and characters share it.
pub trait Drawable {
    /// The tiles it stands on.
    fn footprint(&self) -> Footprint;
    /// Breaks ties between drawables the footprints do not order: lower
    /// first. Usually the screen y of its base.
    fn tie_key(&self) -> i32;
    /// Everything it paints, in world pixels, for culling.
    fn bounds(&self) -> Rect;
}

/// Only the drawables that reach into `view`, in their original order.
/// Culling comes before sorting, because the sort compares every pair.
// Book ch. 10 (generics): `T: Drawable` is a trait bound, so this works for
// any drawable type, with no runtime cost.
pub fn cull<T: Drawable>(items: Vec<T>, view: &Rect) -> Vec<T> {
    // Book ch. 8 (vectors): `into_iter` takes the items out of the vector by
    // value, `filter` keeps some, and `collect` builds a new vector.
    items
        .into_iter()
        .filter(|item| item.bounds().intersects(view))
        .collect()
}

/// The draw order, back to front, as indexes into `items`.
///
/// Rules (ADR 018):
/// - if A is behind B and B is not behind A, A comes first;
/// - when both are "behind" each other (they sit apart on opposite axes,
///   side by side on screen, so they cannot overlap) or neither is (their
///   boxes overlap, which footprints that block each other never do), the
///   pair has no rule of its own;
/// - among the drawables free to go next, the lowest `tie_key` goes, then
///   the earliest in `items`, so the order is stable and never flickers;
/// - a cycle (only possible with overlapping boxes) is broken the same way:
///   the remaining drawable with the lowest key and index goes next.
///
/// It compares every pair, so cull first.
pub fn sort<T: Drawable>(items: &[T]) -> Vec<usize> {
    let n = items.len();
    let boxes: Vec<Footprint> = items.iter().map(Drawable::footprint).collect();
    // Book ch. 8 (vectors): one list per drawable, of the ones that must be
    // drawn after it, and a count of how many must come before it.
    let mut after: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut before_count = vec![0usize; n];
    for a in 0..n {
        for b in 0..n {
            if a != b && boxes[a].is_behind(&boxes[b]) && !boxes[b].is_behind(&boxes[a]) {
                after[a].push(b);
                before_count[b] += 1;
            }
        }
    }

    let key = |i: usize| Reverse((items[i].tie_key(), i));
    // Book ch. 8 (collections): a `BinaryHeap` pops its largest item first;
    // `Reverse` flips that, so it pops the smallest (key, index).
    let mut ready: BinaryHeap<Reverse<(i32, usize)>> =
        (0..n).filter(|&i| before_count[i] == 0).map(key).collect();
    let mut placed = vec![false; n];
    let mut order = Vec::with_capacity(n);
    while order.len() < n {
        let next = match ready.pop() {
            Some(Reverse((_, i))) => i,
            // Nothing is free but some are left: a cycle. Take the smallest.
            None => match (0..n).filter(|&i| !placed[i]).min_by_key(|&i| key(i).0) {
                Some(i) => i,
                None => break,
            },
        };
        if placed[next] {
            continue;
        }
        placed[next] = true;
        order.push(next);
        for &b in &after[next] {
            before_count[b] = before_count[b].saturating_sub(1);
            if before_count[b] == 0 && !placed[b] {
                ready.push(key(b));
            }
        }
    }
    order
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A test drawable: a footprint, a tie key and screen bounds.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Item {
        name: &'static str,
        foot: Footprint,
        key: i32,
        bounds: Rect,
    }

    impl Drawable for Item {
        fn footprint(&self) -> Footprint {
            self.foot
        }
        fn tie_key(&self) -> i32 {
            self.key
        }
        fn bounds(&self) -> Rect {
            self.bounds
        }
    }

    const NOWHERE: Rect = Rect {
        x: 0,
        y: 0,
        w: 1,
        h: 1,
    };

    fn item(name: &'static str, foot: Footprint) -> Item {
        // The key a real drawable would use: how far down its base is.
        Item {
            name,
            foot,
            key: foot.x1 + foot.y1,
            bounds: NOWHERE,
        }
    }

    fn character(name: &'static str, x: f64, y: f64) -> Item {
        item(name, Footprint::at(x, y))
    }

    /// The names in draw order.
    fn drawn(items: &[Item]) -> Vec<&'static str> {
        sort(items).into_iter().map(|i| items[i].name).collect()
    }

    /// Whether `a` is drawn before `b`.
    fn before(order: &[&str], a: &str, b: &str) -> bool {
        let at = |n: &str| order.iter().position(|o| *o == n).unwrap();
        at(a) < at(b)
    }

    /// A 3 × 2 building on tiles x 2..5, y 2..4.
    fn building() -> Item {
        let foot = Footprint {
            x0: 2,
            y0: 2,
            x1: 5,
            y1: 4,
        };
        // A big key on purpose: a single sort key would put it last.
        Item {
            key: 100,
            ..item("building", foot)
        }
    }

    #[test]
    fn walking_character_covers_both_tiles() {
        assert_eq!(Footprint::at(2.0, 3.0), Footprint::tile(2, 3));
        assert_eq!(
            Footprint::at(2.5, 3.0),
            Footprint {
                x0: 2,
                y0: 3,
                x1: 4,
                y1: 4
            }
        );
        assert_eq!(
            Footprint::at(2.25, 2.75),
            Footprint {
                x0: 2,
                y0: 2,
                x1: 4,
                y1: 4
            }
        );
    }

    #[test]
    fn character_beside_building_sorts_in_front() {
        // To the right on screen (x side), in front (y side), and walking
        // along the front between two tiles.
        let items = [
            character("right", 5.0, 3.0),
            character("front", 3.0, 4.0),
            character("walking", 3.5, 4.0),
            building(),
        ];
        let order = drawn(&items);
        for c in ["right", "front", "walking"] {
            assert!(before(&order, "building", c), "{c} in {order:?}");
        }
    }

    #[test]
    fn character_behind_building_sorts_behind() {
        let items = [
            building(),
            character("left", 1.0, 3.0),
            character("back", 3.0, 1.0),
            // Walking behind it, between (1, 1) and (2, 1).
            character("walking", 1.5, 1.0),
        ];
        let order = drawn(&items);
        for c in ["left", "back", "walking"] {
            assert!(before(&order, c, "building"), "{c} in {order:?}");
        }
    }

    #[test]
    fn long_object_against_character_both_sides() {
        // A 1 × 8 fence on x = 4, y 1..9.
        let fence = item(
            "fence",
            Footprint {
                x0: 4,
                y0: 1,
                x1: 5,
                y1: 9,
            },
        );
        let items = [
            fence,
            character("behind", 3.0, 5.0),
            character("front", 5.0, 5.0),
            character("past the end", 4.0, 9.0),
            character("before the start", 4.0, 0.0),
            character("walking in front", 5.0, 7.5),
        ];
        let order = drawn(&items);
        assert!(before(&order, "behind", "fence"), "{order:?}");
        assert!(before(&order, "before the start", "fence"), "{order:?}");
        assert!(before(&order, "fence", "front"), "{order:?}");
        assert!(before(&order, "fence", "past the end"), "{order:?}");
        assert!(before(&order, "fence", "walking in front"), "{order:?}");
    }

    #[test]
    fn sort_is_stable_with_tie_breaker() {
        // Side by side on the screen (each "behind" the other), so only the
        // keys order them.
        let a = Item {
            key: 5,
            ..item("a", Footprint::tile(0, 5))
        };
        let b = Item {
            key: 3,
            ..item("b", Footprint::tile(5, 0))
        };
        assert_eq!(drawn(&[a, b]), ["b", "a"]);
        assert_eq!(drawn(&[b, a]), ["b", "a"]);

        // Two characters on the same tile with the same key: their order in
        // the list decides, every time.
        let c = Item {
            key: 7,
            ..character("c", 1.0, 1.0)
        };
        let d = Item {
            key: 7,
            ..character("d", 1.0, 1.0)
        };
        for _ in 0..3 {
            assert_eq!(drawn(&[c, d]), ["c", "d"]);
            assert_eq!(drawn(&[d, c]), ["d", "c"]);
        }

        // The footprints still win over the keys.
        let back = Item {
            key: 50,
            ..character("back", 0.0, 0.0)
        };
        let front = Item {
            key: 1,
            ..character("front", 3.0, 3.0)
        };
        assert_eq!(drawn(&[front, back]), ["back", "front"]);
        assert!(sort::<Item>(&[]).is_empty());
    }

    #[test]
    fn culling_drops_offscreen() {
        let view = Rect {
            x: 0,
            y: 0,
            w: 100,
            h: 80,
        };
        let at = |name, x, y| Item {
            bounds: Rect { x, y, w: 40, h: 66 },
            ..item(name, Footprint::tile(0, 0))
        };
        let items = vec![
            at("inside", 10, 10),
            at("left edge", -39, 10),
            at("left, out", -40, 10),
            at("right, out", 100, 10),
            at("above, partly in", 30, -65),
            at("below, out", 30, 80),
        ];
        let kept: Vec<&str> = cull(items, &view).iter().map(|i| i.name).collect();
        assert_eq!(kept, ["inside", "left edge", "above, partly in"]);
    }
}
