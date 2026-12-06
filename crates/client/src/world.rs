//! The client's view of the room: who is here, where each player is at any
//! moment, which way they face, what they do (walk, sit, wave, dance, blink),
//! how faded in they are, what each one just said (a speech bubble,
//! unless you do not hear them: `ServerMsg::Hidden`), and who is typing
//! (three dots in a bubble, `ServerMsg::Typing`).
//!
//! The server is the judge: everything here comes from its messages. The
//! client animates between the tiles the server sent; the one exception is
//! your own player, who starts walking a click or a key step at once (local
//! prediction, see `input.rs`) and is put right by the server's answer.
//!
//! Pure logic, no browser APIs: time comes in as `now_ms` (milliseconds,
//! as `performance.now()` gives them), so the tests need no clock.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use lambdaria_shared::path::{steps_walked, tile_after};
use lambdaria_shared::protocol::{
    Gesture, Look, MAX_NAME_CHARS, MAX_PATH, MessageId, PlayerId, PlayerView, Seat, ServerMsg,
    TilePos,
};

use crate::input::{Prediction, Reconcile};
use crate::render::bubble_layout::lifetime_ms;
use crate::render::sprite::{self, Arm, Facing, Pose};
use crate::render::topdown::TILE;
use crate::render::topdown::sprite::{self as top, Act, Heading};
use crate::typing::DOTS_MS;

/// Walking speed: every walk moves at a constant 4 tiles per second, the
/// same constant the server counts with.
pub use lambdaria_shared::protocol::TILES_PER_SEC;

/// How long each walk frame shows, in milliseconds. The reference's walk
/// cycle, about two tiles per four frames at walking speed.
pub const FRAME_MS: f64 = 130.0;

/// How long a player takes to fade in on `Joined`, or out on `Left`.
pub const FADE_MS: f64 = 250.0;

/// On a `Corrected`, how far from the server's position your player may be
/// drawn and still walk back to it, in tiles; farther, it snaps there.
///
/// A refused key step leaves you at most one tile off (the step you
/// predicted), plus up to half a tile for the server's early-step slack
/// and frame timing. More than that means client and server disagree
/// about where you are (out of sync), and walking back in a straight line
/// could cut through walls, so you are put there at once.
pub const SNAP_TILES: f64 = 1.5;

/// A walk that starts no later than this after the last one ended (or
/// while it is still going) carries on its walk cycle: a held key's steps
/// join up exactly, so the legs never restart from the first frame.
const CHAIN_SLACK_MS: f64 = 1.0;

/// A position in tiles; fractional while walking between two tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    /// How far `to` is, in steps: the larger of the two distances, since a
    /// diagonal step covers one tile on each axis in the time of a straight
    /// one (spec 6.4). Walks are timed by it, so a diagonal tile takes as
    /// long as a straight one, as on the server.
    fn distance(self, to: Point) -> f64 {
        (to.x - self.x).abs().max((to.y - self.y).abs())
    }

    /// The point a fraction `t` of the way to `to`.
    fn lerp(self, to: Point, t: f64) -> Point {
        Point {
            x: self.x + (to.x - self.x) * t,
            y: self.y + (to.y - self.y) * t,
        }
    }
}

// Book ch. 10 (the `From` trait): lets a tile turn into a point with
// `Point::from(tile)` or `tile.into()`.
impl From<TilePos> for Point {
    fn from(t: TilePos) -> Point {
        Point {
            x: f64::from(t.x),
            y: f64::from(t.y),
        }
    }
}

/// tan(22.5°): a move whose smaller part is under this share of its larger
/// part is closer to straight than to diagonal.
const TAN_22_5: f64 = 0.414_213_56;

/// The grid step a move from `from` to `to` is, in eight directions: each
/// takes the 45° around it, and `(0, 0)` is no move. Path segments are
/// straight or diagonal, but the first one may start between tiles (a
/// re-route), a little off the grid lines.
fn step_between(from: Point, to: Point) -> (i32, i32) {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    // An axis counts only if it is a big enough part of the move.
    let along = |d: f64, other: f64| {
        if d.abs() > other.abs() * TAN_22_5 {
            d.signum() as i32
        } else {
            0
        }
    };
    (along(dx, dy), along(dy, dx))
}

/// Which way a player faces, in both views: the isometric facing (four
/// tile diagonals) and the top-down heading (eight facings, spec 11). Both
/// turn with every grid step; each renderer reads its own.
// Book ch. 5 (structs): two values that always change together, kept in
// one small `Copy` struct so no code path can turn one and forget the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Facings {
    pub iso: Facing,
    pub top: Heading,
}

impl Facings {
    /// Both facings after a grid step of `dx`, `dy`.
    fn after_step(self, dx: i32, dy: i32) -> Facings {
        Facings {
            iso: self.iso.after_step(dx, dy),
            top: self.top.after_step(dx, dy),
        }
    }

    /// Facing a seat's way.
    fn seated(f: lambdaria_shared::map::Facing) -> Facings {
        Facings {
            iso: f.into(),
            top: f.into(),
        }
    }
}

/// A walk in progress: from a start point through the tiles of a `Walk`,
/// at `TILES_PER_SEC`.
#[derive(Debug, Clone, PartialEq)]
struct Walk {
    /// The first point is where the walk starts (maybe between two tiles);
    /// the rest are the tiles of the path.
    points: Vec<Point>,
    start_ms: f64,
    /// The facing when the walk starts: each segment turns from the one
    /// before (spec 6.4).
    facing: Facings,
    /// The tile the path was planned from, and the path: what the server
    /// counts steps along to know the tile you are on (ADR 011).
    from: TilePos,
    path: Vec<TilePos>,
    /// When the walk cycle (the legs' four frames) started: the start of
    /// this walk, or of the walk it carries on (`CHAIN_SLACK_MS`).
    cycle_ms: f64,
}

impl Walk {
    fn new(start: Point, from: TilePos, path: &[TilePos], start_ms: f64, facing: Facings) -> Walk {
        // Book ch. 13 (iterators): `once` puts the start in front, `chain`
        // adds the path tiles turned into points by `map`.
        let points = std::iter::once(start)
            .chain(path.iter().map(|&t| Point::from(t)))
            .collect();
        Walk {
            points,
            start_ms,
            facing,
            from,
            path: path.to_vec(),
            cycle_ms: start_ms,
        }
    }

    /// The tile the walk is on at `now_ms` by the server's rule: whole
    /// steps along the path at walking speed (`path::tile_after`).
    fn tile(&self, now_ms: f64) -> TilePos {
        let steps = steps_walked((now_ms - self.start_ms) / 1000.0);
        tile_after(self.from, &self.path, steps)
    }

    /// When the walk reaches its last point.
    fn end_ms(&self) -> f64 {
        let len: f64 = self.points.windows(2).map(|s| s[0].distance(s[1])).sum();
        self.start_ms + len / TILES_PER_SEC * 1000.0
    }

    /// Tiles walked by `now_ms`.
    fn walked(&self, now_ms: f64) -> f64 {
        (now_ms - self.start_ms).max(0.0) / 1000.0 * TILES_PER_SEC
    }

    /// Where the walk is at `now_ms`, which way it faces there, and whether
    /// it has reached the end.
    fn at(&self, now_ms: f64) -> (Point, Facings, bool) {
        let mut left = self.walked(now_ms);
        let mut facing = self.facing;
        // Book ch. 13 (iterators): `windows(2)` gives each segment as a
        // pair of neighbouring points.
        for seg in self.points.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let (dx, dy) = step_between(a, b);
            facing = facing.after_step(dx, dy);
            let len = a.distance(b);
            if left < len {
                return (a.lerp(b, left / len), facing, false);
            }
            left -= len;
        }
        let end = self
            .points
            .last()
            .copied()
            .unwrap_or(Point { x: 0.0, y: 0.0 });
        (end, facing, true)
    }

    /// Where the walk is drawn at `now_ms` in the top-down view, in whole
    /// world pixels (the top-left corner of the tile-sized box).
    ///
    /// Spec 6.4: during a diagonal step both axes advance by the same
    /// number of pixels in the same frame. Rounding each axis on its own
    /// would not do that: at a half pixel, `round` goes up on one axis and
    /// down on the other when they move in opposite directions. So the
    /// distance along the segment is rounded once, in whole pixels of its
    /// longer axis, and each axis takes its share of it.
    fn pixel_at(&self, now_ms: f64) -> (i32, i32) {
        let mut left = self.walked(now_ms);
        for seg in self.points.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            let len = a.distance(b);
            if left < len {
                let (pa, pb) = (to_pixels(a), to_pixels(b));
                let (dx, dy) = (pb.0 - pa.0, pb.1 - pa.1);
                let span = dx.abs().max(dy.abs());
                if span == 0 {
                    return pa;
                }
                // Whole pixels walked along the longer axis.
                let done = (left / len * f64::from(span)).round() as i32;
                // A diagonal has `|d| == span`, so both axes get exactly
                // `done` pixels; a slanted re-route gets its share.
                // Book ch. 13 (closures): `share` captures `done` and
                // `span` from this scope, so each axis is one short call.
                let share = |d: i32| (f64::from(d * done) / f64::from(span)).round() as i32;
                return (pa.0 + share(dx), pa.1 + share(dy));
            }
            left -= len;
        }
        self.points.last().copied().map_or((0, 0), to_pixels)
    }
}

/// A position in tiles as the whole world pixel of the top-down view it is
/// drawn at (the top-left corner of its tile-sized box).
fn to_pixels(p: Point) -> (i32, i32) {
    let tile = f64::from(TILE);
    ((p.x * tile).round() as i32, (p.y * tile).round() as i32)
}

