//! What clicks, taps and keys mean for your player, and how the client's
//! guesses meet the server's answers.
//!
//! The client predicts: a click starts walking at once, and each key step
//! moves before the server has answered. The server is still the judge
//! (ADR 011): every `Walk` or `Corrected` it sends for you wins over the
//! prediction.
//!
//! Pure logic, no browser APIs: `scene.rs` turns browser events into calls
//! here, and time comes in as `now_ms`, so the tests need no clock.

use std::collections::VecDeque;

use lambdaria_shared::map::Map;
use lambdaria_shared::path::{find_path, is_valid_step};
use lambdaria_shared::protocol::{MAX_PATH, TilePos};

use crate::render::sprite::Facing;
use crate::world::TILES_PER_SEC;

/// Time to walk one tile: a held key sends one step this often.
pub const STEP_MS: f64 = 1000.0 / TILES_PER_SEC;

/// How long the "can't go there" marker shows.
pub const REFUSED_MS: f64 = 600.0;

/// The shortest time the target marker shows, even for a one-tile walk.
pub const TARGET_MIN_MS: f64 = 600.0;

/// A direction from the arrows or WASD.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// The direction for a `KeyboardEvent.key` (`"ArrowUp"`, `"w"`) or
    /// `KeyboardEvent.code` (`"KeyW"`) string; any other key is `None`.
    pub fn from_key(key: &str) -> Option<Dir> {
        // Book ch. 6 (match): string patterns joined with `|`, and `_`
        // catches every other key.
        match key {
            "ArrowUp" | "w" | "W" | "KeyW" => Some(Dir::Up),
            "ArrowDown" | "s" | "S" | "KeyS" => Some(Dir::Down),
            "ArrowLeft" | "a" | "A" | "KeyA" => Some(Dir::Left),
            "ArrowRight" | "d" | "D" | "KeyD" => Some(Dir::Right),
            _ => None,
        }
    }

    /// The neighbouring tile this way, or `None` past the top or left edge
    /// (the map check catches the other two edges).
    pub fn next(self, from: TilePos) -> Option<TilePos> {
        let TilePos { x, y } = from;
        Some(match self {
            Dir::Up => TilePos {
                x,
                y: y.checked_sub(1)?,
            },
            Dir::Down => TilePos {
                x,
                y: y.checked_add(1)?,
            },
            Dir::Left => TilePos {
                x: x.checked_sub(1)?,
                y,
            },
            Dir::Right => TilePos {
                x: x.checked_add(1)?,
                y,
            },
        })
    }

    pub fn facing(self) -> Facing {
        match self {
            Dir::Up => Facing::Up,
            Dir::Down => Facing::Down,
            Dir::Left => Facing::Left,
            Dir::Right => Facing::Right,
        }
    }
}

/// The `seq` numbers of keyboard steps: 1, 2, 3, ... and never back. The
/// server answers a refused move with the last `seq` it handled (0 before
/// the first step), so the first step is 1.
#[derive(Debug, Default)]
pub struct Seq {
    last: u32,
}

impl Seq {
    pub fn next(&mut self) -> u32 {
        // At four steps a second, `u32` lasts over 30 years; saturating
        // still never goes back if it ever got there.
        self.last = self.last.saturating_add(1);
        self.last
    }
}

/// What a click or tap on the map does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Click {
    /// Walk this path (the same one the server will plan): send `MoveTo`
    /// for its last tile.
    Go(Vec<TilePos>),
    /// Already standing on, or heading to, that tile: nothing to do.
    Stay,
    /// Blocked, off the map or too far: show "can't go there", send nothing.
    Refuse,
}

/// The click decision. `from` is the tile your player is heading to (or
/// stands on), because that is where the server has you: it moves you to
/// the destination as soon as it accepts a move. Planning from there gives
/// the very path the server will plan, so its `Walk` matches.
pub fn plan_click(map: &Map, from: TilePos, to: Option<TilePos>) -> Click {
    let Some(to) = to else {
        return Click::Refuse;
    };
    if to == from {
        // The server ignores a move to where you are (ADR 011).
        return Click::Stay;
    }
    // Same search, same limit as the server's `move_to`.
    match find_path(map, from, to, MAX_PATH) {
        Some(path) => Click::Go(path),
        None => Click::Refuse,
    }
}

/// What a key step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStep {
    /// A legal step: send `Step { to, seq }` and walk there.
    Send(TilePos),
    /// A wall or the map edge that way: only turn to face it, send nothing.
    Face(Facing),
}

/// The key decision, from the tile your player is heading to (see
/// [`plan_click`]). It uses the server's own step check, so the client never
/// sends a step the server would refuse for the map's sake.
pub fn plan_step(map: &Map, from: TilePos, dir: Dir) -> KeyStep {
    match dir.next(from) {
        Some(to) if is_valid_step(map, from, to) => KeyStep::Send(to),
        _ => KeyStep::Face(dir.facing()),
    }
}

