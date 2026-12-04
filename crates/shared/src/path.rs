//! Path finding on a [`Map`]: the A* search the client uses to plan a
//! click-to-move walk, and the step check the server uses to judge it.
//!
//! Both sides run this same code, so a path planned by the client is one the
//! server accepts.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::map::{Map, TilePos};
use crate::protocol::TILES_PER_SEC;

/// What a straight step (up, down, left or right) costs in A*.
const STRAIGHT: usize = 10;
/// What a diagonal step costs: about `STRAIGHT` × √2, so paths go straight
/// where they can instead of zigzagging (spec 6.4).
const DIAGONAL: usize = 14;

/// The cheapest walk from `from` to `to`, one tile at a time in any of the
/// eight directions, by the octile cost: 10 for a straight step, 14 for a
/// diagonal one. A diagonal step never cuts the corner of a wall (see
/// [`is_valid_step`]).
///
/// The path leaves out `from` and ends with `to`, so its length is the
/// number of steps; when `from == to` it is empty. It returns `None` when
/// `from` or `to` is not a walkable tile on the map, when no walk gets
/// there, or when the cheapest walk is longer than `max_len` steps.
/// (`max_len` counts steps, not cost.)
///
/// Ties between walks of the same cost are broken the same way on every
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
    if steps_at_least(from, to) > max_len {
        return None;
    }
    // A walk of at most `max_len` steps costs at most this much, so a tile
    // whose estimate is already higher cannot be on one.
    let max_cost = max_len.saturating_mul(DIAGONAL);

    let width = usize::from(map.width());
    let index = |p: TilePos| usize::from(p.y) * width + usize::from(p.x);
    let tiles = width * usize::from(map.height());

    // Book ch. 8 (vectors): one slot per tile, indexed like the map's own
    // grid. `cost[i]` is the cheapest cost found so far to tile `i`, and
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
            let path = walk_back(&came_from, index, from, to);
            return (path.len() <= max_len).then_some(path);
        }
        let spent = current.cost();
        // The heap may still hold an older, dearer entry for a tile that a
        // cheaper walk reached since; skip it.
        if cost[index(current.at)].is_some_and(|best| best < spent) {
            continue;
        }
        for next in neighbours(current.at).filter(|&p| is_valid_step(map, current.at, p)) {
            let next_cost = spent + step_cost(current.at, next);
            let entry = Open::new(next, next_cost, to);
            // `estimate` never overstates the cost still to pay, so a walk
            // whose estimate is already over the limit can be dropped.
            if entry.estimate > max_cost {
                continue;
            }
            let slot = &mut cost[index(next)];
            if slot.is_none_or(|best| next_cost < best) {
                *slot = Some(next_cost);
                came_from[index(next)] = Some(current.at);
                open.push(Reverse(entry));
            }
        }
    }
    None
}

/// Whether moving from `from` to `to` is one legal step onto a walkable
/// tile: one tile up, down, left or right, or one tile diagonally.
///
/// No corner cutting (spec 6.4): a diagonal step is legal only when both
/// tiles beside it, the two straight steps it skips, are walkable too, so
/// nobody slips through the tip of a wall.
pub fn is_valid_step(map: &Map, from: TilePos, to: TilePos) -> bool {
    // Book ch. 6 (match): a tuple of the two distances, matched against the
    // shapes of a legal step; `_` is everything else (standing still, two
    // tiles away, a knight's move).
    match (from.x.abs_diff(to.x), from.y.abs_diff(to.y)) {
        (1, 0) | (0, 1) => map.is_walkable(to),
        (1, 1) => {
            map.is_walkable(to)
                && map.is_walkable(TilePos { x: to.x, y: from.y })
                && map.is_walkable(TilePos { x: from.x, y: to.y })
        }
        _ => false,
    }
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
    /// Cost paid so far plus `remaining`: the cost of the cheapest walk
    /// through this tile that can still exist.
    estimate: usize,
    /// A lower bound for the cost still to pay to reach the target.
    remaining: usize,
    at: TilePos,
}