/// Fading in after `Joined`, fully shown, or fading out after `Left`.
// Book ch. 6 (enums): each state carries only the data it needs; `Shown`
// needs none.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Fade {
    In { start_ms: f64 },
    Shown,
    Out { start_ms: f64, from: f64 },
}

/// One player in the room.
// Book ch. 5 (structs): the name and look are public for drawing; where the
// player stands is private and only read through methods that take the time.
#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    // Book ch. 15 (`Rc`): the name is shared with every `Drawn` made from
    // this player; cloning an `Rc` only counts one more owner, it copies
    // no text and allocates nothing, so drawing a frame never does.
    pub name: Rc<str>,
    pub look: Look,
    /// Where the player stands when not walking.
    rest: Point,
    /// The tile the player stands on or walks to: where the server has them.
    dest: TilePos,
    walk: Option<Walk>,
    facing: Facings,
    fade: Fade,
    /// The seat the server has the player on, if any.
    seat: Option<Seat>,
    /// The last gesture and when it began.
    gesture: Option<(Gesture, f64)>,
    /// Picks the moments this player blinks at.
    blink_seed: u32,
    /// The walk cycle's start and the end of the last walk, kept when a
    /// walk stops, so the next one can carry the cycle on.
    stride: Option<(f64, f64)>,
}

/// `name` cut to at most `MAX_NAME_CHARS` characters, the server's own
/// limit, so a bad server cannot make a name too wide to draw.
fn capped_name(mut name: String) -> String {
    // Book ch. 8 (strings): a `String` is UTF-8, where one character may
    // take several bytes. `char_indices` gives the byte where each character
    // starts, so `truncate` always cuts between characters, never inside one
    // (which would panic).
    if let Some((end, _)) = name.char_indices().nth(MAX_NAME_CHARS) {
        name.truncate(end);
    }
    name
}

impl Player {
    fn new(view: PlayerView, fade: Fade) -> Player {
        Player {
            name: Rc::from(capped_name(view.name)),
            look: view.look,
            rest: view.pos.into(),
            dest: view.pos,
            walk: None,
            // A seated player faces the seat's way.
            facing: view
                .seat
                .map_or(Facings::default(), |s| Facings::seated(s.facing)),
            fade,
            seat: view.seat,
            gesture: None,
            blink_seed: view.id.0,
            stride: None,
        }
    }

    /// Where the player is at `now_ms`.
    pub fn pos(&self, now_ms: f64) -> Point {
        match &self.walk {
            Some(walk) => walk.at(now_ms).0,
            None => self.rest,
        }
    }

    /// Where the player is drawn at `now_ms`: on the seat while seated.
    pub fn drawn_pos(&self, now_ms: f64) -> Point {
        match self.seat {
            Some(seat) => seat.at.into(),
            None => self.pos(now_ms),
        }
    }

    /// Where the player is drawn at `now_ms` in the top-down view, in
    /// whole world pixels: on the seat while seated, pixel-locked on a
    /// diagonal (`Walk::pixel_at`). The camera follows this same pixel.
    pub fn drawn_px(&self, now_ms: f64) -> (i32, i32) {
        match (self.seat, &self.walk) {
            (Some(seat), _) => to_pixels(seat.at.into()),
            (None, Some(walk)) => walk.pixel_at(now_ms),
            (None, None) => to_pixels(self.rest),
        }
    }

    /// The facing on the current segment; when the player stops, the last
    /// facing stays.
    pub fn facing(&self, now_ms: f64) -> Facing {
        self.facings(now_ms).iso
    }

    /// Both facings on the current segment.
    fn facings(&self, now_ms: f64) -> Facings {
        self.walk
            .as_ref()
            .map_or(self.facing, |walk| walk.at(now_ms).1)
    }

    /// What the top-down sprite shows at `now_ms`: the heading, the pose
    /// (walk frame, seated, wave or dance) and the blink.
    fn act(&self, now_ms: f64) -> Act {
        // The top-down legs count their frames from the walk cycle's
        // start, so chained key steps run through all four frames
        // (`CHAIN_SLACK_MS`); the isometric view keeps its own count.
        let walk_frame = match &self.walk {
            Some(walk) if self.walking(now_ms) => {
                Some((((now_ms - walk.cycle_ms).max(0.0) / FRAME_MS) as u64 % 4) as u8)
            }
            _ => None,
        };
        Act {
            heading: self.facings(now_ms).top,
            pose: top::pose_of(walk_frame, self.seat.is_some(), self.gesturing(now_ms)),
            blink: top::blinking(now_ms, self.blink_seed),
        }
    }

    fn walking(&self, now_ms: f64) -> bool {
        self.walk.as_ref().is_some_and(|walk| !walk.at(now_ms).2)
    }

    /// The walk frame: walking players cycle through the frames every
    /// `FRAME_MS`; a player standing still shows frame 0.
    #[cfg(test)]
    pub fn frame(&self, now_ms: f64) -> u8 {
        match self.pose(now_ms) {
            Pose::Walk(f) => f,
            Pose::Stand | Pose::Sit => 0,
        }
    }

    /// The legs' pose at `now_ms`: walking, seated or standing.
    fn pose(&self, now_ms: f64) -> Pose {
        // Book ch. 19 (match guards): `if` guards pick the arm only while
        // walking.
        match &self.walk {
            Some(walk) if self.walking(now_ms) => {
                Pose::walk(((now_ms - walk.start_ms).max(0.0) / FRAME_MS) as u64)
            }
            _ if self.seat.is_some() => Pose::Sit,
            _ => Pose::Stand,
        }
    }

    /// The gesture going on at `now_ms` and how long ago it began, if any.
    /// A wave lasts `WAVE_MS`; a dance goes on until the player walks
    /// (`start_walk` ends it) or sits.
    fn gesturing(&self, now_ms: f64) -> Option<(Gesture, f64)> {
        let (gesture, start_ms) = self.gesture?;
        let lasts = match gesture {
            Gesture::Wave => sprite::WAVE_MS,
            Gesture::Dance => f64::INFINITY,
        };
        let elapsed = now_ms - start_ms;
        (0.0..lasts)
            .contains(&elapsed)
            .then_some((gesture, elapsed))
    }

    /// What the sprite shows at `now_ms`: the pose, the arms, the facing
    /// and the bob. A walk shows the walk, a gesture shows while standing
    /// (a wave also while seated), otherwise the player stands or sits.
    fn looks(&self, now_ms: f64) -> (Pose, Arm, Facing, i32) {
        let pose = self.pose(now_ms);
        let facing = self.facing(now_ms);
        // Book ch. 19 (destructuring): a tuple of the pose and the gesture,
        // so each combination that matters gets its own arm.
        match (pose, self.gesturing(now_ms)) {
            (Pose::Walk(_), _) => (pose, Arm::Down, facing, sprite::bob(pose)),
            (Pose::Sit, Some((Gesture::Wave, t))) => (pose, sprite::wave_arm(t), facing, 0),
            (Pose::Stand, Some((Gesture::Wave, t))) => (pose, sprite::wave_arm(t), facing, 0),
            (Pose::Stand, Some((Gesture::Dance, t))) => sprite::dance_frame(t),
            _ => (pose, Arm::Down, facing, 0),
        }
    }

    /// How visible the player is, from 0 (gone) to 1.
    pub fn alpha(&self, now_ms: f64) -> f64 {
        let t = |start_ms: f64| ((now_ms - start_ms) / FADE_MS).clamp(0.0, 1.0);
        match self.fade {
            Fade::In { start_ms } => t(start_ms),
            Fade::Shown => 1.0,
            Fade::Out { start_ms, from } => from * (1.0 - t(start_ms)),
        }
    }

    fn fading(&self, now_ms: f64) -> bool {
        match self.fade {
            Fade::In { start_ms } | Fade::Out { start_ms, .. } => now_ms < start_ms + FADE_MS,
            Fade::Shown => false,
        }
    }

    fn gone(&self, now_ms: f64) -> bool {
        matches!(self.fade, Fade::Out { start_ms, .. } if now_ms >= start_ms + FADE_MS)
    }

    /// The tile the player is on at `now_ms`, by the server's rule: the
    /// tile of the walk they stand on or have just entered, or where they
    /// stand.
    fn tile(&self, now_ms: f64) -> TilePos {
        self.walk
            .as_ref()
            .map_or(self.dest, |walk| walk.tile(now_ms))
    }

    /// Starts walking `path` from wherever the player is drawn at `now_ms`.
    /// For counting steps, the walk starts from the tile the player is on.
    fn start_walk(&mut self, path: &[TilePos], now_ms: f64) {
        let from_tile = self.tile(now_ms);
        self.settle(now_ms);
        let start = self.rest;
        if let Some(&last) = path.last() {
            self.dest = last;
        }
        // Any move stands the player up and ends a gesture.
        self.seat = None;
        self.gesture = None;
        let mut walk = Walk::new(start, from_tile, path, now_ms, self.facing);
        // Book ch. 6 (if-let chains): bind the last stride and test it in
        // one condition.
        if let Some((cycle_ms, end_ms)) = self.stride
            && now_ms <= end_ms + CHAIN_SLACK_MS
        {
            walk.cycle_ms = cycle_ms;
        }
        self.walk = Some(walk);
    }

    /// Stands at `pos` at once, dropping any walk.
    fn snap_to(&mut self, pos: TilePos) {
        self.walk = None;
        self.stride = None;
        self.rest = pos.into();
        self.dest = pos;
    }

