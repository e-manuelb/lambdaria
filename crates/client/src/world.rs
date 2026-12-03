//! The client's view of the room: who is here, where each player is at any
//! moment, which way they face, which walk frame they show and how faded in
//! they are.
//!
//! The server is the judge: everything here comes from its messages. The
//! client animates between the tiles the server sent; the one exception is
//! your own player, who starts walking a click or a key step at once (local
//! prediction, see `input.rs`) and is put right by the server's answer.
//!
//! Pure logic, no browser APIs: time comes in as `now_ms` (milliseconds,
//! as `performance.now()` gives them), so the tests need no clock.

use std::collections::HashMap;

use lambdaria_shared::protocol::{Look, PlayerId, PlayerView, ServerMsg, TilePos};

use crate::input::{Prediction, Reconcile};
use crate::render::sprite::{Facing, WALK_FRAMES};

/// Walking speed: every walk moves at a constant 4 tiles per second.
pub const TILES_PER_SEC: f64 = 4.0;

/// How long each walk frame shows, in milliseconds. The reference's walk
/// cycle, about two tiles per four frames at walking speed.
pub const FRAME_MS: f64 = 130.0;

/// How long a player takes to fade in on `Joined`, or out on `Left`.
pub const FADE_MS: f64 = 250.0;

/// A position in tiles; fractional while walking between two tiles.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    fn distance(self, to: Point) -> f64 {
        (to.x - self.x).hypot(to.y - self.y)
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

