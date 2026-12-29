//! The signs over the leaders of the groups in the arena (M8 Task 8, the
//! approved reference m8-group-battle): where each one goes, so that none
//! covers another, a head or a panel, and what it is painted with.
//!
//! A sign takes the place of its leader's name pill (`names`), says who
//! leads and how the group stands, and opens the group's card when touched
//! (`scene.rs`). One with no free place is left out of the picture: the list
//! "Groups here" (`ui/group.rs`) says the same words and never lacks one.
//!
//! The placement and the colours use no browser API, so their tests run on
//! the host; only [`draw`] needs the canvas.

use lambdaria_shared::protocol::{GroupId, PlayerId};
use web_sys::CanvasRenderingContext2d;

use super::cache::FramePaint;
use super::color::Rgba;
use super::paint::Paint;
use super::rect::Rect;
use crate::study::group::SignState;
use crate::theme::Theme;
use crate::ui::icon::Icon;

/// A sign's height, in CSS pixels like everything here: a finger's 44 and
/// the frame around it.
pub const SIGN_H: i32 = 48;
/// The space at each end of a sign, the icon's side and the gap after it.
const PAD: i32 = 10;
const ICON: i32 = 20;
const ICON_GAP: i32 = 8;
/// Between a sign and its leader's hair, and between two signs.
const GAP: i32 = 4;
/// Signs stay this far inside the screen.
const EDGE: i32 = 4;
/// The step of the cut corners: two of them make each one.
const STEP: i32 = 3;

/// The fonts of the two lines: `--font-text` and `--font-mono`.
pub const WHOSE_FONT: &str = "700 13px \"Space Grotesk\",system-ui,sans-serif";
pub const HOW_FONT: &str = "400 12px \"Lambdaria Mono\",ui-monospace,monospace";
/// The middle of each line, from the top of the sign: two lines of 16 and
/// 14 pixels in the middle of it.
const WHOSE_Y: i32 = 18;
const HOW_Y: i32 = 33;

/// What the scene draws over a leader: the words are already in the
/// player's language (`ui::group::sign_text`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupSign {
    pub group: GroupId,
    pub leader: PlayerId,
    pub state: SignState,
    /// The player's own group.
    pub own: bool,
    /// "Rafa's group" and "2 of 4".
    pub whose: String,
    pub how: String,
}

/// Where a sign wants to be: over a head.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    /// The middle of the leader's head, and the top of its hair.
    pub x: i32,
    pub head_top: i32,
    /// Where the leader stands: the one nearest the viewer goes first.
    pub ground: i32,
    /// The sign's width (`width`).
    pub w: i32,
}

/// The width of a sign whose longer line is `text_w` wide, on a screen
/// `view_w` wide: a very long name is squeezed, never cut by the edge.
pub fn width(text_w: i32, view_w: i32) -> i32 {
    (text_w + 2 * PAD + ICON + ICON_GAP).min(view_w - 2 * EDGE)
}

/// The place of each of `spots`, in the same order, on a screen of `view`
/// pixels. None covers another, a head or a panel; `None` is a sign with
/// nowhere to go.
///
/// A sign goes right over its leader if it can. Where a panel is in the way
/// it goes right under the feet: from the other side of the panel it would be
/// read as somebody else's. Else it goes to the nearest free place, and up
/// before to the side, as a stack over one spot is still read as that spot's.
pub fn place(
    spots: &[Spot],
    view: (i32, i32),
    heads: &[Rect],
    panels: &[Rect],
) -> Vec<Option<Rect>> {
    // The nearest to the viewer first. Each one is put in its place in the
    // order: a room has few signs, and `sort` is a few kilobytes of the page
    // for each type it sorts.
    let key = |i: usize| (-spots[i].ground, spots[i].x);
    let mut order: Vec<usize> = Vec::new();
    for i in 0..spots.len() {
        let after = order.iter().position(|&other| key(other) > key(i));
        order.insert(after.unwrap_or(order.len()), i);
    }
    let mut placed: Vec<Option<Rect>> = vec![None; spots.len()];
    for i in order {
        let spot = spots[i];
        let first = Rect {
            // `max` after `min`, not `clamp`, which panics when the screen
            // is narrower than the sign.
            x: (spot.x - spot.w / 2).min(view.0 - EDGE - spot.w).max(EDGE),
            y: spot.head_top - GAP - SIGN_H,
            w: spot.w,
            h: SIGN_H,
        };
        let free = |r: &Rect| {
            let inside = r.x >= EDGE
                && r.y >= EDGE
                && r.x + r.w <= view.0 - EDGE
                && r.y + r.h <= view.1 - EDGE;
            // The gap all around, so that two signs never touch.
            let room = Rect {
                x: r.x - GAP,
                y: r.y - GAP,
                w: r.w + 2 * GAP,
                h: r.h + 2 * GAP,
            };
            inside
                && !heads.iter().chain(panels).any(|t| t.intersects(r))
                // Book ch. 13 (iterators): `flatten` skips the signs that
                // have no place (yet).
                && !placed.iter().flatten().any(|p| p.intersects(&room))
        };
        let under = Rect {
            y: spot.ground + GAP,
            ..first
        };
        // Most signs are alone, and stay there.
        placed[i] = if free(&first) {
            Some(first)
        } else if panels.iter().any(|p| p.intersects(&first)) && free(&under) {
            Some(under)
        } else {
            nearest(first, free)
        };
    }
    placed
}

