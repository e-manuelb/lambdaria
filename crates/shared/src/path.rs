//! Path finding on a [`Map`]: the A* search the client uses to plan a
//! click-to-move walk, and the step check the server uses to judge it.
//!
//! Both sides run this same code, so a path planned by the client is one the
//! server accepts.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::map::{Map, TilePos};
use crate::protocol::TILES_PER_SEC;

/// The shortest walk from `from` to `to`, one tile up, down, left or right
/// at a time.
///
/// The path leaves out `from` and ends with `to`, so its length is the
/// number of steps; when `from == to` it is empty. It returns `None` when
/// `from` or `to` is not a walkable tile on the map, or when every walk is
/// longer than `max_len` steps.
///
/// Ties between paths of the same length are broken the same way on every
/// run and every machine, so the server and the client always agree.
// Book ch. 4 (borrowing): `&Map` lends the map to the function; it reads the
// tiles without taking ownership, so the caller keeps using the map after.
pub fn find_path(map: &Map, from: TilePos, to: TilePos, max_len: usize) -> Option<Vec<TilePos>> {
    if !map.is_walkable(from) || !map.is_walkable(to) {
        return None;
    }
    if from == to {
        return Some(Vec::new());
    }
    if distance(from, to) > max_len {
        return None;
    }

    let width = usize::from(map.width());
    let index = |p: TilePos| usize::from(p.y) * width + usize::from(p.x);
    let tiles = width * usize::from(map.height());

    // Book ch. 8 (vectors): one slot per tile, indexed like the map's own
    // grid. `cost[i]` is the fewest steps found so far to tile `i`, and
    // `came_from[i]` is the tile that walk arrived from.
    let mut cost: Vec<Option<usize>> = vec![None; tiles];
    let mut came_from: Vec<Option<TilePos>> = vec![None; tiles];

    // Book ch. 8 (collections): `BinaryHeap` always pops its largest item.
    // Wrapping each item in `Reverse` flips the order, so it pops the
    // smallest: the most promising tile to look at next.
    let mut open = BinaryHeap::new();
    cost[index(from)] = Some(0);
    open.push(Reverse(Open::new(from, 0, to)));

    while let Some(Reverse(current)) = open.pop() {
        if current.at == to {
            return Some(walk_back(&came_from, index, from, to));
        }
        let steps = current.steps();
        // The heap may still hold an older, longer entry for a tile that a
        // shorter walk reached since; skip it.
        if cost[index(current.at)].is_some_and(|best| best < steps) {
            continue;
        }
        for next in neighbours(current.at).filter(|&p| map.is_walkable(p)) {
            let next_steps = steps + 1;
            let entry = Open::new(next, next_steps, to);
            // `estimate` never overstates the remaining steps, so a walk
            // whose estimate is already over the limit can be dropped.
            if entry.estimate > max_len {
                continue;
            }
            let slot = &mut cost[index(next)];
            if slot.is_none_or(|best| next_steps < best) {
                *slot = Some(next_steps);
                came_from[index(next)] = Some(current.at);
                open.push(Reverse(entry));
            }
        }
    }
    None
}

/// Whether moving from `from` to `to` is one legal step: exactly one tile
/// up, down, left or right, onto a walkable tile.
pub fn is_valid_step(map: &Map, from: TilePos, to: TilePos) -> bool {
    distance(from, to) == 1 && map.is_walkable(to)
}

/// How many whole steps a walk has taken `elapsed_secs` seconds after it
/// started, at [`TILES_PER_SEC`]. Negative or NaN times count as no step.
///
/// The server and the client both use this, with [`tile_after`], to agree
/// on which tile a walker is on (ADR 011).
pub fn steps_walked(elapsed_secs: f64) -> usize {
    // Book ch. 3 (data types): a float-to-integer `as` cast never panics: it
    // rounds towards zero, turns NaN into 0 and stops at `usize::MAX`.
    (elapsed_secs.max(0.0) * TILES_PER_SEC).floor() as usize
}

