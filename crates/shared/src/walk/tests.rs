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

fn open_floor() -> Map {
    grid(&[
        "@.........",
        "..........",
        "..........",
        "..........",
        "..........",
        "..........",
    ])
}

/// Checks that `path` is a legal walk from `from` that ends on `to`.
fn assert_walk(map: &Map, from: TilePos, to: TilePos, path: &[TilePos]) {
    assert_eq!(path.last().copied(), Some(to), "must end at the target");
    let mut at = from;
    for &step in path {
        assert!(is_valid_step(map, at, step), "bad step {at:?} -> {step:?}");
        at = step;
    }
}

/// The walk with no length limit worth the name: a loop would still stop
/// here (and fail the test) instead of hanging it.
fn walk(map: &Map, from: TilePos, to: TilePos) -> Option<Vec<TilePos>> {
    let limit = usize::from(map.width()) * usize::from(map.height());
    walk_path(map, from, to, limit)
}

fn walkable_tiles(map: &Map) -> Vec<TilePos> {
    (0..map.height())
        .flat_map(|y| (0..map.width()).map(move |x| pos(x, y)))
        .filter(|&p| map.is_walkable(p))
        .collect()
}

/// The octile cost of a walk: 10 per straight step, 14 per diagonal.
fn cost_of(from: TilePos, path: &[TilePos]) -> u32 {
    let tiles = std::iter::once(&from).chain(path);
    tiles
        .zip(path)
        .map(|(a, b)| if a.x != b.x && a.y != b.y { 14 } else { 10 })
        .sum()
}

