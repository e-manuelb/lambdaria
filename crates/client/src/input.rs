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

use lambdaria_shared::map::{Facing as SeatFacing, Map, Seat};
use lambdaria_shared::path::is_valid_step;
use lambdaria_shared::protocol::{Gesture, MAX_PATH, PlayerId, STEP_CATCH_UP_MS, TilePos};
use lambdaria_shared::walk::walk_path;

use crate::render::rect::Rect;
use crate::world::TILES_PER_SEC;

/// Time to walk one straight tile: a held key sends one step this often
/// at most. A diagonal step takes longer (`DIAGONAL_STEP_MS`, ADR 032), and
/// `Keys::due` waits for the walk to end (`free_ms`), so the next step then
/// comes when the diagonal one is over.
pub const STEP_MS: f64 = 1000.0 / TILES_PER_SEC;

/// How long the "can't go there" marker shows.
pub const REFUSED_MS: f64 = 600.0;

/// The shortest time the target marker shows, even for a one-tile walk.
pub const TARGET_MIN_MS: f64 = 600.0;

/// How long the first step waits after a fresh press, so
/// two keys pressed together (never quite at the same instant) start with
/// the diagonal they make instead of the first key's straight step.
pub const KEY_GRACE_MS: f64 = 40.0;

/// How long after the grace a key already let go of still
/// takes its step, so a tap shorter than the grace is not lost. Later (say,
/// at the end of a click walk) a released key does nothing, as before.
const TAP_KEEP_MS: f64 = 100.0;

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
        // Book ch. 19 (pattern syntax): string patterns joined with `|`, and
        // `_` catches every other key.
        match key {
            "ArrowUp" | "w" | "W" | "KeyW" => Some(Dir::Up),
            "ArrowDown" | "s" | "S" | "KeyS" => Some(Dir::Down),
            "ArrowLeft" | "a" | "A" | "KeyA" => Some(Dir::Left),
            "ArrowRight" | "d" | "D" | "KeyD" => Some(Dir::Right),
            _ => None,
        }
    }

    /// The grid step this key walks. Seen from above, the screen and the
    /// grid line up (M1.6 plan, Global Constraints): Up is one row back,
    /// Right one column on, and so on.
    pub fn grid_step(self) -> (i8, i8) {
        // Book ch. 6 (enums/match): `match` must cover every variant of
        // `Dir`, so a fifth direction could never be forgotten here.
        match self {
            Dir::Up => (0, -1),
            Dir::Right => (1, 0),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
        }
    }
}

/// The gesture for a `KeyboardEvent.key` (`"1"`) or `KeyboardEvent.code`
/// (`"Digit1"`, `"Numpad1"`): 1 waves, 2 dances, as the hints on the
/// gesture buttons say.
pub fn gesture_from_key(key: &str) -> Option<Gesture> {
    // Book ch. 19 (pattern syntax): `|` lets the key names of the top row
    // and the keypad share an arm; any other key is no gesture.
    match key {
        "1" | "Digit1" | "Numpad1" => Some(Gesture::Wave),
        "2" | "Digit2" | "Numpad2" => Some(Gesture::Dance),
        _ => None,
    }
}

/// Where the held keys walk: -1, 0 or 1 tile on each axis, so one of the
/// eight directions (spec 6.4). Two keys held together give a diagonal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heading {
    // Book ch. 7 (pub visibility): the fields are private, so code outside
    // this module can only get a `Heading` from `Heading::new`, and never
    // the zero heading `(0, 0)`, which points nowhere.
    /// -1 is left, 1 is right.
    dx: i8,
    /// -1 is up, 1 is down.
    dy: i8,
}

impl Heading {
    /// The heading `dx` and `dy` tiles away, each -1, 0 or 1; `None` for
    /// `(0, 0)` or anything farther than one tile.
    // Book ch. 5 (structs): with private fields, a constructor function is
    // the one way in, so it can refuse values the type must never hold.
    pub fn new(dx: i8, dy: i8) -> Option<Heading> {
        let unit = -1..=1;
        (unit.contains(&dx) && unit.contains(&dy) && (dx, dy) != (0, 0))
            .then_some(Heading { dx, dy })
    }

    /// The neighbouring tile this way, or `None` past the top or left edge
    /// (the map check catches the other two edges).
    pub fn next(self, from: TilePos) -> Option<TilePos> {
        // Book ch. 3 (integer overflow): plain `+` on a `u16` would panic
        // in a debug build (and wrap in release) below 0 or past
        // `u16::MAX`. `checked_add_signed` adds a signed offset and gives
        // `None` instead, which `?` passes on.
        Some(TilePos {
            x: from.x.checked_add_signed(i16::from(self.dx))?,
            y: from.y.checked_add_signed(i16::from(self.dy))?,
        })
    }

    /// The grid step this way, `(dx, dy)`, for turning to face it
    /// (`World::face`).
    pub fn step(self) -> (i32, i32) {
        (i32::from(self.dx), i32::from(self.dy))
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
    /// A free seat: walk `path` (the same one the server will plan; empty
    /// when the walk already ends next to the seat), and once there, ask
    /// to sit on `seat`. The client never seats you itself: the server
    /// answers with `Sat`, or refuses (ADR 020).
    Sit { path: Vec<TilePos>, seat: TilePos },
}

/// The click decision. `from` is the tile you are on now by the server's
/// rule (`World::your_tile`), and `dest` the tile you stand on or walk to.
/// Mid-walk, the server plans a new click from the tile you have reached
/// by time, not from the old destination; planning from the same tile
/// gives the very path it will plan, so its `Walk` matches (ADR 011).
pub fn plan_click(map: &Map, from: TilePos, dest: TilePos, to: Option<TilePos>) -> Click {
    // Book ch. 6 (`let ... else`): take the tile out of the `Option`, or
    // leave the function in the `else` branch, which must not go on.
    let Some(to) = to else {
        return Click::Refuse;
    };
    if to == from || to == dest {
        // The server ignores a move to where you are, or to where you are
        // already going (ADR 011).
        return Click::Stay;
    }
    // The same greedy walk (`walk::walk_path`, ADR 038) and the same limit
    // as the server's `move_to`.
    match walk_path(map, from, to, MAX_PATH) {
        Some(path) => Click::Go(path),
        None => Click::Refuse,
    }
}

/// The tap decision: a tap on a seat plans a walk next to it and then a
/// sit; any other tile is a plain walk (`plan_click`). `taken` are the
/// seats other players sit on, and `yours` the one you sit on, if any.
pub fn plan_tap(
    map: &Map,
    from: TilePos,
    dest: TilePos,
    to: Option<TilePos>,
    taken: &[TilePos],
    yours: Option<TilePos>,
) -> Click {
    let Some(seat) = to.and_then(|t| map.seat_at(t)) else {
        return plan_click(map, from, dest, to);
    };
    let at = seat.at;
    if yours == Some(at) {
        return Click::Stay;
    }
    if taken.contains(&at) {
        return Click::Refuse;
    }
    // The server seats you from the tile you stand on once your walk is
    // over, if the seat is next to it, diagonals included (ADR 020). From
    // the backrest side, the walk goes around the seat first (`behind`).
    if is_next_to(dest, at) && !behind(seat, dest) {
        return Click::Sit {
            path: Vec::new(),
            seat: at,
        };
    }
    // Book ch. 13 (iterators): every free tile beside or in front of the
    // seat with the walk there, keeping the shortest walk; among equal
    // walks, the tile the seat faces comes first, then straight
    // neighbours, then diagonal ones, so the choice never depends on the
    // search order. The server plans the same walk to that tile, so the
    // way around needs no new rule.
    neighbours(at)
        .filter(|&n| n != from && map.is_walkable(n) && !behind(seat, n))
        .filter_map(|n| {
            let path = walk_path(map, from, n, MAX_PATH)?;
            Some((path.len(), side_rank(seat, n), path))
        })
        .min_by_key(|(len, rank, _)| (*len, *rank))
        .map_or(Click::Refuse, |(_, _, path)| Click::Sit { path, seat: at })
}

/// Where a player was drawn in the last frame, in CSS pixels from the
/// canvas corner: their body (from the top of the hair to the feet) or
/// their name pill. A tap inside one of these is a tap on the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlayerHit {
    pub id: PlayerId,
    /// This client's own player.
    pub you: bool,
    /// Where the player stands on screen: the one nearest the viewer (the
    /// largest) wins when two overlap, as they are drawn in that order.
    pub ground: i32,
    pub rect: Rect,
}

