//! Where each speech bubble goes, and what it looks like, in screen
//! rectangles only (spec 11, style "E · Chat colorido" of
//! `speech-bubbles.html`; the arrangement of `chat-ui.html`, `LEIA.md`
//! item 4).
//!
//! - A bubble sits over its speaker's name pill, its tail pointing at the
//!   pill's middle; a pill moved aside takes its bubble along.
//! - Front speakers (lowest on screen) are placed first. Each bubble tries
//!   its natural spot, then slides sideways, then rises with a straight
//!   stem down to the pill; it never covers another bubble, a pill, a head
//!   or a HUD panel. On a phone, at each height it also tries finer slides
//!   and its line wrapped narrower (`NARROW_W`) before rising, so a crowd
//!   on a narrow screen keeps its bubbles in the scene.
//! - With no clean spot, chat open or closed, a bubble is never drawn
//!   over anything: it waits in a queue and shows when a spot frees up,
//!   within its own lifetime (the line is in the chat list either way).
//!   Your own bubble goes first, always (board row 231). Then the bubbles
//!   already on screen keep their turn, newest line first, so in a crowd
//!   the oldest bubble of another player is the one that yields (row
//!   238); then the queue, oldest line first. Typing dots come after the
//!   lines.
//! - A bubble with no spot counts as skipped ("dropped") only while the
//!   chat is open, its line in sight there; with the chat closed it waits
//!   ("queued").
//! - The tail always leaves from the flat part of the bottom edge, clear
//!   of the stepped corners, and the bubble and its shadow keep a gap
//!   above the pill, however tall the bubble (row 240).
//!
//! Pure, no browser APIs and no world or sprite types: the caller hands
//! in rectangles on the screen (CSS pixels) and measures the text, so the
//! tests run on the host.

use lambdaria_shared::text::VS16;

use super::color::Rgba;
use super::rect::Rect;
use crate::sorting::order_by;

/// The widest a bubble gets on a desktop and on a phone, border included.
pub const MAX_W: i32 = 160;
pub const MAX_W_PHONE: i32 = 132;
/// The narrower wrap a bubble tries when it finds no spot at its full
/// width (a crowd on a phone), border included.
pub const NARROW_W: i32 = 120;
/// The space between the border and the text, left and right, top and
/// bottom; the height of one line of text; at most this many lines.
pub const PAD_X: i32 = 6;
pub const PAD_Y: i32 = 4;
pub const LINE_H: i32 = 15;
pub const MAX_LINES: usize = 3;
/// The rows of the tail below the bubble, and the free rows between its
/// tip and the name pill (as many as the bubble's shadow has, so the
/// shadow never touches the pill).
pub const TAIL: i32 = 2;
const TIP_GAP: i32 = 2;
/// How far the tail's middle is from the bubble's left and right edges,
/// at least: past the stepped corner (3 pixels) and the tail's half
/// width (3), with a few flat pixels to spare, so the tail never melts
/// into a corner.
pub const TAIL_INSET: i32 = 9;
/// The narrowest bubble, so the tail fits between its corners.
const MIN_W: i32 = 2 * TAIL_INSET + 1;
/// The tail's (or the stem's) box for the overlap tests: 7 pixels wide.
const TAIL_HALF: i32 = 3;
/// Bubbles stay this far inside the screen.
const EDGE: i32 = 4;
/// The search: rise in steps of `LIFT_STEP` up to `MAX_LIFT`, and at each
/// height slide sideways in steps of `SLIDE`, `SLIDES` tries in all.
const LIFT_STEP: i32 = 6;
const MAX_LIFT: i32 = 96;
const SLIDE: i32 = 14;
const SLIDES: i32 = 12;
/// HUD panels are kept clear by this much on every side.
pub const HUD_MARGIN: i32 = 4;

/// Who is speaking; it picks the bubble's colours.
// Book ch. 6 (enums): three kinds of speaker, no data needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    You,
    Player,
    /// A master (NPC). None stands in the plaza yet; they come with the
    /// lessons (M3), and their colours are fixed now with the others.
    #[allow(dead_code)]
    Master,
}

/// The typing dots: three 3 × 3 squares 6 pixels apart, in this grey,
/// each rising 1 pixel in turn for `DOT_STEP_MS` (style E of
/// `speech-bubbles.html`).
pub const DOTS: Rgba = Rgba::hex(0x6a6880);
const DOT: i32 = 3;
const DOT_GAP: i32 = 6;
const DOT_STEP_MS: f64 = 140.0;
/// The width the dots take inside a bubble, as text would.
const DOTS_W: i32 = 18;

/// The dark ink of the outline and the text.
pub const INK: Rgba = Rgba::hex(0x1d1a24);
/// The soft shadow under a bubble, 1 pixel right and 2 down.
pub const SHADOW: Rgba = Rgba::BLACK.alpha(56);

/// A bubble's fill and outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    pub fill: Rgba,
    pub line: Rgba,
}

/// The colours of a bubble: pale yellow for your own, white for other
/// players, warm cream with a gold outline for masters.
pub fn colors(speaker: Speaker) -> Colors {
    // Book ch. 6 (match): every kind of speaker must be handled, so a new
    // one cannot be forgotten here.
    match speaker {
        Speaker::You => Colors {
            fill: Rgba::hex(0xffe08a),
            line: INK,
        },
        Speaker::Player => Colors {
            fill: Rgba::WHITE,
            line: INK,
        },
        Speaker::Master => Colors {
            fill: Rgba::hex(0xfff6e0),
            line: Rgba::hex(0xb8860b),
        },
    }
}

/// How long a bubble stays, in milliseconds: 6 s plus 0.04 s per
/// character, at most 10 s.
pub fn lifetime_ms(text: &str) -> f64 {
    let chars = text.chars().count() as f64;
    (6000.0 + 40.0 * chars).min(10_000.0)
}

/// `text` in lines at most `max_w` pixels wide (as `measure` says), at
/// most `MAX_LINES` of them, the last one ending in "…" when text is left
/// over. Words are kept whole; a word wider than a line is broken between
/// characters.
// Book ch. 13 (closures): `measure` is the canvas in the game and a
// character count in the tests.
pub fn wrap(text: &str, max_w: i32, mut measure: impl FnMut(&str) -> i32) -> Vec<String> {
    let mut fits = |s: &str| measure(s) <= max_w;
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let joined = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if fits(&joined) {
            cur = joined;
            continue;
        }
        if !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
        }
        cur = word.to_string();
        // A word too long for one line: cut it at the last character that
        // still fits, as many times as needed.
        while !fits(&cur) {
            // Book ch. 8 (strings): the cut must fall between characters,
            // so it uses `char_indices`, never a raw byte count.
            let mut cut = cur.len();
            for (at, c) in cur.char_indices().rev() {
                // VS16 colours the emoji before it: never cut the two apart.
                if c == VS16 {
                    continue;
                }
                if at > 0 && fits(&cur[..at]) {
                    cut = at;
                    break;
                }
                cut = at;
            }
            if cut == 0 {
                // Not even one character fits: keep one anyway, with its
                // VS16 if it has one.
                cut = cur
                    .char_indices()
                    .skip(1)
                    .find(|&(_, c)| c != VS16)
                    .map_or(cur.len(), |(at, _)| at);
            }
            let rest = cur.split_off(cut);
            lines.push(std::mem::replace(&mut cur, rest));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > MAX_LINES {
        lines.truncate(MAX_LINES);
        if let Some(last) = lines.last_mut() {
            while !last.is_empty() && !fits(&format!("{last}…")) {
                if last.pop() == Some(VS16) {
                    last.pop();
                }
            }
            let kept = last.trim_end().len();
            last.truncate(kept);
            last.push('…');
        }
    }
    lines
}

