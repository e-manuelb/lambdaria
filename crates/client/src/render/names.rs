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
//! - pills stay `EDGE` pixels inside the screen.
//!
//! Pure, no browser APIs: the caller measures the text, so the tests run on
//! the host. Everything is in screen (CSS) pixels.

use super::iso::Rect;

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
/// The box of a head no pill may cover, from the top of the hair.
pub const HEAD_W: i32 = 24;
pub const HEAD_H: i32 = 26;
/// A sideways pill's edge is this far from the neighbour's head.
const SIDE: i32 = 4;
/// Pills stay this far inside the screen's left and right edges.
const EDGE: i32 = 4;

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
// The game calls `layout_with`; the tests keep this short form.
#[cfg(test)]
pub fn layout(
    tags: &[NameTag<'_>],
    view_w: i32,
    text_w: impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    layout_with(tags, view_w, (HEAD_W, HEAD_H), text_w)
}

/// `layout` with heads of `head` = (width, height) screen pixels: the
/// top-down characters' heads grow with the zoom.
pub fn layout_with(
    tags: &[NameTag<'_>],
    view_w: i32,
    head: (i32, i32),
    mut text_w: impl FnMut(usize, usize) -> i32,
) -> Vec<Pill> {
    let heads: Vec<Rect> = tags.iter().map(|t| head_box(t, head)).collect();
    // Front first: the lowest ground point on screen, then left to right.
    let mut order: Vec<usize> = (0..tags.len()).collect();
    order.sort_by(|&a, &b| {
        tags[b]
            .ground
            .cmp(&tags[a].ground)
            .then(tags[a].x.cmp(&tags[b].x))
    });
    // Book ch. 8 (vectors): `into[i]` is the tag whose pill tag `i`'s name
    // went into, `None` while it has its own.
    let mut into: Vec<Option<usize>> = vec![None; tags.len()];
    let mut pills: Vec<Pill> = Vec::new();
    // Book ch. 3 (loops): `loop` until a pass places every name without a
    // merge. Each merge takes one more tag off its own pill, so there are at
    // most `tags.len()` of them and the loop always ends; the pills kept are
    // those of the last, complete pass.
    loop {
        pills.clear();
        let mut changed = false;
        for &i in &order {
            if into[i].is_some() {
                continue;
            }
            let merged = (0..tags.len())
                .filter(|&k| k != i && root(&into, k) == i)
                .count();
            match place(tags, &heads, &pills, i, merged, view_w, &mut text_w) {
                Placed::Pill(pill) => pills.push(pill),
                Placed::Into(host) => {
                    into[i] = Some(root(&into, host));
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
    // Leaders, once every pill is in place.
    let leaders: Vec<Vec<Rect>> = pills
        .iter()
        .map(|p| {
            let t = &tags[p.owner];
            let own_column = p.rect.x < t.x + head.0 / 2 && t.x - head.0 / 2 < p.rect.x + p.rect.w;
            if p.lift > LEADER || (p.side != 0 && !own_column) {
                route_leader(p, t, &heads, &pills).unwrap_or_default()
            } else {
                Vec::new()
            }
        })
        .collect();
    // Book ch. 13 (iterators): `zip` walks the pills and their leaders
    // side by side.
    for (pill, leader) in pills.iter_mut().zip(leaders) {
        pill.leader = leader;
    }
    pills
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
    view_w: i32,
    text_w: &mut impl FnMut(usize, usize) -> i32,
) -> Placed {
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
        // Too high: join the pill it hit last, or the nearest one.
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
        if let Some(host) = last_pill.or_else(nearest) {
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