/// What a tap on the canvas means (M2 Task 17).
// Book ch. 6 (enums): the tap either names a player or falls through to
// the map; `match` in `scene.rs` handles both.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tap {
    /// Open this player's card; nobody walks.
    Card(PlayerId),
    /// No other player there: a walk, a sit or a refusal (`plan_tap`).
    Map,
}

/// The tap at `(x, y)` CSS pixels, given where the players were drawn.
/// Your own player is not a card: a tap on yourself walks as before.
pub fn tap_at(x: i32, y: i32, hits: &[PlayerHit]) -> Tap {
    let inside = |r: &Rect| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h;
    // Book ch. 13 (iterators): keep the other players under the point and
    // take the one drawn last, nearest the viewer.
    hits.iter()
        .filter(|h| !h.you && inside(&h.rect))
        .max_by_key(|h| h.ground)
        .map_or(Tap::Map, |h| Tap::Card(h.id))
}

/// Whether `a` and `b` are neighbours, diagonals included.
fn is_next_to(a: TilePos, b: TilePos) -> bool {
    a != b && a.x.abs_diff(b.x) <= 1 && a.y.abs_diff(b.y) <= 1
}

/// The eight tiles around `at` that are on the grid (not past its top or
/// left edge).
fn neighbours(at: TilePos) -> impl Iterator<Item = TilePos> {
    // Book ch. 13 (closures): `move` copies `at` into the closures, so the
    // iterator can outlive this function call.
    (-1i16..=1)
        .flat_map(|dx| (-1i16..=1).map(move |dy| (dx, dy)))
        .filter(|&d| d != (0, 0))
        .filter_map(move |(dx, dy)| {
            Some(TilePos {
                x: at.x.checked_add_signed(dx)?,
                y: at.y.checked_add_signed(dy)?,
            })
        })
}

/// How good a side of `seat` tile `n` is to sit down from: 0 for the tile
/// the seat faces, 1 for another straight neighbour, 2 for a diagonal one.
fn side_rank(seat: Seat, n: TilePos) -> u8 {
    let (front, d) = (front_of(seat), offset(seat, n));
    if d == front {
        0
    } else if d.0 == 0 || d.1 == 0 {
        1
    } else {
        2
    }
}

/// The step from `seat` to the tile it faces. On the grid: `Se` is +x,
/// `Sw` is +y, `Ne` is -y and `Nw` is -x.
fn front_of(seat: Seat) -> (i32, i32) {
    match seat.facing {
        SeatFacing::Se => (1, 0),
        SeatFacing::Sw => (0, 1),
        SeatFacing::Ne => (0, -1),
        SeatFacing::Nw => (-1, 0),
    }
}

/// The step from `seat` to tile `n`.
fn offset(seat: Seat, n: TilePos) -> (i32, i32) {
    (
        i32::from(n.x) - i32::from(seat.at.x),
        i32::from(n.y) - i32::from(seat.at.y),
    )
}

/// Whether tile `n` is on the backrest side of `seat`: straight behind
/// it or on a back diagonal. A slide onto the seat from there would cross
/// the backrest, which no draw order can show right (Designer, PR #126),
/// so a tap never sits from these tiles.
fn behind(seat: Seat, n: TilePos) -> bool {
    let (front, d) = (front_of(seat), offset(seat, n));
    // A negative dot product: `n` lies away from the side the seat faces.
    front.0 * d.0 + front.1 * d.1 < 0
}

/// A sit asked for by a tap on a seat, sent once the walk next to it is
/// over: the server only seats a player who has arrived (ADR 020).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingSit {
    /// The tile the walk ends on, next to the seat.
    pub stand: TilePos,
    pub seat: TilePos,
}

/// What a pending sit does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SitDue {
    /// Still walking there.
    Wait,
    /// Arrived: send `Sit { at }` for this seat.
    Send(TilePos),
    /// You are going somewhere else now (another tap, a key, the
    /// server's correction): forget it.
    Drop,
}

impl PendingSit {
    /// The decision, from where your walk ends (`dest`) and when.
    pub fn due(&self, dest: TilePos, walk_end_ms: f64, now_ms: f64) -> SitDue {
        if dest != self.stand {
            SitDue::Drop
        } else if now_ms >= walk_end_ms {
            SitDue::Send(self.seat)
        } else {
            SitDue::Wait
        }
    }
}

/// What a key step does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyStep {
    /// A legal step: send `Step { to, seq }` and walk there.
    Send(TilePos),
    /// A wall or the map edge that way: only turn to face it, send nothing.
    Face(Heading),
}

/// The key decision, from the tile your player is heading to: key steps
/// wait for a walk to end, and the server checks a step on the last tile
/// of a walk from its end, once the walker gets there at walking speed
/// (ADR 011). It uses the server's own step check, so the client never
/// sends a step the server would refuse for the map's sake.
///
/// This is only the straight check: a diagonal that would cut the corner
/// of a wall is refused like a wall. Keys use `plan_step_sliding`, which
/// tries the free axis before giving up.
fn plan_step(map: &Map, from: TilePos, heading: Heading) -> KeyStep {
    match heading.next(from) {
        Some(to) if is_valid_step(map, from, to) => KeyStep::Send(to),
        _ => KeyStep::Face(heading),
    }
}

/// The key decision (spec 6.4): like `plan_step`, but
/// a diagonal blocked by a wall or an object, or one that would cut a
/// corner, slides along the free axis instead of stopping. The horizontal
/// axis is tried first, then the vertical one, as in the reference. Only
/// when both are blocked does the player just turn to face that way.
///
/// The slide is an ordinary straight step, checked by the server's own
/// rule like any other, so the server needs nothing new.
pub fn plan_step_sliding(map: &Map, from: TilePos, heading: Heading) -> KeyStep {
    if let KeyStep::Send(to) = plan_step(map, from, heading) {
        return KeyStep::Send(to);
    }
    let Heading { dx, dy } = heading;
    if dx != 0 && dy != 0 {
        // Book ch. 13 (iterators): `find_map` tries each axis in order and
        // stops at the first one that gives a legal step.
        let slide = [Heading { dx, dy: 0 }, Heading { dx: 0, dy }]
            .into_iter()
            .find_map(|axis| axis.next(from).filter(|&to| is_valid_step(map, from, to)));
        if let Some(to) = slide {
            return KeyStep::Send(to);
        }
    }
    KeyStep::Face(heading)
}

/// The held direction keys, and when the next step is due.
#[derive(Debug, Default)]
pub struct Keys {
    // Book ch. 8 (vectors): the keys held now. Together they make the
    // heading, so their order does not matter.
    held: Vec<Dir>,
    /// When the next step may start, in ms.
    next_ms: f64,
    /// The heading and the tile where it met a wall. While the keys still
    /// make that heading and you are still on that tile, nothing is tried
    /// again.
    stalled: Option<(Heading, TilePos)>,
    /// The keys pressed since the first one went down from
    /// none, kept after they are let go until that first step is taken
    /// (`KEY_GRACE_MS`, `TAP_KEEP_MS`).
    recent: Vec<Dir>,
    /// Whether that first step is still to come. Keys pressed after it are
    /// not kept in `recent`: once you are walking, letting go stops you.
    first_pending: bool,
}