/// A bubble's size for its widest line, `text_w` pixels: the padding
/// around the text, and one `LINE_H` per line.
pub fn size(text_w: i32, lines: usize) -> (i32, i32) {
    let lines = lines.clamp(1, MAX_LINES) as i32;
    (
        (text_w + 2 * PAD_X).max(MIN_W),
        lines * LINE_H + 2 * PAD_Y - 1,
    )
}

/// The size of a bubble with typing dots: as one line of text, so the
/// line pops in at the same height.
pub fn typing_size() -> (i32, i32) {
    size(DOTS_W, 1)
}

/// The three typing dots inside a bubble at `rect`, at `now_ms`: in its
/// middle, the one whose turn it is 1 pixel higher. With reduced motion
/// (`still`) they stay in line.
pub fn dots(rect: Rect, now_ms: f64, still: bool) -> [Rect; 3] {
    let mid = rect.x + rect.w / 2;
    let cy = rect.y + rect.h / 2 - 1;
    let turn = (now_ms / DOT_STEP_MS).floor() as i64 % 3;
    // Book ch. 3 (arrays): `from_fn` builds the fixed-size array from its
    // index, with no `Vec` and no allocation.
    std::array::from_fn(|i| {
        let up = i32::from(!still && turn == i as i64);
        Rect {
            x: mid - 7 + i as i32 * DOT_GAP,
            y: cy - up,
            w: DOT,
            h: DOT,
        }
    })
}

/// Where the tail leaves a bubble at `rect` to point at `anchor_x`: right
/// under it when it can, else as close as the flat bottom edge allows.
pub fn tail_x(anchor_x: i32, rect: Rect) -> i32 {
    let (lo, hi) = (rect.x + TAIL_INSET, rect.x + rect.w - 1 - TAIL_INSET);
    // A bubble narrower than `MIN_W` cannot come from `size`; if one did,
    // its middle is the best there is (and `clamp` would panic).
    if lo > hi {
        return rect.x + rect.w / 2;
    }
    anchor_x.clamp(lo, hi)
}

/// One bubble to place.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Ask {
    /// Its speaker's head, as an index into `Scene::heads`; that head is
    /// no obstacle for this bubble.
    pub head: usize,
    /// Its speaker's name pill, an index into `Scene::pills`, if it has
    /// its own.
    pub pill: Option<usize>,
    /// Where the tail points: the middle of the pill, and the pill's top.
    pub anchor_x: i32,
    pub base: i32,
    /// Where the speaker stands on screen, for the front-first order.
    pub ground: i32,
    pub w: i32,
    pub h: i32,
    /// The size of the same line wrapped narrower ([`NARROW_W`]), if that
    /// differs: tried when the bubble finds no spot at full width.
    pub narrow: Option<(i32, i32)>,
    /// Whether it was on screen before: it keeps its turn over the queue.
    pub shown: bool,
    /// Whether it is your own: first, always.
    pub own: bool,
    /// Whether it shows typing dots, not a line: lines go first.
    pub typing: bool,
    /// When its line arrived (any number that grows, such as the
    /// message's id): the queue serves the oldest first.
    pub seq: i64,
}

/// What is already on the screen, and the screen's size.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub pills: &'a [Rect],
    pub heads: &'a [Rect],
    /// The HUD panels, already grown by `HUD_MARGIN`.
    pub hud: &'a [Rect],
    pub view_w: i32,
    pub view_h: i32,
    /// Whether the chat list is open; a bubble with no clean spot then
    /// counts as dropped (its line is in sight), else as queued. Only
    /// `check` reads it (debug builds and tests): `layout` places the
    /// bubbles the same either way, so the release build sets it and never
    /// reads it (board row 389).
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub chat_open: bool,
}

/// One bubble as placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    /// The `Ask` it answers, as an index into the list given to `layout`.
    pub ask: usize,
    pub rect: Rect,
    /// The tail, or the tail and the stem of a raised bubble: from the
    /// bubble's bottom down to the tip, 1 pixel above the pill.
    pub tail: Rect,
    /// How far it rose above its natural spot (0: none, no stem).
    pub lift: i32,
    /// It uses the narrow wrap (`Ask::narrow`), not the full one.
    pub narrow: bool,
}

/// The tail's box under a bubble at `rect`, pointing at `ask`.
fn tail_of(ask: &Ask, rect: Rect) -> Rect {
    let top = rect.y + rect.h;
    Rect {
        x: ask.anchor_x - TAIL_HALF,
        y: top,
        w: 2 * TAIL_HALF + 1,
        h: (ask.base - TIP_GAP - top).max(TAIL),
    }
}

/// Every rectangle bubble `i` must stay off: the other pills and heads,
/// the HUD panels, and the bubbles and tails placed so far.
// Book ch. 13 (iterators): `chain` joins the lists lazily, without
// copying them into a new vector; `filter` leaves out the speaker's own
// pill and head.
fn obstacles<'a>(
    ask: &'a Ask,
    scene: &'a Scene<'a>,
    placed: &'a [Placed],
) -> impl Iterator<Item = &'a Rect> + 'a {
    let pills = scene
        .pills
        .iter()
        .enumerate()
        .filter(move |&(k, _)| Some(k) != ask.pill)
        .map(|(_, r)| r);
    let heads = scene
        .heads
        .iter()
        .enumerate()
        .filter(move |&(k, _)| k != ask.head)
        .map(|(_, r)| r);
    let bubbles = placed.iter().flat_map(|p| [&p.rect, &p.tail]);
    pills.chain(heads).chain(scene.hud.iter()).chain(bubbles)
}

/// The indices of `asks` in the order they are placed, as [`layout`] says.
fn turns(asks: &[Ask]) -> Vec<usize> {
    order_by(asks.len(), |i| {
        let a = &asks[i];
        let queued = !a.shown;
        // Three yes-or-no questions in one number: `true` is 1, and the
        // first question weighs more than the other two together.
        let rank = 4 * i64::from(!a.own) + 2 * i64::from(a.typing) + i64::from(queued);
        [
            rank,
            // On screen: the newest first. Waiting: the oldest first.
            if queued { a.seq } else { -a.seq },
            // The lowest ground point on screen (the front) first.
            -i64::from(a.ground),
            i64::from(a.anchor_x),
        ]
    })
}