/// The held direction keys, and when the next step is due.
#[derive(Debug, Default)]
pub struct Keys {
    // Book ch. 8 (vectors): the keys held now, in the order pressed. The last
    // one wins, so releasing it goes back to the one held before.
    held: Vec<Dir>,
    /// When the next step may start, in ms.
    next_ms: f64,
}

impl Keys {
    /// A key went down. Browser auto-repeat (`repeat == true`) is ignored:
    /// the step timer already repeats at walking speed.
    pub fn press(&mut self, dir: Dir, repeat: bool, now_ms: f64) {
        if repeat || self.held.contains(&dir) {
            return;
        }
        if self.held.is_empty() {
            // A fresh press steps at once.
            self.next_ms = now_ms;
        }
        self.held.push(dir);
    }

    pub fn release(&mut self, dir: Dir) {
        // Book ch. 13 (closures): `retain` keeps the keys for which the
        // closure says `true`, so every copy of `dir` goes.
        self.held.retain(|&d| d != dir);
    }

    /// Forget every key, for when the window loses focus and the key-up
    /// events would go elsewhere.
    pub fn clear(&mut self) {
        self.held.clear();
    }

    // Only the tests ask now: the scene draws every frame anyway (Task 8).
    #[cfg(test)]
    pub fn any_held(&self) -> bool {
        !self.held.is_empty()
    }

    /// The step due at `now_ms`, if any: its direction and the time it
    /// starts. `free_ms` is when your current walk ends, so steps queue
    /// behind a click walk instead of cutting across it.
    ///
    /// A step starts when the one before it ends, not at the frame that
    /// noticed it, so a held key walks at exactly `TILES_PER_SEC` without
    /// drifting. After a longer pause the rhythm starts again from now.
    pub fn due(&mut self, now_ms: f64, free_ms: f64) -> Option<(Dir, f64)> {
        let dir = *self.held.last()?;
        let at = self.next_ms.max(free_ms);
        if now_ms < at {
            return None;
        }
        let at = if now_ms - at > STEP_MS { now_ms } else { at };
        self.next_ms = at + STEP_MS;
        Some((dir, at))
    }
}

/// A marker on one tile cell, shown from `start_ms` until `until_ms`. The
/// cell may be off the map (negative or too large), for the "can't go
/// there" marker on a click beside the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marker {
    pub cell: (i32, i32),
    pub start_ms: f64,
    pub until_ms: f64,
}

impl Marker {
    /// How far along its life the marker is at `now_ms`, from 0 to 1, or
    /// `None` once it has expired.
    pub fn progress(&self, now_ms: f64) -> Option<f64> {
        (now_ms < self.until_ms).then(|| {
            let life = (self.until_ms - self.start_ms).max(1.0);
            ((now_ms - self.start_ms) / life).clamp(0.0, 1.0)
        })
    }
}

/// The two markers: the target of your click walk, and "can't go there".
#[derive(Debug, Default)]
pub struct Markers {
    pub target: Option<Marker>,
    pub refused: Option<Marker>,
}

impl Markers {
    /// Marks the target of a walk that starts now and arrives at
    /// `arrive_ms`: it shows until you get there, and at least
    /// `TARGET_MIN_MS`.
    pub fn set_target(&mut self, to: TilePos, now_ms: f64, arrive_ms: f64) {
        self.target = Some(Marker {
            cell: (i32::from(to.x), i32::from(to.y)),
            start_ms: now_ms,
            until_ms: arrive_ms.max(now_ms + TARGET_MIN_MS),
        });
        self.refused = None;
    }

    pub fn set_refused(&mut self, cell: (i32, i32), now_ms: f64) {
        self.refused = Some(Marker {
            cell,
            start_ms: now_ms,
            until_ms: now_ms + REFUSED_MS,
        });
    }

    /// Whether a marker still shows. Only the tests ask now: the scene
    /// draws every frame anyway (Task 8).
    #[cfg(test)]
    pub fn visible(&self, now_ms: f64) -> bool {
        // Book ch. 13 (iterators): `iter().flatten()` walks the two
        // `Option`s and skips the `None`s.
        [self.target, self.refused]
            .iter()
            .flatten()
            .any(|m| now_ms < m.until_ms)
    }
}

/// How the client follows the server's answer about your own player.
// Book ch. 6 (enums): each decision carries just what the world needs to
// carry it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reconcile {
    /// The server agrees with the prediction: change nothing.
    Keep,
    /// The server walks you another way: follow its path from where you
    /// are drawn now.
    SnapToPath(Vec<TilePos>),
    /// The server refused a move: stand at its position, at once.
    SnapToPos(TilePos),
}