impl Open {
    fn new(at: TilePos, cost: usize, to: TilePos) -> Open {
        let remaining = octile(at, to);
        Open {
            estimate: cost + remaining,
            remaining,
            at,
        }
    }

    fn cost(&self) -> usize {
        self.estimate - self.remaining
    }
}

/// The octile distance: the cost from `a` to `b` if nothing is in the way,
/// taking as many diagonal steps as fit and going straight for the rest.
fn octile(a: TilePos, b: TilePos) -> usize {
    let (dx, dy) = (
        usize::from(a.x.abs_diff(b.x)),
        usize::from(a.y.abs_diff(b.y)),
    );
    let diagonals = dx.min(dy);
    DIAGONAL * diagonals + STRAIGHT * (dx.max(dy) - diagonals)
}

/// The fewest steps between two tiles if nothing is in the way: with
/// diagonals, the larger of the two distances.
fn steps_at_least(a: TilePos, b: TilePos) -> usize {
    usize::from(a.x.abs_diff(b.x).max(a.y.abs_diff(b.y)))
}

/// What one step from `a` to its neighbour `b` costs.
fn step_cost(a: TilePos, b: TilePos) -> usize {
    if a.x != b.x && a.y != b.y {
        DIAGONAL
    } else {
        STRAIGHT
    }
}