/// Places the bubbles of `asks` that have a clean spot. The ones left
/// out wait for a later frame: called every frame, this is the queue.
/// Your own bubble goes first; then lines before dots; then the bubbles
/// already on screen, newest line first (the oldest yields); then the
/// queue, oldest line first; then front to back.
pub fn layout(asks: &[Ask], scene: &Scene<'_>) -> Vec<Placed> {
    let mut placed: Vec<Placed> = Vec::with_capacity(asks.len());
    for i in turns(asks) {
        let ask = &asks[i];
        let full = (ask.w, ask.h);
        // Book ch. 6 (`match` on an `Option`): a bubble with a narrow wrap
        // (on a phone) tries, at each height in turn, its full width in
        // steps of `SLIDE`, then of 1 pixel, then the narrow wrap, so it
        // keeps low rather than rising into its neighbours' room. Without
        // one (a desktop), the usual search over every height first, and
        // only then the 1-pixel steps.
        let found = match ask.narrow {
            Some(narrow) => find_spot(
                ask,
                &[(full, SLIDE), (full, 1), (narrow, 1)],
                scene,
                &placed,
            )
            .map(|(spot, n)| (spot, n == 2)),
            None => find_spot(ask, &[(full, SLIDE)], scene, &placed)
                .or_else(|| find_spot(ask, &[(full, 1)], scene, &placed))
                .map(|(spot, _)| (spot, false)),
        };
        if let Some(((rect, tail, lift), narrow)) = found {
            placed.push(Placed {
                ask: i,
                rect,
                tail,
                lift,
                narrow,
            });
        }
    }
    placed
}

/// The natural spot: centred over the pill, its tail just above it, kept
/// inside the screen.
#[cfg(test)]
fn natural(ask: &Ask, view_w: i32) -> Rect {
    Rect {
        x: (ask.anchor_x - ask.w / 2).clamp(EDGE, (view_w - EDGE - ask.w).max(EDGE)),
        y: (ask.base - TIP_GAP - TAIL - ask.h).max(EDGE),
        w: ask.w,
        h: ask.h,
    }
}

/// The first clean spot for `ask`, trying each of `tries` (a size and a
/// slide step) at each height from the natural one up: centred first,
/// then sliding left and right in turn, as far as the tail stays on the
/// flat part. Returns the spot and which try found it.
fn find_spot(
    ask: &Ask,
    tries: &[((i32, i32), i32)],
    scene: &Scene<'_>,
    placed: &[Placed],
) -> Option<((Rect, Rect, i32), usize)> {
    let clear = |r: &Rect| !obstacles(ask, scene, placed).any(|o| o.intersects(r));
    for lift in (0..=MAX_LIFT).step_by(LIFT_STEP as usize) {
        // Book ch. 13 (iterators): `enumerate` numbers the tries, so the
        // caller learns which size won.
        for (n, &((w, h), slide)) in tries.iter().enumerate() {
            let y = ask.base - TIP_GAP - TAIL - h - lift;
            // Off the top, or below the screen's bottom (a speaker at the
            // very edge, who needs to go higher).
            if y < EDGE || y + h > scene.view_h - EDGE {
                continue;
            }
            // As many slides as reach `SLIDES * SLIDE` pixels to each side.
            for k in 0..=SLIDES * SLIDE / slide {
                // 0, -slide, +slide, -2 slide, +2 slide, ...
                let side = if k % 2 == 1 { 1 } else { -1 };
                let dx = side * (k + 1) / 2 * slide;
                if dx.abs() > w / 2 - EDGE {
                    continue;
                }
                let x =
                    (ask.anchor_x - w / 2 + dx).clamp(EDGE, (scene.view_w - EDGE - w).max(EDGE));
                let rect = Rect { x, y, w, h };
                // The tail must leave from the flat part of the bottom edge.
                if tail_x(ask.anchor_x, rect) != ask.anchor_x {
                    continue;
                }
                let tail = tail_of(ask, rect);
                if clear(&rect) && clear(&tail) {
                    return Some(((rect, tail, lift), n));
                }
            }
        }
    }
    None
}

/// The reference's console check (`chat-ui.html`, `bubbles-check`).
/// Only the tests and the debug log use it, so a release build leaves it
/// out (`cfg`, as for `debug.rs`).
#[cfg(any(test, debug_assertions))]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Check {
    /// Bubbles shown.
    pub n: usize,
    /// Bubbles or tails over another bubble, a pill or a head.
    pub overlaps: usize,
    /// Bubbles risen with a stem.
    pub lifted: usize,
    /// Bubbles left out for want of room while the chat is open.
    pub dropped: usize,
    /// Bubbles waiting for room while the chat is closed.
    pub queued: usize,
    /// Bubbles under a HUD panel.
    pub under_hud: usize,
    /// Bubbles cut by the screen's edge.
    pub cut: usize,
}

