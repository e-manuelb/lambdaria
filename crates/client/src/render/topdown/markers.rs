//! The signs over a master's name tag (spec 11, the M4 reference
//! `m4-art.js`): the yellow "!" of a lesson to play, the green check of a
//! master finished, and the blue "?" of a review due (the M3 badge's
//! colours, drawn as pixel art). Drawn by code, one art pixel at a time,
//! scaled by the scene's zoom like the characters, so they stay crisp.
//!
//! No browser APIs: the tests read what a `Recorder` was asked to draw.

use crate::masters::Marker;
use crate::render::color::Rgba;
use crate::render::paint::Paint;

use super::art::INK;

/// Every sign is this many art pixels tall, its bottom row on the same
/// line, so the check and the "?" sit where the "!" does.
pub const MARK_H: i32 = 15;

/// How long each of the "!"'s two frames lasts, in ms: it rises one art
/// pixel every other frame, a stepped bob, never a smooth slide.
pub const BOB_MS: f64 = 400.0;

/// The room a sign takes above the tag, in art pixels: its height and the
/// pixel the "!" rises.
pub const CROWN_ART: i32 = MARK_H + 1;

// The pictures, one string per row: `#` the dark outline, the letters the
// colours of `color`, `.` nothing. The reference's own rows (`m4-art.js`).
const BANG: [&str; 15] = [
    ".######.", "#yYYyyy#", "#yYYyyy#", "#yYyyyy#", "#yYyyyy#", "#yyyyyo#", "#yyyyyo#", ".#yyyo#.",
    "..#yo#..", "...##...", "........", "..####..", ".#yYyo#.", ".#yyoo#.", "..####..",
];

const CHECK: [&str; 15] = [
    ".........###.",
    "........#ggg#",
    "........#gGg#",
    ".......#gGg#.",
    ".......#gGg#.",
    "..###.#gGg#..",
    ".#ggg#gGg#...",
    ".#gGg#gGg#...",
    "..#gGgGg#....",
    "..#gGGGg#....",
    "...#gGg#.....",
    "....#g#......",
    ".....#.......",
    ".............",
    ".............",
];

/// The review "?": a round blue badge with a white "?", as the catalog's
/// `.rev` badge (M3), in the same 13 × 15 box as the check.
const REVIEW: [&str; 15] = [
    "....#####....",
    "..##bbbbb##..",
    ".#bbbwwwbbb#.",
    ".#bbwwbwwbb#.",
    "#bbbbbbwwbbb#",
    "#bbbbbwwbbbb#",
    "#bbbbwwbbbbb#",
    "#bbbbbbbbbbb#",
    "#bbbbwwbbbbb#",
    ".#bbbwwbbbb#.",
    ".#bbbbbbbbb#.",
    "..##bbbbb##..",
    "....#####....",
    ".............",
    ".............",
];

/// The colour of one letter of the pictures (`MPAL` in the reference).
fn color(c: u8) -> Option<Rgba> {
    // Book ch. 6 (match): one arm per letter; anything else is see-through.
    match c {
        b'#' => Some(INK),
        b'y' => Some(Rgba::hex(0xffd23f)),
        b'Y' => Some(Rgba::hex(0xfff3a0)),
        b'o' => Some(Rgba::hex(0xd9a020)),
        b'g' => Some(Rgba::hex(0x5ac86a)),
        b'G' => Some(Rgba::hex(0xb8f0be)),
        b'b' => Some(Rgba::hex(0x3f8fe0)),
        b'w' => Some(Rgba::hex(0xffffff)),
        _ => None,
    }
}

/// The picture of `marker`, or `None` for no sign.
fn rows(marker: Marker) -> Option<&'static [&'static str; 15]> {
    match marker {
        Marker::New => Some(&BANG),
        Marker::Done => Some(&CHECK),
        Marker::Review => Some(&REVIEW),
        Marker::None => None,
    }
}

/// How many art pixels the sign rises at `now_ms`: the "!" one pixel every
/// other `BOB_MS` frame, unless the player asked for less motion (`still`).
/// The check and the "?" stand still.
pub fn bob(marker: Marker, now_ms: f64, still: bool) -> i32 {
    let frame = (now_ms / BOB_MS).floor() as i64;
    i32::from(marker == Marker::New && !still && frame % 2 == 1)
}

/// Half the width of `marker`'s picture, in device pixels at `cell`
/// device pixels per art pixel; 0 for no sign.
pub fn half_width(marker: Marker, cell: i32) -> i32 {
    rows(marker).map_or(0, |rows| rows[0].len() as i32 * cell.max(1) / 2)
}

/// Where a sign's centre goes, in device pixels: over its master's head
/// (`head_x`), but never past the tag's span `(left, right)`, so it still
/// stands on the tag when the tag was pushed in from the screen edge or
/// away from another tag. `half` is the sign's half width (`half_width`).
/// A tag narrower than the sign gets it centred.
pub fn sign_x(head_x: i32, (left, right): (i32, i32), half: i32) -> i32 {
    let (lo, hi) = (left + half, right - half);
    if lo > hi {
        return (left + right) / 2;
    }
    head_x.clamp(lo, hi)
}

