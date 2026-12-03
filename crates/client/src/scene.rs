//! The game canvas. For now it only draws one placeholder grass tile in the
//! Atlas RPG style; the real tile engine comes in M1.

use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// Canvas size in CSS pixels.
pub const CANVAS_WIDTH: u32 = 320;
pub const CANVAS_HEIGHT: u32 = 192;

/// Tiles are 32x32 art pixels, each drawn as a 3x3 block of screen pixels.
const TILE: u32 = 32;
const SCALE: u32 = 3;

// Checked by the compiler: the scaled tile must fit the canvas, or `draw`
// would subtract past zero.
const _: () = assert!(TILE * SCALE <= CANVAS_WIDTH && TILE * SCALE <= CANVAS_HEIGHT);

/// Grass palette: the base and Atlas's `shade(base, -0.1)` and
/// `shade(base, 0.12)`.
const GRASS: &str = "#5f9a4f";
const GRASS_DARK: &str = "#568b47";
const GRASS_LIGHT: &str = "#72a664";

/// Top-left corner of each tuft, in art pixels. Fixed, so the tile looks
/// the same on every load.
const TUFTS: [(u32, u32); 7] = [
    (4, 5),
    (19, 3),
    (11, 13),
    (25, 15),
    (5, 23),
    (17, 25),
    (27, 27),
];

/// One filled rectangle, in art pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    pub color: &'static str,
}

/// The rectangles that make up the grass tile: the base, then for each tuft
/// three dark blades and a light tip on the middle one.
pub fn grass_tile() -> Vec<Rect> {
    let rect = |x, y, w, h, color| Rect { x, y, w, h, color };
    let mut rects = vec![rect(0, 0, TILE, TILE, GRASS)];
    // Book ch. 13 (iterators): `flat_map` turns each tuft position into four
    // rectangles and joins them into one sequence.
    rects.extend(TUFTS.iter().flat_map(|&(x, y)| {
        [
            rect(x, y + 1, 1, 2, GRASS_DARK),
            rect(x + 1, y, 1, 3, GRASS_DARK),
            rect(x + 2, y + 1, 1, 2, GRASS_DARK),
            rect(x + 1, y, 1, 1, GRASS_LIGHT),
        ]
    }));
    rects
}

/// Draws the grass tile, scaled 3x, in the middle of `canvas`.
pub fn draw(canvas: &HtmlCanvasElement) {
    let Some(ctx) = context(canvas) else {
        return;
    };
    ctx.clear_rect(0.0, 0.0, CANVAS_WIDTH.into(), CANVAS_HEIGHT.into());
    let size = TILE * SCALE;
    let left = (CANVAS_WIDTH - size) / 2;
    let top = (CANVAS_HEIGHT - size) / 2;
    for r in grass_tile() {
        ctx.set_fill_style_str(r.color);
        ctx.fill_rect(
            (left + r.x * SCALE).into(),
            (top + r.y * SCALE).into(),
            (r.w * SCALE).into(),
            (r.h * SCALE).into(),
        );
    }
}

fn context(canvas: &HtmlCanvasElement) -> Option<CanvasRenderingContext2d> {
    // `get_context` returns a generic JS object; `dyn_into` checks at run
    // time that it really is a 2D context.
    canvas
        .get_context("2d")
        .ok()
        .flatten()?
        .dyn_into::<CanvasRenderingContext2d>()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grass_tile_starts_with_the_base_colour() {
        let tile = grass_tile();
        assert_eq!(
            tile[0],
            Rect {
                x: 0,
                y: 0,
                w: TILE,
                h: TILE,
                color: GRASS
            }
        );
    }

    #[test]
    fn grass_tile_stays_inside_32x32() {
        for r in grass_tile() {
            assert!(r.x + r.w <= TILE && r.y + r.h <= TILE, "{r:?}");
        }
    }
}