/// Checks the bubbles of `layout`: none covers another bubble, a pill, a
/// head or a HUD panel, and none leaves the screen.
#[cfg(any(test, debug_assertions))]
pub fn check(asks: &[Ask], placed: &[Placed], scene: &Scene<'_>) -> Check {
    let waiting = asks.len() - placed.len();
    let (dropped, queued) = if scene.chat_open {
        (waiting, 0)
    } else {
        (0, waiting)
    };
    let mut c = Check {
        n: placed.len(),
        dropped,
        queued,
        lifted: placed.iter().filter(|p| p.lift > 0).count(),
        ..Check::default()
    };
    for (k, b) in placed.iter().enumerate() {
        let ask = &asks[b.ask];
        let hits = |r: &Rect| b.rect.intersects(r) || b.tail.intersects(r);
        c.overlaps += placed[k + 1..]
            .iter()
            .filter(|o| hits(&o.rect) || o.tail.intersects(&b.rect))
            .count();
        c.overlaps += scene
            .pills
            .iter()
            .enumerate()
            .filter(|&(j, r)| Some(j) != ask.pill && hits(r))
            .count();
        c.overlaps += scene
            .heads
            .iter()
            .enumerate()
            .filter(|&(j, r)| j != ask.head && hits(r))
            .count();
        if scene.hud.iter().any(|r| b.rect.intersects(r)) {
            c.under_hud += 1;
        }
        let r = b.rect;
        if r.x < 0 || r.y < 0 || r.x + r.w > scene.view_w || r.y + r.h > scene.view_h {
            c.cut += 1;
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use std::cmp::Reverse;

    use super::*;
    use crate::sorting::Dice;

    #[test]
    fn turns_are_in_the_same_order_as_the_standard_sort() {
        let mut dice = Dice(370);
        for _ in 0..300 {
            // Few different values, so many bubbles tie.
            let asks: Vec<Ask> = (0..dice.roll(0, 60))
                .map(|_| Ask {
                    own: dice.roll(0, 8) == 0,
                    typing: dice.roll(0, 2) == 0,
                    shown: dice.roll(0, 2) == 0,
                    seq: i64::from(dice.roll(-1, 3)),
                    ground: dice.roll(-1, 2),
                    anchor_x: dice.roll(-1, 2),
                    ..Ask::default()
                })
                .collect();
            let mut expected: Vec<usize> = (0..asks.len()).collect();
            expected.sort_by_key(|&i| {
                let a = &asks[i];
                let queued = !a.shown;
                (
                    !a.own,
                    a.typing,
                    queued,
                    if queued { a.seq } else { -a.seq },
                    Reverse(a.ground),
                    a.anchor_x,
                )
            });
            assert_eq!(turns(&asks), expected);
        }
    }

    /// About 7 pixels a character, like 12 px system-ui; VS16 draws
    /// nothing of its own, as on the canvas.
    fn chars(s: &str) -> i32 {
        7 * s.chars().filter(|&c| c != VS16).count() as i32
    }

    const PILL_H: i32 = 18;
    const HEAD: (i32, i32) = (24, 26);

    /// A speaker whose head's middle is at `x` and whose hair starts at
    /// `head_top`, with a pill `pill_w` wide right above it; and a bubble
    /// `w` × `h` for it.
    struct Who {
        x: i32,
        head_top: i32,
        w: i32,
        h: i32,
    }

    fn who(x: i32, head_top: i32) -> Who {
        Who {
            x,
            head_top,
            w: 90,
            h: 22,
        }
    }

    /// The pills, heads and asks of `people`, each with its own pill.
    fn scene_of(people: &[Who]) -> (Vec<Rect>, Vec<Rect>, Vec<Ask>) {
        let heads: Vec<Rect> = people
            .iter()
            .map(|p| Rect {
                x: p.x - HEAD.0 / 2,
                y: p.head_top,
                w: HEAD.0,
                h: HEAD.1,
            })
            .collect();
        let pills: Vec<Rect> = people
            .iter()
            .map(|p| Rect {
                x: p.x - 20,
                y: p.head_top - 6 - PILL_H,
                w: 40,
                h: PILL_H,
            })
            .collect();
        let asks = people
            .iter()
            .enumerate()
            .map(|(i, p)| Ask {
                head: i,
                pill: Some(i),
                anchor_x: p.x,
                base: pills[i].y,
                ground: p.head_top + 60,
                w: p.w,
                h: p.h,
                ..Ask::default()
            })
            .collect();
        (pills, heads, asks)
    }

    fn scene<'a>(
        pills: &'a [Rect],
        heads: &'a [Rect],
        hud: &'a [Rect],
        chat_open: bool,
    ) -> Scene<'a> {
        Scene {
            pills,
            heads,
            hud,
            view_w: 1000,
            view_h: 800,
            chat_open,
        }
    }

    fn clean(c: Check) {
        assert_eq!((c.overlaps, c.under_hud, c.cut), (0, 0, 0), "{c:?}");
    }

    #[test]
    fn bubble_fill_by_speaker() {
        assert_eq!(colors(Speaker::You).fill, Rgba::hex(0xffe08a));
        assert_eq!(colors(Speaker::Player).fill, Rgba::hex(0xffffff));
        assert_eq!(colors(Speaker::Master).fill, Rgba::hex(0xfff6e0));
        // Players have the dark outline, masters a gold one.
        assert_eq!(colors(Speaker::You).line, INK);
        assert_eq!(colors(Speaker::Player).line, INK);
        assert_eq!(colors(Speaker::Master).line, Rgba::hex(0xb8860b));
    }

    #[test]
    fn bubble_lifetime_formula() {
        assert_eq!(lifetime_ms(""), 6000.0);
        assert_eq!(lifetime_ms("oi!"), 6120.0);
        // 50 characters: 6 s + 2 s.
        assert_eq!(lifetime_ms(&"a".repeat(50)), 8000.0);
        // Characters, not bytes: "ção" is 3.
        assert_eq!(lifetime_ms("ção"), 6120.0);
        // Capped at 10 s from 100 characters on.
        assert_eq!(lifetime_ms(&"a".repeat(100)), 10_000.0);
        assert_eq!(lifetime_ms(&"a".repeat(200)), 10_000.0);
    }

    #[test]
    fn wraps_to_three_lines_with_ellipsis() {
        let max = MAX_W - 2 * PAD_X; // 148 px, 21 characters
        // Short: one line.
        assert_eq!(wrap("oi!", max, chars), vec!["oi!"]);
        // Words stay whole across lines.
        let two = wrap("fiz ontem! o mestre do borrow pega pesado", max, chars);
        assert_eq!(two, vec!["fiz ontem! o mestre", "do borrow pega pesado"]);
        // Too long: three lines, the last ending in "…", all within width.
        let long = "quem quer revisar ownership comigo antes do duelo de amanhã na arena? \
                    trago café e paciência para todo mundo";
        let lines = wrap(long, max, chars);
        assert_eq!(lines.len(), MAX_LINES);
        assert!(lines[2].ends_with('…'), "{lines:?}");
        assert!(lines.iter().all(|l| chars(l) <= max), "{lines:?}");
        // One long word is broken between characters.
        let word = wrap(
            "supercalifragilisticexpialidocious_rust_ownership",
            max,
            chars,
        );
        assert_eq!(word.len(), 3);
        assert!(word.iter().all(|l| chars(l) <= max));
        assert_eq!(word[0], "supercalifragilistice");
        // Multi-byte characters are never split.
        let accents = wrap(&"ção ".repeat(30), max, chars);
        assert_eq!(accents.len(), 3);
        assert!(accents[2].ends_with('…'));
        // Emoji with their variation selectors stay readable.
        assert_eq!(wrap("❤️ ☀️", max, chars), vec!["❤️ ☀️"]);
    }

    #[test]
    fn natural_place_when_free() {
        let (pills, heads, asks) = scene_of(&[who(500, 400)]);
        let s = scene(&pills, &heads, &[], false);
        let placed = layout(&asks, &s);
        assert_eq!(placed.len(), 1);
        let b = placed[0];
        assert_eq!(b.lift, 0);
        // Centred over the pill, the tail's tip 1 pixel above it.
        assert_eq!(b.rect.x, 500 - 45);
        assert_eq!(b.rect.y + b.rect.h + TAIL + TIP_GAP, pills[0].y);
        assert_eq!(b.tail.y + b.tail.h, pills[0].y - TIP_GAP);
        clean(check(&asks, &placed, &s));
    }

    #[test]
    fn slides_sideways_on_overlap() {
        // A HUD panel over the left half of the natural spot.
        let (pills, heads, asks) = scene_of(&[who(500, 400)]);
        let natural = natural(&asks[0], 1000);
        let hud = [Rect {
            x: natural.x - 100,
            y: natural.y - 10,
            w: 110,
            h: 40,
        }];
        let s = scene(&pills, &heads, &hud, false);
        let placed = layout(&asks, &s);
        assert_eq!(placed.len(), 1);
        let b = placed[0];
        assert_eq!(b.lift, 0, "same height");
        assert!(b.rect.x > natural.x, "slid to the right");
        // The tail still leaves from the bubble's bottom edge, at the pill.
        assert!(b.rect.x + TAIL_INSET <= 500 && 500 <= b.rect.x + b.rect.w - TAIL_INSET);
        clean(check(&asks, &placed, &s));
    }

    #[test]
    fn rises_with_stem_when_sides_blocked() {
        // Two panels over the natural row, left and right of the pill's
        // column, too wide apart to slide past: only rising helps, with
        // the stem going down between them.
        let (pills, heads, asks) = scene_of(&[who(500, 400)]);
        let natural = natural(&asks[0], 1000);
        let row = |x: i32, w: i32| Rect {
            x,
            y: natural.y,
            w,
            h: natural.h - 4,
        };
        let hud = [row(300, 190), row(510, 190)];
        let s = scene(&pills, &heads, &hud, false);
        let placed = layout(&asks, &s);
        assert_eq!(placed.len(), 1);
        let b = placed[0];
        assert!(b.lift > 0, "raised");
        assert!(b.rect.y + b.rect.h <= hud[0].y, "above the panel");
        // The stem runs straight from the bubble down to the pill.
        assert_eq!(b.tail.y, b.rect.y + b.rect.h);
        assert_eq!(b.tail.y + b.tail.h, pills[0].y - TIP_GAP);
        assert_eq!(check(&asks, &placed, &s).lifted, 1);
    }

    /// Pills laid out by the name pills' own layout for speakers at
    /// `(name, x, head_top, tile)`, their heads, and one ask per speaker
    /// with its own pill, saying `say(owner)`.
    fn crowd(
        spots: &[(&'static str, i32, i32, (i32, i32))],
        say: impl Fn(usize) -> &'static str,
    ) -> (Vec<Rect>, Vec<Rect>, Vec<Ask>) {
        use super::super::names::{self, HEAD_H, HEAD_W, NameTag};
        let tags: Vec<NameTag<'_>> = spots
            .iter()
            .map(|&(text, x, head_top, tile)| NameTag {
                text,
                x,
                head_top,
                ground: head_top + 58,
                tile,
                you: false,
                crown: 0,
            })
            .collect();
        let laid = names::layout(&tags, 1000, |i, merged| {
            chars(tags[i].text) + if merged > 0 { 21 } else { 0 }
        });
        let pills = laid.iter().map(|p| p.rect).collect();
        let heads = tags
            .iter()
            .map(|t| Rect {
                x: t.x - HEAD_W / 2,
                y: t.head_top,
                w: HEAD_W,
                h: HEAD_H,
            })
            .collect();
        let asks = laid
            .iter()
            .enumerate()
            .map(|(k, p)| {
                let (w, h) = size(chars(say(p.owner)), 1);
                Ask {
                    head: p.owner,
                    pill: Some(k),
                    anchor_x: p.rect.x + p.rect.w / 2,
                    base: p.rect.y,
                    ground: tags[p.owner].ground,
                    w,
                    h,
                    ..Ask::default()
                }
            })
            .collect();
        (pills, heads, asks)
    }

    #[test]
    fn never_overlaps_pill_head_or_hud() {
        let hud = [Rect {
            x: 0,
            y: 0,
            w: 220,
            h: 60,
        }];
        let texts = [
            "oi!",
            "eba",
            "fiz ontem",
            "❤️ ☀️",
            "tô indo",
            "sim",
            "alguém?",
            "bora estudar?",
        ];
        // A plaza scene: two rows of neighbours and one speaker right
        // under a HUD panel. Everyone gets a clean bubble, chat open or
        // not, some slid or raised.
        let spaced = [
            ("Ana", 300, 400, (18, 22)),
            ("Bia", 400, 410, (19, 22)),
            ("Caio", 500, 400, (20, 22)),
            ("Duda", 600, 412, (21, 22)),
            ("Enzo", 350, 345, (18, 20)),
            ("Fê", 450, 352, (19, 20)),
            ("Gabi", 550, 345, (20, 20)),
            ("Lia", 90, 110, (5, 5)),
        ];
        let (pills, heads, asks) = crowd(&spaced, |i| texts[i]);
        for chat_open in [false, true] {
            let s = scene(&pills, &heads, &hud, chat_open);
            let placed = layout(&asks, &s);
            let c = check(&asks, &placed, &s);
            clean(c);
            assert_eq!(c.n, asks.len(), "room for everyone: {c:?}");
            // Every bubble's tail points at its own pill.
            for b in &placed {
                let pill = pills[asks[b.ask].pill.unwrap()];
                assert_eq!(b.tail.y + b.tail.h, pill.y - TIP_GAP);
            }
        }
        // A tight crowd around one tile, all talking, with the chat open:
        // the bubbles without a clean spot are left out, and none of the
        // others covers anything.
        let tight = [
            ("Ana", 420, 400, (20, 20)),
            ("Bia", 470, 410, (21, 20)),
            ("Caio", 520, 400, (22, 20)),
            ("Duda", 575, 412, (23, 20)),
            ("Enzo", 450, 352, (20, 18)),
            ("Fê", 545, 352, (22, 18)),
            ("Gabi", 498, 380, (21, 19)),
            ("Hugo", 498, 380, (21, 19)),
        ];
        let (pills, heads, asks) = crowd(&tight, |i| texts[i]);
        let s = scene(&pills, &heads, &hud, true);
        let placed = layout(&asks, &s);
        let c = check(&asks, &placed, &s);
        clean(c);
        assert!(c.n >= 3, "the front ones still talk: {c:?}");
        assert_eq!(c.n + c.dropped, asks.len());
    }

    #[test]
    fn skipped_when_no_room_and_chat_open() {
        // A speaker right under a panel that fills the top of the screen.
        let (pills, heads, asks) = scene_of(&[who(500, 120)]);
        let hud = [Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: 80,
        }];
        // Chat open: the bubble is left out, its line is in the list.
        let s = scene(&pills, &heads, &hud, true);
        let placed = layout(&asks, &s);
        assert!(placed.is_empty());
        let c = check(&asks, &placed, &s);
        assert_eq!((c.n, c.dropped), (0, 1));
        // Chat closed: it waits in the queue instead of covering the
        // panel.
        let s = scene(&pills, &heads, &hud, false);
        let placed = layout(&asks, &s);
        assert!(placed.is_empty());
        let c = check(&asks, &placed, &s);
        assert_eq!((c.n, c.queued, c.dropped), (0, 1, 0));
    }

    /// The tight crowd of `never_overlaps_pill_head_or_hud`, everyone
    /// talking.
    fn tight_crowd() -> (Vec<Rect>, Vec<Rect>, Vec<Ask>) {
        let tight = [
            ("Ana", 420, 400, (20, 20)),
            ("Bia", 470, 410, (21, 20)),
            ("Caio", 520, 400, (22, 20)),
            ("Duda", 575, 412, (23, 20)),
            ("Enzo", 450, 352, (20, 18)),
            ("Fê", 545, 352, (22, 18)),
            ("Gabi", 498, 380, (21, 19)),
            ("Hugo", 498, 380, (21, 19)),
        ];
        let texts = [
            "fiz ontem! o mestre",
            "eba, bora junto",
            "supercalifragilistic",
            "alguém aí?",
            "tô indo agora",
            "quem topa?",
            "bora estudar?",
            "oi gente",
        ];
        crowd(&tight, |i| texts[i])
    }

    #[test]
    fn never_overlaps_when_chat_closed() {
        let hud = [Rect {
            x: 0,
            y: 0,
            w: 220,
            h: 60,
        }];
        let (pills, heads, mut asks) = tight_crowd();
        // Whatever was on screen last frame and whoever you are.
        for (shown, own) in [(false, None), (true, None), (false, Some(3))] {
            for (k, a) in asks.iter_mut().enumerate() {
                a.shown = shown;
                a.own = own == Some(k);
                a.seq = k as i64;
            }
            let s = scene(&pills, &heads, &hud, false);
            let placed = layout(&asks, &s);
            let c = check(&asks, &placed, &s);
            clean(c);
            assert!(c.queued > 0, "too many for the room: {c:?}");
            assert_eq!(c.n + c.queued, asks.len());
            assert_eq!(c.dropped, 0, "nothing dropped with the chat closed");
        }
    }

    /// Two speakers side by side under a panel across the screen: there
    /// is room for one bubble only, it cannot rise.
    fn one_spot() -> (Vec<Rect>, Vec<Rect>, Vec<Ask>, [Rect; 1]) {
        let (pills, heads, mut asks) = scene_of(&[who(500, 120), who(530, 120)]);
        for (k, a) in asks.iter_mut().enumerate() {
            a.seq = k as i64;
        }
        let top = natural(&asks[0], 1000).y;
        let hud = [Rect {
            x: 0,
            y: 0,
            w: 1000,
            h: top,
        }];
        (pills, heads, asks, hud)
    }

    #[test]
    fn queued_bubble_appears_when_spot_frees() {
        let (pills, heads, mut asks, hud) = one_spot();
        let s = scene(&pills, &heads, &hud, false);
        // Frame 1: both new; the older line (0) gets the spot, 1 waits.
        let placed = layout(&asks, &s);
        assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [0]);
        assert_eq!(check(&asks, &placed, &s).queued, 1);
        // Frame 2: 0 is on screen and keeps its spot, even if 1 comes
        // to stand in front of it.
        asks[0].shown = true;
        asks[1].ground = asks[0].ground + 50;
        let placed = layout(&asks, &s);
        assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [0]);
        // Frame 3: 0's line is over; 1 takes the free spot.
        let rest = [asks[1]];
        let placed = layout(&rest, &s);
        assert_eq!(placed.len(), 1);
        clean(check(&rest, &placed, &s));
    }

    #[test]
    fn own_bubble_first_in_queue() {
        let (pills, heads, mut asks, hud) = one_spot();
        let s = scene(&pills, &heads, &hud, false);
        // Your line (1) is newer and further back, yet goes first.
        asks[1].own = true;
        asks[0].ground = asks[1].ground + 50;
        let placed = layout(&asks, &s);
        assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [1]);
        // Another bubble already on screen keeps its spot over the queue,
        // but not over yours (`own_bubble_has_queue_priority`).
        asks[1].own = false;
        asks[0].shown = true;
        let placed = layout(&asks, &s);
        assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [0]);
    }

    /// Board row 231: with the chat closed, your own line is never stuck
    /// in the queue behind bubbles already on screen.
    #[test]
    fn own_bubble_has_queue_priority() {
        let (pills, heads, mut asks, hud) = one_spot();
        // Bubble 0 is on screen; your newer line (1) arrives.
        asks[0].shown = true;
        asks[1].own = true;
        for chat_open in [false, true] {
            let s = scene(&pills, &heads, &hud, chat_open);
            let placed = layout(&asks, &s);
            assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [1]);
        }
        // In the tight crowd, chat closed, everyone talking and on screen
        // already: yours shows wherever you stand, unless the pills and
        // heads around you leave no clean spot even for you alone.
        let (pills, heads, mut asks) = tight_crowd();
        let s = scene(&pills, &heads, &[], false);
        let mut seen = 0;
        for you in 0..asks.len() {
            for (k, a) in asks.iter_mut().enumerate() {
                a.shown = true;
                a.own = k == you;
                a.seq = k as i64;
            }
            let placed = layout(&asks, &s);
            let alone = !layout(&asks[you..=you], &s).is_empty();
            assert_eq!(placed.iter().any(|p| p.ask == you), alone, "you = {you}");
            seen += usize::from(alone);
            clean(check(&asks, &placed, &s));
        }
        assert!(
            seen > asks.len() / 2,
            "most spots in the crowd fit you: {seen}"
        );
    }

    /// Board row 238: when two bubbles want the one free spot, the oldest
    /// line of another player yields, and it is skipped ("dropped") only
    /// with the chat open; with the chat closed it waits ("queued").
    #[test]
    fn oldest_other_bubble_yields_first() {
        let (pills, heads, mut asks, hud) = one_spot();
        // Both on screen already (two players talking together), 0 the
        // older line: 1 keeps the spot, whoever stands in front.
        for a in &mut asks {
            a.shown = true;
        }
        for front in [0, 1] {
            asks[front].ground = asks[1 - front].ground + 50;
            let s = scene(&pills, &heads, &hud, true);
            let placed = layout(&asks, &s);
            assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [1]);
            let c = check(&asks, &placed, &s);
            assert_eq!((c.n, c.dropped, c.queued), (1, 1, 0));
            let s = scene(&pills, &heads, &hud, false);
            let placed = layout(&asks, &s);
            let c = check(&asks, &placed, &s);
            assert_eq!((c.n, c.dropped, c.queued), (1, 0, 1));
        }
        // With room for both, nobody yields, chat open or not.
        let (pills, heads, mut asks) = scene_of(&[who(300, 400), who(700, 400)]);
        for (k, a) in asks.iter_mut().enumerate() {
            a.shown = true;
            a.seq = k as i64;
        }
        for chat_open in [false, true] {
            let s = scene(&pills, &heads, &[], chat_open);
            let c = check(&asks, &layout(&asks, &s), &s);
            assert_eq!((c.n, c.dropped, c.queued), (2, 0, 0));
        }
    }

    /// Typing dots yield to lines, and a line yields to nothing but your
    /// own bubble.
    #[test]
    fn typing_dots_yield_to_lines() {
        let (pills, heads, mut asks, hud) = one_spot();
        asks[0].typing = true;
        asks[0].shown = true;
        let s = scene(&pills, &heads, &hud, false);
        let placed = layout(&asks, &s);
        assert_eq!(placed.iter().map(|p| p.ask).collect::<Vec<_>>(), [1]);
    }

    /// Board row 240: a 3-line bubble (200 × "a") pushed to the side by a
    /// neighbour keeps its tail on the flat part of its bottom edge, and a
    /// clear gap above the name pill, shadow included.
    #[test]
    fn three_line_bubble_keeps_tail_and_gap_above_pill() {
        let max = MAX_W - 2 * PAD_X;
        let lines = wrap(&"a".repeat(200), max, chars);
        assert_eq!(lines.len(), 3);
        let widest = lines.iter().map(|l| chars(l)).max().unwrap();
        let (w, h) = size(widest, lines.len());
        // Alice, with Bob's pill and head close on her right (as in the
        // QA shot), and a panel over her left: the bubble must slide.
        let mut people = [who(460, 400), who(500, 380)];
        people[0].w = w;
        people[0].h = h;
        let (pills, heads, mut asks) = scene_of(&people);
        asks.truncate(1);
        for hud_right in [0, 380, 400, 420] {
            let hud = [Rect {
                x: 0,
                y: 0,
                w: hud_right,
                h: 330,
            }];
            let s = scene(&pills, &heads, &hud, false);
            let placed = layout(&asks, &s);
            assert_eq!(placed.len(), 1, "hud to {hud_right}");
            let b = placed[0];
            clean(check(&asks, &placed, &s));
            // The tail is right under the pill's middle, clear of the
            // stepped corners (3 pixels) by more than its half width.
            assert_eq!(tail_x(asks[0].anchor_x, b.rect), asks[0].anchor_x);
            let tx = asks[0].anchor_x;
            assert!(tx - TAIL_HALF > b.rect.x + 3, "{b:?}");
            assert!(tx + TAIL_HALF < b.rect.x + b.rect.w - 1 - 3, "{b:?}");
            // The shadow's 2 rows below the bubble stay 2 rows above the
            // pill (and the tail's tip too).
            let pill = pills[0];
            assert!(pill.y - (b.rect.y + b.rect.h + 2) >= 2, "{b:?}");
            assert_eq!(b.tail.y + b.tail.h, pill.y - TIP_GAP);
        }
    }

    #[test]
    fn tail_x_stays_on_the_flat_edge() {
        let r = Rect {
            x: 100,
            y: 0,
            w: 60,
            h: 22,
        };
        assert_eq!(tail_x(130, r), 130);
        assert_eq!(tail_x(90, r), 100 + TAIL_INSET);
        assert_eq!(tail_x(200, r), 159 - TAIL_INSET);
        // Even the narrowest bubble has room for it.
        let (w, _) = size(0, 1);
        let thin = Rect { w, ..r };
        assert_eq!(tail_x(0, thin), 100 + TAIL_INSET);
        assert_eq!(tail_x(1000, thin), 100 + TAIL_INSET);
    }

    #[test]
    fn dots_bounce_in_turn() {
        let (w, h) = typing_size();
        assert_eq!((w, h), size(DOTS_W, 1));
        let r = Rect {
            x: 100,
            y: 50,
            w,
            h,
        };
        let at = |t: f64| dots(r, t, false);
        // Three 3 × 3 dots, 6 pixels apart, around the middle.
        let d = at(0.0);
        assert_eq!(d.map(|d| (d.w, d.h)), [(3, 3); 3]);
        assert_eq!(d[1].x - d[0].x, 6);
        assert_eq!(d[2].x - d[1].x, 6);
        assert_eq!(d[0].x, 100 + w / 2 - 7);
        // One up at a time, each for 140 ms, in turn.
        let base = r.y + h / 2 - 1;
        assert_eq!(d.map(|d| d.y), [base - 1, base, base]);
        assert_eq!(at(140.0).map(|d| d.y), [base, base - 1, base]);
        assert_eq!(at(419.0).map(|d| d.y), [base, base, base - 1]);
        assert_eq!(at(420.0).map(|d| d.y), [base - 1, base, base]);
        // Reduced motion: still, in line.
        assert_eq!(dots(r, 140.0, true).map(|d| d.y), [base; 3]);
        // Inside the bubble's fill.
        for d in at(0.0) {
            assert!(d.x > r.x + 1 && d.x + d.w < r.x + r.w - 1);
            assert!(d.y > r.y + 1 && d.y + d.h < r.y + r.h - 1);
        }
    }

    #[test]
    fn never_placed_under_hud_rects() {
        // A 375 × 667 phone: the title panel at the top left, the map's
        // button at the top right, the chat button and the gestures at the
        // bottom, as `hud_panels` measures them (grown by `HUD_MARGIN`).
        let hud = [
            Rect {
                x: 4,
                y: 4,
                w: 176,
                h: 52,
            },
            Rect {
                x: 321,
                y: 2,
                w: 52,
                h: 52,
            },
            Rect {
                x: 8,
                y: 598,
                w: 60,
                h: 60,
            },
            Rect {
                x: 246,
                y: 598,
                w: 124,
                h: 60,
            },
        ];
        let spots = [
            ("Caio", 70, 95, (5, 3)),
            ("Bia", 90, 125, (5, 4)),
            ("Nara", 260, 115, (9, 3)),
            ("Otto", 190, 120, (8, 4)),
            ("Luna", 40, 200, (4, 6)),
            ("Rui", 300, 640, (10, 20)),
        ];
        let texts = [
            "oi, gente!",
            "fiz ontem! o mestre do",
            "quem topa um duelo",
            "bora!",
            "tô indo",
            "eba",
        ];
        let (pills, heads, asks) = crowd(&spots, |i| texts[i]);
        for chat_open in [false, true] {
            let s = Scene {
                view_w: 375,
                view_h: 667,
                ..scene(&pills, &heads, &hud, chat_open)
            };
            let placed = layout(&asks, &s);
            for b in &placed {
                assert!(!hud.iter().any(|h| h.intersects(&b.rect)), "{b:?}");
                assert!(!hud.iter().any(|h| h.intersects(&b.tail)), "{b:?}");
            }
            let c = check(&asks, &placed, &s);
            clean(c);
            assert_eq!(c.n + c.queued + c.dropped, asks.len());
        }
    }

    #[test]
    fn never_under_the_account_button_on_a_360_phone() {
        // A 360 × 800 phone with the chat sheet open (M2 Task 18b): the
        // place panel, the account button and the three buttons under it, the
        // map's button, the gestures and the sheet, grown by `HUD_MARGIN`. The
        // plaza crowd of the Designer's shot: Caio stands right under the
        // account button and says the longest line.
        let grow = |x: i32, y: i32, w: i32, h: i32| Rect {
            x: x - HUD_MARGIN,
            y: y - HUD_MARGIN,
            w: w + 2 * HUD_MARGIN,
            h: h + 2 * HUD_MARGIN,
        };
        let hud = [
            grow(6, 4, 130, 48),
            grow(6, 58, 201, 45),
            grow(310, 6, 44, 44),
            grow(138, 408, 214, 44),
            grow(0, 460, 360, 340),
        ];
        let spots = [
            ("Caio", 84, 152, (4, 5)),
            ("Bia", 148, 88, (6, 3)),
            ("Alice", 180, 168, (7, 6)),
            ("Enzo", 308, 136, (11, 5)),
            ("Gabi", 305, 200, (11, 7)),
            ("Duda", 180, 228, (7, 8)),
        ];
        let texts = [
            "alguém topa um duelo de Rust depois?",
            "oi!",
            "tô indo agora, bora junto?",
            "fiz ontem! o mestre do borrow pega pesado",
            "bora! encontro vocês no chafariz",
            "dica: leiam o porquê das questões",
        ];
        let (pills, heads, asks) = crowd(&spots, |i| texts[i]);
        let s = Scene {
            view_w: 360,
            view_h: 800,
            ..scene(&pills, &heads, &hud, true)
        };
        let placed = layout(&asks, &s);
        for b in &placed {
            assert!(!hud.iter().any(|h| h.intersects(&b.rect)), "{b:?}");
            assert!(!hud.iter().any(|h| h.intersects(&b.tail)), "{b:?}");
        }
        clean(check(&asks, &placed, &s));
    }

    #[test]
    fn vs16_not_counted_toward_width_or_cut() {
        let max = MAX_W - 2 * PAD_X; // 148 px, 21 characters
        // 21 coloured hearts fill one line: their VS16s take no room.
        let hearts = "❤\u{FE0F}".repeat(21);
        assert_eq!(wrap(&hearts, max, chars), vec![hearts.clone()]);
        // A long run is broken between whole emoji, and the "…" cut
        // keeps the last heart coloured.
        let lines = wrap(&"❤\u{FE0F}".repeat(80), max, chars);
        assert_eq!(lines.len(), MAX_LINES);
        assert!(lines.iter().all(|l| !l.starts_with(VS16)), "{lines:?}");
        assert!(lines[2].ends_with("❤\u{FE0F}…"), "{lines:?}");
    }

    #[test]
    fn vs16_never_split_from_its_emoji() {
        // On the canvas the colour form can be wider than the bare symbol;
        // a cut must never keep the symbol and leave its VS16 behind.
        let wide = |s: &str| {
            s.chars()
                .map(|c| if c == VS16 { 5 } else { 7 })
                .sum::<i32>()
        };
        // 13 px: one bare heart (7) fits, a coloured one (12) too, but a
        // heart and "…" (19) do not.
        for max in [10, 13, 30, 40] {
            let lines = wrap(&"❤\u{FE0F}".repeat(9), max, wide);
            for l in &lines {
                let body = l.trim_end_matches('…');
                assert!(!body.starts_with(VS16), "{max}: {lines:?}");
                assert!(body.is_empty() || body.ends_with(VS16), "{max}: {lines:?}");
            }
        }
    }

    #[test]
    fn size_adds_padding_and_lines() {
        assert_eq!(size(20, 1), (32, 22));
        assert_eq!(size(148, 3), (MAX_W, 52));
    }
}
/// The `?social` crowd on a phone with the chat open (M2 Task 18b): the
/// reference's four bubbles must stay in the scene, clear of the HUD.
#[cfg(test)]
mod phone_crowd {
    use super::super::names::{self, HEAD_H, HEAD_W, NameTag};
    use super::*;

