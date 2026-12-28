//! The battle's room: the arena's stone wall with its banners at the back,
//! and a brick floor in perspective down to the front. Drawn once per size
//! into a pixel buffer whose pixel, the cell, measures about 2 CSS pixels:
//! that is the art pixel of the room, bigger than the plaza's because the
//! camera is closer.

use super::View;
use super::layout::{is_phone, whole_zoom};
use crate::render::color::Rgba;
use crate::render::topdown::art::{INK, Pixels, dark};
use crate::render::topdown::floors;
use crate::render::topdown::{night, palette};

/// The floor's colours: the joints, the bricks, their lit edge, and the
/// odd darker brick.
struct FloorColours {
    joint: Rgba,
    brick: Rgba,
    edge: Rgba,
    worn: Rgba,
    /// The line where the wall meets the floor.
    foot: Rgba,
    /// Laid over the whole room, so the figures stand out.
    veil: Rgba,
}

const DAY: FloorColours = FloorColours {
    joint: Rgba::hex(0x7f7590),
    brick: Rgba::hex(0xb3a9c2),
    edge: Rgba::hex(0xbdb4cb),
    worn: Rgba::hex(0xa59bb6),
    foot: Rgba::hex(0x5b5068),
    veil: Rgba::hex(0x281e0a).alpha(10),
};
const NIGHT: FloorColours = FloorColours {
    joint: Rgba::hex(0x2a2436),
    brick: Rgba::hex(0x463e5a),
    edge: Rgba::hex(0x4f4665),
    worn: Rgba::hex(0x3e3750),
    foot: INK,
    veil: Rgba::hex(0x080a18).alpha(56),
};

/// How much of the arena's wall shows, in its art pixels: the skirting
/// board is behind the floor's edge.
const WALL_ROWS: i32 = 56;
/// The skirting board's rows, hidden.
const SKIRT: i32 = 6;
/// The rows a banner needs over the floor to show whole. A stage under about
/// 360 px high has fewer, and hangs none: a cut one looks like a mistake.
const BANNER_ROWS: i32 = 54;

/// Device pixels per cell.
pub fn cell(dpr: f64) -> i32 {
    whole_zoom(2.0, dpr)
}

/// The row where the floor begins, in a room `rows` cells high.
pub fn horizon(rows: i32) -> i32 {
    (f64::from(rows) * 0.3).round() as i32
}

/// The room of `view`, one pixel per cell.
pub fn draw(view: View, night: bool) -> Pixels {
    let view = view.sane();
    let (w, h) = view.device();
    let cell = cell(view.dpr);
    // One more cell where the size is not a whole number of them.
    let whole = |device: i32| device.div_euclid(cell) + i32::from(device % cell != 0);
    let (cols, rows) = (whole(w), whole(h));
    let hz = horizon(rows);
    let mut px = Pixels::new(cols, rows, (0, 0));
    let colours = if night { &NIGHT } else { &DAY };
    wall(&mut px, hz, is_phone(view), night);
    px.rect(0, hz - 2, cols, 2, colours.foot);
    floor(&mut px, hz, f64::from(cell) / view.dpr, view.w, colours);
    shade(&mut px, hz);
    px.rect(0, 0, cols, rows, colours.veil);
    px
}

/// The arena's wall, from the floor up, repeated where the stage is taller.
fn wall(px: &mut Pixels, hz: i32, phone: bool, night: bool) {
    let shares: &[f64] = if phone { &[0.62] } else { &[0.12, 0.5, 0.88] };
    // A banner is one tile wide and hangs in its middle.
    let banners: Vec<i32> = shares
        .iter()
        .map(|share| (f64::from(px.w) * share).round() as i32 - 16)
        .collect();
    let mut bottom = hz;
    while bottom > 0 {
        let hung: &[i32] = if bottom == hz && hz >= BANNER_ROWS {
            &banners
        } else {
            &[]
        };
        // The strip's row 0 is the wall's foot; the skirting board goes
        // under `bottom`, where the floor or the strip below covers it.
        let mut strip = Pixels::new(px.w, WALL_ROWS, (0, WALL_ROWS + SKIRT));
        floors::stone_wall(&mut strip, px.w, hung);
        if night {
            night::apply(&mut strip, &[], palette::NIGHT_ROOM);
        }
        px.draw(&strip, 0, bottom + SKIRT);
        bottom -= WALL_ROWS;
    }
}

/// The bricks. Each cell of the picture asks which point of a flat floor it
/// looks at: far down the screen the points are close together, near the
/// horizon they run away, and that is all the perspective there is.
fn floor(px: &mut Pixels, hz: i32, cell_css: f64, width: f64, c: &FloorColours) {
    // A brick, in floor units.
    const LONG: f64 = 64.0;
    const DEEP: f64 = 32.0;
    let height = f64::from(px.h - hz) * cell_css;
    if height <= 0.0 {
        return;
    }
    // `reach` sets the camera's height, `eye` how far the horizon is.
    let reach = 44_000.0 * height / 312.0;
    let eye = reach / 1280.0;
    let spread = 0.185 * width.max(560.0);
    for y in 0..px.h - hz {
        let depth = reach / (f64::from(y) * cell_css + eye);
        let row = (depth / DEEP).floor();
        let along = depth / DEEP - row;
        // Every other row is shifted by half a brick.
        let shift = if row as i32 % 2 == 0 { 0.0 } else { LONG / 2.0 };
        for x in 0..px.w {
            let side = f64::from(x) * cell_css - width / 2.0;
            let across = side * depth * spread / reach + shift;
            let col = (across / LONG).floor();
            let joint = along > 0.9 || across / LONG - col > 0.94;
            // Specks of the joint's colour on the near bricks.
            let speck = depth < 520.0
                && ((across / 7.0).floor() as i32 * 31 + (depth / 7.0).floor() as i32 * 17)
                    .rem_euclid(23)
                    == 0;
            let colour = if joint || speck {
                c.joint
            } else if (row as i32 * 7 + col as i32 * 13).rem_euclid(5) == 0 {
                c.worn
            } else if along < 0.12 {
                c.edge
            } else {
                c.brick
            };
            px.set_buf(x, hz + y, colour);
        }
    }
}

/// The far end of the floor is darker, in hard steps.
fn shade(px: &mut Pixels, hz: i32) {
    const BANDS: i32 = 6;
    const BAND_ROWS: i32 = 7;
    for band in 0..BANDS {
        let left = f64::from(BANDS - band) / f64::from(BANDS);
        px.rect(0, hz + band * BAND_ROWS, px.w, BAND_ROWS, dark(0.42 * left));
    }
}