    /// Gets back to `pos`, where the server has you after refusing a move
    /// (`Corrected`). `pos` is not where you are now: it is the end of the
    /// walk the server keeps going, or the tile it has you standing on.
    ///
    /// - Your walk already ends at `pos`: it is the server's walk (or ends
    ///   where it does), so it goes on untouched, as the others see it.
    /// - You are drawn within `SNAP_TILES` of `pos`: walk straight back
    ///   to it from where you are drawn, at walking speed.
    /// - Farther: out of sync, so stand there at once.
    fn back_to(&mut self, pos: TilePos, now_ms: f64) {
        if self.dest == pos {
            return;
        }
        // `distance` is the Chebyshev distance, max(|dx|, |dy|), not the
        // straight-line one: with 8-direction movement a diagonal step is
        // one tile, so it counts the steps back. A tile one step away
        // diagonally is 1 here (not 1.41), and walks back like a straight
        // neighbour instead of snapping.
        if self.pos(now_ms).distance(pos.into()) > SNAP_TILES {
            self.snap_to(pos);
            return;
        }
        self.settle(now_ms);
        self.dest = pos;
        // The server already has you on `pos`, so the walk counts from
        // there: a click during it is planned from `pos`, as the server
        // plans it.
        self.walk = Some(Walk::new(self.rest, pos, &[pos], now_ms, self.facing));
    }

    /// Stops any walk where it is at `now_ms`, keeping the facing.
    fn settle(&mut self, now_ms: f64) {
        self.facing = self.facings(now_ms);
        self.rest = self.pos(now_ms);
        if let Some(walk) = self.walk.take() {
            self.stride = Some((walk.cycle_ms, walk.end_ms()));
        }
    }
}

/// One player as the scene draws it at a moment. It owns what it holds
/// (the name is a shared `Rc`), so the scene can keep a list of them from
/// frame to frame and refill it (`World::drawn_into`).
#[derive(Debug, Clone, PartialEq)]
pub struct Drawn {
    pub id: PlayerId,
    pub name: Rc<str>,
    pub look: Look,
    /// Where the player is drawn: on the seat while seated.
    pub pos: Point,
    /// The same in whole world pixels of the top-down view
    /// (`Player::drawn_px`).
    pub px: (i32, i32),
    pub facing: Facing,
    pub pose: Pose,
    pub arm: Arm,
    /// How far the body moves down (negative is up): the walk's bob or
    /// the dance's hop.
    pub bob: i32,
    pub blink: bool,
    /// What the top-down sprite shows (M1.6, `?view=topdown`).
    pub act: Act,
    /// The seat, while seated.
    pub seat: Option<Seat>,
    /// This client's own player.
    pub you: bool,
    pub alpha: f64,
    /// You do not hear this player (`ServerMsg::Hidden`): their name pill
    /// is dimmed (M2 Task 17).
    pub hidden: bool,
}

/// A line a player said, shown as a speech bubble over their name until
/// `until_ms`.
#[derive(Debug, Clone, PartialEq)]
pub struct Saying {
    /// The message's id: the bubble's picture is drawn once per message.
    pub msg: MessageId,
    pub text: Rc<str>,
    pub start_ms: f64,
    pub until_ms: f64,
}

/// Everyone in the room, as the client sees it.
#[derive(Debug, Default)]
pub struct World {
    // Book ch. 8 (HashMap): players by id. `PlayerId` derives `Hash` and
    // `Eq`, so it can be a key; finding a player is one lookup.
    players: HashMap<PlayerId, Player>,
    /// This client's own player, once the server has said who that is.
    you: Option<PlayerId>,
    /// Your moves sent but not yet answered by the server.
    prediction: Prediction,
    /// The last line each player said, while its bubble lasts.
    said: HashMap<PlayerId, Saying>,
    // Book ch. 8 (hash sets): the players you do not hear, as the server
    // last listed them; asking whether one is in it is one lookup.
    /// The players you muted or blocked, or who blocked you.
    hidden: HashSet<PlayerId>,
    /// Who is typing, and until when their dots last (ms).
    typing: HashMap<PlayerId, f64>,
}

impl World {
    pub fn new() -> World {
        World::default()
    }

    /// Applies one server message at `now_ms`. Messages that are not about
    /// the room change nothing.
    pub fn apply(&mut self, msg: ServerMsg, now_ms: f64) {
        match msg {
            // A full snapshot: whoever was here before is dropped, so a
            // reconnect leaves no ghosts behind.
            ServerMsg::Welcome { you, players, .. } => {
                self.you = Some(you);
                self.prediction.reset();
                // A new room: no bubbles from the last one. The server
                // sends this room's hidden list right after.
                self.said.clear();
                self.typing.clear();
                self.hidden.clear();
                // Book ch. 13 (iterators): each view becomes an `(id,
                // player)` pair, and `collect` builds the map from them.
                self.players = players
                    .into_iter()
                    .map(|view| (view.id, Player::new(view, Fade::Shown)))
                    .collect();
            }
            ServerMsg::Joined { player } => {
                let id = player.id;
                self.players
                    .insert(id, Player::new(player, Fade::In { start_ms: now_ms }));
            }
            ServerMsg::Left { id } => {
                self.said.remove(&id);
                self.typing.remove(&id);
                if let Some(p) = self.players.get_mut(&id)
                    && !matches!(p.fade, Fade::Out { .. })
                {
                    let from = p.alpha(now_ms);
                    p.fade = Fade::Out {
                        start_ms: now_ms,
                        from,
                    };
                }
            }
            // The server never sends more than `MAX_PATH` tiles; a longer
            // path is cut there rather than walked to the end.
            ServerMsg::Walk { id, mut path } if Some(id) == self.you => {
                path.truncate(MAX_PATH);
                let decision = self.prediction.on_walk(path);
                self.reconcile(decision, now_ms);
            }
            ServerMsg::Walk { id, mut path } => {
                path.truncate(MAX_PATH);
                if let Some(p) = self.players.get_mut(&id)
                    && !path.is_empty()
                {
                    p.start_walk(&path, now_ms);
                }
            }
            // The server refused a move: get back to where it has you, as
            // of step `seq`, and forget every predicted step (ADR 011).
            ServerMsg::Corrected { pos, .. } => {
                let decision = self.prediction.on_corrected(pos);
                self.reconcile(decision, now_ms);
            }
            ServerMsg::Hello { .. } | ServerMsg::Pong { .. } | ServerMsg::Error { .. } => {}
            // A line in the room: a bubble over the speaker, replacing
            // their last one. The chat panel keeps the lines themselves
            // (`chat_log.rs`). The server already leaves out the players
            // you do not hear; the check here only covers a `Said` that
            // crossed a fresh `Hidden` on the way.
            ServerMsg::Said { id, msg, text, .. } => {
                // The line replaces the dots: the text pops in.
                self.typing.remove(&id);
                if self.players.contains_key(&id) && !self.hidden.contains(&id) {
                    let until_ms = now_ms + lifetime_ms(&text);
                    let saying = Saying {
                        msg,
                        text: Rc::from(text),
                        start_ms: now_ms,
                        until_ms,
                    };
                    self.said.insert(id, saying);
                }
            }
            // Book ch. 13 (iterators): `collect` builds the set straight
            // from the list; `retain` then drops the bubbles of everyone
            // in it.
            ServerMsg::Hidden { ids } => {
                self.hidden = ids.into_iter().collect();
                let hidden = &self.hidden;
                self.said.retain(|id, _| !hidden.contains(id));
                self.typing.retain(|id, _| !hidden.contains(id));
            }
            // Three dots over the typist, for `DOTS_MS` from the last
            // `Typing`; as for `Said`, never for a player you do not hear.
            ServerMsg::Typing { player } => self.start_typing(player, now_ms),
            // The chat's access and refusals are the chat panel's; the
            // hidden players' dimmed pills come from `hidden` (`drawn_into`).
            ServerMsg::ChatAccess { .. } | ServerMsg::ChatRefused { .. } | ServerMsg::Reported => {}
            // Seats and gestures (ADR 020). The snapshot already seats
            // players; `Session::on_text` hands these three over once the
            // input for them arrives (M1.5 Task 9).
            ServerMsg::Sat { id, seat } => {
                if let Some(p) = self.players.get_mut(&id) {
                    p.settle(now_ms);
                    p.seat = Some(seat);
                    p.facing = Facings::seated(seat.facing);
                    p.gesture = None;
                }
            }
            ServerMsg::Stood { id } => {
                if let Some(p) = self.players.get_mut(&id) {
                    p.seat = None;
                }
            }
            ServerMsg::Gesture { id, gesture } => {
                if let Some(p) = self.players.get_mut(&id) {
                    p.gesture = Some((gesture, now_ms));
                }
            }
        }
    }

    /// Carries out a reconcile decision on your own player.
    fn reconcile(&mut self, decision: Reconcile, now_ms: f64) {
        let Some(p) = self.you.and_then(|id| self.players.get_mut(&id)) else {
            return;
        };
        // Book ch. 6 (match): each decision is one arm; `Keep` does nothing,
        // so a matching answer causes no restart and no jitter.
        match decision {
            Reconcile::Keep => {}
            Reconcile::SnapToPath(path) => {
                if !path.is_empty() {
                    p.start_walk(&path, now_ms);
                }
            }
            Reconcile::BackTo(pos) => p.back_to(pos, now_ms),
        }
    }

