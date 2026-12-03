//! The click markers, drawn by code in art pixels like the tiles: the
//! target of your walk (four corner brackets that close in on the tile) and
//! "can't go there" (a small red cross that shakes once). No browser APIs,
//! so they are tested on the host.

use super::color::Rgba;
use super::paint::Paint;
use super::palette::Palette;
use super::tiles::TILE_PX;

/// How long the brackets take to close in, in ms.
const CLOSE_IN_MS: f64 = 180.0;
/// How far in from the tile edge the brackets settle, in art pixels.
const BRACKET_INSET: i32 = 3;
/// Length and thickness of each bracket arm.
const ARM: i32 = 7;
const THICK: i32 = 2;

/// How long the cross shakes, and its horizontal offsets in art pixels.
const SHAKE_MS: f64 = 240.0;
const SHAKE: [i32; 6] = [0, -2, 2, -1, 1, 0];
/// Half the size of the cross.
const CROSS_HALF: i32 = 5;

/// The target marker on the tile whose top-left art pixel is `(x, y)`,
/// `age_ms` after the click.
pub fn draw_target<P: Paint>(out: &mut P, (x, y): (i32, i32), age_ms: f64, pal: &Palette) {
    let t = (age_ms / CLOSE_IN_MS).clamp(0.0, 1.0);
    // Starts a few pixels outside the tile and closes in to its place.
    let inset = BRACKET_INSET - ((1.0 - t) * 4.0).round() as i32;
    let (l, r) = (x + inset, x + TILE_PX - inset);
    let (top, bottom) = (y + inset, y + TILE_PX - inset);
    // Each corner as (corner x, corner y, which way the arms go).
    let corners = [
        (l, top, 1, 1),
        (r, top, -1, 1),
        (l, bottom, 1, -1),
        (r, bottom, -1, -1),
    ];
    // A dark shadow one pixel down and right, then the light bracket.
    for (dx, color) in [(1, pal.ink), (0, pal.light)] {
        for &(cx, cy, sx, sy) in &corners {
            arm(out, cx + dx, cy + dx, sx, sy, color);
        }
    }
}

/// One L-shaped corner at `(cx, cy)`, its arms going right (`sx = 1`) or
/// left (`-1`), and down (`sy = 1`) or up (`-1`).
fn arm<P: Paint>(out: &mut P, cx: i32, cy: i32, sx: i32, sy: i32, color: Rgba) {
    // A rectangle that grows left or up from the corner starts `len` before
    // it, so both directions cover the corner pixel row or column.
    let start = |c: i32, s: i32, len: i32| if s > 0 { c } else { c - len };
    out.fill_rect(start(cx, sx, ARM), start(cy, sy, THICK), ARM, THICK, color);
    out.fill_rect(start(cx, sx, THICK), start(cy, sy, ARM), THICK, ARM, color);
}

/// The "can't go there" cross on the tile whose top-left art pixel is
/// `(x, y)`, `age_ms` after the click.
pub fn draw_refused<P: Paint>(out: &mut P, (x, y): (i32, i32), age_ms: f64, pal: &Palette) {
    let step = (age_ms.max(0.0) / (SHAKE_MS / SHAKE.len() as f64)) as usize;
    let shake = SHAKE.get(step).copied().unwrap_or(0);
    let cx = x + TILE_PX / 2 + shake;
    let cy = y + TILE_PX / 2;
    for (d, color) in [(1, pal.ink), (0, pal.region.accent)] {
        // Two diagonals of 2 × 2 squares.
        for i in -CROSS_HALF..CROSS_HALF {
            out.fill_rect(cx + i + d, cy + i + d, 2, 2, color);
            out.fill_rect(cx - i - 2 + d, cy + i + d, 2, 2, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;

    fn inside_tile(rec: &Recorder, slack: i32) -> bool {
        rec.rects.iter().all(|r| {
            r.x >= -slack
                && r.y >= -slack
                && r.x + r.w <= TILE_PX + slack + 1
                && r.y + r.h <= TILE_PX + slack + 1
        })
    }

    #[test]
    fn markers_use_the_palette_and_stay_on_their_tile() {
        let pal = Palette::plaza();
        let mut rec = Recorder::default();
        draw_target(&mut rec, (0, 0), 1_000.0, &pal);
        assert!(inside_tile(&rec, 0), "settled brackets sit inside the tile");
        assert!(rec.rects.iter().any(|r| r.color == pal.light));

        let mut rec = Recorder::default();
        draw_target(&mut rec, (0, 0), 0.0, &pal);
        assert!(inside_tile(&rec, 1), "closing in from just outside");

        let mut rec = Recorder::default();
        draw_refused(&mut rec, (0, 0), 50.0, &pal);
        assert!(inside_tile(&rec, 0));
        assert!(rec.rects.iter().any(|r| r.color == pal.region.accent));
    }
}