/// The tile a walk from `from` along `path` is on after `steps` steps: the
/// tile it stands on, or the one it has just entered. Before the first
/// step it is `from`; past the end it is the last tile of the path.
pub fn tile_after(from: TilePos, path: &[TilePos], steps: usize) -> TilePos {
    // Book ch. 6 (match): `0` catches "no step yet"; any other count picks
    // the path tile reached, capped at the last one, so the index is always
    // in range.
    match steps.min(path.len()) {
        0 => from,
        n => path[n - 1],
    }
}

/// A tile waiting in the A* open set.
///
/// Book ch. 10 (traits): `derive(Ord)` compares the fields in the order they
/// are written. The heap therefore takes the lowest `estimate` first, then,
/// among equals, the one closest to the target (`remaining`), then the
/// lowest position. That last field makes every tie break the same way, so
/// the search is deterministic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Open {
    /// Steps taken so far plus `remaining`: the length of the best walk
    /// through this tile that can still exist.
    estimate: usize,
    /// A lower bound for the steps still needed to reach the target.
    remaining: usize,
    at: TilePos,
}

impl Open {
    fn new(at: TilePos, steps: usize, to: TilePos) -> Open {
        let remaining = distance(at, to);
        Open {
            estimate: steps + remaining,
            remaining,
            at,
        }
    }

    fn steps(&self) -> usize {
        self.estimate - self.remaining
    }
}

/// The Manhattan distance: the fewest steps between two tiles if nothing is
/// in the way.
fn distance(a: TilePos, b: TilePos) -> usize {
    usize::from(a.x.abs_diff(b.x)) + usize::from(a.y.abs_diff(b.y))
}

/// The tiles one step up, left, right and down from `p`, leaving out those
/// that would fall off the top or left edge.
fn neighbours(p: TilePos) -> impl Iterator<Item = TilePos> {
    let steps = [
        (Some(p.x), p.y.checked_sub(1)),
        (p.x.checked_sub(1), Some(p.y)),
        (p.x.checked_add(1), Some(p.y)),
        (Some(p.x), p.y.checked_add(1)),
    ];
    // Book ch. 13 (iterators and closures): `filter_map` runs the closure on
    // each candidate and keeps only the `Some` results. Tiles past the right
    // or bottom edge are left to `Map::is_walkable`, which says no to them.
    steps
        .into_iter()
        .filter_map(|(x, y)| Some(TilePos { x: x?, y: y? }))
}

