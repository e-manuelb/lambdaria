//! Click-to-walk: the walk a click or tap starts, one greedy step at a time
//! (spec 6.4, ADR 038).
//!
//! No whole path is decided at the click. On every tile the walker takes
//! the free step, in any of the eight directions, that brings it closest
//! to the target. Only when no step gets it strictly closer (an obstacle is
//! in the way) does it ask [`find_path`] for a detour from where it stands,
//! so it sidesteps right next to the obstacle, and it follows that detour
//! until a greedy step works again.
//!
//! The server and the client both run [`next_step`] (through [`walk_path`])
//! from the same tile to the same target, so they walk the same tiles.

use crate::map::{Map, TilePos};
use crate::path::{Dir, find_path, is_valid_step, lengths_to, octile, search, steps_at_least};

/// What the walker does next.
// Book ch. 6 (enums): each answer is one variant, and only `Move` carries
// a tile; `match` on a `Step` must handle all three.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Step onto this tile (one legal step from the current one).
    Move(TilePos),
    /// Standing on the target: the walk is over.
    Arrived,
    /// No walk gets there: the click shows "can't go there".
    Unreachable,
}

/// A click walk in progress: where it started, where it goes, where it is
/// now, and the detour it is following, if any.
// Book ch. 5 (structs): the fields are private, so the only way to change
// a walk is `next_step`, which keeps them consistent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalkState {
    /// The tile the walk started on; with `target`, it draws the straight
    /// line a tie between two steps is settled by.
    origin: TilePos,
    target: TilePos,
    at: TilePos,
    detour: Option<Detour>,
    /// The cheapest length from every tile to the target
    /// ([`lengths_to`]), worked out at the first detour and kept for the
    /// next ones, which then search only along cheapest walks.
    lengths: Option<Vec<Option<usize>>>,
}

/// A detour round an obstacle: a shortest path from the tile where the
/// greedy step got stuck, followed until a greedy step works again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Detour {
    // Book ch. 8 (vectors): the detour's tiles in order; `next` is the
    // index of the one to step on next.
    path: Vec<TilePos>,
    next: usize,
    /// The octile distance to the target where the detour started. The
    /// walk leaves the detour only on a tile strictly closer than this, so
    /// it can never come back to where it got stuck (see [`next_step`]).
    best: usize,
}

impl WalkState {
    /// A walk from `from` to `to` that has not taken a step yet.
    pub fn new(from: TilePos, to: TilePos) -> WalkState {
        WalkState {
            origin: from,
            target: to,
            at: from,
            detour: None,
            lengths: None,
        }
    }

    /// The tile the walker stands on.
    pub fn at(&self) -> TilePos {
        self.at
    }
}

/// The next step of the walk `state` on `map`, and moves `state` onto it.
///
/// The rule (ADR 038):
/// 1. **Greedy:** step onto the free neighbour (eight directions, never
///    cutting a wall's corner, see [`is_valid_step`]) with the smallest
///    octile distance to the target, if that is strictly closer than the
///    tile the walker is on. Ties go to the neighbour closest to the
///    straight line from the walk's origin to the target, then to the
///    first in [`TIE_ORDER`].
/// 2. **Detour:** when no step is strictly closer, search a cheapest walk
///    from here, by the rules of [`find_path`], and follow it. Leave it, back to greedy,
///    only on a tile strictly closer to the target than where the detour
///    started *and* with a greedy step out of it.
///
/// Why it always ends: every greedy step gets strictly closer, and a
/// detour ends either on the target or on a tile strictly closer than
/// where it started. So the distances where detours start keep shrinking,
/// no tile is stuck on twice, and the walk is finite.
pub fn next_step(map: &Map, state: &mut WalkState) -> Step {
    let (at, to) = (state.at, state.target);
    if at == to {
        return Step::Arrived;
    }
    if !map.is_walkable(to) {
        return Step::Unreachable;
    }
    let greedy = greedy_step(map, state.origin, at, to);

    // Book ch. 6 (`if let` chains): on a detour, keep following it unless
    // this tile is closer than where it started *and* a greedy step is free.
    if let Some(detour) = &mut state.detour {
        let leave = octile(at, to) < detour.best && greedy.is_some();
        if !leave && let Some(&next) = detour.path.get(detour.next) {
            detour.next += 1;
            state.at = next;
            return Step::Move(next);
        }
        state.detour = None;
    }

    // Book ch. 6 (match): stuck greedy (`None`) means a detour from here.
    let next = match greedy {
        Some(next) => next,
        None => match detour_path(map, &mut state.lengths, at, to) {
            // A path that gets somewhere has at least one tile: `from` and
            // `to` differ here.
            Some(path) => {
                let first = path[0];
                state.detour = Some(Detour {
                    path,
                    next: 1,
                    best: octile(at, to),
                });
                first
            }
            None => return Step::Unreachable,
        },
    };
    state.at = next;
    Step::Move(next)
}