    /// Your own move, walked before the server answers (local prediction).
    /// The walk starts at `start_ms`, which may be a little before now so a
    /// held key's steps join up exactly; the server should answer with a
    /// `Walk` of exactly `path`.
    pub fn predict(&mut self, path: Vec<TilePos>, start_ms: f64) {
        let Some(p) = self.you.and_then(|id| self.players.get_mut(&id)) else {
            return;
        };
        if path.is_empty() {
            return;
        }
        p.start_walk(&path, start_ms);
        self.prediction.expect(path);
    }

    /// Turns your player as a grid step of `(dx, dy)` would, for a key
    /// towards a wall. Only while standing still: a walk keeps facing where
    /// it goes.
    pub fn face(&mut self, (dx, dy): (i32, i32), now_ms: f64) {
        if let Some(p) = self.you.and_then(|id| self.players.get_mut(&id))
            && !p.walking(now_ms)
        {
            p.settle(now_ms);
            p.facing = p.facing.after_step(dx, dy);
        }
    }

    /// The tile you stand on or walk to, where the server has you once it
    /// accepts your moves; `None` before `Welcome`.
    pub fn your_dest(&self) -> Option<TilePos> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.dest)
    }

    /// The tile you are on at `now_ms` by the server's rule (see
    /// `path::tile_after`): a click mid-walk is planned from here, as the
    /// server will plan it. `None` before `Welcome`.
    pub fn your_tile(&self, now_ms: f64) -> Option<TilePos> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.tile(now_ms))
    }

    /// When your current walk ends, in ms; minus infinity when you stand.
    pub fn your_walk_end(&self) -> f64 {
        self.you
            .and_then(|id| self.players.get(&id))
            .and_then(|p| p.walk.as_ref())
            .map_or(f64::NEG_INFINITY, Walk::end_ms)
    }

    /// Finishes walks that have ended and removes players whose fade out is
    /// over. Returns whether anything still moves or fades, so the scene
    /// knows whether to draw another frame.
    pub fn tick(&mut self, now_ms: f64) -> bool {
        // Book ch. 13 (closures): `retain` keeps the players for which the
        // closure returns `true`.
        self.players.retain(|_, p| !p.gone(now_ms));
        self.said.retain(|_, s| s.until_ms > now_ms);
        self.typing.retain(|_, &mut until| until > now_ms);
        let mut busy = false;
        for p in self.players.values_mut() {
            if p.walk.is_some() && !p.walking(now_ms) {
                p.settle(now_ms);
            }
            busy |= p.walking(now_ms) || p.fading(now_ms) || p.gesturing(now_ms).is_some();
        }
        busy
    }

    /// `id` is typing at `now_ms`: their dots last `DOTS_MS` from now.
    fn start_typing(&mut self, id: PlayerId, now_ms: f64) {
        if self.players.contains_key(&id) && !self.hidden.contains(&id) {
            self.typing.insert(id, now_ms + DOTS_MS);
        }
    }

    /// Your own dots, shown at once while you type (the server sends your
    /// `Typing` to the others only): on when a `ChatTyping` goes out, off
    /// when you send the line or clear the field.
    pub fn set_you_typing(&mut self, on: bool, now_ms: f64) {
        let Some(you) = self.you else {
            return;
        };
        if on {
            self.start_typing(you, now_ms);
        } else {
            self.typing.remove(&you);
        }
    }

    /// Whether `id` shows typing dots at `now_ms`.
    pub fn typing(&self, id: PlayerId, now_ms: f64) -> bool {
        self.typing.get(&id).is_some_and(|&until| now_ms < until)
    }

    /// Whether `id`'s dots are still kept (drawn or not).
    pub fn types(&self, id: PlayerId) -> bool {
        self.typing.contains_key(&id)
    }

    /// The line `id` is saying at `now_ms`, while its bubble lasts.
    pub fn saying(&self, id: PlayerId, now_ms: f64) -> Option<&Saying> {
        self.said.get(&id).filter(|s| now_ms < s.until_ms)
    }

    /// Whether message `msg` is still on someone's bubble.
    pub fn says(&self, msg: MessageId) -> bool {
        self.said.values().any(|s| s.msg == msg)
    }

    /// Whether anyone has a bubble up, with a line or typing dots.
    pub fn anyone_saying(&self) -> bool {
        !self.said.is_empty() || !self.typing.is_empty()
    }

    /// One player, for the tests.
    #[cfg(test)]
    pub fn get(&self, id: PlayerId) -> Option<&Player> {
        self.players.get(&id)
    }

    /// Your gesture going on at `now_ms`, and how long ago it began.
    pub fn your_gesture(&self, now_ms: f64) -> Option<(Gesture, f64)> {
        self.you
            .and_then(|id| self.players.get(&id))
            .and_then(|p| p.gesturing(now_ms))
    }

    /// The seat the server has you on, if any.
    pub fn your_seat(&self) -> Option<Seat> {
        self.you
            .and_then(|id| self.players.get(&id))
            .and_then(|p| p.seat)
    }

    /// The seats other players sit on, so a tap on one is refused at once.
    pub fn seats_taken(&self) -> Vec<TilePos> {
        // Book ch. 13 (iterators): `filter_map` skips you and everyone
        // standing, and keeps the seat tile of the others.
        self.players
            .iter()
            .filter(|(id, _)| Some(**id) != self.you)
            .filter_map(|(_, p)| p.seat.map(|s| s.at))
            .collect()
    }

    /// Your own player's id; `None` before `Welcome`.
    pub fn you(&self) -> Option<PlayerId> {
        self.you
    }

    /// Where this client's player is drawn at `now_ms`, once known.
    pub fn your_pos(&self, now_ms: f64) -> Option<Point> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.drawn_pos(now_ms))
    }

    /// Where this client's player is drawn at `now_ms` in the top-down
    /// view, in whole world pixels: the point the camera follows.
    pub fn your_px(&self, now_ms: f64) -> Option<(i32, i32)> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.drawn_px(now_ms))
    }

    /// Every visible player at `now_ms`, sorted back to front (by `y`), the
    /// order to draw them in, written into `out` in place of what it held.
    ///
    /// The scene calls this once a frame with the same `out`, and the
    /// minimap reads that same list: once `out` has room for everyone in
    /// the room, a frame allocates nothing here (board rows 27 and 87).
    pub fn drawn_into(&self, now_ms: f64, out: &mut Vec<Drawn>) {
        // Book ch. 8 (vectors): `clear` empties the vector but keeps its
        // memory, so `extend` refills the same buffer; it only grows when
        // more players are in view than ever before.
        out.clear();
        // Book ch. 13 (iterators): `map` builds each `Drawn` and `filter`
        // drops the faded-out ones, lazily, as `extend` pulls them.
        out.extend(
            self.players
                .iter()
                .map(|(&id, p)| {
                    let (pose, arm, facing, bob) = p.looks(now_ms);
                    Drawn {
                        id,
                        name: Rc::clone(&p.name),
                        look: p.look,
                        pos: p.drawn_pos(now_ms),
                        px: p.drawn_px(now_ms),
                        facing,
                        pose,
                        arm,
                        bob,
                        blink: sprite::blinking(now_ms, p.blink_seed),
                        act: p.act(now_ms),
                        seat: p.seat,
                        you: Some(id) == self.you,
                        alpha: p.alpha(now_ms),
                        hidden: self.hidden.contains(&id),
                    }
                })
                .filter(|d| d.alpha > 0.0),
        );
        // Book ch. 13 (closures): the sort key is a closure. `total_cmp`
        // orders `f64`s, and the id breaks ties so the order never flickers.
        // `sort_unstable_by` sorts in place without the extra buffer a
        // stable sort allocates; with the id deciding ties, no two players
        // compare equal, so stability would change nothing.
        out.sort_unstable_by(|a, b| a.pos.y.total_cmp(&b.pos.y).then(a.id.cmp(&b.id)));
    }

    /// `drawn_into` into a new vector, for the tests.
    #[cfg(test)]
    pub fn drawn(&self, now_ms: f64) -> Vec<Drawn> {
        let mut out = Vec::new();
        self.drawn_into(now_ms, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{RoomKind, RoomName};

    use super::*;
    use crate::render::topdown::sprite::Pose as TopPose;

    const ANA: PlayerId = PlayerId(7);
    const BIA: PlayerId = PlayerId(8);

    fn tile(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    fn view(id: PlayerId, pos: TilePos) -> PlayerView {
        PlayerView {
            id,
            name: format!("Guest {}", id.0),
            look: Look {
                hair: 0,
                hair_color: 0,
                skin: 0,
                shirt: 0,
                cap: false,
                glasses: false,
                beard: false,
            },
            pos,
            seat: None,
        }
    }

    fn welcome(players: Vec<PlayerView>) -> ServerMsg {
        ServerMsg::Welcome {
            you: ANA,
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
                lang: lambdaria_shared::Lang::Pt,
            },
            players,
        }
    }

    /// A room with Ana at (10, 10).
    fn room() -> World {
        let mut w = World::new();
        w.apply(welcome(vec![view(ANA, tile(10, 10))]), 0.0);
        w
    }

    fn walk(w: &mut World, path: &[TilePos], now_ms: f64) {
        let msg = ServerMsg::Walk {
            id: ANA,
            path: path.to_vec(),
        };
        w.apply(msg, now_ms);
    }

    fn pos(w: &World, now_ms: f64) -> Point {
        w.get(ANA).unwrap().pos(now_ms)
    }

    fn close(a: Point, b: Point) -> bool {
        (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
    }

    #[test]
    fn interpolates_along_path() {
        let mut w = room();
        walk(&mut w, &[tile(11, 10), tile(12, 10), tile(12, 11)], 1000.0);
        // 4 tiles per second: 250 ms per tile.
        assert!(close(pos(&w, 1000.0), Point { x: 10.0, y: 10.0 }));
        assert!(close(pos(&w, 1125.0), Point { x: 10.5, y: 10.0 }));
        assert!(close(pos(&w, 1250.0), Point { x: 11.0, y: 10.0 }));
        assert!(close(pos(&w, 1375.0), Point { x: 11.5, y: 10.0 }));
        // The third segment turns down.
        assert!(close(pos(&w, 1625.0), Point { x: 12.0, y: 10.5 }));
        // +x faces front-right; the turn to +y faces front-left.
        assert_eq!(w.get(ANA).unwrap().facing(1100.0), Facing::FrontRight);
        assert_eq!(w.get(ANA).unwrap().facing(1600.0), Facing::FrontLeft);
    }

    #[test]
    fn facing_from_diagonal_segment() {
        let mut w = room();
        // Grid steps (+1, +1), (+1, 0), (+1, -1), (-1, -1), (-1, +1): on
        // screen down, down-right, right, up and left.
        let path = [
            tile(11, 11),
            tile(12, 11),
            tile(13, 10),
            tile(12, 9),
            tile(11, 10),
        ];
        walk(&mut w, &path, 0.0);
        let facing = |now_ms: f64| w.get(ANA).unwrap().facing(now_ms);
        // Down keeps the start's right side; up turns to the back and keeps
        // it; left keeps the back (spec 6.4).
        assert_eq!(facing(100.0), Facing::FrontRight);
        assert_eq!(facing(350.0), Facing::FrontRight);
        assert_eq!(facing(600.0), Facing::FrontRight);
        assert_eq!(facing(850.0), Facing::BackRight);
        assert_eq!(facing(1100.0), Facing::BackLeft);
        assert_eq!(facing(10_000.0), Facing::BackLeft, "kept once stopped");
        // The top-down heading follows each step with its own facing,
        // the diagonals with the three-quarter ones (spec 11).
        let heading = |now_ms: f64| {
            let d = w.drawn(now_ms).into_iter().find(|d| d.id == ANA).unwrap();
            d.act.heading
        };
        assert_eq!(heading(100.0), Heading::FrontRight);
        assert_eq!(heading(350.0), Heading::Right);
        assert_eq!(heading(600.0), Heading::BackRight);
        assert_eq!(heading(850.0), Heading::BackLeft);
        assert_eq!(heading(1100.0), Heading::FrontLeft);
        assert_eq!(heading(10_000.0), Heading::FrontLeft, "kept once stopped");
        // A diagonal step takes as long as a straight one (spec 6.4): half
        // way after 125 ms, there after 250 ms.
        assert!(close(pos(&w, 125.0), Point { x: 10.5, y: 10.5 }));
        assert!(close(pos(&w, 250.0), Point { x: 11.0, y: 11.0 }));
        assert!(close(pos(&w, 1250.0), Point { x: 11.0, y: 10.0 }));
    }

    #[test]
    fn a_slightly_slanted_segment_faces_straight() {
        // A walk that starts between tiles (a re-route) has a first segment
        // a little off the grid lines; it still faces the main direction.
        let a = Point { x: 10.0, y: 10.0 };
        let b = |x: f64, y: f64| step_between(a, Point { x, y });
        assert_eq!(b(10.3, 11.0), (0, 1));
        assert_eq!(b(9.0, 9.7), (-1, 0));
        assert_eq!(b(10.8, 11.0), (1, 1));
        assert_eq!(b(10.0, 10.0), (0, 0));
    }

    #[test]
    fn finishes_at_destination() {
        let mut w = room();
        walk(&mut w, &[tile(10, 9), tile(10, 8)], 0.0);
        assert!(w.tick(400.0), "still walking");
        assert!(close(pos(&w, 500.0), Point { x: 10.0, y: 8.0 }));
        assert!(close(pos(&w, 9_000.0), Point { x: 10.0, y: 8.0 }));
        assert!(!w.tick(500.0), "nothing moves once there");
        let ana = w.get(ANA).unwrap();
        assert!(close(ana.pos(10_000.0), Point { x: 10.0, y: 8.0 }));
        // The facing stays the one of the last segment.
        assert_eq!(ana.facing(10_000.0), Facing::BackRight);
        assert_eq!(ana.frame(10_000.0), 0);
    }

    #[test]
    fn replacing_walk_starts_from_current_pos() {
        let mut w = room();
        walk(&mut w, &[tile(11, 10), tile(12, 10)], 0.0);
        // Halfway along the first segment, a new walk goes down.
        walk(&mut w, &[tile(10, 11)], 125.0);
        assert!(close(pos(&w, 125.0), Point { x: 10.5, y: 10.0 }), "no jump");
        // The segment from (10.5, 10) to (10, 11) is one step long (the
        // larger of its two distances), walked at the same speed.
        let len = 1.0;
        let mid = 125.0 + len / 2.0 * 250.0;
        assert!(close(pos(&w, mid), Point { x: 10.25, y: 10.5 }));
        assert!(close(
            pos(&w, 125.0 + len * 250.0),
            Point { x: 10.0, y: 11.0 }
        ));
    }

    #[test]
    fn frame_cycles_every_n_ms() {
        let mut w = room();
        let path: Vec<TilePos> = (11..30).map(|x| tile(x, 10)).collect();
        walk(&mut w, &path, 1000.0);
        let ana = w.get(ANA).unwrap();
        let frames: Vec<u8> = (0..9)
            .map(|i| ana.frame(1000.0 + f64::from(i) * FRAME_MS + 1.0))
            .collect();
        assert_eq!(frames, [0, 1, 2, 3, 0, 1, 2, 3, 0]);
        assert_eq!(ana.frame(1000.0 + FRAME_MS - 1.0), 0);
        // Standing still: the standing frame, however much time passes.
        let idle = room();
        assert_eq!(idle.get(ANA).unwrap().frame(1000.0 + FRAME_MS * 3.0), 0);
    }

    #[test]
    fn joined_fades_in() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(3, 4)),
            },
            1000.0,
        );
        let bia = w.get(BIA).unwrap();
        assert_eq!(bia.alpha(1000.0), 0.0);
        assert!((bia.alpha(1000.0 + FADE_MS / 2.0) - 0.5).abs() < 1e-9);
        assert_eq!(bia.alpha(1000.0 + FADE_MS), 1.0);
        assert!(w.tick(1100.0), "fading in is animating");
        assert!(!w.tick(1000.0 + FADE_MS));
        // The snapshot shows players already there at once.
        assert_eq!(w.get(ANA).unwrap().alpha(0.0), 1.0);
    }

    #[test]
    fn left_fades_out_then_is_removed() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(3, 4)),
            },
            0.0,
        );
        w.apply(ServerMsg::Left { id: BIA }, 1000.0);
        let bia = w.get(BIA).unwrap();
        assert_eq!(bia.alpha(1000.0), 1.0);
        assert!((bia.alpha(1000.0 + FADE_MS / 2.0) - 0.5).abs() < 1e-9);
        assert!(w.tick(1100.0), "still fading out");
        assert!(w.get(BIA).is_some());
        assert!(!w.tick(1000.0 + FADE_MS));
        assert!(w.get(BIA).is_none(), "removed after the fade");
        assert!(w.drawn(2000.0).iter().all(|d| d.id != BIA));
    }

    /// A reconnect brings a new snapshot: nobody from before stays.
    #[test]
    fn welcome_replaces_the_room() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(3, 4)),
            },
            0.0,
        );
        walk(&mut w, &[tile(11, 10)], 0.0);
        w.apply(welcome(vec![view(ANA, tile(20, 14))]), 100.0);
        assert!(w.get(BIA).is_none(), "no ghost");
        assert!(close(pos(&w, 200.0), Point { x: 20.0, y: 14.0 }));
        assert_eq!(w.drawn(200.0).len(), 1);
        assert!(close(
            w.your_pos(200.0).unwrap(),
            Point { x: 20.0, y: 14.0 }
        ));
    }

    /// Draws your player frame by frame, 60 a second, from `from_ms` to
    /// `to_ms`, and returns the longest move between two frames, in tiles.
    fn biggest_frame_jump(w: &mut World, from_ms: f64, to_ms: f64) -> f64 {
        let mut last = pos(w, from_ms);
        let mut biggest: f64 = 0.0;
        let mut now = from_ms;
        while now < to_ms {
            now += 1000.0 / 60.0;
            w.tick(now);
            let here = pos(w, now);
            biggest = biggest.max(last.distance(here));
            last = here;
        }
        biggest
    }

    // Book ch. 11 (tests): the reconcile logic is plain Rust with the time
    // passed in, so a test can play a whole walk frame by frame.
    /// A refused move mid-walk: the server keeps the walk going and says
    /// where it ends. You keep walking it, exactly as the others see you.
    #[test]
    fn corrected_mid_walk_keeps_the_server_walk_going() {
        let path: Vec<TilePos> = (11..=15).map(|x| tile(x, 10)).collect();
        // What another player in the room draws: the same `Walk`, no
        // `Corrected` (they never get one).
        let mut seen = room();
        seen.apply(
            ServerMsg::Walk {
                id: ANA,
                path: path.clone(),
            },
            0.0,
        );
        let mut w = room();
        walk(&mut w, &path, 0.0);
        biggest_frame_jump(&mut w, 0.0, 400.0);
        // 400 ms into the 5-tile walk, a forged click on a bench is refused.
        w.apply(
            ServerMsg::Corrected {
                pos: tile(15, 10),
                seq: 0,
            },
            400.0,
        );
        // Ask before `tick` settles the finished walk at its end.
        for now in [400.0, 700.0, 1100.0, 2000.0] {
            assert!(close(pos(&w, now), pos(&seen, now)), "at {now} ms");
        }
        let speed = TILES_PER_SEC / 60.0 + 1e-9;
        assert!(biggest_frame_jump(&mut w, 400.0, 2000.0) <= speed);
        assert!(close(pos(&w, 2000.0), Point::from(tile(15, 10))));
        assert_eq!(w.your_dest(), Some(tile(15, 10)));
    }

    /// A refused key step: you walk back to the server's tile from where
    /// you are drawn, at walking speed, never jumping.
    #[test]
    fn corrected_step_walks_you_back() {
        let mut w = room();
        w.predict(vec![tile(11, 10)], 0.0);
        // 150 ms in, drawn at (10.6, 10): the server says (10, 10).
        w.apply(
            ServerMsg::Corrected {
                pos: tile(10, 10),
                seq: 1,
            },
            150.0,
        );
        assert!(close(pos(&w, 150.0), Point { x: 10.6, y: 10.0 }), "no jump");
        assert_eq!(w.your_dest(), Some(tile(10, 10)));
        assert_eq!(
            w.your_tile(150.0),
            Some(tile(10, 10)),
            "as the server counts"
        );
        let speed = TILES_PER_SEC / 60.0 + 1e-9;
        assert!(biggest_frame_jump(&mut w, 150.0, 1000.0) <= speed);
        // 0.6 tiles back take 150 ms.
        assert!(close(pos(&w, 300.0), Point { x: 10.0, y: 10.0 }));
        assert_eq!(w.your_walk_end(), f64::NEG_INFINITY, "standing again");
    }

    /// Far off the server's position (out of sync): snap there at once.
    #[test]
    fn corrected_snaps_you_to_the_server_position() {
        let mut w = room();
        walk(&mut w, &[tile(11, 10), tile(12, 10)], 0.0);
        w.apply(
            ServerMsg::Corrected {
                pos: tile(10, 12),
                seq: 0,
            },
            100.0,
        );
        assert!(close(pos(&w, 100.0), Point { x: 10.0, y: 12.0 }));
        assert!(close(pos(&w, 900.0), Point { x: 10.0, y: 12.0 }));
    }

    /// Your predicted walk goes on untouched when the server agrees.
    #[test]
    fn matching_walk_keeps_your_prediction() {
        let mut w = room();
        let path = vec![tile(11, 10), tile(12, 10)];
        w.predict(path.clone(), 0.0);
        assert_eq!(w.your_dest(), Some(tile(12, 10)));
        assert_eq!(w.your_walk_end(), 500.0);
        // The answer comes 100 ms later: no restart from the start.
        walk(&mut w, &path, 100.0);
        assert!(close(pos(&w, 125.0), Point { x: 10.5, y: 10.0 }));
        assert!(close(pos(&w, 500.0), Point { x: 12.0, y: 10.0 }));
    }

    /// A different answer: walk the server's path from where you are drawn.
    #[test]
    fn differing_walk_replaces_your_prediction() {
        let mut w = room();
        w.predict(vec![tile(11, 10), tile(12, 10)], 0.0);
        walk(&mut w, &[tile(10, 11)], 125.0);
        assert!(close(pos(&w, 125.0), Point { x: 10.5, y: 10.0 }), "no jump");
        assert_eq!(w.your_dest(), Some(tile(10, 11)));
    }

    /// A refused step: go back to the server's tile; the predicted answer
    /// that might still come is not kept any more.
    #[test]
    fn corrected_drops_your_prediction() {
        let mut w = room();
        w.predict(vec![tile(11, 10)], 0.0);
        w.predict(vec![tile(12, 10)], 250.0);
        w.apply(
            ServerMsg::Corrected {
                pos: tile(11, 10),
                seq: 1,
            },
            300.0,
        );
        assert!(close(pos(&w, 300.0), Point { x: 11.2, y: 10.0 }), "no jump");
        assert!(close(pos(&w, 350.0), Point { x: 11.0, y: 10.0 }));
        assert_eq!(w.your_dest(), Some(tile(11, 10)));
        assert!((w.your_walk_end() - 350.0).abs() < 1e-9);
        // The old guess no longer matches: the step's `Walk`, if it comes,
        // is followed as the server's path, not kept.
        walk(&mut w, &[tile(12, 10)], 400.0);
        assert_eq!(w.your_dest(), Some(tile(12, 10)));
    }

    #[test]
    fn facing_a_wall_only_turns() {
        let mut w = room();
        w.face((-1, 0), 0.0);
        let ana = w.get(ANA).unwrap();
        assert_eq!(ana.facing(10.0), Facing::BackLeft);
        assert!(close(ana.pos(10.0), Point { x: 10.0, y: 10.0 }));
        assert!(!w.tick(10.0), "nothing to animate");
    }

    /// A seated player is drawn on the seat, facing its way, until they
    /// stand; a wave shows for `WAVE_MS`, also seated; a dance only
    /// standing; a walk ends both.
    #[test]
    fn seats_and_gestures_show() {
        use lambdaria_shared::map::Facing as SeatFacing;

        let seat = Seat {
            at: tile(11, 10),
            facing: SeatFacing::Ne,
        };
        let mut w = room();
        fn drawn(w: &World, now: f64) -> Drawn {
            w.drawn(now).into_iter().find(|d| d.id == ANA).unwrap()
        }
        w.apply(ServerMsg::Sat { id: ANA, seat }, 0.0);
        let d = drawn(&w, 10.0);
        assert_eq!(
            (d.pose, d.facing, d.seat),
            (Pose::Sit, Facing::BackRight, Some(seat))
        );
        assert!(close(d.pos, Point { x: 11.0, y: 10.0 }), "on the seat");
        assert_eq!((d.act.pose, d.act.heading), (TopPose::Sit, Heading::Back));
        assert_eq!(
            w.your_dest(),
            Some(tile(10, 10)),
            "stands up where it sat down from"
        );
        w.apply(
            ServerMsg::Gesture {
                id: ANA,
                gesture: Gesture::Wave,
            },
            100.0,
        );
        assert!(matches!(
            drawn(&w, 200.0).arm,
            Arm::Raised { near: true, .. }
        ));
        assert!(w.tick(200.0), "a wave animates");
        assert_eq!(drawn(&w, 100.0 + sprite::WAVE_MS).arm, Arm::Down, "over");
        w.apply(
            ServerMsg::Gesture {
                id: ANA,
                gesture: Gesture::Dance,
            },
            5000.0,
        );
        assert_eq!(drawn(&w, 5100.0).pose, Pose::Sit, "no dancing seated");
        assert_eq!(drawn(&w, 5100.0).act.pose, TopPose::Sit);
        w.apply(ServerMsg::Stood { id: ANA }, 6000.0);
        let d = drawn(&w, 6000.0);
        assert!(d.seat.is_none() && close(d.pos, Point { x: 10.0, y: 10.0 }));
        // Standing, the dance turns, steps and hops.
        w.apply(
            ServerMsg::Gesture {
                id: ANA,
                gesture: Gesture::Dance,
            },
            7000.0,
        );
        let d = drawn(&w, 7300.0);
        assert!(matches!(d.pose, Pose::Walk(_)) && matches!(d.arm, Arm::Raised { .. }));
        assert!(
            matches!(d.act.pose, TopPose::Dance(_)),
            "top-down: the dance"
        );
        // A walk ends the gesture.
        walk(&mut w, &[tile(11, 10)], 7400.0);
        let d = drawn(&w, 7500.0);
        assert_eq!(d.arm, Arm::Down);
        assert!(matches!(d.pose, Pose::Walk(_)));
        // A snapshot seats players at once.
        let mut seated = view(BIA, tile(3, 4));
        seated.seat = Some(seat);
        w.apply(ServerMsg::Joined { player: seated }, 8000.0);
        let bia = w.drawn(8100.0).into_iter().find(|d| d.id == BIA).unwrap();
        assert_eq!((bia.pose, bia.facing), (Pose::Sit, Facing::BackRight));
    }

    /// A dance goes on until a walk; the helpers see your seat, your
    /// gesture and the seats of the others.
    #[test]
    fn dance_lasts_until_a_walk_and_seats_are_seen() {
        use lambdaria_shared::map::Facing as SeatFacing;

        let mut w = room();
        w.apply(
            ServerMsg::Gesture {
                id: ANA,
                gesture: Gesture::Dance,
            },
            0.0,
        );
        assert!(matches!(
            w.your_gesture(600_000.0),
            Some((Gesture::Dance, _))
        ));
        walk(&mut w, &[tile(11, 10)], 600_000.0);
        assert_eq!(w.your_gesture(600_001.0), None, "a walk ends it");

        let seat = Seat {
            at: tile(3, 3),
            facing: SeatFacing::Se,
        };
        let mut bia = view(BIA, tile(4, 3));
        bia.seat = Some(seat);
        w.apply(ServerMsg::Joined { player: bia }, 0.0);
        assert_eq!(w.seats_taken(), vec![tile(3, 3)]);
        assert_eq!(w.your_seat(), None);
        let mine = Seat {
            at: tile(12, 11),
            facing: SeatFacing::Nw,
        };
        w.apply(
            ServerMsg::Sat {
                id: ANA,
                seat: mine,
            },
            700_000.0,
        );
        assert_eq!(w.your_seat(), Some(mine));
        assert_eq!(w.seats_taken(), vec![tile(3, 3)], "yours is not taken");
    }

    #[test]
    fn drawn_back_to_front() {
        let mut w = room();
        for (id, y) in [(BIA, 3), (PlayerId(9), 20)] {
            let msg = ServerMsg::Joined {
                player: view(id, tile(5, y)),
            };
            w.apply(msg, 0.0);
        }
        let ys: Vec<f64> = w.drawn(1000.0).iter().map(|d| d.pos.y).collect();
        assert_eq!(ys, [3.0, 10.0, 20.0]);
    }

    #[test]
    fn unknown_players_and_empty_walks_change_nothing() {
        let mut w = room();
        w.apply(
            ServerMsg::Walk {
                id: PlayerId(99),
                path: vec![tile(1, 1)],
            },
            0.0,
        );
        walk(&mut w, &[], 0.0);
        w.apply(ServerMsg::Left { id: PlayerId(99) }, 0.0);
        assert!(!w.tick(10.0));
        assert!(close(pos(&w, 10.0), Point { x: 10.0, y: 10.0 }));
    }

    /// A click mid-walk: planned from the tile reached by time, as the
    /// server plans it, and walked from where you are drawn.
    #[test]
    fn predicted_reroute_starts_from_the_current_tile() {
        use crate::input::{Click, plan_click};
        use lambdaria_shared::map::plaza;
        use lambdaria_shared::path::find_path;

        let map = plaza();
        let spawn = tile(21, 21);
        let mut w = World::new();
        w.apply(welcome(vec![view(ANA, spawn)]), 0.0);
        let west = find_path(map, spawn, tile(11, 21), MAX_PATH).unwrap();
        w.predict(west, 0.0);

        // 600 ms in: 2.4 tiles walked, so the tile entered is (19, 21).
        let now = 600.0;
        let from = w.your_tile(now).unwrap();
        assert_eq!(from, tile(19, 21));
        let drawn = pos(&w, now);
        assert!(close(drawn, Point { x: 18.6, y: 21.0 }));
        let dest = w.your_dest().unwrap();
        let Click::Go(path) = plan_click(map, from, dest, Some(tile(19, 27))) else {
            panic!("reachable");
        };
        assert_eq!(path[0], tile(19, 22), "next to the current tile");
        w.predict(path, now);
        assert!(close(pos(&w, now), drawn), "turns where it is drawn");
        assert_eq!(w.your_dest(), Some(tile(19, 27)));
        assert_eq!(w.your_tile(now), Some(tile(19, 21)));
    }

    #[test]
    fn long_paths_are_cut_and_long_names_capped() {
        let mut w = room();
        let path: Vec<TilePos> = (0..100).map(|i| tile(11 + i, 10)).collect();
        walk(&mut w, &path, 0.0);
        assert_eq!(w.your_dest(), Some(path[MAX_PATH - 1]));

        // 30 characters, many of them two or three bytes long in UTF-8.
        let long = "ção€".repeat(7) + "ãé";
        assert_eq!(long.chars().count(), 30);
        let mut bia = view(BIA, tile(3, 4));
        bia.name = long;
        w.apply(ServerMsg::Joined { player: bia }, 0.0);
        let name = &w.get(BIA).unwrap().name;
        assert_eq!(name.chars().count(), MAX_NAME_CHARS);
        assert_eq!(&**name, "ção€".repeat(6));
        assert_eq!(
            capped_name("Panda 42".into()),
            "Panda 42",
            "short names stay"
        );
    }

    /// Board rows 27 and 87: a frame allocates nothing for the drawn list.
    /// How it is checked: the scene keeps one `Vec` and refills it every
    /// frame; if a refill allocated, the vector's buffer would move or
    /// grow. Over a thousand frames of walking, fading and gesturing, it
    /// stays the same buffer (same address, same capacity), and the names
    /// are shared with the players, not copied.
    #[test]
    fn drawn_into_reuses_its_buffer() {
        let mut w = World::new();
        let players: Vec<PlayerView> = (0..20)
            .map(|i| view(PlayerId(100 + i), tile(2 + i as u16, 5)))
            .collect();
        w.apply(welcome(players), 0.0);
        let mut out = Vec::new();
        w.drawn_into(0.0, &mut out);
        assert_eq!(out.len(), 20);
        let (ptr, cap) = (out.as_ptr(), out.capacity());
        for i in 0..20u16 {
            let path = vec![tile(2 + i, 6), tile(2 + i, 7)];
            let id = PlayerId(100 + u32::from(i));
            w.apply(ServerMsg::Walk { id, path }, 10.0);
        }
        w.apply(ServerMsg::Left { id: PlayerId(100) }, 20.0);
        for frame in 0..1000 {
            let now = f64::from(frame) * 1000.0 / 60.0;
            w.tick(now);
            w.drawn_into(now, &mut out);
            assert_eq!(out.as_ptr(), ptr, "frame {frame}: the same buffer");
            assert_eq!(out.capacity(), cap, "frame {frame}: never grew");
        }
        assert_eq!(out.len(), 19, "the one who left is gone");
        let first = &out[0];
        let player = w.get(first.id).unwrap();
        assert!(Rc::ptr_eq(&first.name, &player.name), "the name is shared");
        // Sorted back to front, as before.
        assert!(out.windows(2).all(|p| p[0].pos.y <= p[1].pos.y));
    }

    fn said(id: PlayerId, msg: i64, text: &str) -> ServerMsg {
        ServerMsg::Said {
            id,
            msg: MessageId(msg),
            text: text.to_string(),
            at: 0,
        }
    }

    #[test]
    fn bubble_lasts_its_lifetime() {
        let mut w = room();
        w.apply(said(ANA, 1, "oi!"), 1000.0);
        let s = w.saying(ANA, 1000.0).expect("a bubble");
        assert_eq!(&*s.text, "oi!");
        assert_eq!(s.until_ms, 1000.0 + 6120.0);
        assert!(w.saying(ANA, 7119.0).is_some());
        assert!(w.saying(ANA, 7120.0).is_none());
        // A new line replaces the last one.
        w.apply(said(ANA, 2, "tchau"), 2000.0);
        assert_eq!(w.saying(ANA, 2000.0).unwrap().msg, MessageId(2));
        // `tick` forgets it once it is over.
        w.tick(20_000.0);
        assert!(!w.anyone_saying());
    }

    #[test]
    fn queued_bubble_dropped_after_lifetime() {
        // A bubble with no room waits in the layout's queue, but its time
        // runs from the moment the line arrived, drawn or not: once over,
        // it is gone for good (the line stays in the chat list).
        let mut w = room();
        w.apply(said(ANA, 1, "oi!"), 1000.0);
        let until = w.saying(ANA, 1000.0).unwrap().until_ms;
        assert_eq!(until, 1000.0 + lifetime_ms("oi!"));
        assert!(w.saying(ANA, until - 1.0).is_some());
        assert!(w.saying(ANA, until).is_none());
        w.tick(until);
        assert!(!w.says(MessageId(1)));
    }

    /// M2 Task 17: a player you do not hear has a dimmed pill (55%) and
    /// no lines in the chat, but only once the server's `Hidden` says so:
    /// asking to mute changes nothing on screen by itself.
    #[test]
    fn hidden_dims_pill_and_hides_lines() {
        use crate::chat_log::{ChatLog, LineKind};
        use crate::render::names::pill_alpha;
        use crate::safety::{Ask, Safety};

        let mut w = room();
        let mut log = ChatLog::new(true);
        let mut safety = Safety::default();
        let joined = ServerMsg::Joined {
            player: view(BIA, tile(12, 10)),
        };
        log.apply(&welcome(vec![view(ANA, tile(10, 10))]));
        for msg in [joined, said(BIA, 1, "oi"), said(ANA, 2, "oi Bia")] {
            log.apply(&msg);
            w.apply(msg, 0.0);
        }
        // After her fade in, so she is drawn at full strength.
        let bia = |w: &World| w.drawn(FADE_MS).into_iter().find(|d| d.id == BIA).unwrap();
        let said_by = |log: &ChatLog| {
            log.lines()
                .filter(|l| matches!(l.kind, LineKind::Said { .. }))
                .map(|l| l.from)
                .collect::<Vec<_>>()
        };
        // You tap "Mute Bia": the message goes out, nothing is dimmed yet.
        safety.ask(BIA, "Bia", Ask::Mute, false);
        assert!(!bia(&w).hidden);
        assert_eq!(said_by(&log), vec![BIA, ANA]);
        // The server's answer: her pill dims, her lines go.
        let hidden = ServerMsg::Hidden { ids: vec![BIA] };
        log.apply(&hidden);
        w.apply(hidden, 10.0);
        let d = bia(&w);
        assert!(d.hidden);
        assert_eq!(pill_alpha(d.alpha, d.hidden), 0.55);
        assert!(
            !w.drawn(10.0)
                .into_iter()
                .find(|d| d.id == ANA)
                .unwrap()
                .hidden
        );
        assert_eq!(said_by(&log), vec![ANA]);
        // Heard again: full pill, lines back.
        let heard = ServerMsg::Hidden { ids: vec![] };
        log.apply(&heard);
        w.apply(heard, 20.0);
        let d = bia(&w);
        assert_eq!(pill_alpha(d.alpha, d.hidden), 1.0);
        assert_eq!(said_by(&log), vec![BIA, ANA]);
    }

    #[test]
    fn hidden_player_has_no_bubble() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(12, 10)),
            },
            0.0,
        );
        // Bia talks, then you mute her: her bubble goes at once.
        w.apply(said(BIA, 1, "oi"), 100.0);
        assert!(w.saying(BIA, 100.0).is_some());
        w.apply(ServerMsg::Hidden { ids: vec![BIA] }, 200.0);
        assert!(w.saying(BIA, 200.0).is_none());
        // A line from her that crossed the `Hidden` shows no bubble.
        w.apply(said(BIA, 2, "ei"), 300.0);
        assert!(w.saying(BIA, 300.0).is_none());
        // Others still have theirs.
        w.apply(said(ANA, 3, "oi Bia"), 300.0);
        assert!(w.saying(ANA, 300.0).is_some());
        // Unmuted: her next line has a bubble again.
        w.apply(ServerMsg::Hidden { ids: vec![] }, 400.0);
        w.apply(said(BIA, 4, "voltei"), 500.0);
        assert!(w.saying(BIA, 500.0).is_some());
        // Someone not in the room gets none.
        w.apply(said(PlayerId(99), 5, "?"), 500.0);
        assert!(w.saying(PlayerId(99), 500.0).is_none());
        // Leaving takes the bubble along.
        w.apply(ServerMsg::Left { id: BIA }, 600.0);
        assert!(w.saying(BIA, 600.0).is_none());
    }

    fn typing(id: PlayerId) -> ServerMsg {
        ServerMsg::Typing { player: id }
    }

    #[test]
    fn dots_expire_after_5s() {
        let mut w = room();
        w.apply(typing(ANA), 1000.0);
        assert!(w.typing(ANA, 1000.0));
        assert!(w.anyone_saying());
        assert!(w.typing(ANA, 5999.0));
        assert!(!w.typing(ANA, 6000.0), "5 s without a new Typing");
        // A new `Typing` (sent every 3 s while typing) keeps them up.
        w.apply(typing(ANA), 4000.0);
        assert!(w.typing(ANA, 8999.0));
        assert!(!w.typing(ANA, 9000.0));
        w.tick(9000.0);
        assert!(!w.anyone_saying());
        // Nobody else types.
        assert!(!w.typing(PlayerId(99), 1000.0));
    }

    #[test]
    fn message_replaces_dots() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(12, 10)),
            },
            0.0,
        );
        w.apply(typing(BIA), 1000.0);
        w.apply(said(BIA, 1, "oi!"), 2000.0);
        assert!(!w.typing(BIA, 2000.0), "the dots go");
        assert_eq!(&*w.saying(BIA, 2000.0).unwrap().text, "oi!");
        // Your own dots (you are Ana) work the same way, and stop when
        // you clear the field.
        w.set_you_typing(true, 3000.0);
        assert!(w.typing(ANA, 3000.0));
        w.set_you_typing(false, 3100.0);
        assert!(!w.typing(ANA, 3100.0));
        w.set_you_typing(true, 3200.0);
        w.apply(said(ANA, 2, "tchau"), 3300.0);
        assert!(!w.typing(ANA, 3300.0));
        // Leaving takes the dots along.
        w.apply(typing(BIA), 4000.0);
        w.apply(ServerMsg::Left { id: BIA }, 4100.0);
        assert!(!w.typing(BIA, 4100.0));
    }

    #[test]
    fn hidden_player_shows_no_dots() {
        let mut w = room();
        w.apply(
            ServerMsg::Joined {
                player: view(BIA, tile(12, 10)),
            },
            0.0,
        );
        w.apply(typing(BIA), 100.0);
        assert!(w.typing(BIA, 100.0));
        // Muted (or blocked): her dots go at once...
        w.apply(ServerMsg::Hidden { ids: vec![BIA] }, 200.0);
        assert!(!w.typing(BIA, 200.0));
        // ...and a `Typing` that crossed the `Hidden` shows none.
        w.apply(typing(BIA), 300.0);
        assert!(!w.typing(BIA, 300.0));
        // Unmuted: her next `Typing` shows again.
        w.apply(ServerMsg::Hidden { ids: vec![] }, 400.0);
        w.apply(typing(BIA), 500.0);
        assert!(w.typing(BIA, 500.0));
    }

    // ---- The top-down view (M1.6 Task 7). ----

    /// A 20 × 20 field of grass with the spawn at (10, 10).
    fn field() -> lambdaria_shared::map::Map {
        let rows: Vec<String> = (0..20)
            .map(|y| {
                (0..20)
                    .map(|x| if (x, y) == (10, 10) { '@' } else { '.' })
                    .collect()
            })
            .collect();
        let text = format!("legend\n. grass\n@ grass spawn\nmap\n{}\n", rows.join("\n"));
        lambdaria_shared::map::Map::parse(&text).expect("a valid test map")
    }

    /// One frame of the scene's key handling, in the scene's order: the
    /// step a held key owes, then the world's tick.
    fn key_frame(
        w: &mut World,
        keys: &mut crate::input::Keys,
        map: &lambdaria_shared::map::Map,
        now: f64,
    ) {
        use crate::input::{KeyStep, plan_step_sliding};
        let from = w.your_dest().unwrap();
        if let Some((heading, at)) = keys.due(now, w.your_walk_end()) {
            match plan_step_sliding(map, from, heading) {
                KeyStep::Send(to) => w.predict(vec![to], at),
                KeyStep::Face(h) => w.face(h.step(), now),
            }
        }
        w.tick(now);
    }

    fn ana(w: &World, now: f64) -> Drawn {
        w.drawn(now).into_iter().find(|d| d.id == ANA).unwrap()
    }

    #[test]
    fn held_key_chains_without_idle_frame() {
        use crate::input::{Dir, Keys};
        use crate::render::topdown::View;

        let map = field();
        let mut w = room();
        let mut keys = Keys::for_view(View::TopDown);
        keys.press(Dir::Right, false, 0.0);
        // Five steps at 60 frames a second, a frame every 16.7 ms.
        let frame_ms = 1000.0 / 60.0;
        let mut frames = HashSet::new();
        let mut last_x = i32::MIN;
        let mut n = 0;
        while f64::from(n) * frame_ms < 5.0 * crate::input::STEP_MS {
            let now = f64::from(n) * frame_ms;
            key_frame(&mut w, &mut keys, &map, now);
            let d = ana(&w, now);
            n += 1;
            // The first step waits out the grace of a fresh press.
            if now < crate::input::KEY_GRACE_MS {
                assert_eq!(d.act.pose, TopPose::Stand);
                continue;
            }
            // Every frame while the key is held shows a walk frame, never
            // the standing pose, and the walk keeps going right.
            let TopPose::Walk(f) = d.act.pose else {
                panic!("a standing frame at {now} ms: {:?}", d.act.pose);
            };
            frames.insert(f);
            assert_eq!(d.act.heading, Heading::Right);
            assert!(d.px.0 >= last_x, "never steps back");
            last_x = d.px.0;
        }
        // The walk cycle runs on across the steps: all four frames show,
        // not the first two of each step again and again.
        assert_eq!(frames.len(), usize::from(top::WALK_FRAMES), "{frames:?}");
        // Letting go: the step under way ends, then the player stands.
        keys.release(Dir::Right);
        let end = w.your_walk_end();
        key_frame(&mut w, &mut keys, &map, end + 1.0);
        assert_eq!(ana(&w, end + 1.0).act.pose, TopPose::Stand);
        assert_eq!(w.your_dest(), Some(tile(15, 10)), "five steps");
    }

    #[test]
    fn diagonal_advances_equal_pixels() {
        let tile_px = crate::render::topdown::TILE;
        for (dx, dy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let mut w = room();
            let to = tile(
                10u16.checked_add_signed(dx).unwrap(),
                10u16.checked_add_signed(dy).unwrap(),
            );
            w.predict(vec![to], 0.0);
            let (x0, y0) = (10 * tile_px, 10 * tile_px);
            // Every millisecond, and the moments where a naive rounding of
            // each axis on its own would split (a half pixel along).
            let halves = (0..32).map(|k| (f64::from(k) + 0.5) / 32.0 * crate::input::STEP_MS);
            let times = (0..=250).map(f64::from).chain(halves);
            for now in times {
                let (px, py) = w.your_px(now).unwrap();
                let (ax, ay) = (px - x0, py - y0);
                assert_eq!(
                    (ax * dx.signum() as i32, ay * dy.signum() as i32),
                    (ax.abs(), ay.abs()),
                    "moves the right way"
                );
                assert_eq!(ax.abs(), ay.abs(), "({dx}, {dy}) at {now} ms: {ax}, {ay}");
                // The drawn player and your camera's focus agree.
                assert_eq!(ana(&w, now).px, (px, py));
            }
            assert_eq!(
                w.your_px(250.0),
                Some((x0 + i32::from(dx) * tile_px, y0 + i32::from(dy) * tile_px)),
                "a whole tile in one step's time"
            );
        }
    }

    #[test]
    fn a_move_stands_a_seated_player_up() {
        use lambdaria_shared::map::Facing as SeatFacing;

        let mut w = room();
        let seat = Seat {
            at: tile(11, 10),
            facing: SeatFacing::Sw,
        };
        w.apply(ServerMsg::Sat { id: ANA, seat }, 0.0);
        assert_eq!(ana(&w, 10.0).act.pose, TopPose::Sit);
        assert_eq!(ana(&w, 10.0).px, (11 * 32, 10 * 32), "drawn on the seat");
        // A key step (predicted): standing and walking at once, from the
        // tile the player sat down from.
        w.predict(vec![tile(10, 11)], 100.0);
        let d = ana(&w, 150.0);
        assert_eq!(d.seat, None);
        assert!(matches!(d.act.pose, TopPose::Walk(_)));
        assert_eq!(d.act.heading, Heading::Front);
        assert_eq!(w.your_seat(), None);
    }
}
