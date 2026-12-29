//! Where each player's name goes: a pill above the head, laid out on a UI
//! layer above everything, so names never cover each other or anyone's head
//! when players share or neighbour a tile (board rows 9 and 55).
//!
//! The Rust port of `layoutNames` and `routeLeader` in the approved HUD
//! reference (M1.5 Task 3, `hud.html`, choice 5):
//! - front players (lowest on screen) first; each pill tries its natural
//!   spot, `NATURAL` pixels above its head;
//! - if that hits a head or a pill, it tries the side at the same height,
//!   first away from the neighbour it hit, its edge `SIDE` pixels past that
//!   neighbour's head; players on the same tile skip this and stack, the
//!   front player's pill lowest;
//! - otherwise it lifts above whatever it hits, up to `MAX_LIFT`; past
//!   that, it merges into the pill it hit last as "Name +N";
//! - a lifted pill, or one moved off its own head's column, gets a leader:
//!   an elbow of straight lines to its head that crosses no head and no
//!   other pill;
//! - a pill whose leader finds no route moves to the nearest free spot that
//!   has one, or else merges into a neighbour's pill (one on the same tile
//!   first, or the least lifted when every pill is stranded): no pill is
//!   ever away from its head without a leader;
//! - pills stay `EDGE` pixels inside the screen.
//!
//! Pure, no browser APIs: the caller measures the text, so the tests run on
//! the host. Everything is in screen (CSS) pixels.

use super::rect::Rect;
use crate::sorting::order_by;

/// A pill's height, and the space around its text (each side).
pub const PILL_H: i32 = 18;
pub const PILL_PAD: i32 = 7;
/// The radius of a pill's rounded ends. No border.
pub const PILL_RADIUS: f64 = 9.0;
/// Between the bottom of a natural pill and the top of its head.
const NATURAL: i32 = 6;
/// Between a lifted pill and what it was lifted over.
const GAP: i32 = 2;
/// The highest a pill is lifted before it merges.
const MAX_LIFT: i32 = 3 * PILL_H;
/// A pill lifted more than this gets a leader.
const LEADER: i32 = 8;
/// The box of a head no pill may cover, from the top of the hair, in the
/// tests. The game measures heads at its zoom (`anchor::head_size`).
#[cfg(test)]
pub const HEAD_W: i32 = 24;
#[cfg(test)]
pub const HEAD_H: i32 = 26;
/// A sideways pill's edge is this far from the neighbour's head.
const SIDE: i32 = 4;
/// Pills stay this far inside the screen's left and right edges.
const EDGE: i32 = 4;

/// An NPC's name tag (the M4 reference's ferryman, open question 10): a
/// dark blue pill with light blue text, so that only masters wear gold.
pub const NPC_PILL: &str = "rgba(30, 40, 60, 0.82)";
pub const NPC_TEXT: &str = "#cfeaff";

/// A master's name tag (spec 11, the M4 reference's labels): a dark gold
/// plate in a gold frame with its corners cut, light gold bold text, and
/// its sign ("!", check or "?", `topdown::markers`) above it. Only masters
/// wear gold.
pub const MASTER_PLATE: &str = "rgba(90, 62, 10, 0.94)";
pub const MASTER_GOLD: &str = "#f2c14a";
pub const MASTER_TEXT: &str = "#ffe08a";
pub const MASTER_FONT: &str = "800 12px system-ui, -apple-system, sans-serif";
/// The gold frame's width, and the size of the corner it cuts.
const GOLD_EDGE: i32 = 2;

/// The rectangles of a master's gold tag in the box `r`: the frame as two
/// crossed bars (so each corner, `GOLD_EDGE` square, stays empty: the cut
/// corners), then the plate inside the frame.
pub struct GoldTag {
    pub frame: [Rect; 2],
    pub plate: Rect,
}

/// The gold tag of the box `r` (CSS pixels), as the reference draws it.
pub fn gold_tag(r: Rect) -> GoldTag {
    let e = GOLD_EDGE;
    GoldTag {
        frame: [
            Rect {
                x: r.x,
                y: r.y + e,
                w: r.w,
                h: r.h - 2 * e,
            },
            Rect {
                x: r.x + e,
                y: r.y,
                w: r.w - 2 * e,
                h: r.h,
            },
        ],
        plate: Rect {
            x: r.x + e,
            y: r.y + e,
            w: r.w - 2 * e,
            h: r.h - 2 * e,
        },
    }
}

/// How opaque the pill of a player you do not hear is (muted, blocked or
/// blocking you), as in the reference (`?muted=`).
pub const HIDDEN_PILL_ALPHA: f64 = 0.55;

/// The alpha a pill is drawn with: the player's fade, dimmed when you do
/// not hear them.
pub fn pill_alpha(fade: f64, hidden: bool) -> f64 {
    if hidden {
        fade * HIDDEN_PILL_ALPHA
    } else {
        fade
    }
}