impl Keys {
    /// A key went down. Browser auto-repeat (`repeat == true`) is ignored:
    /// the step timer already repeats at walking speed.
    pub fn press(&mut self, dir: Dir, repeat: bool, now_ms: f64) {
        if repeat || self.held.contains(&dir) {
            return;
        }
        if self.held.is_empty() {
            // A fresh press steps after `KEY_GRACE_MS`, so a second key
            // pressed meanwhile joins it into a diagonal.
            self.next_ms = now_ms + KEY_GRACE_MS;
            self.recent.clear();
            self.first_pending = true;
        }
        if self.first_pending && !self.recent.contains(&dir) {
            self.recent.push(dir);
        }
        self.held.push(dir);
        self.stalled = None;
    }

    pub fn release(&mut self, dir: Dir) {
        // Book ch. 13 (closures): `retain` keeps the keys for which the
        // closure says `true`, so every copy of `dir` goes.
        self.held.retain(|&d| d != dir);
        self.stalled = None;
    }

    /// Forget every key, for when the window loses focus or the tab is
    /// hidden, and the key-up events would go elsewhere or never come.
    pub fn clear(&mut self) {
        self.held.clear();
        self.recent.clear();
        self.stalled = None;
    }

    /// The held keys' `heading` met a wall at `at`: try nothing more until
    /// the keys change or you are somewhere else.
    pub fn stall(&mut self, heading: Heading, at: TilePos) {
        self.stalled = Some((heading, at));
    }

    /// Whether the held keys are pushing against the wall they already met
    /// at `at`, so a frame has nothing to do for them.
    pub fn stalled_at(&self, at: TilePos) -> bool {
        self.stalled
            .is_some_and(|s| Some(s.0) == self.heading() && s.1 == at)
    }

    /// The way the held keys walk: the grid steps of the held keys added
    /// up, each axis then cut back to -1, 0 or 1. Each key walks straight
    /// and two give a diagonal; opposite keys cancel out. `None` when nothing is held or everything
    /// cancels.
    pub fn heading(&self) -> Option<Heading> {
        self.sum(&self.held)
    }

    /// The heading `keys` make together (see `heading`).
    fn sum(&self, keys: &[Dir]) -> Option<Heading> {
        // Book ch. 13 (iterators): `fold` carries the running sum through
        // the keys. A key is listed once at most, so the sum stays within
        // -2..=2 on each axis.
        let (dx, dy) = keys.iter().fold((0i8, 0i8), |(x, y), d| {
            let (sx, sy) = d.grid_step();
            (x + sx, y + sy)
        });
        Heading::new(dx.signum(), dy.signum())
    }

    // Only the tests ask now: the scene draws every frame anyway (Task 8).
    #[cfg(test)]
    pub fn any_held(&self) -> bool {
        !self.held.is_empty()
    }

    /// The step due at `now_ms`, if any: its heading and the time it
    /// starts. `free_ms` is when your current walk ends, so steps queue
    /// behind a click walk instead of cutting across it.
    ///
    /// A step starts when the one before it ends, not at the frame that
    /// noticed it, so a held key walks at exactly `TILES_PER_SEC` without
    /// drifting. A step sent more than `STEP_CATCH_UP_MS` late (a frame
    /// hitch, a pause) starts the rhythm again from now: catching up more
    /// would send the next step so soon that the server, which starts the
    /// late step when it arrives, could refuse it.
    pub fn due(&mut self, now_ms: f64, free_ms: f64) -> Option<(Heading, f64)> {
        // Keys tapped and let go during the grace still step, shortly
        // after it.
        let tapped = || {
            (now_ms <= self.next_ms + TAP_KEEP_MS)
                .then(|| self.sum(&self.recent))
                .flatten()
        };
        let heading = self.heading().or_else(tapped)?;
        let at = self.next_ms.max(free_ms);
        if now_ms < at {
            return None;
        }
        // Book ch. 3 (data types): `as f64` turns the shared whole-ms
        // constant into the float the browser clock uses; it is exact.
        let at = if now_ms - at > STEP_CATCH_UP_MS as f64 {
            now_ms
        } else {
            at
        };
        self.next_ms = at + STEP_MS;
        self.recent.clear();
        self.first_pending = false;
        Some((heading, at))
    }
}

/// Whether a key press aimed at this element is typing, not walking: the
/// element is an `input`, `textarea` or `select` (`tag`, as
/// `Element.tagName` gives it, in any case), or it is editable.
pub fn is_typing_target(tag: &str, editable: bool) -> bool {
    editable
        || ["INPUT", "TEXTAREA", "SELECT"]
            .iter()
            .any(|t| tag.eq_ignore_ascii_case(t))
}

/// What a key press asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyIntent {
    /// 1 waves, 2 dances.
    Gesture(Gesture),
    /// Arrows and WASD.
    Walk(Dir),
    /// Enter: open the chat and put the cursor in its field.
    OpenChat,
    /// Enter while you stand in front of a master (M4 Task 13): open the
    /// master's dialogue instead of the chat.
    Talk,
    /// L: open the lesson catalog (M3 Task 15), as the Lessons button's
    /// hint says.
    OpenLessons,
    /// B: open the backpack (M3 Task 18), as its button's hint says.
    OpenBackpack,
    /// P: open build mode's project screen (M4.5 Task 10), for an account
    /// that has the Workshop button.
    OpenProject,
    /// Esc in a text field: leave it, back to walking.
    LeaveField,
    Nothing,
}

/// What the key `key` (or physical key `code`, for layouts whose letters
/// are not Latin) asks for. While `typing` in a text field, every key is
/// text: no gesture, no step, only Esc to leave the field.
pub fn key_intent(key: &str, code: &str, typing: bool) -> KeyIntent {
    if typing {
        return if key == "Escape" {
            KeyIntent::LeaveField
        } else {
            KeyIntent::Nothing
        };
    }
    if key == "Enter" {
        return KeyIntent::OpenChat;
    }
    // `code` too, for layouts whose letters are not Latin.
    if key.eq_ignore_ascii_case("l") || code == "KeyL" {
        return KeyIntent::OpenLessons;
    }
    if key.eq_ignore_ascii_case("b") || code == "KeyB" {
        return KeyIntent::OpenBackpack;
    }
    if key.eq_ignore_ascii_case("p") || code == "KeyP" {
        return KeyIntent::OpenProject;
    }
    // Book ch. 13 (closures): `or_else` calls its closure only when the
    // first lookup found nothing.
    if let Some(gesture) = gesture_from_key(key).or_else(|| gesture_from_key(code)) {
        return KeyIntent::Gesture(gesture);
    }
    match Dir::from_key(key).or_else(|| Dir::from_key(code)) {
        Some(dir) => KeyIntent::Walk(dir),
        None => KeyIntent::Nothing,
    }
}

/// Like [`key_intent`], for the world and the chat behind the windows:
/// while `panel_open` (a panel that takes the keys for itself, the boss
/// battle), no key steps, gestures or opens the chat. While `by_master`
/// (you stand in front of a master, the walk over), Enter talks to the
/// master rather than opening the chat.
pub fn world_key_intent(
    key: &str,
    code: &str,
    typing: bool,
    panel_open: bool,
    by_master: bool,
) -> KeyIntent {
    if panel_open {
        return KeyIntent::Nothing;
    }
    match key_intent(key, code, typing) {
        KeyIntent::OpenChat if by_master => KeyIntent::Talk,
        intent => intent,
    }
}

/// A press that moved farther than this, in CSS pixels, is a drag.
pub const TAP_SLOP_PX: f64 = 8.0;

/// A press held longer than this, in ms, is not a tap.
pub const TAP_MAX_MS: f64 = 500.0;

/// One pointer pressed on the map that may still become a tap.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Press {
    id: i32,
    x: f64,
    y: f64,
    start_ms: f64,
}

/// Turns pointer events into taps: a press and release in about the same
/// place, quickly, with no other finger down. Drags and pinches move
/// nothing.
#[derive(Debug, Default)]
pub struct Taps {
    /// The pointers down now, by `pointerId`.
    down: Vec<i32>,
    /// The press that may become a tap; `None` once it cannot.
    press: Option<Press>,
}

