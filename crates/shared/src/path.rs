//! Path finding on a [`Map`]: the A* search the client uses to plan a
//! click-to-move walk, and the step check the server uses to judge it.
//!
//! Both sides run this same code, so a path planned by the client is one the
//! server accepts.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::map::{Map, TilePos};
use crate::protocol::{DIAGONAL_STEP_MS, STRAIGHT_STEP_MS};

/// What a straight step (up, down, left or right) costs in A*.
const STRAIGHT: usize = 10;
/// What a diagonal step costs: about `STRAIGHT` × √2, so paths go straight
/// where they can instead of zigzagging (spec 6.4).
const DIAGONAL: usize = 14;

/// The cheapest walk from `from` to `to`, one tile at a time in any of the
/// eight directions. A diagonal step never cuts the corner of a wall (see
/// [`is_valid_step`]).
///
/// "Cheapest" is decided in this order (spec 6.4, ADR 036):
/// 1. the shortest walk by the octile cost: 10 for a straight step, 14 for
///    a diagonal one;
/// 2. among walks just as short, the one that stays closest to the plain
///    walk, the walk it would take on an empty floor ("diagonal until lined
///    up, then straight"): it keeps that line up to an obstacle, sidesteps
///    there and is back on the line right after;
/// 3. among those, the one that changes direction least;
/// 4. among those, the one that goes diagonally until it is lined up with
///    the target, then straight.
///
/// The later rules only break ties, so they never make a walk longer.
///
/// The path leaves out `from` and ends with `to`, so its length is the
/// number of steps; when `from == to` it is empty. It returns `None` when
/// `from` or `to` is not a walkable tile on the map, when no walk gets
/// there, or when the cheapest walk is longer than `max_len` steps.
/// (`max_len` counts steps, not cost.)
///
/// Ties left after the three rules are broken the same way on every run and
/// every machine, so the server and the client always agree.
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
    let plain = PlainWalk::new(from, to);

    // The search runs over states, not tiles: a tile together with the
    // direction of the step that reached it, because whether the next step
    // is a turn depends on that direction. Each tile has `HEADINGS` states:
    // one per direction, plus one for "no step yet" (only `from` has it).
    let width = usize::from(map.width());
    let index = |state: State| {
        (usize::from(state.at.y) * width + usize::from(state.at.x)) * HEADINGS
            + heading_slot(state.heading)
    };
    let states = width * usize::from(map.height()) * HEADINGS;

    // Book ch. 8 (vectors): one slot per state, indexed by `index`.
    // `cost[i]` is the cheapest cost found so far to state `i`, and
    // `came_from[i]` is the state that walk arrived from. Plain vectors, not
    // a `HashMap`, so no iteration order can sneak into the result.
    let mut cost: Vec<Option<Cost>> = vec![None; states];
    let mut came_from: Vec<Option<State>> = vec![None; states];

    // Book ch. 8 (collections): `BinaryHeap` always pops its largest item.
    // Wrapping each item in `Reverse` flips the order, so it pops the
    // smallest: the most promising state to look at next.
    let mut open = BinaryHeap::new();
    let start = State {
        at: from,
        heading: None,
    };
    cost[index(start)] = Some(Cost::ZERO);
    open.push(Reverse(Open::new(start, Cost::ZERO, to)));

    while let Some(Reverse(current)) = open.pop() {
        if current.state.at == to {
            let path = walk_back(&came_from, index, current.state);
            return (path.len() <= max_len).then_some(path);
        }
        let spent = current.spent;
        // The heap may still hold an older, dearer entry for a state that a
        // cheaper walk reached since; skip it.
        if cost[index(current.state)].is_some_and(|best| best < spent) {
            continue;
        }
        for dir in Dir::ALL {
            let Some(next) = dir.step(current.state.at) else {
                continue;
            };
            if !is_valid_step(map, current.state.at, next) {
                continue;
            }
            let next_cost = spent.then(step_cost(current.state, dir, next, &plain));
            let state = State {
                at: next,
                heading: Some(dir),
            };
            let entry = Open::new(state, next_cost, to);
            // `estimate` never overstates the cost still to pay, so a walk
            // whose estimate is already over the limit can be dropped.
            if entry.estimate.length > max_cost {
                continue;
            }
            let slot = &mut cost[index(state)];
            if slot.is_none_or(|best| next_cost < best) {
                *slot = Some(next_cost);
                came_from[index(state)] = Some(current.state);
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
    // Book ch. 19 (pattern syntax): a tuple of the two distances, matched
    // against the shapes of a legal step; `_` is everything else (standing
    // still, two tiles away, a knight's move).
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

/// How long the step from `from` to its neighbour `to` takes, in ms:
/// [`DIAGONAL_STEP_MS`] when it changes both coordinates, otherwise
/// [`STRAIGHT_STEP_MS`]. A diagonal step covers √2 times the distance, so
/// it takes √2 times as long and the speed is the same in every direction
/// (spec 6.4, ADR 032).
pub fn step_ms(from: TilePos, to: TilePos) -> u64 {
    if from.x != to.x && from.y != to.y {
        DIAGONAL_STEP_MS
    } else {
        STRAIGHT_STEP_MS
    }
}

/// How long a whole walk from `from` along `path` takes, in ms.
pub fn walk_ms(from: TilePos, path: &[TilePos]) -> u64 {
    // Book ch. 13 (iterators): `once(from).chain(path)` lists every tile
    // the walk stands on, and `zip` pairs each with the next one: the steps.
    let tiles = std::iter::once(&from).chain(path);
    tiles.zip(path).map(|(&a, &b)| step_ms(a, b)).sum()
}

/// How many whole steps a walk from `from` along `path` has taken
/// `elapsed_ms` milliseconds after it started, each step taking
/// [`step_ms`]: at most `path.len()`. Negative or NaN times count as no
/// step.
///
/// The server and the client both use this, with [`tile_after`], to agree
/// on which tile a walker is on (ADR 011).
pub fn steps_walked(from: TilePos, path: &[TilePos], elapsed_ms: f64) -> usize {
    let tiles = std::iter::once(&from).chain(path);
    let mut done: u64 = 0;
    // Book ch. 13 (iterators): `take_while` stops at the first step not
    // finished by `elapsed_ms`; `count` counts the ones before it. The
    // closure changes `done`, the running total, as it goes.
    tiles
        .zip(path)
        .take_while(|&(&a, &b)| {
            done += step_ms(a, b);
            // Book ch. 3 (data types): a whole number of ms up to 64 × 354
            // is exact as an `f64`. A NaN compares false: no step.
            done as f64 <= elapsed_ms
        })
        .count()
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

/// The eight directions of a step. `y` grows downwards, as on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Dir {
    Up,
    Left,
    Right,
    Down,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Dir {
    /// Every direction, straight ones first: the order A* tries them in.
    const ALL: [Dir; 8] = [
        Dir::Up,
        Dir::Left,
        Dir::Right,
        Dir::Down,
        Dir::UpLeft,
        Dir::UpRight,
        Dir::DownLeft,
        Dir::DownRight,
    ];

    /// How far one step in this direction moves, in tiles: `(dx, dy)`.
    fn offset(self) -> (i8, i8) {
        // Book ch. 6 (match): `match` must cover every variant of the enum,
        // so adding a direction without its offset would not compile.
        match self {
            Dir::Up => (0, -1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::UpLeft => (-1, -1),
            Dir::UpRight => (1, -1),
            Dir::DownLeft => (-1, 1),
            Dir::DownRight => (1, 1),
        }
    }

    fn is_diagonal(self) -> bool {
        let (dx, dy) = self.offset();
        dx != 0 && dy != 0
    }

    /// The tile one step from `p` in this direction, or `None` past the top
    /// or left edge. Tiles past the right or bottom edge are left to
    /// `Map::is_walkable`, which says no to them.
    fn step(self, p: TilePos) -> Option<TilePos> {
        let (dx, dy) = self.offset();
        Some(TilePos {
            x: p.x.checked_add_signed(i16::from(dx))?,
            y: p.y.checked_add_signed(i16::from(dy))?,
        })
    }
}

/// States per tile: one per direction, plus "no step yet".
const HEADINGS: usize = Dir::ALL.len() + 1;

/// Where a heading's state sits among a tile's `HEADINGS` slots.
fn heading_slot(heading: Option<Dir>) -> usize {
    // Book ch. 6 (match): `Option` is an enum too; `None` (the start, no
    // step taken yet) gets the last slot.
    match heading {
        Some(dir) => dir as usize,
        None => Dir::ALL.len(),
    }
}

/// A node of the search: a tile and the direction of the step that
/// reached it (`None` only at the start).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    at: TilePos,
    heading: Option<Dir>,
}

/// The cost of a walk, compared field by field: length first, then how far
/// it strays from the plain walk, then turns, then straight steps taken too
/// early.
///
/// Book ch. 10 (traits): `derive(Ord)` compares the fields in the order they
/// are written, so two walks are compared by `length`, and only when that is
/// equal by `off_line`, and so on. That is how each rule stays "smaller than
/// any difference in the rules before it" without picking a magic weight;
/// adding a rule is adding a field in the right place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Cost {
    /// The octile length: 10 per straight step, 14 per diagonal.
    length: usize,
    /// For every tile the walk steps on, how far that tile is from the
    /// plain walk (see [`PlainWalk::off_line`]), added up: lower means the
    /// walk keeps its line for longer.
    off_line: usize,
    /// How many times the walk changes direction.
    turns: usize,
    /// Straight steps taken while the target was not yet lined up (not in
    /// the same row or column): fewer means "diagonal first, then
    /// straight".
    early_straight: usize,
}

impl Cost {
    const ZERO: Cost = Cost {
        length: 0,
        off_line: 0,
        turns: 0,
        early_straight: 0,
    };

    /// This cost followed by one more step.
    fn then(self, step: Cost) -> Cost {
        Cost {
            length: self.length + step.length,
            off_line: self.off_line + step.off_line,
            turns: self.turns + step.turns,
            early_straight: self.early_straight + step.early_straight,
        }
    }
}

/// A state waiting in the A* open set.
///
/// Book ch. 10 (traits): `derive(Ord)` compares the fields in the order they
/// are written. The heap therefore takes the lowest `estimate` first, then,
/// among equals, the one closest to the target (`remaining`), then the
/// lowest state. That last field makes every tie break the same way, so
/// the search is deterministic.
///
/// It also picks the side when an obstacle can be passed on either side
/// at the same cost: where the two detours meet again, the state whose
/// heading comes first in [`Dir`] is looked at first and keeps its walk.
/// Upward steps come before downward ones and leftward before rightward,
/// so on a row the walk passes in front of the obstacle (lower on the
/// screen, never hidden behind it) and on a column it passes on the right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Open {
    /// Cost paid so far plus `remaining` in length: the cost of the
    /// cheapest walk through this state that can still exist.
    estimate: Cost,
    /// A lower bound for the length still to walk to reach the target.
    remaining: usize,
    state: State,
    /// The cost paid so far.
    spent: Cost,
}

impl Open {
    fn new(state: State, spent: Cost, to: TilePos) -> Open {
        let remaining = octile(state.at, to);
        // Straying, turns and early straight steps still to come are
        // estimated as zero, which never overstates them, so A* stays exact.
        Open {
            estimate: spent.then(Cost {
                length: remaining,
                ..Cost::ZERO
            }),
            remaining,
            state,
            spent,
        }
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

/// What one step in direction `dir` costs, from `state` onto the tile
/// `next`, on a walk whose plain walk is `plain`.
fn step_cost(state: State, dir: Dir, next: TilePos, plain: &PlainWalk) -> Cost {
    let at = state.at;
    let to = plain.to;
    let lined_up = at.x == to.x || at.y == to.y;
    Cost {
        length: if dir.is_diagonal() {
            DIAGONAL
        } else {
            STRAIGHT
        },
        off_line: plain.off_line(next),
        turns: usize::from(state.heading.is_some_and(|h| h != dir)),
        early_straight: usize::from(!dir.is_diagonal() && !lined_up),
    }
}

/// The walk from `from` to `to` on an empty floor, the line a walker keeps
/// when nothing is in the way: diagonally from `from` to `corner`, where it
/// is lined up with `to`, then straight to `to` (ADR 036).
///
/// One of the two legs may be empty (`corner` equal to `from` or to `to`).
#[derive(Debug, Clone, Copy)]
struct PlainWalk {
    from: TilePos,
    corner: TilePos,
    to: TilePos,
}

impl PlainWalk {
    fn new(from: TilePos, to: TilePos) -> PlainWalk {
        // As many diagonal steps as the shorter side, towards `to`.
        let diagonals = from.x.abs_diff(to.x).min(from.y.abs_diff(to.y));
        let towards = |a: u16, b: u16| if b >= a { a + diagonals } else { a - diagonals };
        PlainWalk {
            from,
            corner: TilePos {
                x: towards(from.x, to.x),
                y: towards(from.y, to.y),
            },
            to,
        }
    }

    /// How far the tile `p` is from this walk, in half tiles: twice the
    /// Chebyshev distance (the larger of the x and y gaps) from the centre
    /// of `p` to the nearer of the two legs. Tiles on the walk get 0.
    ///
    /// It looks only at the tile, never at the walk so far, so the cost of
    /// a walk is a plain sum over its tiles and A* stays exact. Half tiles
    /// keep it a whole number (a tile can sit half a tile off a diagonal),
    /// so native and WebAssembly builds give the same answer.
    fn off_line(&self, p: TilePos) -> usize {
        let diagonal = twice_to_diagonal(self.from, self.corner, p);
        let straight =
            2 * gap(p.x, self.corner.x, self.to.x).max(gap(p.y, self.corner.y, self.to.y));
        diagonal.min(straight)
    }
}

/// How far `v` is from the range between `a` and `b` (either order): 0
/// inside it.
fn gap(v: u16, a: u16, b: u16) -> usize {
    let (low, high) = (a.min(b), a.max(b));
    // Book ch. 3 (data types): `saturating_sub` stops at 0 instead of
    // underflowing the `u16`, so at most one of the two terms is non-zero:
    // how far `v` is below the range, or how far above it.
    usize::from(low.saturating_sub(v) + v.saturating_sub(high))
}

/// Twice the Chebyshev distance from `p` to the diagonal segment from `a`
/// to `c` (`c` lies on a diagonal of `a`, or is `a`).
///
/// The segment's points are `a + t·(sx, sy)` for `t` from 0 to `d`. Seen
/// along the diagonal, `p` sits at `u` steps in x and `v` in y; its gap to
/// the point at `t` is the larger of `|u - t|` and `|v - t|`. The best `t`
/// is halfway between `u` and `v`, `(u + v) / 2`, which leaves a gap of
/// `|u - v| / 2`; when that `t` falls off the segment, the nearer end is
/// the closest point. Doubling every gap keeps the halves whole.
fn twice_to_diagonal(a: TilePos, c: TilePos, p: TilePos) -> usize {
    // Book ch. 3 (data types): `i32::from` widens the `u16` coordinates
    // losslessly, so the differences below can go negative.
    let along = |a: u16, c: u16, p: u16| {
        let sign = if c >= a { 1 } else { -1 };
        (i32::from(p) - i32::from(a)) * sign
    };
    let (u, v) = (along(a.x, c.x, p.x), along(a.y, c.y, p.y));
    let d = i32::from(a.x.abs_diff(c.x));
    let twice = if u + v < 0 {
        2 * u.abs().max(v.abs())
    } else if u + v > 2 * d {
        2 * (u - d).abs().max((v - d).abs())
    } else {
        (u - v).abs()
    };
    // Book ch. 3 (data types): `twice` is never negative; `unsigned_abs`
    // gives it as a `u32`, and `as usize` widens that without loss on the
    // 32- and 64-bit targets the game builds for.
    twice.unsigned_abs() as usize
}

/// Follows `came_from` back from the state `end` to the start and returns
/// the walk in order, without the start tile.
fn walk_back(
    came_from: &[Option<State>],
    index: impl Fn(State) -> usize,
    end: State,
) -> Vec<TilePos> {
    let mut path = vec![end.at];
    let mut at = end;
    // The start state is the only one with no `came_from`, so the loop
    // stops there, and its tile is left out.
    while let Some(previous) = came_from[index(at)] {
        if came_from[index(previous)].is_none() {
            break;
        }
        path.push(previous.at);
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
        // Valid: ends at `b`, and every step is legal.
        assert_walk(map, a, b, &path);
        // Stable: the same search finds the same path every time.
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

    /// How many times a walk changes direction, counting from `from`.
    fn turns_of(from: TilePos, path: &[TilePos]) -> usize {
        let mut at = from;
        let mut last = None;
        let mut turns = 0;
        for &p in path {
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
        turns
    }

    /// Spec 6.4: among the shortest walks, the one with the fewest turns,
    /// and of those the one that goes diagonally until it is lined up with
    /// the target, then straight.
    // Book ch. 11 (tests): each case is a plain `assert_eq!` on the exact
    // path, so a failure prints the path that came out.
    #[test]
    fn fewest_turns_among_equal_paths() {
        let map = grid(&[
            "@.......", //
            "........", "........", "........", "........", "........",
        ]);
        // Three diagonals down-right, then two straight steps right.
        let (from, to) = (pos(0, 0), pos(5, 3));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_eq!(
            path,
            vec![pos(1, 1), pos(2, 2), pos(3, 3), pos(4, 3), pos(5, 3)]
        );
        assert_eq!(turns_of(from, &path), 1);

        // The same in all four quadrants and with the long side on y.
        let centre = pos(3, 3);
        let cases = [
            (pos(7, 1), vec![pos(4, 2), pos(5, 1), pos(6, 1), pos(7, 1)]),
            (pos(0, 1), vec![pos(2, 2), pos(1, 1), pos(0, 1)]),
            (pos(1, 5), vec![pos(2, 4), pos(1, 5)]),
            (pos(4, 0), vec![pos(4, 2), pos(4, 1), pos(4, 0)]),
            (pos(5, 5), vec![pos(4, 4), pos(5, 5)]),
        ];
        for (to, want) in cases {
            let path = find_path(&map, centre, to, 50).unwrap();
            assert_eq!(path, want, "{centre:?} -> {to:?}");
            assert!(turns_of(centre, &path) <= 1, "{path:?}");
        }

        // Round an obstacle the walk keeps its row up to the wall and is
        // back on it right after (ADR 036). Before, the fewest turns won
        // here: it left the row at the start and came back at the end, two
        // turns; now it sidesteps at the wall, four turns, same length.
        let map = grid(&[
            "@.......", //
            "...W....", "...W....", "........",
        ]);
        let (from, to) = (pos(0, 2), pos(7, 2));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        assert_eq!(cost_of(from, &path), 5 * 10 + 2 * 14);
        assert_eq!(
            path,
            vec![
                pos(1, 2),
                pos(2, 3),
                pos(3, 3),
                pos(4, 3),
                pos(5, 2),
                pos(6, 2),
                pos(7, 2)
            ]
        );
        assert_eq!(turns_of(from, &path), 4, "{path:?}");
    }

    /// The turn cost only breaks ties: every path is exactly as long, in
    /// octile cost, as the plain shortest walk Dijkstra's search finds.
    #[test]
    fn turn_cost_never_lengthens_path() {
        let maps = [
            grid(&["@.........", "..........", "..........", ".........."]),
            grid(&[
                "@...W.....", //
                "....W..W..",
                ".W..W..W..",
                ".W.....W..",
                ".WWWW..W..",
                "..........",
            ]),
            grid(&[
                "@.W.......", //
                "..W.WWWW..",
                "..W....W..",
                "..WWWW.W..",
                ".......W..",
            ]),
            plaza().clone(),
        ];
        for map in &maps {
            let width = usize::from(map.width());
            let tiles = walkable_tiles(map);
            let mut rng = Rng(0x7E57_2026_1206);
            for _ in 0..60 {
                let from = tiles[rng.below(tiles.len())];
                let to = tiles[rng.below(tiles.len())];
                let cheapest = costs_from(map, from)[usize::from(to.y) * width + usize::from(to.x)];
                let path = find_path(map, from, to, usize::MAX);
                assert_eq!(
                    path.as_ref().map(|p| cost_of(from, p)),
                    cheapest,
                    "{from:?} -> {to:?}"
                );
            }
        }
    }

    /// The same input gives the same path, call after call.
    #[test]
    fn path_is_deterministic() {
        let map = grid(&[
            "@.........", //
            "....W.....",
            "....W.....",
            "..........",
            "..........",
        ]);
        let cases = [
            (pos(0, 0), pos(9, 4)),
            (pos(9, 0), pos(0, 4)),
            (pos(2, 2), pos(7, 1)),
            (pos(5, 4), pos(3, 0)),
        ];
        for (from, to) in cases {
            let first = find_path(&map, from, to, 50).unwrap();
            assert_walk(&map, from, to, &first);
            for _ in 0..50 {
                assert_eq!(find_path(&map, from, to, 50).as_ref(), Some(&first));
            }
        }
    }

    /// The owner's chair case (2026-12-07, ADR 036): a straight walk with an
    /// obstacle near its end keeps its line up to the tile next to the
    /// obstacle and only sidesteps there, instead of leaving the line at
    /// the start.
    #[test]
    fn detour_starts_near_obstacle() {
        // A chair (`W`) one tile before the target, on the walk's row.
        let map = grid(&[
            "@.........", //
            "..........",
            "........W.",
            "..........",
            "..........",
        ]);
        let (from, to) = (pos(0, 2), pos(9, 2));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        // On the row up to (6, 2). A diagonal step never cuts the corner of
        // the chair, so the sidestep starts one tile before it: (7, 2) then
        // (8, 3) would clip it. Along the chair, then up onto the target.
        assert_eq!(&path[..6], (1..=6).map(|x| pos(x, 2)).collect::<Vec<_>>());
        assert_eq!(&path[6..], &[pos(7, 3), pos(8, 3), pos(9, 3), pos(9, 2)]);

        // A bench in the middle of a corridor three tiles wide: the walk
        // keeps the middle row up to the bench.
        let map = grid(&[
            "WWWWWWWWWWWW", //
            "@...........",
            ".....W......",
            "............",
            "WWWWWWWWWWWW",
        ]);
        let (from, to) = (pos(0, 2), pos(11, 2));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        assert_eq!(&path[..3], (1..=3).map(|x| pos(x, 2)).collect::<Vec<_>>());
        assert_eq!(&path[3..6], &[pos(4, 3), pos(5, 3), pos(6, 3)]);
        assert_eq!(&path[6..], (7..=11).map(|x| pos(x, 2)).collect::<Vec<_>>());
    }

    /// After the obstacle the walk is back on its line at once: off it
    /// only on the three tiles beside the bench (no diagonal may cut the
    /// bench's corner, so a shorter sidestep is not a legal walk).
    ///
    /// Which side: the two sides tie on every rule, and the tie is broken
    /// the same way every time (see `Open`). On a row the walk passes in
    /// front of the bench (the lower side on the screen), so it is never
    /// drawn hidden behind it; on a column it passes on the right.
    #[test]
    fn rejoins_line_after_obstacle() {
        let map = grid(&[
            "@.........", //
            "..........",
            "....W.....",
            "..........",
            "..........",
        ]);
        let (from, to) = (pos(0, 2), pos(9, 2));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        let off: Vec<_> = path.iter().copied().filter(|p| p.y != 2).collect();
        assert_eq!(off, vec![pos(3, 3), pos(4, 3), pos(5, 3)], "{path:?}");
        assert_eq!(path[5], pos(6, 2), "back on the row right after");
        // The same going the other way, from a tile right next to the
        // bench, and down and up a column.
        let path = find_path(&map, to, from, 50).unwrap();
        let off: Vec<_> = path.iter().copied().filter(|p| p.y != 2).collect();
        assert_eq!(off, vec![pos(5, 3), pos(4, 3), pos(3, 3)], "{path:?}");
        let path = find_path(&map, pos(3, 2), to, 50).unwrap();
        assert_eq!(&path[..3], &[pos(3, 3), pos(4, 3), pos(5, 3)]);
        assert_eq!(path[3], pos(6, 2));
        let map = grid(&[
            "@....", //
            ".....", ".....", ".....", "..W..", ".....", ".....", ".....",
        ]);
        let (from, to) = (pos(2, 0), pos(2, 7));
        for (from, to) in [(from, to), (to, from)] {
            let path = find_path(&map, from, to, 50).unwrap();
            assert_walk(&map, from, to, &path);
            let mut off: Vec<_> = path.iter().copied().filter(|p| p.x != 2).collect();
            off.sort();
            assert_eq!(off, vec![pos(3, 3), pos(3, 4), pos(3, 5)], "{path:?}");
        }
    }

    /// The new tie-break never makes a walk longer: over many pairs, on
    /// test maps and on the plaza, the walk costs exactly what Dijkstra's
    /// search says is the least.
    #[test]
    fn path_length_unchanged_by_tiebreak() {
        let maps = [
            grid(&[
                "@.........", //
                "....W.....",
                "....W..WW.",
                ".......WW.",
                "..W.......",
                "..........",
            ]),
            grid(&[
                "@.........", //
                "...WW.....",
                "...WW.W...",
                "......W...",
                ".W........",
            ]),
            plaza().clone(),
        ];
        for map in &maps {
            let width = usize::from(map.width());
            let tiles = walkable_tiles(map);
            let mut rng = Rng(0xC4A1_2026_1207);
            for _ in 0..80 {
                let from = tiles[rng.below(tiles.len())];
                let costs = costs_from(map, from);
                for _ in 0..3 {
                    let to = tiles[rng.below(tiles.len())];
                    let cheapest = costs[usize::from(to.y) * width + usize::from(to.x)];
                    let path = find_path(map, from, to, usize::MAX);
                    assert_eq!(
                        path.as_ref().map(|p| cost_of(from, p)),
                        cheapest,
                        "{from:?} -> {to:?}"
                    );
                }
            }
        }
    }

    /// On open floor a walk to an off-axis target still reads as one
    /// line or one bend: never a zigzag that hugs the straight line.
    #[test]
    fn open_floor_walk_has_at_most_one_bend() {
        let map = grid(&[
            "@.........",
            "..........",
            "..........",
            "..........",
            "..........",
            "..........",
        ]);
        let tiles = walkable_tiles(&map);
        for &from in &tiles {
            for &to in &tiles {
                let path = find_path(&map, from, to, 50).unwrap();
                assert!(turns_of(from, &path) <= 1, "{from:?} -> {to:?}: {path:?}");
                // And the bend is "diagonal until lined up, then straight".
                if let Some(first) = path.first()
                    && from.x != to.x
                    && from.y != to.y
                {
                    assert!(first.x != from.x && first.y != from.y, "{path:?}");
                }
            }
        }
    }

    /// A diagonal walk with a 2 × 2 table on its line: it keeps the
    /// diagonal up to the table, goes along one side of it, and is back on
    /// the diagonal right after.
    #[test]
    fn diagonal_around_a_table() {
        let map = grid(&[
            "@.......", //
            "........", "........", "...WW...", "...WW...", "........", "........", "........",
        ]);
        let (from, to) = (pos(0, 0), pos(7, 7));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        // On the diagonal up to the table's corner...
        assert_eq!(&path[..2], &[pos(1, 1), pos(2, 2)]);
        // ...down its left side and along its front (no diagonal may cut
        // its corners)...
        assert_eq!(
            &path[2..7],
            &[pos(2, 3), pos(2, 4), pos(2, 5), pos(3, 5), pos(4, 5)]
        );
        // ...and back on the diagonal right after.
        assert_eq!(&path[7..], &[pos(5, 5), pos(6, 6), pos(7, 7)]);
        // Coming down the other diagonal it also passes in front.
        let (from, to) = (pos(7, 0), pos(0, 7));
        let path = find_path(&map, from, to, 50).unwrap();
        assert_walk(&map, from, to, &path);
        assert_eq!(&path[..2], &[pos(6, 1), pos(5, 2)]);
        assert_eq!(&path[7..], &[pos(2, 5), pos(1, 6), pos(0, 7)]);
    }

    #[test]
    fn steps_walked_counts_whole_steps_at_walking_speed() {
        let from = pos(1, 1);
        let straight = [pos(2, 1), pos(3, 1), pos(4, 1)];
        assert_eq!(steps_walked(from, &straight, 0.0), 0);
        assert_eq!(steps_walked(from, &straight, 249.0), 0);
        assert_eq!(steps_walked(from, &straight, 250.0), 1);
        assert_eq!(steps_walked(from, &straight, 600.0), 2);
        assert_eq!(
            steps_walked(from, &straight, -1.0),
            0,
            "a walk that starts later"
        );
        assert_eq!(steps_walked(from, &straight, f64::NAN), 0);
        assert_eq!(
            steps_walked(from, &straight, f64::INFINITY),
            3,
            "capped at the path"
        );
        // A diagonal, then a straight step.
        let mixed = [pos(2, 2), pos(3, 2)];
        assert_eq!(steps_walked(from, &mixed, 353.0), 0);
        assert_eq!(steps_walked(from, &mixed, 354.0), 1);
        assert_eq!(steps_walked(from, &mixed, 603.0), 1);
        assert_eq!(steps_walked(from, &mixed, 604.0), 2);
        assert_eq!(walk_ms(from, &mixed), 604);
        assert_eq!(walk_ms(from, &[]), 0, "an empty walk");
    }

    #[test]
    fn diagonal_step_lasts_sqrt2_straight() {
        let from = pos(5, 5);
        assert_eq!(step_ms(from, pos(6, 5)), STRAIGHT_STEP_MS);
        assert_eq!(step_ms(from, pos(5, 4)), STRAIGHT_STEP_MS);
        for to in [pos(6, 6), pos(4, 4), pos(6, 4), pos(4, 6)] {
            assert_eq!(step_ms(from, to), DIAGONAL_STEP_MS);
        }
        // √2 × 250 = 353.55..., rounded up: never faster than straight.
        let exact = STRAIGHT_STEP_MS as f64 * std::f64::consts::SQRT_2;
        assert!(DIAGONAL_STEP_MS as f64 >= exact);
        assert!(DIAGONAL_STEP_MS as f64 - exact < 1.0);
        // The same speed both ways, within half a percent.
        let straight_speed = 1.0 / STRAIGHT_STEP_MS as f64;
        let diagonal_speed = std::f64::consts::SQRT_2 / DIAGONAL_STEP_MS as f64;
        assert!((diagonal_speed / straight_speed - 1.0).abs() < 0.005);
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