/// The tiles one step from `p` in the eight directions, straight ones
/// first, leaving out those that would fall off the top or left edge.
fn neighbours(p: TilePos) -> impl Iterator<Item = TilePos> {
    let (up, down) = (p.y.checked_sub(1), p.y.checked_add(1));
    let (left, right) = (p.x.checked_sub(1), p.x.checked_add(1));
    let steps = [
        (Some(p.x), up),
        (left, Some(p.y)),
        (right, Some(p.y)),
        (Some(p.x), down),
        (left, up),
        (right, up),
        (left, down),
        (right, down),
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
    use crate::protocol::MAX_PATH;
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

    /// The octile cost of a walk: 10 per straight step, 14 per diagonal.
    fn cost_of(from: TilePos, path: &[TilePos]) -> u32 {
        let mut at = from;
        let mut cost = 0;
        for &p in path {
            cost += if at.x != p.x && at.y != p.y { 14 } else { 10 };
            at = p;
        }
        cost
    }

    /// The legal steps out of `p`, found by trying all eight offsets with
    /// `is_valid_step`: written apart from the A* code, to check it.
    fn legal_steps(map: &Map, p: TilePos) -> Vec<TilePos> {
        let mut out = Vec::new();
        for dy in -1..=1 {
            for dx in -1..=1 {
                let x = u16::try_from(i32::from(p.x) + dx);
                let y = u16::try_from(i32::from(p.y) + dy);
                if let (Ok(x), Ok(y)) = (x, y)
                    && is_valid_step(map, p, pos(x, y))
                {
                    out.push(pos(x, y));
                }
            }
        }
        out
    }

    /// The cheapest octile cost from `from` to every tile, by Dijkstra's
    /// search: an independent answer to check A* against.
    fn costs_from(map: &Map, from: TilePos) -> Vec<Option<u32>> {
        let width = usize::from(map.width());
        let index = |p: TilePos| usize::from(p.y) * width + usize::from(p.x);
        let mut costs = vec![None; width * usize::from(map.height())];
        let mut open = BinaryHeap::from([Reverse((0, from))]);
        while let Some(Reverse((cost, p))) = open.pop() {
            if costs[index(p)].is_some() {
                continue;
            }
            costs[index(p)] = Some(cost);
            for n in legal_steps(map, p) {
                if costs[index(n)].is_none() {
                    open.push(Reverse((cost + cost_of(p, &[n]), n)));
                }
            }
        }
        costs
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
    fn diagonal_line() {
        let map = grid(&["@...", "....", "....", "...."]);
        let path = find_path(&map, pos(0, 0), pos(3, 3), 10).unwrap();
        assert_eq!(path, vec![pos(1, 1), pos(2, 2), pos(3, 3)]);
        // And back up the other diagonal.
        let path = find_path(&map, pos(0, 3), pos(3, 0), 10).unwrap();
        assert_eq!(path, vec![pos(1, 2), pos(2, 1), pos(3, 0)]);
    }

    #[test]
    fn no_corner_cutting() {
        // The diagonal from (0, 0) to (1, 1) would slip past the tip of the
        // wall at (1, 0), so the walk goes down first and then across.
        let map = grid(&[
            "@W", //
            "..",
        ]);
        let path = find_path(&map, pos(0, 0), pos(1, 1), 10).unwrap();
        assert_eq!(path, vec![pos(0, 1), pos(1, 1)]);
        // Between two walls that touch at a corner there is no way through.
        let map = grid(&[
            "@W", //
            "W.",
        ]);
        assert_eq!(find_path(&map, pos(0, 0), pos(1, 1), 10), None);
    }

    #[test]
    fn prefers_straight_when_equal() {
        // Along a row, a zigzag of diagonals takes as many steps as the
        // straight line; the octile cost makes the straight line cheaper.
        let map = grid(&["@.....", "......", "......"]);
        let path = find_path(&map, pos(0, 1), pos(5, 1), 10).unwrap();
        assert_eq!(path, (1..=5).map(|x| pos(x, 1)).collect::<Vec<_>>());
        // Off the row, the walk uses only the diagonals it needs and bends
        // once: straight and diagonal steps are not mixed into a zigzag.
        let (from, to) = (pos(0, 0), pos(5, 2));
        let path = find_path(&map, from, to, 10).unwrap();
        assert_walk(&map, from, to, &path);
        assert_eq!(path.len(), 5);
        assert_eq!(cost_of(from, &path), 3 * 10 + 2 * 14);
        let mut at = from;
        let mut turns = 0;
        let mut last = None;
        for &p in &path {
            let dir = (
                i32::from(p.x) - i32::from(at.x),
                i32::from(p.y) - i32::from(at.y),
            );
            if last.is_some_and(|d| d != dir) {
                turns += 1;
            }
            last = Some(dir);
            at = p;
        }
        assert_eq!(turns, 1, "{path:?}");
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
        // Round the foot of the wall: two diagonals, four straight steps.
        assert_eq!(path.len(), 6);
        assert_eq!(cost_of(from, &path), 4 * 10 + 2 * 14);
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
        assert_eq!(find_path(&map, from, to, 5), None);
        assert_eq!(find_path(&map, from, to, 6).map(|p| p.len()), Some(6));
        assert_eq!(find_path(&map, pos(0, 0), pos(1, 0), 0), None);
        // `max_len` counts steps, not cost: three diagonals fit in three.
        let open = grid(&["@...", "....", "....", "...."]);
        assert_eq!(find_path(&open, pos(0, 0), pos(3, 3), 2), None);
        assert_eq!(
            find_path(&open, pos(0, 0), pos(3, 3), 3).map(|p| p.len()),
            Some(3)
        );
    }

    #[test]
    fn deterministic() {
        // An open field has many cheapest paths, now with diagonals too;
        // every call must pick the same one.
        let map = grid(&["@.....", "......", "......", "......"]);
        let (from, to) = (pos(0, 0), pos(5, 3));
        let first = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &first);
        // Three diagonals and two straight steps.
        assert_eq!(first.len(), 5);
        assert_eq!(cost_of(from, &first), 2 * 10 + 3 * 14);
        for _ in 0..100 {
            assert_eq!(find_path(&map, from, to, 50).as_ref(), Some(&first));
        }
        // The same for every direction: one fixed path each way.
        let centre = pos(3, 2);
        for to in [pos(0, 0), pos(5, 0), pos(0, 3), pos(5, 3), pos(1, 3)] {
            let first = find_path(&map, centre, to, 50).unwrap();
            assert_walk(&map, centre, to, &first);
            for _ in 0..10 {
                assert_eq!(find_path(&map, centre, to, 50).as_ref(), Some(&first));
            }
        }
    }

    #[test]
    fn valid_steps() {
        let map = grid(&["@.W", "..."]);
        assert!(is_valid_step(&map, pos(0, 0), pos(1, 0)));
        assert!(is_valid_step(&map, pos(0, 0), pos(0, 1)));
        assert!(is_valid_step(&map, pos(1, 0), pos(0, 0)));
        // Onto a wall, two tiles, a knight's move, standing still, off the
        // map.
        assert!(!is_valid_step(&map, pos(1, 0), pos(2, 0)));
        assert!(!is_valid_step(&map, pos(0, 1), pos(2, 1)));
        assert!(!is_valid_step(&map, pos(0, 0), pos(2, 1)));
        assert!(!is_valid_step(&map, pos(0, 0), pos(0, 0)));
        assert!(!is_valid_step(&map, pos(2, 1), pos(3, 1)));
        assert!(!is_valid_step(&map, pos(0, 1), pos(0, 2)));
    }

    #[test]
    fn is_valid_step_diagonal() {
        let map = grid(&["@..", "...", "..."]);
        let centre = pos(1, 1);
        for to in [pos(0, 0), pos(2, 0), pos(0, 2), pos(2, 2)] {
            assert!(is_valid_step(&map, centre, to), "{to:?}");
            assert!(is_valid_step(&map, to, centre), "back from {to:?}");
        }
        // Two tiles diagonally is still too far, and off the map is no tile.
        assert!(!is_valid_step(&map, pos(0, 0), pos(2, 2)));
        assert!(!is_valid_step(&map, pos(2, 2), pos(3, 3)));
        // A diagonal onto a wall is refused like any step onto a wall.
        let map = grid(&["@.", ".W"]);
        assert!(!is_valid_step(&map, pos(0, 0), pos(1, 1)));
    }

    #[test]
    fn is_valid_step_refuses_corner_cut() {
        // A wall at (1, 0): the diagonals that pass its corner are refused
        // both ways, while the ones clear of it are fine.
        let map = grid(&["@W.", "...", "..."]);
        assert!(!is_valid_step(&map, pos(0, 0), pos(1, 1)));
        assert!(!is_valid_step(&map, pos(1, 1), pos(0, 0)));
        assert!(!is_valid_step(&map, pos(1, 1), pos(2, 0)));
        assert!(!is_valid_step(&map, pos(2, 0), pos(1, 1)));
        assert!(is_valid_step(&map, pos(1, 1), pos(0, 2)));
        assert!(is_valid_step(&map, pos(1, 1), pos(2, 2)));
        // The tip of the wall on the other side counts too.
        let map = grid(&["@.", "W."]);
        assert!(!is_valid_step(&map, pos(0, 0), pos(1, 1)));
    }

    /// About 200 random pairs of walkable plaza tiles: each has a path, the
    /// path is a legal walk, and it costs as little as Dijkstra's search
    /// says.
    #[test]
    fn plaza_every_pair_sample() {
        let map = plaza();
        let tiles = walkable_tiles(map);
        let mut rng = Rng(0x1A3B_DA5A_2026_1203);
        let max_len = usize::from(map.width()) * usize::from(map.height());
        let width = usize::from(map.width());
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
            let cheapest = costs_from(map, from)[usize::from(to.y) * width + usize::from(to.x)];
            assert_eq!(Some(cost_of(from, &path)), cheapest, "{from:?} -> {to:?}");
        }
    }

    /// The two ends of the most expensive walk on the plaza, found by two
    /// Dijkstra sweeps: the tile farthest from spawn, then the tile
    /// farthest from that one.
    fn plaza_far_pair(map: &Map) -> (TilePos, TilePos) {
        let width = usize::from(map.width());
        let farthest = |from: TilePos| {
            let costs = costs_from(map, from);
            // Book ch. 13 (iterators): `max_by_key` keeps the tile with the
            // highest cost; ties go to the last one, which is fixed for a
            // given map.
            walkable_tiles(map)
                .into_iter()
                .max_by_key(|p| costs[usize::from(p.y) * width + usize::from(p.x)])
                .expect("the plaza has walkable tiles")
        };
        let a = farthest(crate::map::spawn_of(map));
        (a, farthest(a))
    }

    /// The longest walk on the plaza is found, is a chain of valid steps
    /// ending on the target, and is the same walk on every run. Nothing here
    /// reads the clock, so the result never depends on how busy the machine
    /// is; the timing lives in `plaza_worst_path_is_fast` below.
    // Book ch. 11 (tests): a test in the normal run should give the same
    // answer every time. Checks that depend on wall-clock time go behind
    // `#[ignore]` and run on purpose.
    #[test]
    fn plaza_worst_path_is_valid_and_stable() {
        let map = plaza();
        let (a, b) = plaza_far_pair(map);
        let max_len = usize::from(map.width()) * usize::from(map.height());

        let path = find_path(map, a, b, max_len).expect("plaza is connected");
        assert_eq!(path.last(), Some(&b));
        let mut at = a;
        for &next in &path {
            assert!(is_valid_step(map, at, next), "{at:?} -> {next:?}");
            at = next;
        }
        for _ in 0..10 {
            assert_eq!(find_path(map, a, b, max_len).as_ref(), Some(&path));
        }
    }

    /// Times the longest walk on the plaza: under 1 ms per search. Wall-clock
    /// time on a shared CI runner varies, so this runs only on purpose:
    ///   cargo test --release -p lambdaria-shared plaza_worst_path_is_fast -- --ignored --nocapture
    #[test]
    #[ignore = "wall-clock timing; run it on purpose, ideally in a release build"]
    fn plaza_worst_path_is_fast() {
        let map = plaza();
        let (a, b) = plaza_far_pair(map);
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

    /// The benchmark for the PR: every pair of walkable plaza tiles, with
    /// the server's limit (`MAX_PATH`), timed once each; then the slowest
    /// pair again, 1000 times, for a steady number. Release build:
    ///   cargo test --release -p lambdaria-shared plaza_worst_path_benchmark -- --ignored --nocapture
    #[test]
    #[ignore = "benchmark; run it in a release build for the number"]
    fn plaza_worst_path_benchmark() {
        let map = plaza();
        let tiles = walkable_tiles(map);
        let mut worst = (std::time::Duration::ZERO, tiles[0], tiles[0]);
        for &from in &tiles {
            for &to in &tiles {
                let start = Instant::now();
                let path = find_path(map, from, to, MAX_PATH);
                let took = start.elapsed();
                std::hint::black_box(path);
                if took > worst.0 {
                    worst = (took, from, to);
                }
            }
        }
        let (_, a, b) = worst;
        const RUNS: u32 = 1000;
        let start = Instant::now();
        let mut found = None;
        for _ in 0..RUNS {
            found = std::hint::black_box(find_path(map, a, b, MAX_PATH));
        }
        let each = start.elapsed() / RUNS;
        let steps = found.map(|p| p.len());
        println!(
            "{} pairs; slowest {a:?} -> {b:?} ({steps:?} steps): {each:?} per search",
            tiles.len() * tiles.len()
        );
        let (far_a, far_b) = plaza_far_pair(map);
        let start = Instant::now();
        for _ in 0..RUNS {
            std::hint::black_box(find_path(map, far_a, far_b, usize::MAX));
        }
        println!(
            "most expensive walk {far_a:?} -> {far_b:?}: {:?} per search",
            start.elapsed() / RUNS
        );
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