    /// The test font: 7 pixels a character.
    fn chars(s: &str) -> i32 {
        7 * s.chars().count() as i32
    }

    /// A bubble's size for `text` wrapped at `max_w`, border included.
    fn sized(text: &str, max_w: i32) -> (i32, i32) {
        let lines = wrap(text, max_w - 2 * PAD_X, chars);
        let widest = lines.iter().map(|l| chars(l)).max().unwrap_or(0);
        size(widest, lines.len())
    }

    /// One person: name, tile offset from you, line (if any), message id.
    type Person = (&'static str, (i32, i32), Option<&'static str>, i64);

    /// The crowd of `debug.rs` (`?social`) around you, where the game
    /// puts it: Duda asks for (2, -5) and stands on the nearest free tile.
    const CROWD: [Person; 6] = [
        ("Lia", (0, 0), Some("tô indo agora, bora junto?"), -10),
        (
            "Caio",
            (1, 3),
            Some("alguém topa um duelo de Rust depois?"),
            -4,
        ),
        (
            "Enzo",
            (3, 2),
            Some("fiz ontem! o mestre do borrow pega pesado"),
            -1,
        ),
        (
            "Gabi",
            (3, -2),
            Some("bora! encontro vocês no chafariz"),
            -2,
        ),
        (
            "Duda",
            (1, -5),
            Some("dica: leiam o porquê das questões que errarem, ajuda muito"),
            -3,
        ),
        ("Bia", (-4, -6), None, 0),
    ];