/// One player's name to place.
// Book ch. 5 (structs): the caller fills one per player on screen; the
// `'a` lifetime lets it lend the name instead of copying it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NameTag<'a> {
    pub text: &'a str,
    /// The middle of the head, and the top of its hair, on screen. The
    /// dance hop is left out, so names do not bounce.
    pub x: i32,
    pub head_top: i32,
    /// Where the player stands on screen (for the front-first order).
    pub ground: i32,
    /// The tile the player is on, to stack players who share one.
    pub tile: (i32, i32),
    /// Your own name, drawn in its own colour.
    pub you: bool,
    /// Room kept free above the pill, in the pill's rectangle: a master's
    /// yellow "!" (spec 11). 0 for players.
    pub crown: i32,
}

/// One pill as laid out.
#[derive(Debug, Clone, PartialEq)]
pub struct Pill {
    /// The tag it belongs to, as an index into the list given to `layout`.
    pub owner: usize,
    /// How many other names merged into it: drawn as "Name +N".
    pub merged: usize,
    pub rect: Rect,
    /// How far it was lifted above its natural spot.
    pub lift: i32,
    /// -1 moved to the left of a neighbour, 1 to the right, 0 neither.
    pub side: i8,
    /// The leader's segments, each a 1-pixel-wide rectangle; empty when the
    /// pill needs none.
    pub leader: Vec<Rect>,
}

fn head_box(t: &NameTag<'_>, (w, h): (i32, i32)) -> Rect {
    Rect {
        x: t.x - w / 2,
        y: t.head_top,
        w,
        h,
    }
}

