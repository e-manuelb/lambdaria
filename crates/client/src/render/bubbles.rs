//! The browser side of the speech bubbles (spec 11, style "E · Chat
//! colorido" of `speech-bubbles.html`): each message's bubble is measured,
//! wrapped and drawn once into an offscreen canvas, then copied every frame
//! to the spot `bubble_layout` picks. Only the tail, and the stem of a
//! raised bubble, are drawn each frame, since they follow the speaker.
//!
//! The bubble is pixel art at the scenery's pixel size (one CSS pixel):
//! stepped corners, a 1-pixel outline, a soft shadow 1 pixel right and 2
//! down, and a 3-row tail. A new bubble "pops": its first frame is drawn
//! 1 pixel larger on each side.
//!
//! While a player types, their bubble holds three bouncing dots instead
//! of a line (M2 Task 16b): the same body, with the dots drawn each frame
//! over it.

use std::collections::HashMap;

use lambdaria_shared::protocol::{MessageId, PlayerId};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::bubble_layout::{self, Colors, DOTS, LINE_H, PAD_X, PAD_Y, SHADOW};
use super::cache::offscreen;
use super::rect::Rect;

/// The text of a bubble: 12 CSS pixels, like the names.
pub const BUBBLE_FONT: &str = "600 12px system-ui, -apple-system, sans-serif";
/// How each row of the outline steps in from the edge, from the top (and
/// the bottom) row on; the fill and the shadow step the same way.
const OUTLINE_STEPS: [i32; 3] = [3, 2, 1];
const FILL_STEPS: [i32; 2] = [2, 1];
/// The rows of the tail, from the bubble's bottom outline down.
const TAIL_ROWS: i32 = 3;
/// A bubble fades out over its last this many milliseconds.
const FADE_OUT_MS: f64 = 400.0;

/// One message's bubble: its lines and size, measured once, and its
/// picture once drawn.
struct Bubble {
    lines: Vec<String>,
    w: i32,
    h: i32,
    colors: Colors,
    /// The picture, at the device pixel ratio it was drawn for.
    art: Option<(HtmlCanvasElement, f64)>,
    /// Whether its pop frame was drawn.
    shown: bool,
}

/// What a bubble holds: a message's line, or a player's typing dots.
// Book ch. 6 (enums): two kinds of bubble, each with the id that names
// it; deriving `Hash` and `Eq` lets the enum be part of a map key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Content {
    Said(MessageId),
    Typing(PlayerId),
}

/// A bubble's key: what it holds, and the widest it may be.
pub type Key = (Content, i32);

/// The bubbles on screen, by what they hold.
// Book ch. 8 (HashMap): one lookup per bubble per frame; the key holds the
// widest line too, so a phone turned to a desktop wraps the text again.
#[derive(Default)]
pub struct Bubbles {
    by_msg: HashMap<Key, Bubble>,
}

impl Bubbles {
    /// The size of the bubble `key` (a message's `text`, at most `key.1`
    /// pixels wide, or typing dots), measured with `ctx` (its font set to
    /// `BUBBLE_FONT`) the first time.
    pub fn size(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        key: Key,
        text: &str,
        colors: Colors,
    ) -> (i32, i32) {
        // Book ch. 8 (the entry API): measure only on the first frame of a
        // message; later frames find it in the map.
        let bubble = self.by_msg.entry(key).or_insert_with(|| {
            let (lines, (w, h)) = match key.0 {
                Content::Typing(_) => (Vec::new(), bubble_layout::typing_size()),
                Content::Said(_) => {
                    let measure =
                        |s: &str| ctx.measure_text(s).map_or(0.0, |m| m.width()).ceil() as i32;
                    let lines = bubble_layout::wrap(text, key.1 - 2 * PAD_X, measure);
                    let widest = lines.iter().map(|l| measure(l)).max().unwrap_or(0);
                    let size = bubble_layout::size(widest, lines.len());
                    (lines, size)
                }
            };
            Bubble {
                lines,
                w,
                h,
                colors,
                art: None,
                shown: false,
            }
        });
        (bubble.w, bubble.h)
    }

    /// Whether the bubble of `key` was drawn already: it then keeps its
    /// turn over the bubbles still waiting for room.
    pub fn shown(&self, key: Key) -> bool {
        self.by_msg.get(&key).is_some_and(|b| b.shown)
    }

    /// Forgets the bubbles `keep` says no to.
    pub fn retain(&mut self, keep: impl Fn(Content) -> bool) {
        self.by_msg.retain(|&(content, _), _| keep(content));
    }