/// Draws `marker` centred on `cx`, its bottom row ending at `bottom`, at
/// `cell` device pixels per art pixel, raised `lift` art pixels (`bob`).
pub fn draw_marker<P: Paint>(
    out: &mut P,
    marker: Marker,
    (cx, bottom): (i32, i32),
    cell: i32,
    lift: i32,
) {
    let Some(rows) = rows(marker) else {
        return;
    };
    let cell = cell.max(1);
    let width = rows[0].len() as i32;
    let left = cx - width * cell / 2;
    let top = bottom - (MARK_H + lift) * cell;
    for (y, row) in rows.iter().enumerate() {
        let bytes = row.as_bytes();
        let mut x = 0;
        // One rectangle per run of the same colour in a row, not one per
        // pixel.
        while x < bytes.len() {
            let run = bytes[x..].iter().take_while(|&&c| c == bytes[x]).count();
            if let Some(c) = color(bytes[x]) {
                out.fill_rect(
                    left + x as i32 * cell,
                    top + y as i32 * cell,
                    run as i32 * cell,
                    cell,
                    c,
                );
            }
            x += run;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;

    #[test]
    fn every_picture_is_a_clean_grid() {
        for rows in [&BANG, &CHECK, &REVIEW] {
            let w = rows[0].len();
            assert!(rows.iter().all(|r| r.len() == w), "rows of one width");
            assert!(
                rows.iter()
                    .all(|r| r.bytes().all(|c| c == b'.' || color(c).is_some())),
                "only known colours"
            );
        }
        assert_eq!(BANG[0].len(), 8);
        assert_eq!(CHECK[0].len(), 13);
        assert_eq!(REVIEW[0].len(), 13);
    }

    #[test]
    fn the_sign_stays_over_the_head_but_on_the_tag() {
        let tag = (100, 200);
        // Head over the tag: the sign is right over the head.
        assert_eq!(sign_x(150, tag, 8), 150);
        // Head past either end (the tag was pushed in): the sign stops at
        // the nearest end, still wholly on the tag.
        assert_eq!(sign_x(40, tag, 8), 108);
        assert_eq!(sign_x(260, tag, 8), 192);
        // A tag narrower than the sign: centred on it.
        assert_eq!(sign_x(40, (100, 110), 8), 105);
        assert_eq!(half_width(Marker::New, 2), 8);
        assert_eq!(half_width(Marker::Done, 2), 13);
        assert_eq!(half_width(Marker::None, 2), 0);
    }

    #[test]
    fn the_bang_bobs_one_pixel_in_steps() {
        assert_eq!(bob(Marker::New, 0.0, false), 0);
        assert_eq!(bob(Marker::New, 399.0, false), 0);
        assert_eq!(bob(Marker::New, 400.0, false), 1);
        assert_eq!(bob(Marker::New, 799.0, false), 1);
        assert_eq!(bob(Marker::New, 800.0, false), 0);
        // Reduced motion, the check and the "?": no bob.
        assert_eq!(bob(Marker::New, 400.0, true), 0);
        assert_eq!(bob(Marker::Done, 400.0, false), 0);
        assert_eq!(bob(Marker::Review, 400.0, false), 0);
    }

    #[test]
    fn markers_scale_with_the_zoom_and_sit_on_the_line() {
        let mut out = Recorder::default();
        draw_marker(&mut out, Marker::New, (100, 200), 2, 0);
        // The 8 × 15 "!" at 2 device pixels per art pixel: 16 × 30.
        let left = out.rects.iter().map(|r| r.x).min().unwrap();
        let right = out.rects.iter().map(|r| r.x + r.w).max().unwrap();
        let top = out.rects.iter().map(|r| r.y).min().unwrap();
        let bottom = out.rects.iter().map(|r| r.y + r.h).max().unwrap();
        assert_eq!((left, right, top, bottom), (92, 108, 170, 200));
        // Its outline is the ink, its body the reference's yellow.
        assert!(out.rects.iter().any(|r| r.color == INK));
        assert!(out.rects.iter().any(|r| r.color == Rgba::hex(0xffd23f)));
        // Raised one art pixel by the bob: everything 2 device px higher.
        let mut up = Recorder::default();
        draw_marker(&mut up, Marker::New, (100, 200), 2, 1);
        assert_eq!(up.rects.iter().map(|r| r.y).min(), Some(168));
        // The check is green, the "?" blue; no marker draws nothing.
        let mut check = Recorder::default();
        draw_marker(&mut check, Marker::Done, (100, 200), 1, 0);
        assert!(check.rects.iter().any(|r| r.color == Rgba::hex(0x5ac86a)));
        let mut review = Recorder::default();
        draw_marker(&mut review, Marker::Review, (100, 200), 1, 0);
        assert!(review.rects.iter().any(|r| r.color == Rgba::hex(0x3f8fe0)));
        let mut none = Recorder::default();
        draw_marker(&mut none, Marker::None, (100, 200), 1, 0);
        assert!(none.rects.is_empty());
    }
}