/// The whole click walk from `from` to `to`: every tile [`next_step`]
/// steps on, in order, without `from`. Empty when `from == to`.
///
/// `None` when `from` or `to` is not walkable, when no walk gets there, or
/// when neither this walk nor [`find_path`]'s fits in `max_len` steps: the
/// clicks refused before are refused now, and a refused click shows
/// "can't go there" just as before.
///
/// A greedy walk can be longer than the shortest one (it walks up to an
/// obstacle before going round it). In the rare case where that makes it
/// longer than `max_len` while the shortest walk fits, the walk is the
/// shortest walk instead, so no click that worked before is refused.
pub fn walk_path(map: &Map, from: TilePos, to: TilePos, max_len: usize) -> Option<Vec<TilePos>> {
    if !map.is_walkable(from) || !map.is_walkable(to) || steps_at_least(from, to) > max_len {
        return None;
    }
    let mut state = WalkState::new(from, to);
    let mut path = Vec::new();
    loop {
        match next_step(map, &mut state) {
            Step::Move(next) => {
                path.push(next);
                if path.len() > max_len {
                    return find_path(map, from, to, max_len);
                }
            }
            Step::Arrived => return Some(path),
            Step::Unreachable => return None,
        }
    }
}

/// A cheapest walk from `at` to `to`: the walk [`find_path`] finds, with
/// the exact lengths of `lengths` (filled in on the first call) as its
/// estimate, so the search stays on cheapest walks. `None` when no walk
/// gets there.
fn detour_path(
    map: &Map,
    lengths: &mut Option<Vec<Option<usize>>>,
    at: TilePos,
    to: TilePos,
) -> Option<Vec<TilePos>> {
    // Book ch. 6 (`Option`): `get_or_insert_with` runs the closure only
    // when there is nothing yet, and lends out what is there either way.
    let lengths = lengths.get_or_insert_with(|| lengths_to(map, to));
    let width = usize::from(map.width());
    let length = |p: TilePos| {
        // A tile past the right or bottom edge has no length.
        let x = usize::from(p.x);
        (x < width)
            .then(|| lengths.get(usize::from(p.y) * width + x).copied().flatten())
            .flatten()
    };
    search(map, at, to, usize::MAX, length)
}

/// The last tie-break between two greedy steps: down first, then
/// sideways, then up; straight steps before diagonal ones. Two steps tie
/// mostly when a diagonal is blocked and the two straight steps that make
/// it up are equally good: the walker then takes the downward one (or the
/// sideways one rather than the upward one), so it passes the obstacle on
/// its lower side, in front of it on the screen, never hidden behind it.
const TIE_ORDER: [Dir; 8] = [
    Dir::Down,
    Dir::Left,
    Dir::Right,
    Dir::Up,
    Dir::DownLeft,
    Dir::DownRight,
    Dir::UpLeft,
    Dir::UpRight,
];

/// The greedy step out of `at`: the free neighbour strictly closer to
/// `to` than `at`, picked as [`next_step`] says. `None` when there is none.
fn greedy_step(map: &Map, origin: TilePos, at: TilePos, to: TilePos) -> Option<TilePos> {
    let here = octile(at, to);
    // Book ch. 13 (iterators and closures): try the eight neighbours in
    // `TIE_ORDER`, keep the free ones that get closer, and pick the
    // smallest key. `min_by_key` keeps the first of equal keys, so the
    // direction order is the last tie-break.
    TIE_ORDER
        .iter()
        .filter_map(|dir| dir.step(at))
        .filter(|&next| is_valid_step(map, at, next) && octile(next, to) < here)
        .min_by_key(|&next| (octile(next, to), off_line(origin, to, next)))
}

/// How far `p` is from the straight line through `a` and `b`, times the
/// length of `a`→`b`: the size of the cross product. Comparing it for two
/// tiles compares their distances to the line, with whole numbers only, so
/// the native server and the WebAssembly client always agree.
fn off_line(a: TilePos, b: TilePos, p: TilePos) -> i64 {
    // Book ch. 3 (data types): `i64::from` widens the `u16` coordinates
    // losslessly, so the differences can go negative and never overflow.
    let (ux, uy) = (
        i64::from(b.x) - i64::from(a.x),
        i64::from(b.y) - i64::from(a.y),
    );
    let (vx, vy) = (
        i64::from(p.x) - i64::from(a.x),
        i64::from(p.y) - i64::from(a.y),
    );
    (ux * vy - uy * vx).abs()
}

// `pub(crate)` so the map tests can run the bounded-steps check on the
// island maps too.
#[cfg(test)]
pub(crate) mod tests;