    /// Draws the bubble `key` at `rect`, with its tail (and its stem, if
    /// `lift > 0`) down to `tail`, pointing at `anchor_x`. `ctx` draws in
    /// CSS pixels; `alpha` is the speaker's fade times the bubble's. `pop`
    /// lets a new bubble pop. Typing dots are drawn over it by
    /// [`draw_dots`].
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        key: Key,
        placed: (Rect, Rect, i32),
        anchor_x: i32,
        dpr: f64,
        alpha: f64,
        pop: bool,
    ) {
        let Some(b) = self.by_msg.get_mut(&key) else {
            return;
        };
        let (rect, tail, lift) = placed;
        ctx.set_global_alpha(alpha);
        let (fill, line) = (b.colors.fill.css_hex(), b.colors.line.css_hex());
        if pop && !b.shown {
            // The first frame, 1 pixel larger on each side, drawn directly.
            let big = Rect {
                x: rect.x - 1,
                y: rect.y - 1,
                w: rect.w + 2,
                h: rect.h + 2,
            };
            paint_body(ctx, big, &b.lines, b.colors);
        } else {
            if b.art.as_ref().is_none_or(|(_, at)| *at != dpr) {
                b.art = picture(b, dpr);
            }
            if let Some((canvas, _)) = &b.art {
                let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
                    canvas,
                    rect.x.into(),
                    rect.y.into(),
                    f64::from(canvas.width()) / dpr,
                    f64::from(canvas.height()) / dpr,
                );
            }
        }
        b.shown = true;
        // The tail leaves the bubble's bottom edge above the pill's middle,
        // on its flat part.
        let tx = bubble_layout::tail_x(anchor_x, rect);
        draw_tail(ctx, tx, rect.y + rect.h - 1, line.as_str(), fill.as_str());
        if lift > 0 {
            // The stem: straight down from the tail's tip to 1 pixel above
            // the pill, outlined like the bubble.
            let top = rect.y + rect.h - 1 + TAIL_ROWS;
            let bottom = tail.y + tail.h;
            if bottom > top + 1 {
                ctx.set_fill_style_str(line.as_str());
                ctx.fill_rect(
                    f64::from(anchor_x - 1),
                    top.into(),
                    3.0,
                    f64::from(bottom - top),
                );
                ctx.set_fill_style_str(fill.as_str());
                ctx.fill_rect(
                    anchor_x.into(),
                    top.into(),
                    1.0,
                    f64::from(bottom - top - 1),
                );
            }
        }
    }
}

/// `?popSheet`, in debug builds: a bubble's frame before it appears (no
/// bubble), its pop frame and the frame after, side by side on a plain
/// ground, drawn by `Bubbles::draw` itself at one pixel per CSS pixel
/// and shown 3× larger, centred across a view `view_w` wide, below the
/// HUD's top panels.
#[cfg(debug_assertions)]
pub fn draw_pop_sheet(ctx: &CanvasRenderingContext2d, view_w: i32) {
    const SCALE: i32 = 3;
    let colors = bubble_layout::colors(bubble_layout::Speaker::Player);
    let key = (Content::Said(MessageId(-1)), bubble_layout::MAX_W);
    let mut sheet = Bubbles::default();
    let Some((_, measure)) = offscreen(1, 1) else {
        return;
    };
    measure.set_font(BUBBLE_FONT);
    let (w, h) = sheet.size(&measure, key, "oi, gente!", colors);
    // Each cell: the bubble and its tail, with room for the pop frame
    // and the shadow.
    let (cell_w, cell_h) = (w + 8, h + 12);
    let Some((canvas, cell)) = offscreen((3 * cell_w) as u32, cell_h as u32) else {
        return;
    };
    cell.set_fill_style_str("#6f9a4e");
    cell.fill_rect(0.0, 0.0, (3 * cell_w).into(), cell_h.into());
    cell.set_fill_style_str("#1d1a24");
    for k in 1..3 {
        cell.fill_rect((k * cell_w).into(), 0.0, 1.0, cell_h.into());
    }
    // Frame 2 pops (the bubble's first frame), frame 3 is the usual one.
    for k in 1..3 {
        let rect = Rect {
            x: k * cell_w + 4,
            y: 3,
            w,
            h,
        };
        let tail = Rect {
            x: rect.x + w / 2 - 3,
            y: rect.y + h,
            w: 7,
            h: 2,
        };
        sheet.draw(&cell, key, (rect, tail, 0), rect.x + w / 2, 1.0, 1.0, true);
    }
    let (sw, sh) = (3 * cell_w * SCALE, cell_h * SCALE);
    ctx.set_image_smoothing_enabled(false);
    let _ = ctx.draw_image_with_html_canvas_element_and_dw_and_dh(
        &canvas,
        f64::from((view_w - sw) / 2),
        140.0,
        sw.into(),
        sh.into(),
    );
}