impl Taps {
    /// A pointer went down at `(x, y)` CSS pixels. `main` is whether it is
    /// the primary pointer and the main button (a left click or a touch).
    pub fn down(&mut self, id: i32, x: f64, y: f64, main: bool, now_ms: f64) {
        if !self.down.contains(&id) {
            self.down.push(id);
        }
        self.press = (main && self.down.len() == 1).then_some(Press {
            id,
            x,
            y,
            start_ms: now_ms,
        });
    }

    /// A pointer moved: a press that strays past `TAP_SLOP_PX` is a drag.
    pub fn moved(&mut self, id: i32, x: f64, y: f64) {
        // Book ch. 6 (if-let chains): `if let ... && ...` binds the press and
        // tests it in one condition; each part runs only if the one before
        // matched. Edition 2024 allows chaining `let` like this.
        if let Some(p) = self.press
            && p.id == id
            && (x - p.x).hypot(y - p.y) > TAP_SLOP_PX
        {
            self.press = None;
        }
    }

    /// A pointer went up at `(x, y)`: the tap point, if this was a tap.
    pub fn up(&mut self, id: i32, x: f64, y: f64, now_ms: f64) -> Option<(f64, f64)> {
        self.moved(id, x, y);
        self.down.retain(|&d| d != id);
        let p = self.press.take_if(|p| p.id == id)?;
        (now_ms - p.start_ms <= TAP_MAX_MS).then_some((x, y))
    }

    /// A pointer was cancelled by the browser: it is no longer down, and
    /// its press is no tap.
    pub fn cancel(&mut self, id: i32) {
        self.down.retain(|&d| d != id);
        self.press.take_if(|p| p.id == id);
    }