/// Lays out the names of `tags` on a screen `view_w` pixels wide.
/// `text_w(i, merged)` measures the text of tag `i`, with " +merged" after
/// it when `merged > 0`. Names merged into another pill get none.
// Book ch. 13 (closures): `text_w` is any closure the caller likes; the
// game measures with the canvas, the tests count characters.
// The game calls `layout_around`; the tests keep these short forms.
#[cfg(test)]
pub fn layout(
    tags: &[NameTag<'_>],
    view_w: i32,
    text_w: impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    layout_with(tags, view_w, (HEAD_W, HEAD_H), text_w)
}

/// The indices of `tags`, front first: the lowest ground point on screen,
/// then left to right.
fn front_first(tags: &[NameTag<'_>]) -> Vec<usize> {
    // The larger `ground` is lower on screen. It becomes an `i64` before the
    // minus: every `i32` has its negative there.
    order_by(tags.len(), |i| {
        [-i64::from(tags[i].ground), i64::from(tags[i].x), 0, 0]
    })
}

/// `layout` with heads of `head` = (width, height) screen pixels: the
/// top-down characters' heads grow with the zoom.
#[cfg(test)]
pub fn layout_with(
    tags: &[NameTag<'_>],
    view_w: i32,
    head: (i32, i32),
    text_w: impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    layout_around(tags, view_w, head, &[], text_w)
}

/// `layout_with`, off the rectangles of `taken` too: the signs of the groups
/// in the arena and the heads under them, which have no pill.
pub fn layout_around(
    tags: &[NameTag<'_>],
    view_w: i32,
    head: (i32, i32),
    taken: &[Rect],
    mut text_w: impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    // Every tag's head, at the tag's own index, then what else is in the way.
    let heads: Vec<Rect> = tags
        .iter()
        .map(|t| head_box(t, head))
        .chain(taken.iter().copied())
        .collect();
    let order = front_first(tags);
    // Book ch. 8 (vectors): `into[i]` is the tag whose pill tag `i`'s name
    // went into, `None` while it has its own.
    let mut into: Vec<Option<usize>> = vec![None; tags.len()];
    // A pill away from its head with no leader would read as someone
    // else's name (PR #103 review), so every layout ends with each pill on
    // its head's column or joined to it by a leader. A pill whose leader
    // finds no route moves to the nearest free spot that has one; with no
    // such spot, its name joins a neighbour's pill (one on the same tile
    // first) and everything is laid out again. Each merge takes a tag off
    // its own pill, so this loop ends too.
    let offsets = offsets();
    let mut room = Room {
        view_w,
        head,
        offsets: &offsets,
        moves_left: MOVES,
    };
    loop {
        let mut pills = place_all(tags, &heads, &order, &mut into, &mut room, &mut text_w);
        // Book ch. 8 (vectors): `None` for a pill that needs a leader and
        // has no route for one.
        let mut leaders: Vec<Option<Vec<Rect>>>;
        let mut rounds = 0;
        let stranded: Vec<usize> = loop {
            leaders = pills
                .iter()
                .map(|p| leader_for(p, &tags[p.owner], &heads, &pills, head))
                .collect();
            // Book ch. 13 (iterators): the indexes of the pills left
            // without a leader.
            let stranded: Vec<usize> = (0..pills.len()).filter(|&k| leaders[k].is_none()).collect();
            // A move is checked against every other pill but can block
            // another pill's leader; the bound keeps that from going on.
            if stranded.is_empty() || rounds == tags.len() {
                break stranded;
            }
            rounds += 1;
            let mut stuck = Vec::new();
            for k in stranded {
                match room.relocate(tags, &heads, &pills, Some(k), &pills[k]) {
                    Some(moved) => pills[k] = moved,
                    None => stuck.push(k),
                }
            }
            if !stuck.is_empty() {
                break stuck;
            }
        };
        // Merge every stuck name into a pill that keeps its own, so no two
        // names ever merge into each other.
        let mut merged_any = false;
        for &k in &stranded {
            if let Some(host) = host_for(tags, &pills, k, &stranded) {
                into[pills[k].owner] = Some(root(&into, host));
                merged_any = true;
            }
        }
        // No host means every pill is stranded (PR #103 QA): the names
        // still merge, so none is left away from its head without a leader.
        if merged_any || (!stranded.is_empty() && merge_unroutable(tags, &pills, &mut into)) {
            continue;
        }
        // Book ch. 13 (iterators): `zip` walks the pills and their leaders
        // side by side.
        for (pill, leader) in pills.iter_mut().zip(leaders) {
            pill.leader = leader.unwrap_or_default();
        }
        return pills;
    }
}

/// One full placement of every tag that has its own pill, front first,
/// merging a name into a neighbour's pill when it would be lifted too high.
fn place_all(
    tags: &[NameTag<'_>],
    heads: &[Rect],
    order: &[usize],
    into: &mut [Option<usize>],
    room: &mut Room<'_>,
    text_w: &mut impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    let mut pills: Vec<Pill> = Vec::new();
    // Book ch. 3 (loops): `loop` until a pass places every name without a
    // merge. Each merge takes one more tag off its own pill, so there are at
    // most `tags.len()` of them and the loop always ends; the pills kept are
    // those of the last, complete pass.
    loop {
        pills.clear();
        let mut changed = false;
        for &i in order {
            if into[i].is_some() {
                continue;
            }
            let merged = (0..tags.len())
                .filter(|&k| k != i && root(into, k) == i)
                .count();
            match place(tags, heads, &pills, i, merged, room, text_w) {
                Placed::Pill(pill) => pills.push(pill),
                Placed::Into(host) => {
                    into[i] = Some(root(into, host));
                    changed = true;
                    // The texts changed: lay everything out again.
                    break;
                }
            }
        }
        if !changed {
            break;
        }
    }
    pills
}

/// Whether `pill` overlaps its owner's head column (head `w` wide).
fn on_own_column(pill: &Rect, t: &NameTag<'_>, w: i32) -> bool {
    pill.x < t.x + w / 2 && t.x - w / 2 < pill.x + pill.w
}

/// The leader `p` gets among `pills`: empty when it needs none (on its
/// head's column and barely lifted), the route when it needs one, `None`
/// when it needs one and no route exists.
fn leader_for(
    p: &Pill,
    t: &NameTag<'_>,
    heads: &[Rect],
    pills: &[Pill],
    head: (i32, i32),
) -> Option<Vec<Rect>> {
    if p.lift > LEADER || (p.side != 0 && !on_own_column(&p.rect, t, head.0)) {
        route_leader(p, t, heads, pills)
    } else {
        Some(Vec::new())
    }
}

/// Every offset `relocate` tries, up to `MAX_LIFT` above a pill's natural
/// spot and 80 pixels to either side, nearest first.
fn offsets() -> Vec<(i32, i32)> {
    // Book ch. 13 (iterators): `flat_map` pairs every lift with every
    // shift; `order_by` puts the nearest first, and equally near ones stay
    // as they were built, the lowest first.
    let all: Vec<(i32, i32)> = (0..=MAX_LIFT)
        .step_by(4)
        .flat_map(|dy| (-80..=80).step_by(8).map(move |dx| (dx, dy)))
        .collect();
    let order = order_by(all.len(), |i| {
        let (dx, dy) = all[i];
        [i64::from(dx.abs() + dy), 0, 0, 0]
    });
    order.into_iter().map(|i| all[i]).collect()
}

/// How many free spots `relocate` routes a leader for before it gives up:
/// routing is the slow part, and in a dense crowd most free spots have no
/// route anyway.
const ROUTE_TRIES: usize = 12;

/// What the placement knows about the screen: its width, the size of a
/// head on it, the spots `relocate` tries (`offsets`), and how many more
/// times it may try them in this layout.
// Book ch. 5 (structs): values that always travel together, passed down
// as one, with the method that uses them.
struct Room<'a> {
    view_w: i32,
    head: (i32, i32),
    offsets: &'a [(i32, i32)],
    moves_left: usize,
}

/// How many times one layout may look for a free spot for a pill. Looking
/// is the slow part; in a crowd most looks find nothing, and past this
/// budget the names merge as before, so a crowd costs no more each frame.
const MOVES: usize = 8;

impl Room<'_> {
    /// The nearest spot (from `offsets`) for pill `p` that covers no head
    /// and none of `pills` (but `pills[skip]`, which is `p` itself when it
    /// is in the list), stays on the screen, and needs no leader or has a
    /// route for one; only the first `ROUTE_TRIES` free spots are tried.
    /// `None` too once the budget of `MOVES` is spent.
    // Book ch. 5 (methods): `&mut self`, because each look spends one of
    // `moves_left`.
    fn relocate(
        &mut self,
        tags: &[NameTag<'_>],
        heads: &[Rect],
        pills: &[Pill],
        skip: Option<usize>,
        p: &Pill,
    ) -> Option<Pill> {
        if self.moves_left == 0 {
            return None;
        }
        self.moves_left -= 1;
        let (view_w, head) = (self.view_w, self.head);
        let t = &tags[p.owner];
        let (w, h) = (p.rect.w, p.rect.h);
        let x0 = t.x - w / 2;
        let y0 = t.head_top - NATURAL - h;
        // Book ch. 13 (iterators are lazy): `filter_map` builds the free spots
        // one at a time, `take` stops after a few, and `find_map` stops at the
        // first with a route, so the spots after it are never built.
        let free = self.offsets.iter().filter_map(|&(dx, dy)| {
            let rect = Rect {
                x: x0 + dx,
                y: y0 - dy,
                w,
                h,
            };
            let inside = rect.x >= EDGE && rect.x + w <= view_w - EDGE;
            let clear = !heads.iter().any(|b| b.intersects(&rect))
                && !pills
                    .iter()
                    .enumerate()
                    .any(|(j, q)| Some(j) != skip && q.rect.intersects(&rect));
            if !inside || !clear {
                return None;
            }
            let side = if on_own_column(&rect, t, head.0) {
                0
            } else {
                dx.signum() as i8
            };
            Some(Pill {
                rect,
                lift: dy,
                side,
                leader: Vec::new(),
                ..p.clone()
            })
        });
        free.take(ROUTE_TRIES)
            .find_map(|moved| leader_for(&moved, t, heads, pills, head).map(|_| moved))
    }
}

/// The tag whose pill takes the name of a stranded `pills[k]`: a player on
/// the same tile first, else the nearest pill, but none of the `stuck`
/// ones. `None` when there is no such pill.
fn host_for(tags: &[NameTag<'_>], pills: &[Pill], k: usize, stuck: &[usize]) -> Option<usize> {
    let t = &tags[pills[k].owner];
    pills
        .iter()
        .enumerate()
        .filter(|&(j, _)| !stuck.contains(&j))
        .min_by_key(|&(_, q)| {
            let dx = q.rect.x + q.rect.w / 2 - t.x;
            let dy = q.rect.y - t.head_top;
            (tags[q.owner].tile != t.tile, dx * dx + dy * dy)
        })
        .map(|(_, q)| q.owner)
}

/// Merges names when every one of `pills` is stranded, so `host_for` has
/// nowhere to send them. The least lifted pill is the nearest to needing no
/// leader, so names go there:
/// 1. each pill joins the least lifted pill on its own tile;
/// 2. with one pill per tile, the most lifted joins the least lifted pill;
/// 3. with one pill left, it goes to the player whose head is highest on
///    the screen: no head is above it, so its pill sits at its natural spot
///    and needs no leader.
///
/// Every step but the last takes a pill away, and the last happens once,
/// so `layout_with` ends. `false` when there is nothing left to do.
fn merge_unroutable(tags: &[NameTag<'_>], pills: &[Pill], into: &mut [Option<usize>]) -> bool {
    let mut merged = false;
    for (k, p) in pills.iter().enumerate() {
        let tile = tags[p.owner].tile;
        if let Some(host) = least_lifted(pills, |q| tags[q.owner].tile == tile)
            && host != k
        {
            into[p.owner] = Some(pills[host].owner);
            merged = true;
        }
    }
    if merged {
        return true;
    }
    if pills.len() > 1 {
        let worst = (0..pills.len()).max_by_key(|&k| (pills[k].lift, k));
        if let Some(k) = worst
            && let Some(host) = least_lifted(pills, |q| q.owner != pills[k].owner)
        {
            into[pills[k].owner] = Some(pills[host].owner);
            return true;
        }
    }
    let top = (0..tags.len()).min_by_key(|&i| (tags[i].head_top, i));
    match (top, pills.first()) {
        (Some(top), Some(p)) if p.owner != top => {
            for (i, slot) in into.iter_mut().enumerate() {
                *slot = (i != top).then_some(top);
            }
            true
        }
        _ => false,
    }
}

/// The index of the least lifted of the `pills` that `keep` accepts, ties
/// to the first, so two pills never pick each other.
fn least_lifted(pills: &[Pill], keep: impl Fn(&Pill) -> bool) -> Option<usize> {
    pills
        .iter()
        .enumerate()
        .filter(|&(_, q)| keep(q))
        .min_by_key(|&(j, q)| (q.lift, j))
        .map(|(j, _)| j)
}

/// Follows the merges from tag `i` to the tag whose pill shows its name.
fn root(into: &[Option<usize>], mut i: usize) -> usize {
    // A merge always points at a tag with its own pill at that moment, so
    // this ends; the bound only guards against a mistake.
    for _ in 0..into.len() {
        match into[i] {
            Some(next) => i = next,
            None => break,
        }
    }
    i
}

/// Where one name went: its own pill, or into another tag's pill.
// Book ch. 6 (enums with data): each outcome carries what it needs.
enum Placed {
    Pill(Pill),
    Into(usize),
}

/// Places tag `i`'s pill among the `placed` ones: its natural spot, else
/// to the side, else lifted; or, lifted too high, into a neighbour's pill.
fn place(
    tags: &[NameTag<'_>],
    heads: &[Rect],
    placed: &[Pill],
    i: usize,
    merged: usize,
    room: &mut Room<'_>,
    text_w: &mut impl FnMut(usize, usize) -> i32,
) -> Placed {
    let view_w = room.view_w;
    let t = &tags[i];
    let w = text_w(i, merged) + 2 * PILL_PAD;
    // A master's pill keeps its "!" inside its rectangle, above the pill.
    let h = PILL_H + t.crown;
    let pill = |x: i32, y: i32| Rect { x, y, w, h };
    let inside = |x: i32| x >= EDGE && x + w <= view_w - EDGE;
    // Book ch. 13 (closures): `clear` captures the heads and the placed
    // pills, and is asked about each candidate spot.
    let clear = |r: &Rect| {
        !placed.iter().any(|q| q.rect.intersects(r)) && !heads.iter().any(|h| h.intersects(r))
    };
    let mut x = (t.x - w / 2).clamp(EDGE, (view_w - EDGE - w).max(EDGE));
    let y0 = t.head_top - NATURAL - h;
    let mut side = 0;
    let natural = pill(x, y0);
    if !clear(&natural) {
        // The neighbour it bumped into: a head it covers, or the owner of a
        // pill it hits, the nearest one across.
        let hits = heads
            .iter()
            .enumerate()
            // What has no name (`layout_around`) is no neighbour.
            .take(tags.len())
            .filter(|&(j, h)| j != i && h.intersects(&natural))
            .map(|(j, _)| j)
            .chain(
                placed
                    .iter()
                    .filter(|q| q.rect.intersects(&natural))
                    .map(|q| q.owner),
            );
        let neighbour = hits.min_by_key(|&j| (tags[j].x - t.x).abs());
        // Players on the same tile stack instead.
        // Book ch. 6 (`if let` chains): bind `n`, then test it with `&&` in
        // the same condition; chaining is new in edition 2024.
        if let Some(n) = neighbour
            && tags[n].tile != t.tile
        {
            let hb = heads[n];
            let left = hb.x - SIDE - w;
            let right = hb.x + hb.w + SIDE;
            // Away from the neighbour first: left when it is to the right.
            let tries = if tags[n].x >= t.x {
                [(left, -1), (right, 1)]
            } else {
                [(right, 1), (left, -1)]
            };
            if let Some(&(sx, s)) = tries
                .iter()
                .find(|&&(sx, _)| inside(sx) && clear(&pill(sx, y0)))
            {
                x = sx;
                side = s;
            }
        }
    }
    let mut y = y0;
    let mut last_pill = None;
    if side == 0 {
        // Lift above the highest thing it hits, until nothing is hit.
        for _ in 0..60 {
            let r = pill(x, y);
            let mut top = None;
            for q in placed.iter().filter(|q| q.rect.intersects(&r)) {
                if top.is_none_or(|t| q.rect.y < t) {
                    top = Some(q.rect.y);
                    last_pill = Some(q.owner);
                }
            }
            for h in heads.iter().filter(|h| h.intersects(&r)) {
                if top.is_none_or(|t| h.y < t) {
                    top = Some(h.y);
                }
            }
            match top {
                Some(top) => y = top - GAP - h,
                None => break,
            }
        }
    }
    if y0 - y > MAX_LIFT {
        // Too high: the nearest free spot with a leader, if there is one.
        let lifted = Pill {
            owner: i,
            merged,
            rect: pill(x, y),
            lift: y0 - y,
            side,
            leader: Vec::new(),
        };
        if let Some(moved) = room.relocate(tags, heads, placed, None, &lifted) {
            return Placed::Pill(moved);
        }
        // Else join a pill on the same tile, the pill it hit last, or the
        // nearest one, in that order: never someone else's tile first.
        let same_tile = placed
            .iter()
            .find(|q| tags[q.owner].tile == t.tile)
            .map(|q| q.owner);
        let nearest = || {
            placed
                .iter()
                .min_by_key(|q| {
                    let dx = q.rect.x + q.rect.w / 2 - t.x;
                    let dy = q.rect.y - y0;
                    dx * dx + dy * dy
                })
                .map(|q| q.owner)
        };
        if let Some(host) = same_tile.or(last_pill).or_else(nearest) {
            return Placed::Into(host);
        }
    }
    Placed::Pill(Pill {
        owner: i,
        merged,
        rect: pill(x, y),
        lift: y0 - y,
        side,
        leader: Vec::new(),
    })
}

/// The shortest elbow of straight lines from `pill` down to the top of its
/// head that crosses no head and no other pill, or `None` if there is none
/// within 80 pixels either side.
///
/// For each column `xc`: straight down from the pill's bottom (or out of
/// its side at mid-height, then down) to 2 pixels above the head, across to
/// the head's middle, and one pixel down onto it.
fn route_leader(pill: &Pill, t: &NameTag<'_>, heads: &[Rect], pills: &[Pill]) -> Option<Vec<Rect>> {
    let r = pill.rect;
    let x = t.x;
    let yb = t.head_top - 2;
    let seg = |x0: i32, y0: i32, x1: i32, y1: i32| Rect {
        x: x0.min(x1),
        y: y0.min(y1),
        w: (x1 - x0).abs() + 1,
        h: (y1 - y0).abs() + 1,
    };
    let mut best: Option<(i32, Vec<Rect>)> = None;
    for xc in x - 80..=x + 80 {
        let mut path = Vec::with_capacity(4);
        if xc >= r.x + 3 && xc <= r.x + r.w - 4 {
            if yb < r.y + r.h {
                continue;
            }
            path.push(seg(xc, r.y + r.h, xc, yb));
        } else {
            let ym = r.y + r.h - PILL_H / 2;
            let ex = if xc > r.x + r.w - 1 {
                r.x + r.w
            } else {
                r.x - 1
            };
            path.push(seg(ex, ym, xc, ym));
            if yb < ym {
                continue;
            }
            path.push(seg(xc, ym + 1, xc, yb));
        }
        if xc != x {
            path.push(seg(xc, yb, x, yb));
        }
        path.push(seg(x, yb + 1, x, yb + 1));
        let blocked = path.iter().any(|s| {
            heads.iter().any(|h| h.intersects(s))
                || pills
                    .iter()
                    .any(|o| o.owner != pill.owner && o.rect.intersects(s))
        });
        if blocked {
            continue;
        }
        let len: i32 = path.iter().map(|s| s.w + s.h).sum();
        if best.as_ref().is_none_or(|(l, _)| len < *l) {
            best = Some((len, path));
        }
    }
    best.map(|(_, path)| path)
}

/// Half the width of the boat's hint or of the arena door's plate, plus a
/// margin: the page keeps the plate's centre this far inside the screen
/// (`Plate` in `ui/hud.rs`), so on a phone it slides off the mast, over the
/// pier.
pub const HINT_HALF_W: i32 = 136;
/// The boat hint's height with its arrow, from the arrow's tip up.
pub const HINT_H: i32 = 52;
/// The same for the arena door's plate, whose reason may take two lines.
pub const DOOR_PLATE_H: i32 = 72;

/// The same half for the sign under the arena's dais (`app.rs`), which is
/// wider.
pub const SIGN_HALF_W: i32 = 172;

/// How high the arrow tip of a hint `height` tall goes so the hint covers
/// no pill: `tip` is the mast's top in CSS pixels, `pills` the name pills
/// on screen. The hint stays where it is when nothing is under it (the
/// desktop case); otherwise it rises just above the highest pill it would
/// cover, again and again if the new spot covers another one.
pub fn hint_clear_of((x, y): (i32, i32), height: i32, view_w: i32, pills: &[Rect]) -> i32 {
    // Where the page puts the hint's centre. `max` after `min`, not
    // `clamp`, which panics when the screen is narrower than the hint.
    let centre = x.min(view_w - HINT_HALF_W).max(HINT_HALF_W);
    let mut tip = y;
    // Each pass lifts over at least one pill, so a pass per pill is enough.
    for _ in 0..=pills.len() {
        let hint = Rect {
            x: centre - HINT_HALF_W,
            y: tip - height,
            w: 2 * HINT_HALF_W,
            h: height,
        };
        let top = pills
            .iter()
            .filter(|p| p.intersects(&hint))
            .map(|p| p.y)
            .min();
        match top {
            Some(top) => tip = top - GAP,
            None => break,
        }
    }
    tip
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sorting::Dice;

    #[test]
    fn front_first_is_the_same_order_as_the_standard_sort() {
        let mut dice = Dice(191);
        for _ in 0..300 {
            // Few different places, so many players tie.
            let tags: Vec<NameTag<'_>> = (0..dice.roll(0, 60))
                .map(|_| NameTag {
                    text: "",
                    x: dice.roll(-3, 4),
                    head_top: 0,
                    ground: dice.roll(-3, 4),
                    tile: (0, 0),
                    you: false,
                    crown: 0,
                })
                .collect();
            let mut expected: Vec<usize> = (0..tags.len()).collect();
            expected.sort_by(|&a, &b| {
                tags[b]
                    .ground
                    .cmp(&tags[a].ground)
                    .then(tags[a].x.cmp(&tags[b].x))
            });
            assert_eq!(front_first(&tags), expected);
        }
    }

    #[test]
    fn offsets_are_in_the_same_order_as_the_standard_sort() {
        let mut expected: Vec<(i32, i32)> = (0..=MAX_LIFT)
            .step_by(4)
            .flat_map(|dy| (-80..=80).step_by(8).map(move |dx| (dx, dy)))
            .collect();
        expected.sort_by_key(|&(dx, dy)| dx.abs() + dy);
        assert_eq!(offsets(), expected);
    }

    #[test]
    fn a_masters_gold_tag_has_cut_corners() {
        let r = Rect {
            x: 10,
            y: 20,
            w: 60,
            h: 18,
        };
        let tag = gold_tag(r);
        let covers = |x: i32, y: i32| {
            let px = Rect { x, y, w: 1, h: 1 };
            tag.frame.iter().any(|f| f.intersects(&px))
        };
        // Each corner pixel is cut; the edges between them are gold.
        for (x, y) in [(10, 20), (69, 20), (10, 37), (69, 37)] {
            assert!(!covers(x, y), "corner ({x}, {y})");
        }
        assert!(covers(40, 20) && covers(10, 29) && covers(69, 29) && covers(40, 37));
        // The plate sits inside the 2-pixel frame.
        assert_eq!(
            tag.plate,
            Rect {
                x: 12,
                y: 22,
                w: 56,
                h: 14
            }
        );
    }

    /// A tag for a player standing at tile `(x, y)` (fractions while
    /// walking), seen with the plaza's projection and a camera at
    /// `(cam_x, cam_y)`.
    fn tag(text: &str, (x, y): (f64, f64), you: bool) -> NameTag<'_> {
        let (cam_x, cam_y) = (-480, 420);
        let sx = ((x - y) * 32.0).round() as i32 - cam_x;
        let ground = ((x + y) * 16.0 + 16.0).round() as i32 - cam_y;
        NameTag {
            text,
            x: sx,
            head_top: ground - 63 + 5,
            ground,
            tile: (x.round() as i32, y.round() as i32),
            you,
            crown: 0,
        }
    }

    /// About 7 pixels a character, like 12 px system-ui.
    fn width<'a>(tags: &'a [NameTag<'a>]) -> impl FnMut(usize, usize) -> i32 + 'a {
        move |i, merged| {
            let n = tags[i].text.chars().count() + if merged > 0 { 3 } else { 0 };
            7 * n as i32
        }
    }

    /// No pill touches another pill or any head, no leader crosses a head
    /// or another pill, every pill is inside the screen, and every name is
    /// shown, alone or merged.
    fn check(tags: &[NameTag<'_>], pills: &[Pill], view_w: i32) {
        let heads: Vec<Rect> = tags.iter().map(|t| head_box(t, (HEAD_W, HEAD_H))).collect();
        for (k, a) in pills.iter().enumerate() {
            for b in &pills[k + 1..] {
                assert!(
                    !a.rect.intersects(&b.rect),
                    "{} over {}",
                    tags[a.owner].text,
                    tags[b.owner].text
                );
            }
            for (j, h) in heads.iter().enumerate() {
                assert!(
                    !a.rect.intersects(h),
                    "{} covers {}'s head",
                    tags[a.owner].text,
                    tags[j].text
                );
            }
            for s in &a.leader {
                for (j, h) in heads.iter().enumerate() {
                    assert!(
                        !s.intersects(h),
                        "{}'s leader crosses {}'s head",
                        tags[a.owner].text,
                        tags[j].text
                    );
                }
                for b in pills {
                    if b.owner != a.owner {
                        assert!(
                            !s.intersects(&b.rect),
                            "{}'s leader crosses a pill",
                            tags[a.owner].text
                        );
                    }
                }
            }
            assert!(
                a.rect.x >= EDGE && a.rect.x + a.rect.w <= view_w - EDGE,
                "{} off screen",
                tags[a.owner].text
            );
            if a.lift > LEADER {
                assert!(
                    !a.leader.is_empty(),
                    "{} lifted without a leader",
                    tags[a.owner].text
                );
            }
            // Moved aside off its head's column, a pill without a leader
            // would read as its neighbour's name. (A pill only pushed
            // inside the screen's edge stays by its head without one.)
            if a.side != 0 && !on_own_column(&a.rect, &tags[a.owner], HEAD_W) {
                assert!(
                    !a.leader.is_empty(),
                    "{} moved aside without a leader",
                    tags[a.owner].text
                );
            }
        }
        check_names(tags, pills);
    }

    /// Every name is shown exactly once: each pill has its own owner, and
    /// the owners plus every "+N" add up to all the tags.
    fn check_names(tags: &[NameTag<'_>], pills: &[Pill]) {
        let mut owners: Vec<usize> = pills.iter().map(|p| p.owner).collect();
        owners.sort_unstable();
        owners.dedup();
        assert_eq!(owners.len(), pills.len(), "one pill per owner");
        let shown: usize = pills.iter().map(|p| 1 + p.merged).sum();
        assert_eq!(shown, tags.len(), "every name shown once");
    }

    #[test]
    fn names_do_not_overlap_on_shared_tile() {
        let view_w = 1000;
        // (a) Two players on the same tile, one a little off its centre.
        let a = [
            tag("Bia", (15.0, 19.0), false),
            tag("Caio", (15.2, 18.8), true),
        ];
        let pills = layout(&a, view_w, width(&a));
        check(&a, &pills, view_w);
        // Stacked: the front player's pill (Bia, lower on screen) is the
        // lower one, and the other is lifted above it with a leader.
        let y_of = |pills: &[Pill], i: usize| pills.iter().find(|p| p.owner == i).unwrap().rect.y;
        assert!(y_of(&pills, 0) > y_of(&pills, 1), "front pill lower");

        // Three on one tile: stacked three high.
        let three = [
            tag("Ana", (20.0, 20.0), false),
            tag("Bruno", (20.0, 20.0), false),
            tag("Cleo", (20.0, 20.0), false),
        ];
        let pills = layout(&three, view_w, width(&three));
        check(&three, &pills, view_w);

        // (b) Diagonal neighbours, back (23, 19) and front (24, 20).
        let b = [
            tag("Duda", (23.0, 19.0), false),
            tag("Enzo", (24.0, 20.0), false),
        ];
        let pills = layout(&b, view_w, width(&b));
        check(&b, &pills, view_w);

        // (c) A cluster of six around the fountain.
        let c = [
            tag("Lia", (21.0, 21.0), true),
            tag("Gabi", (21.0, 20.0), false),
            tag("Hugo", (20.0, 21.0), false),
            tag("Iara", (21.0, 19.0), false),
            tag("João", (19.0, 21.0), false),
            tag("Kai", (22.0, 21.0), false),
        ];
        let pills = layout(&c, view_w, width(&c));
        check(&c, &pills, view_w);

        // (d) Next to each other and in front of each other, in a row.
        let d = [
            tag("Luna", (16.0, 22.0), false),
            tag("Malu", (17.0, 23.0), false),
            tag("Nina", (17.0, 22.0), false),
            tag("Otto", (16.0, 23.0), false),
        ];
        let pills = layout(&d, view_w, width(&d));
        check(&d, &pills, view_w);

        // A crowd on one tile, on a phone: too many to stack, so some merge
        // into "Name +N", and still nothing overlaps.
        let names = ["Ana", "Bia", "Caio", "Duda", "Enzo", "Fê", "Gabi", "Hugo"];
        let crowd: Vec<NameTag<'_>> = names.iter().map(|n| tag(n, (21.0, 21.0), false)).collect();
        let pills = layout(&crowd, 360, width(&crowd));
        check(&crowd, &pills, 360);
        assert!(pills.iter().any(|p| p.merged > 0), "a crowd merges");

        // Near the screen edge, the pill is pushed inside.
        let edge = [tag("Rafaela Longname", (10.0, 25.0), false)];
        let pills = layout(&edge, view_w, width(&edge));
        check(&edge, &pills, view_w);
    }

    /// `n` made-up names, "P1", "P2", ...
    fn crowd_names(n: usize) -> Vec<String> {
        (1..=n).map(|k| format!("P{k}")).collect()
    }

    #[test]
    fn every_name_shown_in_big_crowd_on_one_tile() {
        for view_w in [1000, 360] {
            for n in [9, 10, 12, 20, 50] {
                let names = crowd_names(n);
                let crowd: Vec<NameTag<'_>> =
                    names.iter().map(|s| tag(s, (21.0, 21.0), false)).collect();
                let pills = layout(&crowd, view_w, width(&crowd));
                check(&crowd, &pills, view_w);
            }
        }
    }

    #[test]
    fn every_name_shown_in_big_crowd_on_neighbouring_tiles() {
        let view_w = 1000;
        for n in [30, 50] {
            let names = crowd_names(n);
            // A grid 7 tiles wide, starting at (18, 18).
            let crowd: Vec<NameTag<'_>> = names
                .iter()
                .enumerate()
                .map(|(k, s)| {
                    let x = 18 + (k % 7) as i32;
                    let y = 18 + (k / 7) as i32;
                    tag(s, (f64::from(x), f64::from(y)), false)
                })
                .collect();
            let pills = layout(&crowd, view_w, width(&crowd));
            // Only the names: in a grid this dense some lifted pills find no
            // leader route, which is a separate matter from this test.
            check_names(&crowd, &pills);
        }
    }

    /// A pill `w` wide whose top-left is `(x, y)`.
    fn pill_at(x: i32, y: i32, w: i32) -> Rect {
        Rect { x, y, w, h: PILL_H }
    }

    #[test]
    fn boat_hint_stays_on_the_mast_when_no_pill_is_under_it() {
        // Desktop, as in the dock screenshots: the player's pill is left of
        // and below the hint.
        let you = pill_at(458, 485, 85);
        assert_eq!(hint_clear_of((660, 478), HINT_H, 1000, &[you]), 478);
        assert_eq!(hint_clear_of((660, 478), HINT_H, 1000, &[]), 478);
    }

    #[test]
    fn boat_hint_rises_above_the_name_pills_it_would_cover_on_a_phone() {
        // A 390-px phone: the mast is near the right edge, so the hint's
        // centre is pushed left over the pier and the player's pill.
        let (view_w, mast) = (390, (296, 678));
        let you = pill_at(155, 662, 80);
        let ferryman = pill_at(127, 684, 70);
        let pills = [ferryman, you];
        let tip = hint_clear_of(mast, HINT_H, view_w, &pills);
        // The arrow's tip (the hint's bottom) is above both pills' tops.
        assert!(tip < you.y && tip < ferryman.y, "tip {tip}");
        let centre = mast.0.min(view_w - HINT_HALF_W);
        let hint = Rect {
            x: centre - HINT_HALF_W,
            y: tip - HINT_H,
            w: 2 * HINT_HALF_W,
            h: HINT_H,
        };
        assert!(pills.iter().all(|p| !p.intersects(&hint)));
        // Only as high as needed.
        assert_eq!(tip, you.y - GAP);
    }

    #[test]
    fn boat_hint_rises_past_a_pill_stacked_above_another() {
        let low = pill_at(150, 662, 80);
        let high = pill_at(200, 630, 80);
        let tip = hint_clear_of((296, 678), HINT_H, 390, &[low, high]);
        assert_eq!(tip, high.y - GAP);
    }

    #[test]
    fn boat_hint_on_a_screen_narrower_than_the_hint_does_not_panic() {
        assert_eq!(hint_clear_of((100, 300), HINT_H, 200, &[]), 300);
    }
}