/// The free place nearest to `first`: up to seven signs higher, two lower
/// (beside the head, or over the body) and 200 pixels to each side.
fn nearest(first: Rect, free: impl Fn(&Rect) -> bool) -> Option<Rect> {
    let mut best = None;
    let mut best_price = i32::MAX;
    let mut dy = -7 * (SIGN_H + GAP);
    while dy <= 2 * (SIGN_H + GAP) {
        let mut dx: i32 = -200;
        while dx <= 200 {
            // Twice the price to the side, and three times down, where bodies
            // are.
            let price = 2 * dx.abs() + if dy > 0 { 3 * dy } else { -dy };
            let r = Rect {
                x: first.x + dx,
                y: first.y + dy,
                ..first
            };
            // The price is the quick question, so it is asked first.
            if price < best_price && free(&r) {
                best = Some(r);
                best_price = price;
            }
            dx += 8;
        }
        dy += 4;
    }
    best
}

/// The sign at `(x, y)`, if a tap there is on one. They never overlap, so
/// there is at most one.
pub fn hit(x: i32, y: i32, signs: &[(GroupId, Rect)]) -> Option<GroupId> {
    signs
        .iter()
        .find(|(_, r)| x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h)
        .map(|(group, _)| *group)
}

/// The colours of a sign: the interface's, not the map's. A canvas cannot
/// read `styles/tokens.css`, so they are written here again and a test
/// compares the two, as with the names of the world map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colours {
    /// The thin outline: `--edge`, `--off-edge` or `--danger-edge`.
    pub edge: Rgba,
    /// `--bg`, or `--bg-2` for the player's own group.
    pub face: Rgba,
    /// `--text`, which is `--ico-line` too.
    pub text: Rgba,
    /// The second line: `--teal-text`, `--muted` or `--danger`.
    pub how: Rgba,
    pub icon_fill: Rgba,
    pub icon_metal: Rgba,
}

/// The colours of a sign in `state`. The player's own keeps its face only
/// while the group is open, as in the reference.
pub fn colours(theme: Theme, state: SignState, own: bool) -> Colours {
    // Book ch. 6 (match on a tuple): every pair of look and state has its
    // arm, and a fourth state would not compile until it has its colours.
    let (edge, how) = match (theme, state) {
        (Theme::Light, SignState::Open) => (0xbf7e1e, 0x11605a),
        (Theme::Light, SignState::Full) => (0xd8d0bf, 0x6b6255),
        (Theme::Light, SignState::Fighting) => (0xc0442e, 0xa93220),
        (Theme::Night, SignState::Open) => (0xf0b85a, 0x9ff0e4),
        (Theme::Night, SignState::Full) => (0x3a4258, 0xa9b1c4),
        (Theme::Night, SignState::Fighting) => (0xff8f7a, 0xff8f7a),
    };
    let own = own && state == SignState::Open;
    let (face, text, icon_fill, icon_metal) = match theme {
        Theme::Light => (
            if own { 0xfff6e4 } else { 0xfffbf2 },
            0x2b2620,
            0xe0a040,
            0xaab4c1,
        ),
        Theme::Night => (
            if own { 0x171e30 } else { 0x101524 },
            0xf1ead9,
            0xf0b85a,
            0xc9d2de,
        ),
    };
    Colours {
        edge: Rgba::hex(edge),
        face: Rgba::hex(face),
        text: Rgba::hex(text),
        how: Rgba::hex(how),
        icon_fill: Rgba::hex(icon_fill),
        icon_metal: Rgba::hex(icon_metal),
    }
}