    /// The HUD on a phone `w` wide whose chat sheet starts at `sheet`: the
    /// place, the row of buttons, the map's button, the gestures and the sheet, as `hud_panels` measures them in the game.
    fn hud(w: i32, sheet: i32) -> [Rect; 5] {
        let grow = |x: i32, y: i32, rw: i32, rh: i32| Rect {
            x: x - HUD_MARGIN,
            y: y - HUD_MARGIN,
            w: rw + 2 * HUD_MARGIN,
            h: rh + 2 * HUD_MARGIN,
        };
        [
            grow(6, 4, 130, 48),
            grow(6, 58, 201, 45),
            grow(w - 50, 6, 44, 44),
            grow(w - 222, sheet - 52, 214, 44),
            grow(0, sheet, w, 300),
        ]
    }

    /// Lays the crowd out for a few frames (the queue: shown bubbles keep
    /// their turn), you at `you` (your head's middle and top).
    fn frames(view: (i32, i32), you: (i32, i32), hud: &[Rect]) -> (Vec<Ask>, Vec<Placed>, Check) {
        let tags: Vec<NameTag<'_>> = CROWD
            .iter()
            .enumerate()
            .map(|(i, &(text, (dx, dy), _, _))| {
                let head_top = you.1 + 16 * (dx + dy);
                NameTag {
                    text,
                    x: you.0 + 32 * (dx - dy),
                    head_top,
                    ground: head_top + 58,
                    tile: (i as i32, i as i32),
                    you: i == 0,
                    crown: 0,
                }
            })
            .filter(|t| t.x > -14 && t.x < view.0 + 14 && t.head_top > -26)
            .collect();
        let pills = names::layout(&tags, view.0, |i, _| chars(tags[i].text));
        let pill_rects: Vec<Rect> = pills.iter().map(|p| p.rect).collect();
        let heads: Vec<Rect> = tags
            .iter()
            .map(|t| Rect {
                x: t.x - HEAD_W / 2,
                y: t.head_top,
                w: HEAD_W,
                h: HEAD_H,
            })
            .collect();
        let mut asks: Vec<Ask> = Vec::new();
        for (k, p) in pills.iter().enumerate() {
            let tag = &tags[p.owner];
            let Some(&(_, _, Some(text), seq)) = CROWD.iter().find(|c| c.0 == tag.text) else {
                continue;
            };
            let (w, h) = sized(text, MAX_W_PHONE);
            asks.push(Ask {
                head: p.owner,
                pill: Some(k),
                anchor_x: p.rect.x + p.rect.w / 2,
                base: p.rect.y,
                ground: tag.ground,
                w,
                h,
                narrow: Some(sized(text, NARROW_W)).filter(|&n| n != (w, h)),
                own: tag.you,
                seq,
                ..Ask::default()
            });
        }
        let scene = Scene {
            pills: &pill_rects,
            heads: &heads,
            hud,
            view_w: view.0,
            view_h: view.1,
            chat_open: true,
        };
        let mut placed = Vec::new();
        for _ in 0..4 {
            placed = layout(&asks, &scene);
            for b in &placed {
                asks[b.ask].shown = true;
            }
        }
        let c = check(&asks, &placed, &scene);
        (asks, placed, c)
    }