/// The three typing dots of a bubble at `rect`, at `now_ms`
/// (`bubble_layout::dots`), in the dots' grey. Drawn each frame, since
/// they move; `still` for reduced motion.
pub fn draw_dots(ctx: &CanvasRenderingContext2d, rect: Rect, now_ms: f64, still: bool) {
    ctx.set_fill_style_str(DOTS.css_hex().as_str());
    for d in bubble_layout::dots(rect, now_ms, still) {
        ctx.fill_rect(d.x.into(), d.y.into(), d.w.into(), d.h.into());
    }
}

/// How opaque a bubble is `left_ms` before it ends: fully, until its last
/// `FADE_OUT_MS`. With reduced motion it never fades.
pub fn fade(left_ms: f64, reduced_motion: bool) -> f64 {
    if reduced_motion {
        1.0
    } else {
        (left_ms / FADE_OUT_MS).clamp(0.0, 1.0)
    }
}

/// A bubble's picture: shadow, outline, fill and text, drawn once at
/// `dpr` device pixels per CSS pixel. Room for the shadow is left at the
/// right and the bottom.
fn picture(b: &Bubble, dpr: f64) -> Option<(HtmlCanvasElement, f64)> {
    let w = (f64::from(b.w + 1) * dpr).ceil() as u32;
    let h = (f64::from(b.h + 2) * dpr).ceil() as u32;
    let (canvas, ctx) = offscreen(w, h)?;
    let _ = ctx.set_transform(dpr, 0.0, 0.0, dpr, 0.0, 0.0);
    let at = Rect {
        x: 0,
        y: 0,
        w: b.w,
        h: b.h,
    };
    paint_body(&ctx, at, &b.lines, b.colors);
    Some((canvas, dpr))
}

/// The body of a bubble at `r`: its shadow, outline, fill and lines.
fn paint_body(ctx: &CanvasRenderingContext2d, r: Rect, lines: &[String], colors: Colors) {
    let shadow = Rect {
        x: r.x + 1,
        y: r.y + 2,
        ..r
    };
    stepped(ctx, shadow, &OUTLINE_STEPS, SHADOW.css_hex().as_str());
    stepped(ctx, r, &OUTLINE_STEPS, colors.line.css_hex().as_str());
    let inner = Rect {
        x: r.x + 1,
        y: r.y + 1,
        w: r.w - 2,
        h: r.h - 2,
    };
    stepped(ctx, inner, &FILL_STEPS, colors.fill.css_hex().as_str());
    ctx.set_font(BUBBLE_FONT);
    ctx.set_text_align("center");
    ctx.set_text_baseline("middle");
    ctx.set_fill_style_str(bubble_layout::INK.css_hex().as_str());
    let cx = f64::from(r.x) + f64::from(r.w) / 2.0;
    // Book ch. 13 (iterators): `enumerate` numbers the lines for their rows.
    for (i, line) in lines.iter().enumerate() {
        let cy = r.y + PAD_Y + i as i32 * LINE_H + LINE_H / 2 + 1;
        let _ = ctx.fill_text(line, cx, cy.into());
    }
}

/// A rectangle whose top and bottom rows step in by `steps` pixels, row by
/// row: the pixel-art rounded corner. The rows in between are one
/// rectangle.
fn stepped(ctx: &CanvasRenderingContext2d, r: Rect, steps: &[i32], color: &str) {
    ctx.set_fill_style_str(color);
    let n = (steps.len() as i32).min(r.h / 2);
    for (row, &inset) in steps.iter().take(n as usize).enumerate() {
        let row = row as i32;
        let w = f64::from(r.w - 2 * inset);
        let x = f64::from(r.x + inset);
        ctx.fill_rect(x, f64::from(r.y + row), w, 1.0);
        ctx.fill_rect(x, f64::from(r.y + r.h - 1 - row), w, 1.0);
    }
    ctx.fill_rect(
        r.x.into(),
        f64::from(r.y + n),
        r.w.into(),
        f64::from(r.h - 2 * n),
    );
}

/// The tail under a bubble whose bottom outline is row `y`: a triangle in
/// the outline's colour, 7, 5 and 3 pixels wide, with the fill running
/// into it through a gap in the outline.
fn draw_tail(ctx: &CanvasRenderingContext2d, cx: i32, y: i32, line: &str, fill: &str) {
    ctx.set_fill_style_str(line);
    for i in 0..TAIL_ROWS {
        let half = TAIL_ROWS - i;
        ctx.fill_rect(
            f64::from(cx - half),
            f64::from(y + i),
            f64::from(2 * half + 1),
            1.0,
        );
    }
    ctx.set_fill_style_str(fill);
    for i in 0..TAIL_ROWS - 1 {
        let half = TAIL_ROWS - 1 - i;
        ctx.fill_rect(
            f64::from(cx - half),
            f64::from(y - 1 + i),
            f64::from(2 * half + 1),
            1.0,
        );
    }
}