    /// Forget every pointer, as when the tab is hidden.
    pub fn clear(&mut self) {
        self.down.clear();
        self.press = None;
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
    /// The server refused a move: get back to its position. That is where
    /// the server's walk in progress ends, or where it has you standing
    /// (see `World::reconcile` for how).
    BackTo(TilePos),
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

    /// A server `Corrected { pos, seq }`: `pos` is where the server has
    /// you as of step `seq`, at the end of any walk it keeps going. Every
    /// predicted step is dropped. Steps sent after `seq`
    /// are still on their way; the server answers each of them on its own,
    /// and those answers then arrive with nothing pending, so the client
    /// follows them as they are.
    pub fn on_corrected(&mut self, pos: TilePos) -> Reconcile {
        self.pending.clear();
        Reconcile::BackTo(pos)
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::map::plaza;
    use lambdaria_shared::protocol::STEP_EARLY_SLACK_MS;

    use super::*;
    use crate::render::camera::Camera;
    use crate::render::topdown::TILE;
    use crate::render::topdown::sprite::Heading as TopHeading;

    fn tile(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    /// The plaza spawn, on the cobblestones; (13, 12) is a bench and (0, 0)
    /// a tree.
    const SPAWN: TilePos = TilePos { x: 21, y: 22 };
    const BENCH: TilePos = TilePos { x: 22, y: 23 };

    #[test]
    fn default_view_is_top_down() {
        // M1.6 Task 9: with no URL flag, the keys walk the grid as seen
        // from above. Up is one row back, not the old screen-up diagonal
        // (-1, -1).
        let mut keys = Keys::default();
        keys.press(Dir::Up, false, 0.0);
        assert_eq!(keys.heading(), Some(Heading { dx: 0, dy: -1 }));
        // And a fresh press waits out the grace, so a second key pressed
        // meanwhile makes a diagonal.
        assert_eq!(keys.due(0.0, f64::NEG_INFINITY), None);
    }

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
        // The gesture keys are no directions, and the other way round.
        for (key, gesture) in [
            ("1", Gesture::Wave),
            ("Digit1", Gesture::Wave),
            ("Numpad2", Gesture::Dance),
            ("2", Gesture::Dance),
        ] {
            assert_eq!(gesture_from_key(key), Some(gesture), "{key}");
            assert_eq!(Dir::from_key(key), None, "{key}");
        }
        assert_eq!(gesture_from_key("3"), None);
        assert_eq!(gesture_from_key("w"), None);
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
        assert_eq!(p.on_corrected(SPAWN), Reconcile::BackTo(SPAWN));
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
    fn click_path_matches_shared_walk_path() {
        let map = plaza();
        let to = tile(30, 20);
        let expected = walk_path(map, SPAWN, to, MAX_PATH).expect("reachable");
        assert_eq!(
            plan_click(map, SPAWN, SPAWN, Some(to)),
            Click::Go(expected.clone())
        );
        assert_eq!(expected.last(), Some(&to));
        assert_eq!(plan_click(map, SPAWN, SPAWN, Some(SPAWN)), Click::Stay);
    }

    #[test]
    fn blocked_click_sends_nothing() {
        let map = plaza();
        assert_eq!(plan_click(map, SPAWN, SPAWN, Some(BENCH)), Click::Refuse);
        assert_eq!(
            plan_click(map, SPAWN, SPAWN, Some(tile(4, 0))),
            Click::Refuse,
            "tree"
        );
        assert_eq!(
            plan_click(map, SPAWN, SPAWN, Some(tile(5, 35))),
            Click::Refuse,
            "water"
        );
        assert_eq!(
            plan_click(map, SPAWN, SPAWN, None),
            Click::Refuse,
            "off the map"
        );

        // Walkable but walled off: unreachable.
        let walled = Map::parse("legend\n. grass\n@ grass spawn\nW wall\nmap\n@W.\n").unwrap();
        assert_eq!(
            plan_click(&walled, tile(0, 0), tile(0, 0), Some(tile(2, 0))),
            Click::Refuse
        );
    }

    // Book ch. 11 (test organization): `tests` is a child module of
    // `input`, and a child sees its parent's private items, so these
    // constants may use the private fields directly.
    const UP: Heading = Heading { dx: 0, dy: -1 };
    const LEFT: Heading = Heading { dx: -1, dy: 0 };
    const RIGHT: Heading = Heading { dx: 1, dy: 0 };

    #[test]
    fn a_heading_is_one_of_the_eight_directions() {
        assert_eq!(Heading::new(0, 0), None, "the zero heading points nowhere");
        assert_eq!(Heading::new(2, 0), None);
        assert_eq!(Heading::new(0, -2), None);
        assert_eq!(Heading::new(i8::MIN, 1), None);
        assert_eq!(Heading::new(0, -1), Some(UP));
        assert_eq!(Heading::new(1, 0), Some(RIGHT));
        // All eight directions, and nothing else, out of the 3 x 3 grid.
        let all: Vec<Heading> = (-1..=1)
            .flat_map(|dx| (-1..=1).filter_map(move |dy| Heading::new(dx, dy)))
            .collect();
        assert_eq!(all.len(), 8);
    }

    #[test]
    fn step_into_wall_is_not_sent() {
        let map = plaza();
        // The bench is right of (21, 23).
        let next_to_bench = tile(21, 23);
        assert_eq!(plan_step(map, next_to_bench, RIGHT), KeyStep::Face(RIGHT));
        // The top-left corner of the map: up is past the edge.
        assert_eq!(plan_step(map, tile(0, 0), UP), KeyStep::Face(UP));
        assert_eq!(plan_step(map, SPAWN, LEFT), KeyStep::Send(tile(20, 22)));
    }

    #[test]
    fn held_key_steps_at_walking_speed() {
        let mut keys = Keys::default();
        // Pressed a grace before 1000 ms, so the first step is due at 1000.
        keys.press(Dir::Up, false, 1000.0 - KEY_GRACE_MS);
        assert_eq!(keys.due(1000.0, f64::NEG_INFINITY), Some((UP, 1000.0)));
        assert_eq!(keys.due(1100.0, f64::NEG_INFINITY), None);
        // Repeat events change nothing.
        keys.press(Dir::Up, true, 1200.0);
        // A frame a bit late still starts the step on the beat.
        assert_eq!(keys.due(1260.0, 1250.0), Some((UP, 1250.0)));
        // A second key joins in on the next beat, as a diagonal; releasing
        // it goes back to the first.
        keys.press(Dir::Left, false, 1300.0);
        let up_left = Heading::new(-1, -1).unwrap();
        assert_eq!(keys.due(1500.0, 1500.0), Some((up_left, 1500.0)));
        keys.release(Dir::Left);
        assert_eq!(keys.due(1750.0, 1750.0), Some((UP, 1750.0)));
        keys.release(Dir::Up);
        assert!(!keys.any_held());
        assert_eq!(keys.due(5000.0, f64::NEG_INFINITY), None);
    }

    #[test]
    fn diagonal_steps_do_not_cut_corners() {
        // Two keys walk a grid diagonal.
        let mut keys = Keys::default();
        keys.press(Dir::Right, false, 0.0);
        keys.press(Dir::Up, false, 0.0);
        let up_right = keys.heading().unwrap();
        assert_eq!(up_right.step(), (1, -1));
        assert_eq!(up_right.next(SPAWN), Some(tile(22, 21)));
        assert_eq!(
            keys.due(KEY_GRACE_MS, f64::NEG_INFINITY),
            Some((up_right, KEY_GRACE_MS))
        );
        // The plaza map: a diagonal onto open cobbles is sent...
        let map = plaza();
        assert_eq!(plan_step(map, SPAWN, up_right), KeyStep::Send(tile(22, 21)));
        // ...but the straight check refuses one past the corner of the
        // bench at (22, 23); `plan_step_sliding` then tries the free axis.
        let down_right = Heading::new(1, 1).unwrap();
        assert_eq!(
            plan_step(map, tile(21, 23), down_right),
            KeyStep::Face(down_right)
        );
    }

    #[test]
    fn a_frame_at_most_catch_up_late_keeps_the_beat() {
        let catch_up = STEP_CATCH_UP_MS as f64;
        // Up to and exactly at the `STEP_CATCH_UP_MS` boundary.
        for hitch in [0.0, 1.0, 16.0, catch_up - 0.5, catch_up] {
            let mut keys = Keys::default();
            // Pressed a grace before 0, so the first step is due at 0.
            keys.press(Dir::Left, false, -KEY_GRACE_MS);
            assert_eq!(keys.due(0.0, f64::NEG_INFINITY), Some((LEFT, 0.0)));
            // The second step, due at `STEP_MS`, is noticed `hitch` ms late
            // but still starts on the beat...
            let noticed = STEP_MS + hitch;
            assert_eq!(
                keys.due(noticed, f64::NEG_INFINITY),
                Some((LEFT, STEP_MS)),
                "{hitch}"
            );
            // ...so the third is due one step after the beat, not after the
            // late frame.
            assert_eq!(keys.due(2.0 * STEP_MS - 1.0, f64::NEG_INFINITY), None);
            assert_eq!(
                keys.due(2.0 * STEP_MS, f64::NEG_INFINITY),
                Some((LEFT, 2.0 * STEP_MS)),
                "{hitch}"
            );
        }
    }

    #[test]
    fn a_frame_hitch_restarts_the_beat_instead_of_catching_up() {
        let slack = STEP_EARLY_SLACK_MS as f64;
        let catch_up = STEP_CATCH_UP_MS as f64;
        // Just past the `STEP_CATCH_UP_MS` boundary, around the server's
        // `STEP_EARLY_SLACK_MS`, and longer hitches up to almost a step.
        for hitch in [
            catch_up + 0.5,
            catch_up + 1.0,
            slack - 1.0,
            slack,
            slack + 1.0,
            120.0,
            200.0,
            240.0,
        ] {
            let mut keys = Keys::default();
            // Pressed a grace before 0, so the first step is due at 0.
            keys.press(Dir::Left, false, -KEY_GRACE_MS);
            assert_eq!(keys.due(0.0, f64::NEG_INFINITY), Some((LEFT, 0.0)));
            // The second step, due at `STEP_MS`, is sent `hitch` ms late.
            let sent = STEP_MS + hitch;
            assert_eq!(keys.due(sent, f64::NEG_INFINITY), Some((LEFT, sent)));
            // The server takes the next one no sooner than `slack` before
            // that late step ends: it waits a whole step instead.
            let soonest = sent + STEP_MS - slack;
            assert_eq!(keys.due(soonest, f64::NEG_INFINITY), None, "{hitch}");
            assert_eq!(keys.due(sent + STEP_MS - 1.0, f64::NEG_INFINITY), None);
            assert_eq!(
                keys.due(sent + STEP_MS, f64::NEG_INFINITY),
                Some((LEFT, sent + STEP_MS))
            );
        }
    }

    #[test]
    fn steps_wait_for_a_click_walk() {
        let mut keys = Keys::default();
        keys.press(Dir::Down, false, 0.0);
        assert_eq!(keys.due(10.0, 2000.0), None, "still walking a click path");
        assert_eq!(keys.due(2005.0, 2000.0), Some((DOWN, 2000.0)));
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

    #[test]
    fn click_mid_walk_on_the_destination_stays() {
        let map = plaza();
        let (now_on, dest) = (tile(18, 21), tile(15, 21));
        assert_eq!(plan_click(map, now_on, dest, Some(dest)), Click::Stay);
        assert_eq!(plan_click(map, now_on, dest, Some(now_on)), Click::Stay);
        assert_eq!(
            plan_click(map, now_on, dest, Some(tile(18, 23))),
            Click::Go(vec![tile(18, 22), tile(18, 23)]),
            "planned from the tile you are on, not the destination"
        );
    }

    #[test]
    fn a_key_against_a_wall_stalls_until_something_changes() {
        let mut keys = Keys::default();
        keys.press(Dir::Right, false, 0.0);
        let wall_side = tile(12, 12);
        keys.stall(RIGHT, wall_side);
        assert!(keys.stalled_at(wall_side));
        assert!(!keys.stalled_at(tile(12, 13)), "somewhere else");
        keys.press(Dir::Up, false, 10.0);
        assert!(!keys.stalled_at(wall_side), "another key");
        keys.stall(Heading::new(1, -1).unwrap(), wall_side);
        keys.clear();
        assert!(!keys.stalled_at(wall_side), "nothing held");
    }

    #[test]
    fn typing_targets_are_not_walking() {
        for tag in ["INPUT", "input", "TEXTAREA", "Select"] {
            assert!(is_typing_target(tag, false), "{tag}");
        }
        assert!(is_typing_target("DIV", true), "contenteditable");
        for tag in ["CANVAS", "BODY", "BUTTON", ""] {
            assert!(!is_typing_target(tag, false), "{tag}");
        }
    }

    #[test]
    fn gesture_keys_ignored_while_typing() {
        // Walking: 1 and 2 are gestures, Enter opens the chat.
        assert_eq!(
            key_intent("1", "Digit1", false),
            KeyIntent::Gesture(Gesture::Wave)
        );
        assert_eq!(
            key_intent("&", "Digit1", false),
            KeyIntent::Gesture(Gesture::Wave),
            "a layout where the top row types symbols"
        );
        assert_eq!(key_intent("Enter", "Enter", false), KeyIntent::OpenChat);
        assert_eq!(key_intent("L", "KeyL", false), KeyIntent::OpenLessons);
        assert_eq!(key_intent("д", "KeyL", false), KeyIntent::OpenLessons);
        assert_eq!(key_intent("b", "KeyB", false), KeyIntent::OpenBackpack);
        assert_eq!(key_intent("и", "KeyB", false), KeyIntent::OpenBackpack);
        assert_eq!(key_intent("P", "KeyP", false), KeyIntent::OpenProject);
        assert_eq!(key_intent("з", "KeyP", false), KeyIntent::OpenProject);
        assert_eq!(key_intent("p", "KeyP", true), KeyIntent::Nothing);
        assert_eq!(key_intent("b", "KeyB", true), KeyIntent::Nothing);
        assert_eq!(key_intent("l", "KeyL", true), KeyIntent::Nothing);
        assert_eq!(key_intent("w", "KeyW", false), KeyIntent::Walk(Dir::Up));
        assert_eq!(key_intent("Escape", "Escape", false), KeyIntent::Nothing);
        // Typing: the same keys are text; only Esc leaves the field.
        for (key, code) in [
            ("1", "Digit1"),
            ("2", "Numpad2"),
            ("w", "KeyW"),
            ("ArrowLeft", "ArrowLeft"),
            ("Enter", "Enter"),
        ] {
            assert_eq!(key_intent(key, code, true), KeyIntent::Nothing, "{key}");
        }
        assert_eq!(key_intent("Escape", "Escape", true), KeyIntent::LeaveField);
    }

    #[test]
    fn world_keys_do_nothing_while_a_panel_takes_them() {
        // The boss battle open: its digits, C and Enter, and the steps,
        // never reach the world or the chat.
        for (key, code) in [
            ("1", "Digit1"),
            ("2", "Digit2"),
            ("Enter", "Enter"),
            ("w", "KeyW"),
            ("ArrowLeft", "ArrowLeft"),
        ] {
            assert_eq!(
                world_key_intent(key, code, false, true, false),
                KeyIntent::Nothing,
                "{key}"
            );
        }
        // No panel: the usual intents.
        assert_eq!(
            world_key_intent("1", "Digit1", false, false, false),
            KeyIntent::Gesture(Gesture::Wave)
        );
        assert_eq!(
            world_key_intent("ArrowLeft", "ArrowLeft", false, false, false),
            KeyIntent::Walk(Dir::Left)
        );
        assert_eq!(
            world_key_intent("Enter", "Enter", false, false, false),
            KeyIntent::OpenChat
        );
    }

    #[test]
    fn a_quick_press_in_place_is_a_tap() {
        let mut taps = Taps::default();
        taps.down(1, 100.0, 100.0, true, 0.0);
        taps.moved(1, 103.0, 102.0);
        assert_eq!(taps.up(1, 104.0, 103.0, 200.0), Some((104.0, 103.0)));
        // Only once.
        assert_eq!(taps.up(1, 104.0, 103.0, 210.0), None);
        // A right click or a second pointer type is not.
        taps.down(2, 0.0, 0.0, false, 300.0);
        assert_eq!(taps.up(2, 0.0, 0.0, 310.0), None);
    }

    #[test]
    fn drags_long_presses_and_pinches_are_not_taps() {
        let mut taps = Taps::default();
        // A 40 px drag, even if it comes back.
        taps.down(1, 100.0, 100.0, true, 0.0);
        taps.moved(1, 140.0, 100.0);
        taps.moved(1, 100.0, 100.0);
        assert_eq!(taps.up(1, 100.0, 100.0, 100.0), None);
        // Released far away without a move event.
        taps.down(1, 100.0, 100.0, true, 0.0);
        assert_eq!(taps.up(1, 100.0, 140.0, 100.0), None);
        // Held too long.
        taps.down(1, 100.0, 100.0, true, 0.0);
        assert_eq!(taps.up(1, 100.0, 100.0, TAP_MAX_MS + 1.0), None);
        // A pinch: two fingers down, then each lifts.
        taps.down(1, 100.0, 100.0, true, 0.0);
        taps.down(2, 200.0, 100.0, false, 10.0);
        assert_eq!(taps.up(2, 200.0, 100.0, 50.0), None);
        assert_eq!(taps.up(1, 100.0, 100.0, 60.0), None);
        // A cancelled press, then all is clear again.
        taps.down(3, 0.0, 0.0, true, 0.0);
        taps.cancel(3);
        assert_eq!(taps.up(3, 0.0, 0.0, 10.0), None);
        taps.down(4, 0.0, 0.0, true, 0.0);
        assert_eq!(taps.up(4, 0.0, 0.0, 10.0), Some((0.0, 0.0)));
    }

    #[test]
    fn a_pending_sit_goes_out_on_arrival() {
        let sit = PendingSit {
            stand: tile(4, 2),
            seat: tile(3, 1),
        };
        assert_eq!(sit.due(tile(4, 2), 1000.0, 999.0), SitDue::Wait);
        assert_eq!(
            sit.due(tile(4, 2), 1000.0, 1000.0),
            SitDue::Send(tile(3, 1))
        );
        assert_eq!(sit.due(tile(5, 5), 1000.0, 2000.0), SitDue::Drop);
    }

    #[test]
    fn tap_on_player_opens_card_not_walk() {
        let rect = |x, y, w, h| Rect { x, y, w, h };
        let hit = |id, you, ground, r| PlayerHit {
            id: PlayerId(id),
            you,
            ground,
            rect: r,
        };
        let hits = [
            // Gabi, her body and her name pill.
            hit(3, false, 200, rect(100, 130, 28, 72)),
            hit(3, false, 200, rect(95, 108, 40, 18)),
            // Duda stands in front of Gabi, overlapping her legs.
            hit(4, false, 230, rect(110, 160, 28, 72)),
            // You.
            hit(7, true, 300, rect(300, 230, 28, 72)),
        ];
        // On Gabi's head or her pill: her card, and no walk.
        assert_eq!(tap_at(114, 140, &hits), Tap::Card(PlayerId(3)));
        assert_eq!(tap_at(100, 115, &hits), Tap::Card(PlayerId(3)));
        // Where both are drawn, the one in front (Duda) is the one seen.
        assert_eq!(tap_at(120, 190, &hits), Tap::Card(PlayerId(4)));
        // On yourself, or on the ground: the map's usual walk.
        assert_eq!(tap_at(310, 250, &hits), Tap::Map);
        assert_eq!(tap_at(600, 600, &hits), Tap::Map);
        // The right and bottom edges are outside, as for `Rect`.
        assert_eq!(tap_at(128, 140, &hits[..1]), Tap::Map);
    }

    #[test]
    fn click_on_chair_plans_walk_then_sit() {
        let room = lambdaria_shared::map::maps()
            .get(lambdaria_shared::map::STUDY_ROOM)
            .unwrap();
        let entry = tile(2, 6);
        let chair = tile(3, 2);
        assert!(room.seat_at(chair).is_some() && !room.is_walkable(chair));
        // From the entry: walk to the free tile next to the chair with the
        // shortest walk, the very path the server will plan, then sit.
        let Click::Sit { path, seat } = plan_tap(room, entry, entry, Some(chair), &[], None) else {
            panic!("a walk, then a sit");
        };
        assert_eq!(seat, chair);
        let stand = *path.last().expect("the chair is not next to the entry");
        assert!(stand.x.abs_diff(chair.x) <= 1 && stand.y.abs_diff(chair.y) <= 1);
        assert!(room.is_walkable(stand));
        assert_eq!(path, walk_path(room, entry, stand, MAX_PATH).unwrap());
        // Tiles on the chair's backrest side do not count: the walk goes
        // around the chair instead (`behind`).
        let seat = room.seat_at(chair).unwrap();
        assert!(!behind(seat, stand));
        let shortest = (-1i16..=1)
            .flat_map(|dx| (-1i16..=1).map(move |dy| (dx, dy)))
            .filter_map(|(dx, dy)| {
                let n = tile(
                    chair.x.checked_add_signed(dx)?,
                    chair.y.checked_add_signed(dy)?,
                );
                if behind(seat, n) {
                    return None;
                }
                walk_path(room, entry, n, MAX_PATH).map(|p| p.len())
            })
            .min()
            .unwrap();
        assert_eq!(path.len(), shortest, "no free neighbour is nearer");
        // A walk that already ends next to the seat sits there with no
        // new walk.
        assert_eq!(
            plan_tap(room, stand, stand, Some(chair), &[], None),
            Click::Sit {
                path: vec![],
                seat: chair
            }
        );
        // On the plaza, the bench next to the spawn (diagonally).
        assert_eq!(
            plan_tap(plaza(), SPAWN, SPAWN, Some(BENCH), &[], None),
            Click::Sit {
                path: vec![],
                seat: BENCH
            }
        );
        // Someone else sits there: refused, nothing is sent. Your own
        // seat: nothing to do.
        assert_eq!(
            plan_tap(room, entry, entry, Some(chair), &[chair], None),
            Click::Refuse
        );
        assert_eq!(
            plan_tap(room, stand, stand, Some(chair), &[], Some(chair)),
            Click::Stay
        );
    }

    /// The tile a tap on `seat` from `from` walks to, before the slide
    /// onto the seat: the end of the path, or `from` for no walk.
    fn sit_stand(map: &Map, from: TilePos, seat: TilePos) -> TilePos {
        match plan_tap(map, from, from, Some(seat), &[], None) {
            Click::Sit { path, seat: s } => {
                assert_eq!(s, seat);
                path.last().copied().unwrap_or(from)
            }
            other => panic!("a sit from {from:?}, got {other:?}"),
        }
    }

    #[test]
    fn sit_from_behind_the_backrest_walks_around_the_bench() {
        // The bench (22,23) faces the fountain (`ne`, -y): its backrest is
        // on the south side. From the south, the walk goes around and ends
        // on a side tile, so the slide onto the seat never crosses the
        // backrest (Designer, PR #126 @ 87d3c7a).
        let sides = [tile(21, 23), tile(23, 23)];
        for from in [tile(22, 25), tile(22, 24), tile(21, 24), tile(23, 24)] {
            let stand = sit_stand(plaza(), from, BENCH);
            assert!(sides.contains(&stand), "from {from:?}: {stand:?}");
            // The path is the one the server plans for that tile.
            let Click::Sit { path, .. } = plan_tap(plaza(), from, from, Some(BENCH), &[], None)
            else {
                unreachable!();
            };
            assert_eq!(path, walk_path(plaza(), from, stand, MAX_PATH).unwrap());
        }
        // A bench facing the camera (`sw`, +y) has its backrest north:
        // from the north the walk goes around too.
        let bench = tile(22, 16);
        assert_eq!(
            plaza().seat_at(bench).map(|s| s.facing),
            Some(SeatFacing::Sw)
        );
        for from in [tile(22, 14), tile(22, 15)] {
            let stand = sit_stand(plaza(), from, bench);
            assert!(
                [tile(21, 16), tile(23, 16)].contains(&stand),
                "from {from:?}: {stand:?}"
            );
        }
    }

    #[test]
    fn sit_from_the_front_or_side_is_unchanged() {
        // From the front: the front tile; from the side: the side tile;
        // already next to it on a front diagonal: no walk at all.
        assert_eq!(sit_stand(plaza(), tile(22, 21), BENCH), tile(22, 22));
        assert_eq!(sit_stand(plaza(), tile(20, 23), BENCH), tile(21, 23));
        assert_eq!(sit_stand(plaza(), tile(24, 23), BENCH), tile(23, 23));
        for next_to in [tile(22, 22), tile(21, 23), tile(23, 23), SPAWN] {
            assert_eq!(
                plan_tap(plaza(), next_to, next_to, Some(BENCH), &[], None),
                Click::Sit {
                    path: vec![],
                    seat: BENCH
                },
                "{next_to:?}"
            );
        }
    }

    #[test]
    fn every_seat_can_be_reached_without_crossing_its_backrest() {
        // Each seat on every map keeps a walkable tile beside or in front
        // of it, so no seat becomes one you can never tap to sit on.
        for id in [
            lambdaria_shared::map::PLAZA,
            lambdaria_shared::map::STUDY_ROOM,
        ] {
            let map = lambdaria_shared::map::maps().get(id).unwrap();
            for seat in map.objects().iter().flat_map(|o| o.seats.iter()) {
                let ok = neighbours(seat.at).any(|n| map.is_walkable(n) && !behind(*seat, n));
                assert!(ok, "{id}: seat {:?}", seat.at);
            }
        }
    }

    // ---- Seen from above (M1.6 Task 7): keys follow the grid. ----

    const DOWN: Heading = Heading { dx: 0, dy: 1 };

    /// Keys with `keys` pressed, in that order.
    fn top_keys(keys: &[&str]) -> Keys {
        let mut held = Keys::default();
        for key in keys {
            held.press(Dir::from_key(key).unwrap(), false, 0.0);
        }
        held
    }

    /// A small test map: `.` is grass, `@` the spawn (grass too) and `W`
    /// a wall, one string per row.
    fn grid(rows: &[&str]) -> Map {
        let text = format!(
            "legend\n. grass\n@ grass spawn\nW wall\nmap\n{}\n",
            rows.join("\n")
        );
        Map::parse(&text).expect("a valid test map")
    }

    #[test]
    fn arrow_keys_map_to_grid_steps() {
        // Global Constraints: Up is (0, -1), Right (1, 0), Down (0, 1),
        // Left (-1, 0), for the arrows and WASD alike.
        let table = [
            ("ArrowUp", UP),
            ("ArrowRight", RIGHT),
            ("ArrowDown", DOWN),
            ("ArrowLeft", LEFT),
            ("w", UP),
            ("KeyD", RIGHT),
            ("s", DOWN),
            ("A", LEFT),
        ];
        for (key, heading) in table {
            assert_eq!(top_keys(&[key]).heading(), Some(heading), "{key}");
        }
        // On the plaza, one step left of the spawn onto the cobbles is sent
        // as a straight grid step.
        assert_eq!(
            plan_step_sliding(plaza(), SPAWN, LEFT),
            KeyStep::Send(tile(20, 22))
        );
        assert_eq!(Keys::default().heading(), None, "nothing held yet");
    }

    #[test]
    fn two_keys_give_diagonal() {
        let table = [
            (["ArrowUp", "ArrowRight"], (1, -1)),
            (["ArrowRight", "ArrowDown"], (1, 1)),
            (["ArrowDown", "ArrowLeft"], (-1, 1)),
            (["ArrowLeft", "ArrowUp"], (-1, -1)),
            (["w", "d"], (1, -1)),
            (["KeyA", "KeyS"], (-1, 1)),
        ];
        for (pair, step) in table {
            for order in [pair, [pair[1], pair[0]]] {
                let heading = top_keys(&order).heading();
                assert_eq!(heading.map(Heading::step), Some(step), "{order:?}");
            }
        }
        // Letting go of one key of the pair walks straight again.
        let mut keys = top_keys(&["ArrowUp", "ArrowRight"]);
        keys.release(Dir::Up);
        assert_eq!(keys.heading(), Some(RIGHT));
    }

    #[test]
    fn keys_pressed_together_start_diagonal() {
        // Up, then Right 15 ms later: the first step waits out the grace
        // and walks the diagonal both make.
        let mut keys = Keys::default();
        keys.press(Dir::Up, false, 1000.0);
        assert_eq!(keys.due(1000.0, f64::NEG_INFINITY), None, "grace");
        keys.press(Dir::Right, false, 1015.0);
        let up_right = Heading::new(1, -1).unwrap();
        assert_eq!(
            keys.due(1000.0 + KEY_GRACE_MS, f64::NEG_INFINITY),
            Some((up_right, 1000.0 + KEY_GRACE_MS))
        );
        // Then the held pair walks on at walking speed.
        let next = 1000.0 + KEY_GRACE_MS + STEP_MS;
        assert_eq!(keys.due(next, next), Some((up_right, next)));
    }

    #[test]
    fn quick_tap_still_steps_once() {
        // Pressed and let go within the grace: one step, a frame later.
        let mut keys = Keys::default();
        keys.press(Dir::Left, false, 0.0);
        keys.release(Dir::Left);
        assert_eq!(keys.due(16.0, f64::NEG_INFINITY), None, "grace");
        assert_eq!(
            keys.due(48.0, f64::NEG_INFINITY),
            Some((LEFT, KEY_GRACE_MS))
        );
        assert_eq!(keys.due(500.0, f64::NEG_INFINITY), None, "only once");
        // A tap during a long click walk does not step when it ends.
        let mut keys = Keys::default();
        keys.press(Dir::Left, false, 0.0);
        keys.release(Dir::Left);
        assert_eq!(keys.due(48.0, 2000.0), None, "still walking");
        assert_eq!(keys.due(2010.0, 2000.0), None, "let go long ago");
    }

    #[test]
    fn key_tapped_while_walking_does_not_step_after_release() {
        // Walking right, Up tapped and both let go within one step: you
        // stop, with no step up afterwards.
        let mut keys = Keys::default();
        keys.press(Dir::Right, false, 0.0);
        assert_eq!(
            keys.due(40.0, f64::NEG_INFINITY),
            Some((RIGHT, KEY_GRACE_MS))
        );
        keys.press(Dir::Up, false, 100.0);
        keys.release(Dir::Up);
        keys.release(Dir::Right);
        for now in [291.0, 300.0, 400.0, 1000.0] {
            assert_eq!(keys.due(now, f64::NEG_INFINITY), None, "at {now}");
        }
    }

    #[test]
    fn opposite_keys_cancel() {
        assert_eq!(top_keys(&["ArrowLeft", "ArrowRight"]).heading(), None);
        assert_eq!(top_keys(&["w", "s"]).heading(), None);
        let mut keys = top_keys(&["ArrowLeft", "ArrowRight"]);
        assert_eq!(keys.due(0.0, f64::NEG_INFINITY), None, "standing still");
        // A third key walks its own way; the cancelled pair adds nothing.
        keys.press(Dir::Up, false, 10.0);
        assert_eq!(keys.heading(), Some(UP));
        keys.press(Dir::Down, false, 20.0);
        assert_eq!(keys.heading(), None, "all four cancel out");
        // Letting go of one side walks the other.
        keys.release(Dir::Left);
        assert_eq!(keys.heading(), Some(RIGHT));
    }

    #[test]
    fn blocked_diagonal_slides_along_free_axis() {
        let up_right = Heading::new(1, -1).unwrap();
        // A wall along the top: up-right slides right along it.
        let map = grid(&["WWWW", ".@..", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Send(tile(2, 1))
        );
        // A wall on the right: down-right slides down along it.
        let map = grid(&["....", ".@W.", "..W."]);
        let down_right = Heading::new(1, 1).unwrap();
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), down_right),
            KeyStep::Send(tile(1, 2))
        );
        // Only the diagonal tile is blocked and both sides are free: the
        // horizontal axis goes first, as in the reference.
        let map = grid(&["..W.", ".@..", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Send(tile(2, 1))
        );
        // The map's top edge counts as a wall.
        let map = grid(&[".@..", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 0), up_right),
            KeyStep::Send(tile(2, 0))
        );
        // A free diagonal is walked as a diagonal, never slid.
        let map = grid(&["....", ".@..", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Send(tile(2, 0))
        );
        // The straight check alone would not slide.
        let map = grid(&["WWWW", ".@..", "...."]);
        assert_eq!(
            plan_step(&map, tile(1, 1), up_right),
            KeyStep::Face(up_right)
        );
    }

    #[test]
    fn corner_cutting_diagonal_slides() {
        // The diagonal tile is free, but the wall beside it would be cut
        // at its corner (spec 6.4): slide along the other, free axis.
        let up_right = Heading::new(1, -1).unwrap();
        let map = grid(&["....", ".@W.", "...."]);
        assert!(map.is_walkable(tile(2, 0)), "the diagonal tile is free");
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Send(tile(1, 0))
        );
        let map = grid(&[".W..", ".@..", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Send(tile(2, 1))
        );
        // On the plaza: past the corner of the bench right of (21, 23),
        // down-right slides down instead of stopping.
        let down_right = Heading::new(1, 1).unwrap();
        assert_eq!(
            plan_step_sliding(plaza(), tile(21, 23), down_right),
            KeyStep::Send(tile(21, 24))
        );
    }

    #[test]
    fn fully_blocked_diagonal_only_faces() {
        let up_right = Heading::new(1, -1).unwrap();
        let map = grid(&["WWWW", ".@W.", "...."]);
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), up_right),
            KeyStep::Face(up_right),
            "both axes blocked: turn, send nothing"
        );
        // A straight step into a wall only faces it too.
        assert_eq!(
            plan_step_sliding(&map, tile(1, 1), RIGHT),
            KeyStep::Face(RIGHT)
        );
        // The world turns the player to the three-quarter facing.
        let mut world = crate::world::World::new();
        world.apply(you_at(tile(1, 1)), 0.0);
        world.face(up_right.step(), 0.0);
        let you = &world.drawn(10.0)[0];
        assert_eq!(you.act.heading, TopHeading::BackRight);
        assert!(!world.tick(10.0), "no walk: only a turn");
    }