    #[test]
    fn four_bubbles_stay_in_the_scene_on_phones() {
        // 360 x 800 and 390 x 844, the chat sheet open, you where the
        // game's camera puts you.
        for (view, you, sheet) in [((360, 800), (180, 172), 500), ((390, 844), (195, 194), 544)] {
            let hud = hud(view.0, sheet);
            let (_, placed, c) = frames(view, you, &hud);
            assert!(placed.len() >= 4, "{view:?}: {placed:?}");
            for b in &placed {
                assert!(!hud.iter().any(|h| h.intersects(&b.rect)), "{view:?} {b:?}");
                assert!(!hud.iter().any(|h| h.intersects(&b.tail)), "{view:?} {b:?}");
            }
            assert_eq!(
                (c.overlaps, c.under_hud, c.cut),
                (0, 0, 0),
                "{view:?} {c:?}"
            );
        }
    }

    #[test]
    fn narrow_wrap_only_without_room() {
        // One speaker alone: the full-width bubble, at its natural spot.
        let ask = Ask {
            anchor_x: 180,
            base: 300,
            w: 120,
            h: 37,
            narrow: Some((96, 52)),
            ..Ask::default()
        };
        let scene = Scene {
            pills: &[],
            heads: &[],
            hud: &[],
            view_w: 360,
            view_h: 800,
            chat_open: true,
        };
        let placed = layout(&[ask], &scene);
        assert_eq!(placed.len(), 1);
        assert!(!placed[0].narrow && placed[0].lift == 0, "{placed:?}");
        assert_eq!(placed[0].rect.w, 120);
    }
}