/// `--shadow`: its colour, how far it falls and its blur.
fn shadow(theme: Theme) -> (&'static str, f64, f64) {
    match theme {
        Theme::Light => ("rgba(120, 80, 20, 0.26)", 5.0, 10.0),
        Theme::Night => ("rgba(240, 184, 90, 0.28)", 0.0, 12.0),
    }
}

/// The picture of a state: a flag to follow, a lock, a sword.
pub fn icon(state: SignState) -> Icon {
    match state {
        SignState::Open => Icon::Flag,
        SignState::Full => Icon::Lock,
        SignState::Fighting => Icon::Sword,
    }
}

/// The corners of a button's shape (`--step-btn`): two steps cut from the
/// top left and from the bottom right.
fn corners(r: Rect) -> [(i32, i32); 12] {
    let (left, top, right, bottom) = (r.x, r.y, r.x + r.w, r.y + r.h);
    let (one, two) = (STEP, 2 * STEP);
    [
        (left, top + two),
        (left + one, top + two),
        (left + one, top + one),
        (left + two, top + one),
        (left + two, top),
        (right, top),
        (right, bottom - two),
        (right - one, bottom - two),
        (right - one, bottom - one),
        (right - two, bottom - one),
        (right - two, bottom),
        (left, bottom),
    ]
}

/// Paints the icon in the square of `side` device pixels at `at`. The
/// drawing has 12 cells a side: each edge is rounded on its own, so the
/// cells meet with no seam at any size.
fn paint_icon(out: &mut impl Paint, icon: Icon, at: (i32, i32), side: f64, colours: &Colours) {
    let rows = icon.rows();
    let edge = |cell: usize| (cell as f64 * side / rows.len() as f64).round() as i32;
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.chars().enumerate() {
            let colour = match cell {
                '#' => colours.text,
                '+' => colours.icon_fill,
                '=' => colours.icon_metal,
                // The three icons of a sign have no other colour (a test
                // looks), and `.` is see-through.
                _ => continue,
            };
            out.fill_rect(
                at.0 + edge(x),
                at.1 + edge(y),
                edge(x + 1) - edge(x),
                edge(y + 1) - edge(y),
                colour,
            );
        }
    }
}