/// Follows `came_from` back from `to` to `from` and returns the walk in
/// order, without `from`.
fn walk_back(
    came_from: &[Option<TilePos>],
    index: impl Fn(TilePos) -> usize,
    from: TilePos,
    to: TilePos,
) -> Vec<TilePos> {
    let mut path = vec![to];
    let mut at = to;
    while let Some(previous) = came_from[index(at)] {
        if previous == from {
            break;
        }
        path.push(previous);
        at = previous;
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::plaza;
    use std::time::Instant;

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    /// Builds a test map from grid rows: `.` grass, `W` wall and `@` the
    /// spawn, which is grass too.
    fn grid(rows: &[&str]) -> Map {
        let text = format!(
            "legend\n. grass\nW wall\n@ grass spawn\nmap\n{}\n",
            rows.join("\n")
        );
        Map::parse(&text).expect("test map is valid")
    }

    /// Checks that `path` is a legal walk from `from` to `to`.
    fn assert_walk(map: &Map, from: TilePos, to: TilePos, path: &[TilePos]) {
        assert_eq!(
            path.last().copied(),
            Some(to),
            "path must end at the target"
        );
        let mut at = from;
        for &step in path {
            assert!(is_valid_step(map, at, step), "bad step {at:?} -> {step:?}");
            at = step;
        }
    }

    /// The fewest steps from `from` to every tile, by breadth-first search:
    /// an independent answer to check A* against.
    fn steps_from(map: &Map, from: TilePos) -> Vec<Option<usize>> {
        let width = usize::from(map.width());
        let index = |p: TilePos| usize::from(p.y) * width + usize::from(p.x);
        let mut steps = vec![None; width * usize::from(map.height())];
        let mut queue = std::collections::VecDeque::from([from]);
        steps[index(from)] = Some(0);
        while let Some(p) = queue.pop_front() {
            let here = steps[index(p)].expect("queued tiles have a count");
            for n in neighbours(p).filter(|&n| map.is_walkable(n)) {
                if steps[index(n)].is_none() {
                    steps[index(n)] = Some(here + 1);
                    queue.push_back(n);
                }
            }
        }
        steps
    }

    fn walkable_tiles(map: &Map) -> Vec<TilePos> {
        (0..map.height())
            .flat_map(|y| (0..map.width()).map(move |x| pos(x, y)))
            .filter(|&p| map.is_walkable(p))
            .collect()
    }

    /// A small seeded random number generator (xorshift64), so the sample
    /// is the same on every run without adding a dependency.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            (self.0 % n as u64) as usize
        }
    }

    #[test]
    fn straight_line() {
        let map = grid(&["@....", "....."]);
        let path = find_path(&map, pos(0, 0), pos(4, 0), 10).unwrap();
        assert_eq!(path, vec![pos(1, 0), pos(2, 0), pos(3, 0), pos(4, 0)]);
    }

    #[test]
    fn same_tile_is_an_empty_path() {
        let map = grid(&["@.."]);
        assert_eq!(find_path(&map, pos(1, 0), pos(1, 0), 0), Some(vec![]));
    }

    #[test]
    fn around_a_wall() {
        let map = grid(&[
            "@.W..", //
            "..W..", ".....",
        ]);
        let (from, to) = (pos(0, 0), pos(4, 0));
        let path = find_path(&map, from, to, 20).unwrap();
        assert_walk(&map, from, to, &path);
        // Down two, across four, up two.
        assert_eq!(path.len(), 8);
    }

    #[test]
    fn blocked_target_is_none() {
        let map = grid(&["@.W.."]);
        assert_eq!(find_path(&map, pos(0, 0), pos(2, 0), 10), None);
        // Outside the map.
        assert_eq!(find_path(&map, pos(0, 0), pos(5, 0), 10), None);
        assert_eq!(
            find_path(&map, pos(0, 0), pos(u16::MAX, u16::MAX), 10),
            None
        );
        // A start that is not walkable is refused too.
        assert_eq!(find_path(&map, pos(2, 0), pos(0, 0), 10), None);
    }

    #[test]
    fn unreachable_is_none() {
        let map = grid(&[
            "@.W..", //
            "..W..", "WWW..",
        ]);
        assert_eq!(find_path(&map, pos(0, 0), pos(4, 2), 100), None);
    }

    #[test]
    fn max_len_is_respected() {
        let map = grid(&[
            "@.W..", //
            "..W..", ".....",
        ]);
        let (from, to) = (pos(0, 0), pos(4, 0));
        assert_eq!(find_path(&map, from, to, 7), None);
        assert_eq!(find_path(&map, from, to, 8).map(|p| p.len()), Some(8));
        assert_eq!(find_path(&map, pos(0, 0), pos(1, 0), 0), None);
    }

    #[test]
    fn deterministic() {
        // An open field has many shortest paths; every call must pick the
        // same one.
        let map = grid(&["@.....", "......", "......", "......"]);
        let (from, to) = (pos(0, 0), pos(5, 3));
        let first = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &first);
        assert_eq!(first.len(), 8);
        for _ in 0..100 {
            assert_eq!(find_path(&map, from, to, 50).as_ref(), Some(&first));
        }
    }

    #[test]
    fn valid_steps() {
        let map = grid(&["@.W", "..."]);
        assert!(is_valid_step(&map, pos(0, 0), pos(1, 0)));
        assert!(is_valid_step(&map, pos(0, 0), pos(0, 1)));
        assert!(is_valid_step(&map, pos(1, 0), pos(0, 0)));
        // Onto a wall, diagonal, two tiles, standing still, off the map.
        assert!(!is_valid_step(&map, pos(1, 0), pos(2, 0)));
        assert!(!is_valid_step(&map, pos(0, 0), pos(1, 1)));
        assert!(!is_valid_step(&map, pos(0, 1), pos(2, 1)));
        assert!(!is_valid_step(&map, pos(0, 0), pos(0, 0)));
        assert!(!is_valid_step(&map, pos(2, 1), pos(3, 1)));
        assert!(!is_valid_step(&map, pos(0, 1), pos(0, 2)));
    }

    /// About 200 random pairs of walkable plaza tiles: each has a path, the
    /// path is a legal walk, and it is as short as breadth-first search says.
    #[test]
    fn plaza_every_pair_sample() {
        let map = plaza();
        let tiles = walkable_tiles(map);
        let mut rng = Rng(0x1A3B_DA5A_2026_1203);
        let max_len = usize::from(map.width()) * usize::from(map.height());
        for _ in 0..200 {
            let from = tiles[rng.below(tiles.len())];
            let to = tiles[rng.below(tiles.len())];
            let path = find_path(map, from, to, max_len)
                .unwrap_or_else(|| panic!("no path from {from:?} to {to:?}"));
            if from == to {
                assert!(path.is_empty());
                continue;
            }
            assert_walk(map, from, to, &path);
            let width = usize::from(map.width());
            let shortest = steps_from(map, from)[usize::from(to.y) * width + usize::from(to.x)];
            assert_eq!(Some(path.len()), shortest, "{from:?} -> {to:?}");
        }
    }

    /// Times the longest walk on the plaza. Its two ends are found by two
    /// breadth-first sweeps: the tile farthest from spawn, then the tile
    /// farthest from that one. Run with `-- --nocapture` to see the number.
    #[test]
    fn plaza_worst_path_is_fast() {
        let map = plaza();
        let width = usize::from(map.width());
        let farthest = |from: TilePos| {
            let steps = steps_from(map, from);
            // Book ch. 13 (iterators): `max_by_key` keeps the tile with the
            // most steps; ties go to the last one, which is fixed for a
            // given map.
            walkable_tiles(map)
                .into_iter()
                .max_by_key(|p| steps[usize::from(p.y) * width + usize::from(p.x)])
                .expect("the plaza has walkable tiles")
        };
        let a = farthest(map.spawn());
        let b = farthest(a);
        let max_len = usize::from(map.width()) * usize::from(map.height());

        const RUNS: u32 = 100;
        let start = Instant::now();
        let mut len = 0;
        for _ in 0..RUNS {
            len = find_path(map, a, b, max_len)
                .expect("plaza is connected")
                .len();
        }
        let each = start.elapsed() / RUNS;
        println!("worst plaza path: {a:?} -> {b:?}, {len} steps, {each:?} per search");
        assert!(each.as_micros() < 1000, "{each:?} per search");
    }

    #[test]
    fn steps_walked_counts_whole_steps_at_walking_speed() {
        assert_eq!(steps_walked(0.0), 0);
        assert_eq!(steps_walked(0.249), 0);
        assert_eq!(steps_walked(0.25), 1);
        assert_eq!(steps_walked(0.6), 2);
        assert_eq!(steps_walked(-1.0), 0, "a walk that starts later");
        assert_eq!(steps_walked(f64::NAN), 0);
        assert_eq!(steps_walked(f64::INFINITY), usize::MAX);
    }

    #[test]
    fn tile_after_follows_the_path_and_stops_at_its_end() {
        let from = pos(1, 1);
        let path = [pos(2, 1), pos(3, 1), pos(3, 2)];
        assert_eq!(tile_after(from, &path, 0), from);
        assert_eq!(tile_after(from, &path, 1), pos(2, 1));
        assert_eq!(tile_after(from, &path, 3), pos(3, 2));
        assert_eq!(tile_after(from, &path, usize::MAX), pos(3, 2));
        assert_eq!(tile_after(from, &[], 5), from, "an empty walk");
    }
}