/// Your moves the server has not answered yet, as the `Walk` each one should
/// bring back, oldest first. The server answers moves in the order sent.
#[derive(Debug, Default)]
pub struct Prediction {
    // Book ch. 8 (collections): a `VecDeque` adds at the back and takes from
    // the front cheaply, the shape of a queue.
    pending: VecDeque<Vec<TilePos>>,
}

impl Prediction {
    /// A move was sent and walked locally; the server should answer with
    /// a `Walk` of exactly `path`.
    pub fn expect(&mut self, path: Vec<TilePos>) {
        self.pending.push_back(path);
    }

    /// A new room snapshot (after a reconnect): nothing is pending.
    pub fn reset(&mut self) {
        self.pending.clear();
    }

    /// A server `Walk` for you.
    pub fn on_walk(&mut self, path: Vec<TilePos>) -> Reconcile {
        if self.pending.front() == Some(&path) {
            self.pending.pop_front();
            Reconcile::Keep
        } else {
            // Not what we walked: every later guess built on the wrong
            // place, so all of them go.
            self.pending.clear();
            Reconcile::SnapToPath(path)
        }
    }

    /// A server `Corrected { pos, seq }`: `pos` is your position as of
    /// step `seq`. Every predicted step is dropped. Steps sent after `seq`
    /// are still on their way; the server answers each of them on its own,
    /// and those answers then arrive with nothing pending, so the client
    /// follows them as they are.
    pub fn on_corrected(&mut self, pos: TilePos) -> Reconcile {
        self.pending.clear();
        Reconcile::SnapToPos(pos)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::map::plaza;

    use super::*;

    fn tile(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    /// The plaza spawn, on the cobblestones; (13, 12) is a bench and (0, 0)
    /// a tree.
    const SPAWN: TilePos = TilePos { x: 19, y: 14 };
    const BENCH: TilePos = TilePos { x: 13, y: 12 };

    #[test]
    fn wasd_and_arrows_map_to_directions() {
        let table = [
            ("ArrowUp", Dir::Up),
            ("ArrowDown", Dir::Down),
            ("ArrowLeft", Dir::Left),
            ("ArrowRight", Dir::Right),
            ("w", Dir::Up),
            ("W", Dir::Up),
            ("KeyW", Dir::Up),
            ("a", Dir::Left),
            ("KeyA", Dir::Left),
            ("s", Dir::Down),
            ("KeyS", Dir::Down),
            ("d", Dir::Right),
            ("D", Dir::Right),
            ("KeyD", Dir::Right),
        ];
        for (key, dir) in table {
            assert_eq!(Dir::from_key(key), Some(dir), "{key}");
        }
        for key in ["q", "Enter", " ", "Shift", "KeyQ", "ArrowUpX", ""] {
            assert_eq!(Dir::from_key(key), None, "{key:?}");
        }
    }

    #[test]
    fn seq_is_monotonic() {
        let mut seq = Seq::default();
        let got: Vec<u32> = (0..5).map(|_| seq.next()).collect();
        assert_eq!(got, [1, 2, 3, 4, 5], "starts after the server's 0");
        // Never goes back, even at the very end of the range.
        let mut seq = Seq { last: u32::MAX - 1 };
        assert_eq!(seq.next(), u32::MAX);
        assert_eq!(seq.next(), u32::MAX, "stays at the top, never wraps to 0");
    }

    #[test]
    fn reconcile_keeps_matching_walk() {
        let mut p = Prediction::default();
        p.expect(vec![tile(20, 14), tile(21, 14)]);
        p.expect(vec![tile(21, 15)]);
        assert_eq!(p.on_walk(vec![tile(20, 14), tile(21, 14)]), Reconcile::Keep);
        assert_eq!(p.on_walk(vec![tile(21, 15)]), Reconcile::Keep);
        assert_eq!(p.len(), 0, "each answer is matched once");
    }

    #[test]
    fn reconcile_snaps_to_differing_walk() {
        let mut p = Prediction::default();
        p.expect(vec![tile(20, 14)]);
        p.expect(vec![tile(21, 14)]);
        let server = vec![tile(19, 15), tile(19, 16)];
        assert_eq!(
            p.on_walk(server.clone()),
            Reconcile::SnapToPath(server),
            "the server's path wins"
        );
        assert_eq!(p.len(), 0, "later guesses built on the wrong place");
        // A walk with nothing predicted is followed too.
        assert_eq!(
            p.on_walk(vec![tile(21, 14)]),
            Reconcile::SnapToPath(vec![tile(21, 14)])
        );
    }

    #[test]
    fn reconcile_snaps_on_corrected() {
        let mut p = Prediction::default();
        p.expect(vec![tile(20, 14)]);
        assert_eq!(p.on_corrected(SPAWN), Reconcile::SnapToPos(SPAWN));
    }

    #[test]
    fn corrected_drops_predicted_steps() {
        let mut p = Prediction::default();
        p.expect(vec![tile(20, 14)]);
        p.expect(vec![tile(21, 14)]);
        p.on_corrected(SPAWN);
        assert_eq!(p.len(), 0);
        // The old guess no longer matches anything: the server's answer is
        // followed, not kept.
        assert_eq!(
            p.on_walk(vec![tile(20, 14)]),
            Reconcile::SnapToPath(vec![tile(20, 14)])
        );
    }

    #[test]
    fn click_path_matches_shared_find_path() {
        let map = plaza();
        let to = tile(30, 20);
        let expected = find_path(map, SPAWN, to, MAX_PATH).expect("reachable");
        assert_eq!(
            plan_click(map, SPAWN, Some(to)),
            Click::Go(expected.clone())
        );
        assert_eq!(expected.last(), Some(&to));
        assert_eq!(plan_click(map, SPAWN, Some(SPAWN)), Click::Stay);
    }

    #[test]
    fn blocked_click_sends_nothing() {
        let map = plaza();
        assert_eq!(plan_click(map, SPAWN, Some(BENCH)), Click::Refuse);
        assert_eq!(
            plan_click(map, SPAWN, Some(tile(0, 0))),
            Click::Refuse,
            "tree"
        );
        assert_eq!(
            plan_click(map, SPAWN, Some(tile(5, 27))),
            Click::Refuse,
            "water"
        );
        assert_eq!(plan_click(map, SPAWN, None), Click::Refuse, "off the map");

        // Walkable but walled off: unreachable.
        let walled = Map::parse("legend\n. grass\n@ grass spawn\nW wall\nmap\n@W.\n").unwrap();
        assert_eq!(
            plan_click(&walled, tile(0, 0), Some(tile(2, 0))),
            Click::Refuse
        );
    }

    #[test]
    fn step_into_wall_is_not_sent() {
        let map = plaza();
        // The bench is right of (12, 12).
        let next_to_bench = tile(12, 12);
        assert_eq!(
            plan_step(map, next_to_bench, Dir::Right),
            KeyStep::Face(Facing::Right)
        );
        // The top-left corner of the map: up is past the edge.
        assert_eq!(
            plan_step(map, tile(0, 0), Dir::Up),
            KeyStep::Face(Facing::Up)
        );
        assert_eq!(
            plan_step(map, SPAWN, Dir::Left),
            KeyStep::Send(tile(18, 14))
        );
    }

    #[test]
    fn held_key_steps_at_walking_speed() {
        let mut keys = Keys::default();
        keys.press(Dir::Up, false, 1000.0);
        assert_eq!(keys.due(1000.0, f64::NEG_INFINITY), Some((Dir::Up, 1000.0)));
        assert_eq!(keys.due(1100.0, f64::NEG_INFINITY), None);
        // Repeat events change nothing.
        keys.press(Dir::Up, true, 1200.0);
        // A frame a bit late still starts the step on the beat.
        assert_eq!(keys.due(1260.0, 1250.0), Some((Dir::Up, 1250.0)));
        // The newest key wins; releasing it returns to the older one.
        keys.press(Dir::Left, false, 1300.0);
        assert_eq!(keys.due(1500.0, 1500.0), Some((Dir::Left, 1500.0)));
        keys.release(Dir::Left);
        assert_eq!(keys.due(1750.0, 1750.0), Some((Dir::Up, 1750.0)));
        keys.release(Dir::Up);
        assert!(!keys.any_held());
        assert_eq!(keys.due(5000.0, f64::NEG_INFINITY), None);
    }

    #[test]
    fn steps_wait_for_a_click_walk() {
        let mut keys = Keys::default();
        keys.press(Dir::Down, false, 0.0);
        assert_eq!(keys.due(10.0, 2000.0), None, "still walking a click path");
        assert_eq!(keys.due(2005.0, 2000.0), Some((Dir::Down, 2000.0)));
    }

    #[test]
    fn markers_expire() {
        let mut m = Markers::default();
        m.set_refused((-1, 3), 100.0);
        assert!(m.visible(100.0 + REFUSED_MS - 1.0));
        assert!(!m.visible(100.0 + REFUSED_MS));
        m.set_target(tile(3, 4), 1000.0, 3500.0);
        assert!(m.refused.is_none(), "a new target clears the refusal");
        let target = m.target.unwrap();
        assert_eq!(target.until_ms, 3500.0, "until you arrive");
        assert_eq!(target.progress(1000.0), Some(0.0));
        assert_eq!(target.progress(3500.0), None);
        m.set_target(tile(3, 4), 0.0, 250.0);
        assert_eq!(m.target.unwrap().until_ms, TARGET_MIN_MS);
    }
}