/// Draws `sign` in `r`. The context is in CSS pixels, `dpr` device pixels
/// each, and is left like that.
pub fn draw(ctx: &CanvasRenderingContext2d, sign: &GroupSign, r: Rect, theme: Theme, dpr: f64) {
    let colours = colours(theme, sign.state, sign.own);
    let shape = |r: Rect, colour: Rgba| {
        ctx.set_fill_style_str(colour.css_hex().as_str());
        ctx.begin_path();
        for (x, y) in corners(r) {
            // On a new path the first `line_to` only moves there.
            ctx.line_to(x.into(), y.into());
        }
        ctx.close_path();
        ctx.fill();
    };
    // The shadow is the outline's; it ignores the context's transform.
    let (shade, fall, blur) = shadow(theme);
    ctx.set_shadow_color(shade);
    ctx.set_shadow_offset_y(fall * dpr);
    ctx.set_shadow_blur(blur * dpr);
    shape(r, colours.edge);
    ctx.set_shadow_color("transparent");
    ctx.set_shadow_offset_y(0.0);
    ctx.set_shadow_blur(0.0);
    shape(
        Rect {
            x: r.x + 1,
            y: r.y + 1,
            w: r.w - 2,
            h: r.h - 2,
        },
        colours.face,
    );
    let device = |v: i32| (f64::from(v) * dpr).round() as i32;
    let _ = ctx.set_transform(1.0, 0.0, 0.0, 1.0, 0.0, 0.0);
    paint_icon(
        &mut FramePaint::new(ctx),
        icon(sign.state),
        (device(r.x + PAD), device(r.y + (SIGN_H - ICON) / 2)),
        f64::from(ICON) * dpr,
        &colours,
    );
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    ctx.set_text_align("left");
    ctx.set_text_baseline("middle");
    let left = f64::from(r.x + PAD + ICON + ICON_GAP);
    let room = f64::from(r.w - 2 * PAD - ICON - ICON_GAP);
    for (font, colour, text, y) in [
        (WHOSE_FONT, colours.text, &sign.whose, WHOSE_Y),
        (HOW_FONT, colours.how, &sign.how, HOW_Y),
    ] {
        ctx.set_font(font);
        ctx.set_fill_style_str(colour.css_hex().as_str());
        // With a width it squeezes a line that is longer.
        let _ = ctx.fill_text_with_max_width(text, left, f64::from(r.y + y), room);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;

    const STATES: [SignState; 3] = [SignState::Open, SignState::Full, SignState::Fighting];
    const PHONES: [(i32, i32); 2] = [(390, 844), (360, 800)];

    /// A leader's head, as large as the game draws it on a phone.
    fn head(spot: &Spot) -> Rect {
        Rect {
            x: spot.x - 16,
            y: spot.head_top,
            w: 32,
            h: 32,
        }
    }

    fn spot(x: i32, head_top: i32) -> Spot {
        Spot {
            x,
            head_top,
            ground: head_top + 60,
            w: 142,
        }
    }

    /// Every sign on the screen, off the others and off what is taken.
    fn check(placed: &[Option<Rect>], view: (i32, i32), taken: &[Rect]) {
        let shown: Vec<Rect> = placed.iter().flatten().copied().collect();
        for (i, a) in shown.iter().enumerate() {
            assert!(a.x >= 0 && a.x + a.w <= view.0, "{a:?} in {view:?}");
            assert!(a.y >= 0 && a.y + a.h <= view.1, "{a:?} in {view:?}");
            assert!(!taken.iter().any(|t| t.intersects(a)), "{a:?} on {taken:?}");
            for b in &shown[i + 1..] {
                assert!(!a.intersects(b), "{a:?} on {b:?}");
            }
        }
    }

    #[test]
    fn a_sign_alone_is_centred_over_its_leader() {
        let at = spot(200, 300);
        let placed = place(&[at], (390, 844), &[head(&at)], &[]);
        let r = placed[0].unwrap();
        assert_eq!((r.x + r.w / 2, r.y + r.h), (200, 300 - GAP));
    }

    #[test]
    fn a_sign_at_the_side_of_the_screen_stays_inside() {
        for x in [0, 389] {
            let at = spot(x, 300);
            let placed = place(&[at], (390, 844), &[head(&at)], &[]);
            assert!(placed[0].is_some());
            check(&placed, (390, 844), &[head(&at)]);
        }
    }

    #[test]
    fn a_leader_at_the_top_has_the_sign_beside_the_head() {
        let at = spot(200, 10);
        let taken = [head(&at)];
        let placed = place(&[at], (390, 844), &taken, &[]);
        assert!(placed[0].is_some());
        check(&placed, (390, 844), &taken);
    }

    #[test]
    fn eight_leaders_on_one_spot_have_eight_signs_on_a_phone() {
        for view in PHONES {
            let spots = [spot(view.0 / 2, 430); 8];
            let mut taken: Vec<Rect> = spots.iter().map(head).collect();
            // The panels at the top and at the bottom.
            for y in [0, view.1 - 60] {
                taken.push(Rect {
                    x: 0,
                    y,
                    w: view.0,
                    h: 60,
                });
            }
            let placed = place(&spots, view, &taken, &[]);
            assert!(placed.iter().all(Option::is_some), "{view:?} {placed:?}");
            check(&placed, view, &taken);
        }
    }

    #[test]
    fn eight_leaders_side_by_side_have_signs_that_do_not_touch() {
        for view in PHONES {
            let spots: Vec<Spot> = (0..8)
                .map(|i| spot(40 + 40 * i, 400 + 10 * (i % 3)))
                .collect();
            let taken: Vec<Rect> = spots.iter().map(head).collect();
            let placed = place(&spots, view, &taken, &[]);
            assert!(placed.iter().all(Option::is_some), "{view:?} {placed:?}");
            check(&placed, view, &taken);
        }
    }

    #[test]
    fn a_sign_goes_round_a_panel() {
        let at = spot(200, 200);
        let panel = Rect {
            x: 0,
            y: 0,
            w: 390,
            h: 170,
        };
        let placed = place(&[at], (390, 844), &[head(&at)], &[panel]);
        // Right under the feet, not on the far side of the panel.
        let r = placed[0].unwrap();
        assert_eq!((r.x + r.w / 2, r.y), (200, at.ground + GAP));
    }

    /// The boss's sign hides the leader down to the feet: there is no place
    /// under them, so the group's sign goes over the boss's.
    #[test]
    fn a_sign_goes_over_the_panel_that_hides_its_leader() {
        let at = spot(200, 300);
        let panel = Rect {
            x: 30,
            y: 290,
            w: 330,
            h: 90,
        };
        let placed = place(&[at], (390, 844), &[head(&at)], &[panel]);
        assert!(placed[0].unwrap().y + SIGN_H <= panel.y);
        check(&placed, (390, 844), &[head(&at), panel]);
    }

    /// Where somebody stands right under the leader, a sign on that head would
    /// hide it.
    #[test]
    fn a_sign_under_the_feet_covers_no_head() {
        let (at, other) = (spot(200, 200), spot(200, 270));
        let panel = Rect {
            x: 0,
            y: 0,
            w: 390,
            h: 170,
        };
        let heads = [head(&at), head(&other)];
        let placed = place(&[at], (390, 844), &heads, &[panel]);
        assert!(placed[0].is_some());
        check(&placed, (390, 844), &[heads[0], heads[1], panel]);
    }

    #[test]
    fn a_sign_with_no_room_is_left_out() {
        let all = Rect {
            x: 0,
            y: 0,
            w: 390,
            h: 844,
        };
        assert_eq!(place(&[spot(200, 300)], (390, 844), &[], &[all]), [None]);
    }

    #[test]
    fn the_longest_name_fits_a_phone() {
        assert_eq!(width(94, 360), 142);
        let w = width(900, 360);
        let at = Spot {
            w,
            ..spot(180, 300)
        };
        let placed = place(&[at], (360, 800), &[head(&at)], &[]);
        assert!(placed[0].is_some());
        check(&placed, (360, 800), &[head(&at)]);
    }

    #[test]
    fn a_tap_finds_the_sign_under_it() {
        let r = Rect {
            x: 10,
            y: 20,
            w: 100,
            h: SIGN_H,
        };
        let below = Rect { y: 80, ..r };
        let signs = [(GroupId(1), r), (GroupId(2), below)];
        assert_eq!(hit(10, 20, &signs), Some(GroupId(1)));
        assert_eq!(hit(109, 80, &signs), Some(GroupId(2)));
        assert_eq!(hit(110, 20, &signs), None);
        assert_eq!(hit(10, 20 + SIGN_H, &signs), None);
    }

    /// `styles/tokens.css` has the interface's colours: a token that changes
    /// must change here too.
    #[test]
    fn a_sign_wears_the_colours_of_the_theme() {
        let css = crate::css::rules(&crate::css::read("styles/tokens.css"));
        for (theme, name) in [(Theme::Light, "light"), (Theme::Night, "night")] {
            let selector = format!("[data-theme=\"{name}\"]");
            let is = |colour: Rgba, token: &str| {
                let value = crate::css::value(&css, "", &selector, token);
                assert_eq!(value, Some(colour.css_hex().as_str()), "{name} {token}");
            };
            for (state, edge, how) in [
                (SignState::Open, "--edge", "--teal-text"),
                (SignState::Full, "--off-edge", "--muted"),
                (SignState::Fighting, "--danger-edge", "--danger"),
            ] {
                let c = colours(theme, state, false);
                is(c.edge, edge);
                is(c.how, how);
                is(c.face, "--bg");
                is(c.text, "--text");
                is(c.icon_fill, "--ico-fill");
                is(c.icon_metal, "--ico-metal");
            }
            is(colours(theme, SignState::Open, true).face, "--bg-2");
            is(colours(theme, SignState::Full, true).face, "--bg");
            let (shade, fall, blur) = shadow(theme);
            let fall = if fall == 0.0 {
                "0".to_string()
            } else {
                format!("{fall}px")
            };
            // `css::value` writes a value with no space after a comma.
            let shade = shade.replace(", ", ",");
            let shadow = format!("drop-shadow(0 {fall} {blur}px {shade})");
            let value = crate::css::value(&css, "", &selector, "--shadow");
            assert_eq!(value, Some(shadow.as_str()), "{name}");
        }
    }

    #[test]
    fn the_icons_of_a_sign_are_drawn_whole() {
        for state in STATES {
            let cells = icon(state).rows().concat();
            assert!(cells.chars().all(|c| "#+=.".contains(c)), "{state:?}");
            for side in [20.0, 27.5, 40.0] {
                let mut out = Recorder::default();
                let colours = colours(Theme::Light, state, false);
                paint_icon(&mut out, icon(state), (0, 0), side, &colours);
                assert_eq!(
                    out.rects.len(),
                    cells.chars().filter(|&c| c != '.').count(),
                    "{state:?} at {side}"
                );
                assert!(out.rects.iter().all(|r| r.w > 0 && r.h > 0));
            }
        }
    }

    #[test]
    fn a_sign_has_the_shape_of_a_button() {
        let r = Rect {
            x: 0,
            y: 0,
            w: 100,
            h: SIGN_H,
        };
        let shape = corners(r);
        // The two whole corners, and the two that are cut.
        assert!(shape.contains(&(100, 0)) && shape.contains(&(0, SIGN_H)));
        assert!(!shape.contains(&(0, 0)) && !shape.contains(&(100, SIGN_H)));
    }
}