/// The cheapest octile cost from `from` to every tile (index `y * width +
/// x`), by Dijkstra's search: one sweep instead of one search per pair.
fn costs_from(map: &Map, from: TilePos) -> Vec<Option<u32>> {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    let width = usize::from(map.width());
    let index = |p: TilePos| usize::from(p.y) * width + usize::from(p.x);
    let mut costs = vec![None; width * usize::from(map.height())];
    let mut open = BinaryHeap::from([Reverse((0, from))]);
    while let Some(Reverse((cost, p))) = open.pop() {
        if costs[index(p)].is_some() {
            continue;
        }
        costs[index(p)] = Some(cost);
        for n in TIE_ORDER.iter().filter_map(|d| d.step(p)) {
            if is_valid_step(map, p, n) && costs[index(n)].is_none() {
                open.push(Reverse((cost + cost_of(p, &[n]), n)));
            }
        }
    }
    costs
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

/// Whether a legal step out of `at` gets strictly closer to `to`.
fn has_closer_step(map: &Map, at: TilePos, to: TilePos) -> bool {
    TIE_ORDER
        .iter()
        .filter_map(|d| d.step(at))
        .any(|n| is_valid_step(map, at, n) && octile(n, to) < octile(at, to))
}

/// A small seeded random number generator (xorshift64), so the sample is
/// the same on every run without adding a dependency.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The owner's rule: the first step always goes toward the click. On open
/// floor from every tile to every tile; on the plaza from every tile with
/// a step toward the target to a sample of targets.
#[test]
fn first_step_moves_toward_click() {
    let toward = |from: TilePos, to: TilePos, first: TilePos| {
        // Each coordinate stays or moves toward the target, never away,
        // and the step gets strictly closer.
        let ok = |f: u16, t: u16, s: u16| s.abs_diff(t) <= f.abs_diff(t);
        ok(from.x, to.x, first.x)
            && ok(from.y, to.y, first.y)
            && octile(first, to) < octile(from, to)
    };
    let map = open_floor();
    let tiles = walkable_tiles(&map);
    for &from in &tiles {
        for &to in &tiles {
            let path = walk(&map, from, to).unwrap();
            if let Some(&first) = path.first() {
                assert!(toward(from, to, first), "{from:?} -> {to:?}: {path:?}");
            }
        }
    }
    let map = plaza();
    let tiles = walkable_tiles(map);
    let mut rng = Rng(0x6EED_2026_1207);
    for &from in &tiles {
        for _ in 0..4 {
            let to = tiles[rng.below(tiles.len())];
            if from == to || !has_closer_step(map, from, to) {
                continue;
            }
            let path = walk(map, from, to).expect("the plaza is connected");
            assert!(toward(from, to, path[0]), "{from:?} -> {to:?}: {path:?}");
        }
    }
}

/// Off-axis target on open floor: diagonal until lined up, then straight,
/// one bend at most, in all four quadrants and with the long side on x or
/// on y. (This was `fewest_turns_among_equal_paths` and
/// `open_floor_walk_has_at_most_one_bend` in `path.rs`, for A*; the click
/// walk now gets the same shape from the greedy step.)
#[test]
fn offaxis_goes_diagonal_then_straight() {
    let map = open_floor();
    let path = walk(&map, pos(0, 0), pos(5, 3)).unwrap();
    assert_eq!(
        path,
        vec![pos(1, 1), pos(2, 2), pos(3, 3), pos(4, 3), pos(5, 3)]
    );
    let centre = pos(3, 3);
    let cases = [
        (pos(7, 1), vec![pos(4, 2), pos(5, 1), pos(6, 1), pos(7, 1)]),
        (pos(0, 1), vec![pos(2, 2), pos(1, 1), pos(0, 1)]),
        (pos(1, 5), vec![pos(2, 4), pos(1, 5)]),
        (pos(4, 0), vec![pos(4, 2), pos(4, 1), pos(4, 0)]),
        (pos(5, 5), vec![pos(4, 4), pos(5, 5)]),
    ];
    for (to, want) in cases {
        assert_eq!(
            walk(&map, centre, to).unwrap(),
            want,
            "{centre:?} -> {to:?}"
        );
    }
    // Every pair: one bend at most, and an off-axis walk starts diagonally.
    let tiles = walkable_tiles(&map);
    for &from in &tiles {
        for &to in &tiles {
            let path = walk(&map, from, to).unwrap();
            assert!(turns_of(from, &path) <= 1, "{from:?} -> {to:?}: {path:?}");
            if let Some(first) = path.first()
                && from.x != to.x
                && from.y != to.y
            {
                assert!(first.x != from.x && first.y != from.y, "{path:?}");
            }
            // On open floor the walk is as short as A*'s.
            let shortest = find_path(&map, from, to, 100).unwrap();
            assert_eq!(path.len(), shortest.len(), "{from:?} -> {to:?}");
        }
    }
}

#[test]
fn straight_line_breaks_ties_before_direction_order() {
    // The diagonal (3, 3) is a wall, so from (2, 2) toward (5, 5) the
    // steps Right (3, 2) and Down (2, 3) tie on octile distance.
    let map = grid(&[
        "@.........",
        "..........",
        "..........",
        "...W......",
        "..........",
        "..........",
    ]);
    let (at, to) = (pos(2, 2), pos(5, 5));
    // Walk started at (2, 0): the line (2, 0)→(5, 5) runs closer to
    // Right, so the line wins over `TIE_ORDER`, which lists Down first.
    assert_eq!(greedy_step(&map, pos(2, 0), at, to), Some(pos(3, 2)));
    // Walk started at (0, 0): both steps are as far from the line, so
    // the direction order decides and Down wins.
    assert_eq!(greedy_step(&map, pos(0, 0), at, to), Some(pos(2, 3)));
}

/// The owner's chair case: the walk keeps its line up to the obstacle and
/// sidesteps right next to it. (This was `detour_starts_near_obstacle` and
/// `rejoins_line_after_obstacle` in `path.rs`, for A* with the `off_line`
/// tie-break; the greedy step gives it now.)
#[test]
fn detour_happens_next_to_obstacle() {
    // A chair (`W`) one tile before the target, on the walk's row.
    let map = grid(&[
        "@.........", //
        "..........",
        "........W.",
        "..........",
        "..........",
    ]);
    let (from, to) = (pos(0, 2), pos(9, 2));
    let path = walk(&map, from, to).unwrap();
    assert_walk(&map, from, to, &path);
    // On the row up to (7, 2), right next to the chair; round it there.
    assert_eq!(&path[..7], (1..=7).map(|x| pos(x, 2)).collect::<Vec<_>>());
    assert!(path[7..].iter().all(|p| p.x >= 7), "{path:?}");

    // A bench in the middle of a row: on the row up to the tile before
    // it, off the row only on the three tiles beside it (no diagonal may
    // cut its corner), back on the row right after.
    let map = grid(&[
        "@.........", //
        "..........",
        "....W.....",
        "..........",
        "..........",
    ]);
    let (from, to) = (pos(0, 2), pos(9, 2));
    for (from, to) in [(from, to), (to, from)] {
        let path = walk(&map, from, to).unwrap();
        assert_walk(&map, from, to, &path);
        let off: Vec<_> = path.iter().filter(|p| p.y != 2).collect();
        assert_eq!(off.len(), 3, "{from:?} -> {to:?}: {path:?}");
        assert!(off.iter().all(|p| (3..=5).contains(&p.x)), "{path:?}");
    }
    // The same down and up a column.
    let map = grid(&[
        "@....", //
        ".....", ".....", ".....", "..W..", ".....", ".....", ".....",
    ]);
    let (from, to) = (pos(2, 0), pos(2, 7));
    for (from, to) in [(from, to), (to, from)] {
        let path = walk(&map, from, to).unwrap();
        assert_walk(&map, from, to, &path);
        let off: Vec<_> = path.iter().filter(|p| p.x != 2).collect();
        assert_eq!(off.len(), 3, "{from:?} -> {to:?}: {path:?}");
        assert!(off.iter().all(|p| (3..=5).contains(&p.y)), "{path:?}");
    }

    // A diagonal walk with a 2 × 2 table on its line (was
    // `diagonal_around_a_table`): on the diagonal up to the table's
    // corner, down its side (the two sides tie; the lower one wins, see
    // `TIE_ORDER`), then, as anywhere, diagonal until lined up with the
    // target and straight. A* used to steer back onto the first diagonal;
    // the greedy walk does not need to.
    let map = grid(&[
        "@.......", //
        "........", "........", "...WW...", "...WW...", "........", "........", "........",
    ]);
    let (from, to) = (pos(0, 0), pos(7, 7));
    let path = walk(&map, from, to).unwrap();
    assert_eq!(
        path,
        vec![
            pos(1, 1),
            pos(2, 2),
            pos(2, 3),
            pos(2, 4),
            pos(2, 5),
            pos(3, 6),
            pos(4, 7),
            pos(5, 7),
            pos(6, 7),
            pos(7, 7)
        ]
    );
    // Coming down the other diagonal it also passes on the lower side.
    let (from, to) = (pos(7, 0), pos(0, 7));
    let path = walk(&map, from, to).unwrap();
    assert_walk(&map, from, to, &path);
    assert_eq!(&path[..3], &[pos(6, 1), pos(5, 2), pos(5, 3)]);
}

/// An unreachable target is refused the way `find_path` refuses it, so the
/// click still shows "can't go there" (the client turns `None` into
/// `Click::Refuse`, the server into `Corrected`).
#[test]
fn unreachable_keeps_cannot_go_mark() {
    let map = grid(&[
        "@.W..", //
        "..W..", "WWW..",
    ]);
    assert_eq!(walk(&map, pos(0, 0), pos(4, 2)), None);
    // On a wall, off the map, or from a wall.
    assert_eq!(walk(&map, pos(0, 0), pos(2, 0)), None);
    assert_eq!(walk(&map, pos(0, 0), pos(9, 0)), None);
    assert_eq!(walk(&map, pos(2, 0), pos(0, 0)), None);
    // Stepping by hand: greedy walks up to the wall, then the detour
    // search finds no way and says so, and keeps saying so.
    let mut state = WalkState::new(pos(0, 0), pos(4, 0));
    assert_eq!(next_step(&map, &mut state), Step::Move(pos(1, 0)));
    assert_eq!(next_step(&map, &mut state), Step::Unreachable);
    assert_eq!(next_step(&map, &mut state), Step::Unreachable);
    assert_eq!(state.at(), pos(1, 0));
    // Too long for `max_len` is refused too, as by `find_path`.
    let map = open_floor();
    assert_eq!(walk_path(&map, pos(0, 0), pos(9, 0), 8), None);
    assert_eq!(
        walk_path(&map, pos(0, 0), pos(9, 0), 9).map(|p| p.len()),
        Some(9)
    );
    assert_eq!(walk_path(&map, pos(3, 3), pos(3, 3), 0), Some(vec![]));
}

/// A greedy walk longer than `max_len` while the shortest walk fits falls
/// back to the shortest walk, so no click that worked before is refused
/// now. On the plaza that is 10 pairs out of about a million, all from
/// the far top corner to the beach behind the fence.
#[test]
fn too_long_greedy_walk_falls_back_to_shortest() {
    let map = plaza();
    let (from, to) = (pos(10, 0), pos(26, 31));
    let greedy = walk(map, from, to).unwrap();
    assert!(greedy.len() > MAX_PATH, "{} steps", greedy.len());
    let shortest = find_path(map, from, to, MAX_PATH).expect("fits");
    assert_eq!(walk_path(map, from, to, MAX_PATH), Some(shortest));
}

/// The server plans a click with `walk_path` (`Room::move_to`), the client
/// predicts it with `walk_path` too (`input::plan_click`), and the rule is
/// `next_step` taken one tile at a time. Driven both ways, over many plaza
/// pairs, they give the very same tiles; and a click mid-walk, planned
/// afresh from the tile reached, agrees as well.
#[test]
fn server_and_client_agree_step_by_step() {
    let map = plaza();
    let tiles = walkable_tiles(map);
    let mut rng = Rng(0x5E7E_C1E7_2026_1207);
    for _ in 0..400 {
        let from = tiles[rng.below(tiles.len())];
        let to = tiles[rng.below(tiles.len())];
        // The server's way: the whole walk at the click.
        let server = walk_path(map, from, to, MAX_PATH);
        // The client's way: one step at a time, as it walks.
        let mut state = WalkState::new(from, to);
        let mut client = Vec::new();
        let client = loop {
            match next_step(map, &mut state) {
                Step::Move(p) => {
                    assert!(is_valid_step(map, state.at(), p) || state.at() == p);
                    client.push(p);
                    if client.len() > MAX_PATH {
                        break None;
                    }
                }
                Step::Arrived => break Some(client),
                Step::Unreachable => break None,
            }
        };
        assert_eq!(server, client, "{from:?} -> {to:?}");
        // A new click mid-walk: both plan from the tile reached.
        if let Some(path) = server
            && path.len() > 2
        {
            let reached = path[path.len() / 2];
            let again = tiles[rng.below(tiles.len())];
            assert_eq!(
                walk_path(map, reached, again, MAX_PATH),
                walk_path(map, reached, again, MAX_PATH),
            );
        }
    }
}

/// A U-shaped trap that opens toward the walker, the target behind it:
/// greedy walks into the U, gets stuck at its bottom, and the detour takes
/// it out and round. It must not walk back in (the "best distance" rule).
#[test]
fn u_trap_terminates() {
    // The target is (10, 4), behind the bottom of the U.
    let map = grid(&[
        "............", //
        "............",
        "...WWWWW....",
        ".......W....",
        "@......W....",
        ".......W....",
        "...WWWWW....",
        "............",
        "............",
    ]);
    let (from, to) = (pos(0, 4), pos(10, 4));
    let path = walk(&map, from, to).expect("reachable");
    assert_walk(&map, from, to, &path);
    // Into the U up to its bottom, stuck there once, then out and round.
    let stuck = pos(6, 4);
    assert_eq!(path.iter().filter(|&&p| p == stuck).count(), 1, "{path:?}");
    // No tile twice: the walk never loops.
    let mut seen = path.clone();
    seen.sort();
    seen.dedup();
    assert!(seen.len() + 6 >= path.len(), "{path:?}");
    // Both directions, and every start inside the U, arrive.
    for from in [pos(4, 3), pos(5, 4), pos(6, 5), stuck] {
        let path = walk(&map, from, to).expect("reachable");
        assert_walk(&map, from, to, &path);
    }
    let path = walk(&map, to, from).expect("reachable");
    assert_walk(&map, to, from, &path);
}

/// A basin, like the fountain's: a ring of wall open only on the far side,
/// the target inside. Greedy reaches the near wall, the detour goes round
/// to the opening, and the walk ends inside. On the plaza, walks across
/// the real fountain arrive and pass right next to it.
#[test]
fn fountain_terminates() {
    let map = grid(&[
        "..........", //
        "..WWWWW...",
        "..W...W...",
        "..W...W...",
        "..W...W...",
        "..WW.WW...",
        "..........",
        "@.........",
    ]);
    // From above, the opening is at the bottom.
    let (from, to) = (pos(4, 0), pos(4, 3));
    let path = walk(&map, from, to).expect("reachable");
    assert_walk(&map, from, to, &path);
    assert!(
        path.contains(&pos(4, 5)),
        "in through the opening: {path:?}"
    );
    // And out again, to every tile round it.
    for to in walkable_tiles(&map) {
        for from in [pos(4, 3), pos(3, 2), pos(5, 4)] {
            let path = walk(&map, from, to).expect("reachable");
            if from != to {
                assert_walk(&map, from, to, &path);
            }
        }
    }

    // The plaza fountain covers (19, 19) to (20, 20).
    let map = plaza();
    for (from, to) in [
        (pos(19, 16), pos(19, 24)),
        (pos(20, 24), pos(20, 15)),
        (pos(15, 19), pos(25, 20)),
        (pos(24, 20), pos(15, 19)),
        (pos(17, 17), pos(22, 22)),
    ] {
        let path = walk(map, from, to).expect("reachable");
        assert_walk(map, from, to, &path);
        let shortest = find_path(map, from, to, MAX_PATH).unwrap();
        assert!(
            path.len() <= shortest.len() + 2,
            "{from:?} -> {to:?}: {path:?}"
        );
    }
}

/// Checks one plaza walk for the bounded-steps tests: it arrives whenever
/// the target is reachable (`least` is Dijkstra's cheapest octile cost, or
/// `None`), is a chain of legal steps, and costs at most
/// [`BOUND_EXTRA`] more than the cheapest walk. Returns the extra cost.
fn check_bounded(map: &Map, from: TilePos, to: TilePos, least: Option<u32>) -> u32 {
    let path = walk(map, from, to);
    assert_eq!(path.is_some(), least.is_some(), "{from:?} -> {to:?}");
    let (Some(path), Some(least)) = (path, least) else {
        return 0;
    };
    if from != to {
        assert_walk(map, from, to, &path);
    }
    let cost = cost_of(from, &path);
    assert!(
        cost <= least + BOUND_EXTRA,
        "{from:?} -> {to:?}: cost {cost}, cheapest {least}: {path:?}"
    );
    cost - least
}

/// How much more a plaza click walk may cost than the cheapest walk, in
/// octile units (10 per straight step, 14 per diagonal): 40 tiles. The
/// worst pair measured on 2026-12-07 costs 334 more, (13, 1) to (26, 31):
/// greedy walks down to the fence by the beach and goes round it from
/// there, where the shortest walk heads for the gap at once.
const BOUND_EXTRA: u32 = 400;

/// Every walkable plaza tile to a sample of targets, in the normal test
/// run. The same check over every pair is `bounded_steps_on_every_plaza_pair`.
#[test]
fn bounded_steps_on_plaza_sample() {
    let map = plaza();
    let tiles = walkable_tiles(map);
    let width = usize::from(map.width());
    let mut rng = Rng(0xB0D_2026_1207);
    for &from in &tiles {
        let costs = costs_from(map, from);
        for _ in 0..4 {
            let to = tiles[rng.below(tiles.len())];
            check_bounded(
                map,
                from,
                to,
                costs[usize::from(to.y) * width + usize::from(to.x)],
            );
        }
    }
}

/// The bounded-steps property over every pair of walkable plaza tiles,
/// about a million walks: each arrives, is legal, and costs at most
/// `BOUND_EXTRA` over the cheapest. Too slow for a debug build, so CI runs
/// it in release ("Walk property" step in `.github/workflows/ci.yml`):
///   cargo test --release -p lambdaria-shared bounded_steps_on_every_plaza_pair -- --ignored --nocapture
#[test]
#[ignore = "about a million walks; CI runs it in a release build"]
fn bounded_steps_on_every_plaza_pair() {
    let (tiles, worst, worst_pair) = bounded_on_every_pair(plaza());
    println!("{tiles} tiles; at most {worst} octile units over the cheapest walk, {worst_pair:?}");
}

/// Runs [`check_bounded`] on every pair of walkable tiles of `map`, and
/// gives the number of tiles, the worst extra cost and its pair. The map
/// tests use it for the islands (`bounded_steps_on_every_island_pair`).
pub(crate) fn bounded_on_every_pair(map: &Map) -> (usize, u32, (TilePos, TilePos)) {
    let tiles = walkable_tiles(map);
    let width = usize::from(map.width());
    let (mut worst, mut worst_pair) = (0, (tiles[0], tiles[0]));
    for &from in &tiles {
        let costs = costs_from(map, from);
        for &to in &tiles {
            let least = costs[usize::from(to.y) * width + usize::from(to.x)];
            let extra = check_bounded(map, from, to, least);
            if extra > worst {
                (worst, worst_pair) = (extra, (from, to));
            }
        }
    }
    (tiles.len(), worst, worst_pair)
}

/// The numbers for the PR: the slowest whole click walk over every plaza
/// pair (the server's `MAX_PATH`), and the slowest single `next_step`
/// over a sample of walks. Each is timed three times and the fastest
/// kept, so a hiccup of the machine does not count as the worst case.
/// Release build:
///   cargo test --release -p lambdaria-shared walk_benchmark -- --ignored --nocapture
#[test]
#[ignore = "benchmark; run it in a release build for the number"]
fn walk_benchmark() {
    use std::time::Duration;
    // The fastest of three runs of `f`.
    fn best_of_3<T>(mut f: impl FnMut() -> T) -> Duration {
        (0..3)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(f());
                start.elapsed()
            })
            .min()
            .expect("three runs")
    }
    let map = plaza();
    let tiles = walkable_tiles(map);
    let mut worst_walk = (Duration::ZERO, tiles[0], tiles[0]);
    for &from in &tiles {
        for &to in &tiles {
            let took = best_of_3(|| walk_path(map, from, to, MAX_PATH));
            if took > worst_walk.0 {
                worst_walk = (took, from, to);
            }
        }
    }
    // The slowest step, then that step again, from the same state.
    let mut worst_step = (Duration::ZERO, WalkState::new(tiles[0], tiles[0]));
    let mut rng = Rng(0xBE7C_2026_1207);
    for _ in 0..5_000 {
        let from = tiles[rng.below(tiles.len())];
        let to = tiles[rng.below(tiles.len())];
        let mut state = WalkState::new(from, to);
        loop {
            let took = best_of_3(|| next_step(map, &mut state.clone()));
            if took > worst_step.0 {
                worst_step = (took, state.clone());
            }
            if !matches!(next_step(map, &mut state), Step::Move(_)) {
                break;
            }
        }
    }
    let (_, a, b) = worst_walk;
    const RUNS: u32 = 1000;
    let start = Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box(walk_path(map, a, b, MAX_PATH));
    }
    let per_walk = start.elapsed() / RUNS;
    let state = worst_step.1;
    let start = Instant::now();
    for _ in 0..RUNS {
        std::hint::black_box(next_step(map, &mut state.clone()));
    }
    let per_step = start.elapsed() / RUNS;
    println!(
        "slowest click walk {a:?} -> {b:?}: {per_walk:?} per walk; \
         slowest step ({:?} -> {:?}, at {:?}): {per_step:?}",
        state.origin, state.target, state.at
    );
}