/// Which way to face when moving from `from` to `to`. Mostly sideways
/// segments face left or right, the rest up or down; no move gives `None`.
fn facing_between(from: Point, to: Point) -> Option<Facing> {
    let (dx, dy) = (to.x - from.x, to.y - from.y);
    if dx == 0.0 && dy == 0.0 {
        None
    } else if dx.abs() > dy.abs() {
        Some(if dx > 0.0 {
            Facing::Right
        } else {
            Facing::Left
        })
    } else {
        Some(if dy > 0.0 { Facing::Down } else { Facing::Up })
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
}

impl Walk {
    fn new(from: Point, path: &[TilePos], start_ms: f64) -> Walk {
        // Book ch. 13 (iterators): `once` puts the start in front, `chain`
        // adds the path tiles turned into points by `map`.
        let points = std::iter::once(from)
            .chain(path.iter().map(|&t| Point::from(t)))
            .collect();
        Walk { points, start_ms }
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
    fn at(&self, now_ms: f64) -> (Point, Option<Facing>, bool) {
        let mut left = self.walked(now_ms);
        let mut facing = None;
        // Book ch. 13 (iterators): `windows(2)` gives each segment as a
        // pair of neighbouring points.
        for seg in self.points.windows(2) {
            let (a, b) = (seg[0], seg[1]);
            facing = facing_between(a, b).or(facing);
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
    pub name: String,
    pub look: Look,
    /// Where the player stands when not walking.
    rest: Point,
    /// The tile the player stands on or walks to: where the server has them.
    dest: TilePos,
    walk: Option<Walk>,
    facing: Facing,
    fade: Fade,
}

impl Player {
    fn new(view: PlayerView, fade: Fade) -> Player {
        Player {
            name: view.name,
            look: view.look,
            rest: view.pos.into(),
            dest: view.pos,
            walk: None,
            facing: Facing::Down,
            fade,
        }
    }

    /// Where the player is at `now_ms`.
    pub fn pos(&self, now_ms: f64) -> Point {
        match &self.walk {
            Some(walk) => walk.at(now_ms).0,
            None => self.rest,
        }
    }

    /// The direction of the current segment; when the player stops, the
    /// last direction stays.
    pub fn facing(&self, now_ms: f64) -> Facing {
        self.walk
            .as_ref()
            .and_then(|walk| walk.at(now_ms).1)
            .unwrap_or(self.facing)
    }

    fn walking(&self, now_ms: f64) -> bool {
        self.walk.as_ref().is_some_and(|walk| !walk.at(now_ms).2)
    }

    /// The walk frame: walking players cycle through the frames every
    /// `FRAME_MS`; a player standing still shows frame 0.
    pub fn frame(&self, now_ms: f64) -> u8 {
        // Book ch. 6 (match): `if` guards pick the arm only while walking.
        match &self.walk {
            Some(walk) if self.walking(now_ms) => {
                let n = ((now_ms - walk.start_ms).max(0.0) / FRAME_MS) as u64;
                (n % u64::from(WALK_FRAMES)) as u8
            }
            _ => 0,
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

    /// Starts walking `path` from wherever the player is at `now_ms`.
    fn start_walk(&mut self, path: &[TilePos], now_ms: f64) {
        self.settle(now_ms);
        let from = self.rest;
        if let Some(&last) = path.last() {
            self.dest = last;
        }
        self.walk = Some(Walk::new(from, path, now_ms));
    }

    /// Stands at `pos` at once, dropping any walk.
    fn snap_to(&mut self, pos: TilePos) {
        self.walk = None;
        self.rest = pos.into();
        self.dest = pos;
    }

    /// Stops any walk where it is at `now_ms`, keeping the facing.
    fn settle(&mut self, now_ms: f64) {
        self.facing = self.facing(now_ms);
        self.rest = self.pos(now_ms);
        self.walk = None;
    }
}

/// One player as the scene draws it at a moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawn<'a> {
    pub id: PlayerId,
    pub name: &'a str,
    pub look: &'a Look,
    pub pos: Point,
    pub facing: Facing,
    pub frame: u8,
    pub alpha: f64,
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
            ServerMsg::Walk { id, path } if Some(id) == self.you => {
                let decision = self.prediction.on_walk(path);
                self.reconcile(decision, now_ms);
            }
            ServerMsg::Walk { id, path } => {
                if let Some(p) = self.players.get_mut(&id)
                    && !path.is_empty()
                {
                    p.start_walk(&path, now_ms);
                }
            }
            // The server refused a move: stand where it says, as of step
            // `seq`, and forget every predicted step (ADR 011).
            ServerMsg::Corrected { pos, .. } => {
                let decision = self.prediction.on_corrected(pos);
                self.reconcile(decision, now_ms);
            }
            ServerMsg::Hello { .. } | ServerMsg::Pong { .. } | ServerMsg::Error { .. } => {}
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
            Reconcile::SnapToPos(pos) => p.snap_to(pos),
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

    /// Turns your player to face `facing`, for a key towards a wall. Only
    /// while standing still: a walk keeps facing where it goes.
    pub fn face(&mut self, facing: Facing, now_ms: f64) {
        if let Some(p) = self.you.and_then(|id| self.players.get_mut(&id))
            && !p.walking(now_ms)
        {
            p.settle(now_ms);
            p.facing = facing;
        }
    }

    /// The tile you stand on or walk to, where the server has you once it
    /// accepts your moves; `None` before `Welcome`.
    pub fn your_dest(&self) -> Option<TilePos> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.dest)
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
        let mut busy = false;
        for p in self.players.values_mut() {
            if p.walk.is_some() && !p.walking(now_ms) {
                p.settle(now_ms);
            }
            busy |= p.walking(now_ms) || p.fading(now_ms);
        }
        busy
    }

    /// One player, for the tests.
    #[cfg(test)]
    pub fn get(&self, id: PlayerId) -> Option<&Player> {
        self.players.get(&id)
    }

    /// Where this client's player is at `now_ms`, once known.
    pub fn your_pos(&self, now_ms: f64) -> Option<Point> {
        self.you
            .and_then(|id| self.players.get(&id))
            .map(|p| p.pos(now_ms))
    }

    /// Every visible player at `now_ms`, sorted back to front (by `y`), the
    /// order to draw them in.
    pub fn drawn(&self, now_ms: f64) -> Vec<Drawn<'_>> {
        let mut list: Vec<Drawn<'_>> = self
            .players
            .iter()
            .map(|(&id, p)| Drawn {
                id,
                name: &p.name,
                look: &p.look,
                pos: p.pos(now_ms),
                facing: p.facing(now_ms),
                frame: p.frame(now_ms),
                alpha: p.alpha(now_ms),
            })
            .filter(|d| d.alpha > 0.0)
            .collect();
        // Book ch. 13 (closures): the sort key is a closure. `total_cmp`
        // orders `f64`s, and the id breaks ties so the order never flickers.
        list.sort_by(|a, b| a.pos.y.total_cmp(&b.pos.y).then(a.id.cmp(&b.id)));
        list
    }
}

#[cfg(test)]
mod tests {
    use lambdaria_shared::protocol::{RoomKind, RoomName};

    use super::*;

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
        }
    }

    fn welcome(players: Vec<PlayerView>) -> ServerMsg {
        ServerMsg::Welcome {
            you: ANA,
            room: RoomName {
                key: RoomKind::Plaza,
                n: 1,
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
        assert_eq!(w.get(ANA).unwrap().facing(1100.0), Facing::Right);
        assert_eq!(w.get(ANA).unwrap().facing(1600.0), Facing::Down);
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
        assert_eq!(ana.facing(10_000.0), Facing::Up);
        assert_eq!(ana.frame(10_000.0), 0);
    }

    #[test]
    fn replacing_walk_starts_from_current_pos() {
        let mut w = room();
        walk(&mut w, &[tile(11, 10), tile(12, 10)], 0.0);
        // Halfway along the first segment, a new walk goes down.
        walk(&mut w, &[tile(10, 11)], 125.0);
        assert!(close(pos(&w, 125.0), Point { x: 10.5, y: 10.0 }), "no jump");
        // The segment from (10.5, 10) to (10, 11) is sqrt(1.25) tiles long,
        // walked at the same speed.
        let len = 1.25f64.sqrt();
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

    /// A refused step: stand at the server's tile; the predicted answer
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
        assert!(close(pos(&w, 300.0), Point { x: 11.0, y: 10.0 }));
        assert_eq!(w.your_dest(), Some(tile(11, 10)));
        assert_eq!(w.your_walk_end(), f64::NEG_INFINITY);
    }

    #[test]
    fn facing_a_wall_only_turns() {
        let mut w = room();
        w.face(Facing::Left, 0.0);
        let ana = w.get(ANA).unwrap();
        assert_eq!(ana.facing(10.0), Facing::Left);
        assert!(close(ana.pos(10.0), Point { x: 10.0, y: 10.0 }));
        assert!(!w.tick(10.0), "nothing to animate");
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
}