    /// A `Welcome` with only you (id 1) on `at`.
    fn you_at(at: TilePos) -> lambdaria_shared::protocol::ServerMsg {
        use lambdaria_shared::protocol::{Look, PlayerView, RoomKind, RoomName, ServerMsg};
        ServerMsg::Welcome {
            you: PlayerId(1),
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: lambdaria_shared::Lang::En,
                place: None,
            },
            players: vec![PlayerView {
                id: PlayerId(1),
                name: "You".into(),
                look: Look {
                    hair: 0,
                    hair_color: 0,
                    skin: 0,
                    shirt: 0,
                    cap: false,
                    glasses: false,
                    beard: false,
                },
                pos: at,
                seat: None,
                studying: None,
            }],
        }
    }

    #[test]
    fn tap_on_roof_targets_floor_tile() {
        let map = plaza();
        // A building whose roof rises above its footprint, and a column
        // where the floor tile just above the footprint is walkable.
        let (building, under) = map
            .objects()
            .iter()
            .filter(|o| o.kind.name().starts_with("building") && o.height_px > 0 && o.origin.y > 0)
            .find_map(|o| {
                (o.origin.x..o.origin.x + o.width)
                    .map(|x| tile(x, o.origin.y - 1))
                    .find(|&t| map.is_walkable(t))
                    .map(|t| (o, t))
            })
            .expect("a building with grass above its footprint");
        // A world pixel halfway up the roof's rise above the footprint,
        // in the middle of that floor tile's width: the roof covers it on
        // screen.
        let top = i32::from(building.origin.y) * TILE;
        let rise = i32::from(building.height_px);
        let (wx, wy) = (i32::from(under.x) * TILE + 16, top - (rise + 1) / 2);
        assert!((top - rise..top).contains(&wy), "inside the rise");
        // The camera on the building, desktop and phone zooms.
        for (screen, zoom) in [((1000, 800), 2), ((1170, 2532), 3)] {
            let cam = Camera::follow(
                (f64::from(wx), f64::from(wy)),
                (map.width(), map.height()),
                screen,
                zoom,
            );
            let (sx, sy) = crate::render::topdown::world_to_screen((wx, wy), (cam.x, cam.y), zoom);
            // Every screen pixel of that world pixel maps to the floor
            // tile under it, never to the building.
            for (dx, dy) in [(0, 0), (zoom - 1, zoom - 1)] {
                let at = cam.screen_to_tile(sx + dx, sy + dy);
                assert_eq!(at, Some(under), "zoom {zoom}");
            }
            assert_eq!(
                cam.screen_to_cell(sx, sy),
                (i32::from(under.x), i32::from(under.y))
            );
        }
        assert!(!building.covers(under), "not the building's footprint");
        let Click::Go(path) = plan_tap(map, SPAWN, SPAWN, Some(under), &[], None) else {
            panic!("a walk to the covered tile");
        };
        assert_eq!(path, walk_path(map, SPAWN, under, MAX_PATH).unwrap());
        // A tap on a player there still opens the card, not a walk.
        let hit = PlayerHit {
            id: PlayerId(3),
            you: false,
            ground: 100,
            rect: Rect {
                x: 90,
                y: 40,
                w: 28,
                h: 60,
            },
        };
        assert_eq!(tap_at(100, 50, &[hit]), Tap::Card(PlayerId(3)));
    }
}
