//! Solids on the isometric grid: the pen that draws in grid units, boxes
//! (prisms) with their three shaded faces, flat faces on a wall (windows,
//! doors, signs), sloped roofs with tile rows, flat roofs with a parapet,
//! and the buildings built from them. The Rust port of the `Pen` class and
//! `building()` of the approved object sheet
//! (`docs/superpowers/specs/assets/plaza-objects.html`).
//!
//! Only `Paint` is used, so everything here runs on the host in tests.
//!
//! Coordinates: `x` grows to the lower right on screen, `y` to the lower
//! left, `z` is pixels up from the floor. A pen's origin is the top corner
//! of tile (0, 0) of whatever it draws.

use lambdaria_shared::map::Object;

use super::color::Rgba;
use super::iso::{TILE_H, TILE_W};
use super::paint::Paint;
use super::palette::{BuildingColors, Palette};

const HALF_W: f64 = (TILE_W / 2) as f64;
const HALF_H: f64 = (TILE_H / 2) as f64;

/// A point on screen, in pixels; fractions are rounded when filled.
pub type Pt = (f64, f64);

/// Draws in grid units on any `Paint`.
// Book ch. 10 (generics): `P: Paint` lets the same pen fill rectangles on
// the browser canvas or on the tests' `Recorder`.
// Book ch. 10 (lifetimes): the pen borrows the surface (`&'a mut P`) for
// as long as it lives; it never owns it.
pub struct Pen<'a, P: Paint> {
    out: &'a mut P,
    ox: f64,
    oy: f64,
}

impl<'a, P: Paint> Pen<'a, P> {
    /// A pen whose tile (0, 0) has its top corner at `(ox, oy)` on `out`.
    pub fn new(out: &'a mut P, (ox, oy): (i32, i32)) -> Pen<'a, P> {
        Pen {
            out,
            ox: f64::from(ox),
            oy: f64::from(oy),
        }
    }

    /// The screen point of grid point `(x, y)` lifted `z` pixels.
    pub fn w(&self, x: f64, y: f64, z: f64) -> Pt {
        (self.ox + (x - y) * HALF_W, self.oy + (x + y) * HALF_H - z)
    }

    /// The same surface, with the origin moved to tile `(dx, dy)`.
    // Book ch. 10 (lifetimes): the new pen reborrows `self.out`, so it can
    // only live while `self` is not used (`'_` ties the two together).
    pub fn at(&mut self, dx: f64, dy: f64) -> Pen<'_, P> {
        let (ox, oy) = (self.ox + (dx - dy) * HALF_W, self.oy + (dx + dy) * HALF_H);
        Pen {
            out: &mut *self.out,
            ox,
            oy,
        }
    }

    /// One filled rectangle in screen pixels, rounded to whole pixels.
    pub fn rect(&mut self, x: f64, y: f64, w: i32, h: i32, c: Rgba) {
        self.out
            .fill_rect(x.round() as i32, y.round() as i32, w, h, c);
    }

    /// A filled polygon, one row of pixels at a time: on each row, from the
    /// leftmost to the rightmost edge crossing its middle.
    pub fn poly(&mut self, pts: &[Pt], c: Rgba) {
        // Book ch. 13 (iterators): `fold` carries the lowest and highest y
        // through the points in one pass.
        let (y0, y1) = pts.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
            (lo.min(p.1), hi.max(p.1))
        });
        let (y0, y1) = (y0.floor() as i32, y1.ceil() as i32);
        for y in y0..=y1 {
            let yc = f64::from(y) + 0.5;
            let (mut xa, mut xb) = (f64::MAX, f64::MIN);
            for (i, &(ax, ay)) in pts.iter().enumerate() {
                let (bx, by) = pts[(i + 1) % pts.len()];
                if (yc >= ay && yc < by) || (yc >= by && yc < ay) {
                    let x = ax + (yc - ay) * (bx - ax) / (by - ay);
                    xa = xa.min(x);
                    xb = xb.max(x);
                }
            }
            if xb > xa {
                let (a, b) = (xa.round() as i32, xb.round() as i32);
                if b > a {
                    self.out.fill_rect(a, y, b - a, 1, c);
                }
            }
        }
    }

    /// A one-pixel line from `a` to `b`.
    pub fn line(&mut self, a: Pt, b: Pt, c: Rgba) {
        let n = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0);
        let steps = n as i32;
        for i in 0..=steps {
            let t = f64::from(i) / n;
            let x = (a.0 + (b.0 - a.0) * t - 0.5).round() as i32;
            let y = (a.1 + (b.1 - a.1) * t - 0.5).round() as i32;
            self.out.fill_rect(x, y, 1, 1, c);
        }
    }

    /// A filled ellipse around `(cx, cy)`, with an optional one-pixel rim.
    pub fn blob(&mut self, (cx, cy): (i32, i32), rx: i32, ry: i32, c: Rgba, rim: Option<Rgba>) {
        let mut fill = |rx: i32, ry: i32, c: Rgba| {
            for k in -ry..=ry {
                let f = 1.0 - f64::from(k * k) / f64::from(ry * ry);
                let w = (f64::from(rx) * f.max(0.0).sqrt()).round() as i32;
                self.out.fill_rect(cx - w, cy + k, 2 * w, 1, c);
            }
        };
        if let Some(rim) = rim {
            fill(rx + 1, ry + 1, rim);
        }
        fill(rx, ry, c);
    }

    /// The diamond of tile `(x, y)`, flat on the floor.
    pub fn tile(&mut self, x: f64, y: f64, c: Rgba) {
        let pts = [
            self.w(x, y, 0.0),
            self.w(x + 1.0, y, 0.0),
            self.w(x + 1.0, y + 1.0, 0.0),
            self.w(x, y + 1.0, 0.0),
        ];
        self.poly(&pts, c);
    }

    /// A flat face on the plane `y`, from `xa` to `xb` and `za` to `zb`:
    /// a decal on a wall that faces the lower left (a window, a door).
    pub fn face_y(&mut self, (xa, xb): (f64, f64), y: f64, (za, zb): (f64, f64), c: Rgba) {
        let pts = [
            self.w(xa, y, za),
            self.w(xb, y, za),
            self.w(xb, y, zb),
            self.w(xa, y, zb),
        ];
        self.poly(&pts, c);
    }

    /// A flat face on the plane `x`, facing the lower right.
    pub fn face_x(&mut self, x: f64, (ya, yb): (f64, f64), (za, zb): (f64, f64), c: Rgba) {
        let pts = [
            self.w(x, ya, za),
            self.w(x, yb, za),
            self.w(x, yb, zb),
            self.w(x, ya, zb),
        ];
        self.poly(&pts, c);
    }

    /// A box: the left face, the right face and the top, each in its own
    /// shade, a dark outline and a light front edge (spec 11).
    pub fn prism(&mut self, b: Box3, c: Rgba, top: Option<Rgba>) {
        let s = Shades::new(c, top);
        let Box3 {
            x0,
            y0,
            x1,
            y1,
            z0,
            z1,
        } = b;
        // The corners: A is the back, B the right, C the front, D the left;
        // 0 on the floor of the box, 1 on its top.
        let a1 = self.w(x0, y0, z1);
        let (b0, b1) = (self.w(x1, y0, z0), self.w(x1, y0, z1));
        let (c0, c1) = (self.w(x1, y1, z0), self.w(x1, y1, z1));
        let (d0, d1) = (self.w(x0, y1, z0), self.w(x0, y1, z1));
        let tall = z1 > z0;
        if tall {
            self.poly(&[d0, c0, c1, d1], s.left);
            self.poly(&[c0, b0, b1, c1], s.right);
        }
        self.poly(&[a1, b1, c1, d1], s.top);
        if tall {
            self.line(c1, (c0.0, c0.1 - 1.0), s.edge);
        }
        self.line(a1, b1, s.top_outline);
        self.line(d1, a1, s.top_outline);
        if tall {
            self.line(d0, d1, s.left_outline);
            self.line(b0, b1, s.right_outline);
            self.line(d0, c0, s.left_outline);
            self.line(c0, b0, s.right_outline);
            self.line(d1, c1, s.front_outline);
            self.line(c1, b1, s.front_outline);
        } else {
            self.line(d1, c1, s.top_outline);
            self.line(c1, b1, s.top_outline);
        }
    }
}

/// A box in grid units, `x0..x1` by `y0..y1`, from `z0` to `z1` pixels up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box3 {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
    pub z0: f64,
    pub z1: f64,
}

/// Shorthand for a `Box3`: `bx(x0, y0, x1, y1, z0, z1)`.
pub fn bx(x0: f64, y0: f64, x1: f64, y1: f64, z0: f64, z1: f64) -> Box3 {
    Box3 {
        x0,
        y0,
        x1,
        y1,
        z0,
        z1,
    }
}

/// The colours of a solid, all from its face colour: the light comes from
/// the upper left, so the left face has the colour itself, the right face
/// is darker and the top lighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shades {
    pub left: Rgba,
    pub right: Rgba,
    pub top: Rgba,
    /// The dark outline around each face.
    pub left_outline: Rgba,
    pub right_outline: Rgba,
    pub top_outline: Rgba,
    pub front_outline: Rgba,
    /// The light front edge, where the two lit faces meet.
    pub edge: Rgba,
}

impl Shades {
    /// The shades of a solid of colour `c`, with its own `top` if given.
    pub fn new(c: Rgba, top: Option<Rgba>) -> Shades {
        let top = top.unwrap_or_else(|| c.shade(0.16));
        let right = c.scale(0.78);
        Shades {
            left: c,
            right,
            top,
            left_outline: c.scale(0.55),
            right_outline: right.scale(0.55),
            top_outline: top.scale(0.62),
            front_outline: top.scale(0.7),
            edge: Rgba::WHITE.alpha(71),
        }
    }
}

/// How a building looks, apart from its colours: the wall height, where
/// its windows and door are, and its chimney.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Footprint along x and the rows of wall (the porch row not counted).
    pub w: f64,
    pub rows: f64,
    /// The wall height in pixels; the roof rises 20 px per wall row above.
    pub wall_h: f64,
    /// The door's column, counted from the footprint's left edge.
    pub door: f64,
    /// Windows on the front wall (x of each) and on the right wall (y).
    pub windows_front: &'static [f64],
    pub windows_side: &'static [f64],
    /// The chimney's x on the roof, if it has one.
    pub chimney: Option<f64>,
}

/// How far a building's roof hangs over its walls, in tiles.
const EAVE: f64 = 0.12;
/// How much higher than the walls the roof's ridge is, per wall row.
const RISE_PER_ROW: f64 = 20.0;
/// Chimney height above the ridge, in pixels, and its cap.
const CHIMNEY_UP: f64 = 14.0;
const CHIMNEY_CAP: f64 = 4.0;

impl Shape {
    /// The shape of a building object, from the approved layout's table.
    pub fn of(o: &Object) -> Shape {
        use lambdaria_shared::map::ObjectKind as K;
        let rows = o.porch.map_or(o.depth, |p| p.saturating_sub(o.origin.y));
        let door = o
            .door
            .as_ref()
            .map_or(0.0, |d| f64::from(d.at.x.saturating_sub(o.origin.x)));
        let (wall_h, front, side, chimney): (f64, &'static [f64], &'static [f64], Option<f64>) =
            match (o.kind, o.variant.as_deref()) {
                (K::BuildingStudyRoom, _) => (70.0, &[0.4, 3.6], &[1.0, 2.6], Some(1.2)),
                (K::BuildingCafe, _) => (60.0, &[0.5, 3.0], &[1.0, 2.4], None),
                (K::BuildingLibrary, _) => (76.0, &[0.4, 3.6], &[1.0, 2.4], None),
                (K::BuildingArena, _) => (84.0, &[0.5, 1.7, 4.4, 5.6, 6.8], &[1.0, 2.8], None),
                (_, Some("green")) => (54.0, &[0.1], &[1.0], Some(0.4)),
                (_, Some("rose")) => (54.0, &[0.1], &[1.0], None),
                _ => (54.0, &[0.1], &[1.0], Some(2.2)),
            };
        Shape {
            w: f64::from(o.width),
            rows: f64::from(rows),
            wall_h,
            door,
            windows_front: front,
            windows_side: side,
            chimney,
        }
    }

    /// How far the ridge rises above the walls.
    fn rise(&self) -> f64 {
        self.rows * RISE_PER_ROW
    }

    /// The top of the chimney cap, in pixels above the floor.
    fn chimney_top(&self) -> f64 {
        self.wall_h + self.rise() + CHIMNEY_UP + CHIMNEY_CAP
    }
}

/// The flat part of a building, drawn with the floor: the porch slabs in
/// front of the walls and the door mat.
pub fn porch<P: Paint>(pen: &mut Pen<P>, s: &Shape, pal: &Palette) {
    let c = &pal.objects;
    let (w, yw) = (s.w, s.rows);
    pen.prism(
        bx(0.02, yw, w - 0.02, yw + 0.96, 0.0, 2.0),
        c.porch,
        Some(c.porch_top),
    );
    for i in 1..s.w as i32 {
        let x = f64::from(i);
        let (a, b) = (pen.w(x, yw + 0.02, 2.0), pen.w(x, yw + 0.94, 2.0));
        pen.line(a, b, c.porch_seam);
    }
    let d = s.door;
    pen.prism(
        bx(d + 0.12, yw + 0.08, d + 0.88, yw + 0.7, 2.0, 2.0),
        c.door_mat,
        Some(c.door_mat_top),
    );
}

/// A window on the wall at `y = wall` (facing the lower left), its left
/// edge at `x`: frame, glass (lit at night), mullion and sill.
fn window_front<P: Paint>(
    pen: &mut Pen<P>,
    x: f64,
    wall: f64,
    top: f64,
    glass: Rgba,
    sill: Rgba,
    pal: &Palette,
) {
    let f = pal.objects.frame;
    pen.face_y((x + 0.12, x + 0.88), wall, (top - 40.0, top - 12.0), f);
    pen.face_y((x + 0.17, x + 0.83), wall, (top - 37.0, top - 15.0), glass);
    pen.face_y((x + 0.48, x + 0.52), wall, (top - 37.0, top - 15.0), f);
    pen.face_y((x + 0.1, x + 0.9), wall, (top - 43.0, top - 40.0), sill);
}

/// A window on the wall at `x = wall` (facing the lower right).
fn window_side<P: Paint>(
    pen: &mut Pen<P>,
    wall: f64,
    y: f64,
    top: f64,
    glass: Rgba,
    pal: &Palette,
) {
    let f = pal.objects.frame_side;
    pen.face_x(wall, (y + 0.12, y + 0.88), (top - 40.0, top - 12.0), f);
    pen.face_x(wall, (y + 0.17, y + 0.83), (top - 37.0, top - 15.0), glass);
    pen.face_x(wall, (y + 0.48, y + 0.52), (top - 37.0, top - 15.0), f);
}

/// A door on the wall at `y = wall`: dark frame, leaf and brass knob.
fn door_front<P: Paint>(pen: &mut Pen<P>, x: f64, wall: f64, leaf: Rgba, pal: &Palette) {
    let c = &pal.objects;
    pen.face_y((x + 0.18, x + 0.82), wall, (6.0, 52.0), c.door_frame);
    pen.face_y((x + 0.24, x + 0.76), wall, (6.0, 48.0), leaf);
    pen.face_y((x + 0.62, x + 0.68), wall, (26.0, 30.0), c.brass);
}

/// A gable roof over walls `w` wide and `rows` deep whose eaves are at
/// `eave_z`: the back slope, the right gable, the front slope with its rows
/// of tiles, and the dark ridge and edges.
pub fn roof_slope<P: Paint>(
    pen: &mut Pen<P>,
    (w, rows): (f64, f64),
    eave_z: f64,
    rise: f64,
    roof: Rgba,
    gable: Rgba,
) -> RoofDrawn {
    let ym = rows / 2.0;
    let (xl, xr) = (-EAVE, w + EAVE);
    let ridge = eave_z + 4.0 + rise;
    let gable_pts = [
        pen.w(w - 0.1, 0.1, eave_z + 4.0),
        pen.w(w - 0.1, rows - 0.1, eave_z + 4.0),
        pen.w(w - 0.1, ym, ridge),
    ];
    pen.poly(&gable_pts, gable);
    let back = [
        pen.w(xl, -EAVE, eave_z),
        pen.w(xr, -EAVE, eave_z),
        pen.w(xr, ym, ridge),
        pen.w(xl, ym, ridge),
    ];
    pen.poly(&back, roof.scale(0.8));
    RoofDrawn {
        front: [
            pen.w(xl, rows + EAVE, eave_z),
            pen.w(xr, rows + EAVE, eave_z),
            pen.w(xr, ym, ridge),
            pen.w(xl, ym, ridge),
        ],
        rows,
        eave_z,
        ridge,
        w,
        roof,
    }
}

/// The front slope of a gable roof, kept apart from the back so a chimney
/// can stand between them.
pub struct RoofDrawn {
    front: [Pt; 4],
    rows: f64,
    eave_z: f64,
    ridge: f64,
    w: f64,
    roof: Rgba,
}

impl RoofDrawn {
    /// The front slope with its rows of tiles, the ridge and the edges.
    pub fn finish<P: Paint>(self, pen: &mut Pen<P>) {
        let RoofDrawn {
            front,
            rows,
            eave_z,
            ridge,
            w,
            roof,
        } = self;
        pen.poly(&front, roof);
        let (xl, xr, ym) = (-EAVE, w + EAVE, rows / 2.0);
        let y_front = rows + EAVE;
        // Rows of tiles: three per wall row, lines across the slope.
        let steps = (rows * 3.0).round().max(3.0) as i32;
        for k in 1..steps {
            let t = f64::from(k) / f64::from(steps);
            let y = y_front - t * (y_front - ym);
            let z = eave_z + t * (ridge - eave_z);
            let (a, b) = (pen.w(xl, y, z), pen.w(xr, y, z));
            pen.line(a, b, roof.scale(0.86));
        }
        let dark = roof.scale(0.6);
        let (r0, r1) = (pen.w(xl, ym, ridge), pen.w(xr, ym, ridge));
        pen.line(r0, r1, dark);
        let (e0, e1) = (pen.w(xr, y_front, eave_z), pen.w(xr, ym, ridge));
        pen.line(e0, e1, dark);
        let (f0, f1) = (pen.w(xl, y_front, eave_z), pen.w(xr, y_front, eave_z));
        pen.line(f0, f1, roof.scale(0.55));
    }
}

/// A flat roof with a low wall (parapet) around its edge, over a block
/// `w` × `d` tiles whose walls end at `z`: the roof deck, then the four
/// parapet walls, the back ones first so the front ones cover them.
// No plaza building has a flat roof; spec 11 and ADR 018 ask for the piece
// for the regions to come, so it is kept and tested, unused for now.
#[allow(dead_code)]
pub fn flat_roof<P: Paint>(pen: &mut Pen<P>, (w, d): (f64, f64), z: f64, deck: Rgba, wall: Rgba) {
    const PARAPET_H: f64 = 8.0;
    const T: f64 = 0.1;
    pen.prism(bx(0.0, 0.0, w, d, z, z), deck, Some(deck));
    let top = z + PARAPET_H;
    pen.prism(bx(0.0, 0.0, w, T, z, top), wall, None);
    pen.prism(bx(0.0, T, T, d, z, top), wall, None);
    pen.prism(bx(w - T, T, w, d, z, top), wall, None);
    pen.prism(bx(T, d - T, w - T, d, z, top), wall, None);
}

/// A whole building on its footprint (the porch is drawn with the floor,
/// see `porch`): plinth, walls with windows and door, the roof with its
/// tiles, and the chimney. `night` lights the windows.
pub fn building<P: Paint>(
    pen: &mut Pen<P>,
    s: &Shape,
    look: BuildingColors,
    night: bool,
    pal: &Palette,
) {
    let c = &pal.objects;
    let glass = if night { c.glass_lit } else { c.glass };
    let (w, yw) = (s.w, s.rows);
    let (xa, xb, ya, yb) = (0.1, w - 0.1, 0.1, yw - 0.1);
    let h = s.wall_h;
    let wall = look.wall;
    pen.prism(bx(0.02, 0.02, w - 0.02, yw, 0.0, 6.0), c.plinth, None);
    pen.prism(bx(xa, ya, xb, yb, 6.0, h), wall, Some(wall.shade(0.1)));
    pen.face_y((xa, xb), yb, (6.0, 9.0), wall.scale(0.8));
    pen.face_x(xb, (ya, yb), (6.0, 9.0), wall.scale(0.65));
    for &x in s.windows_front {
        window_front(pen, x, yb, h, glass, wall.scale(0.7), pal);
    }
    for &y in s.windows_side {
        window_side(pen, xb, y, h, glass, pal);
    }
    door_front(pen, s.door, yb, look.door, pal);
    let d = s.door;
    pen.prism(
        bx(d + 0.14, yb, d + 0.86, yw + 0.06, 0.0, 6.0),
        c.step,
        Some(c.step_top),
    );
    let roof = roof_slope(pen, (w, yw), h - 4.0, s.rise(), look.roof, wall.scale(0.85));
    if let Some(cx) = s.chimney {
        // The chimney starts inside the back slope, at its height there.
        let cy = 0.5;
        let ym = yw / 2.0;
        let base = h - 4.0 + (cy + EAVE) / (ym + EAVE) * (s.rise() + 4.0) - 6.0;
        let top = h + s.rise() + CHIMNEY_UP;
        pen.prism(bx(cx, cy, cx + 0.3, cy + 0.3, base, top), c.chimney, None);
        pen.prism(
            bx(
                cx - 0.03,
                cy - 0.03,
                cx + 0.33,
                cy + 0.33,
                top,
                top + CHIMNEY_CAP,
            ),
            c.chimney_cap,
            None,
        );
    }
    roof.finish(pen);
}

/// How many puffs make the smoke column, and how high it rises above the
/// chimney, in pixels.
const SMOKE_PUFFS: i32 = 8;
pub const SMOKE_RISE: f64 = 56.0;

/// The column of smoke rising from a building's chimney at time `t`
/// seconds: puffs that leave the chimney one after another, grow, drift
/// with the wind and fade, close enough to overlap into one column. Each
/// puff has a shadowed lower right side, so it reads against a light
/// roof too. Drawn every frame over the cached building.
pub fn chimney_smoke<P: Paint>(pen: &mut Pen<P>, s: &Shape, t: f64, pal: &Palette) {
    let Some(cx) = s.chimney else {
        return;
    };
    let (sx, sy) = pen.w(cx + 0.15, 0.65, s.chimney_top() + 2.0);
    // The oldest (highest, faintest) puff first, so the young ones near the
    // chimney are drawn on top.
    // `cycle` counts the puffs let out so far; the one `k` puffs back is
    // `k + f` puffs up the column, and keeps its number `id` all the way.
    let n = f64::from(SMOKE_PUFFS);
    let cycle = t * 0.35 * n;
    let (base, f) = (cycle.floor(), cycle.rem_euclid(1.0));
    for k in (0..SMOKE_PUFFS).rev() {
        let k = f64::from(k);
        let ph = (k + f) / n;
        let id = base - k;
        let x = (sx + (t * 1.3 + id).sin() * 1.5 + ph * ph * 12.0).round() as i32;
        let y = (sy - ph * SMOKE_RISE).round() as i32;
        let r = 2 + (ph * 5.0).round() as i32;
        let alpha = ((0.9 - ph * 0.85) * 255.0).round() as u8;
        pen.blob(
            (x + 1, y + 1),
            r,
            r,
            pal.life.smoke_shadow.alpha(alpha),
            None,
        );
        pen.blob((x, y), r, r, pal.life.smoke.alpha(alpha), None);
    }
}

/// The wall a window is on. On screen, the front wall's edges run down to
/// the right and the side wall's down to the left, so a window's halo is
/// cut along that slope (`life::draw_window_halo`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wall {
    /// The wall at `y = rows`, facing the lower left.
    Front,
    /// The wall at `x = w`, facing the lower right.
    Side,
}

/// The screen points, relative to the pen, where a building's windows glow
/// at night, each with the wall it is on.
pub fn window_glows(s: &Shape) -> Vec<(Pt, Wall)> {
    let (xb, yb) = (s.w - 0.1, s.rows - 0.1);
    let z = s.wall_h - 26.0;
    let w = |x: f64, y: f64| ((x - y) * HALF_W, (x + y) * HALF_H - z);
    // Book ch. 13 (iterators): `chain` joins the front and the side
    // windows into one list.
    s.windows_front
        .iter()
        .map(|&x| (w(x + 0.5, yb), Wall::Front))
        .chain(s.windows_side.iter().map(|&y| (w(xb, y + 0.5), Wall::Side)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;

    #[test]
    fn solid_faces_have_distinct_shades() {
        for c in [
            Rgba::hex(0xeadbc4),
            Rgba::hex(0x3a3040),
            Rgba::hex(0xc98d55),
            Rgba::hex(0x6f9fd6),
        ] {
            let s = Shades::new(c, None);
            assert_ne!(s.left, s.right, "{c:?}");
            assert_ne!(s.left, s.top, "{c:?}");
            assert_ne!(s.right, s.top, "{c:?}");
            // The light comes from the upper left: top brightest, then the
            // left face, then the right.
            assert!(s.top.luma() > s.left.luma() && s.left.luma() > s.right.luma());
            // Each outline is darker than the face it rims.
            assert!(s.left_outline.luma() < s.left.luma());
            assert!(s.right_outline.luma() < s.right.luma());
            assert!(s.top_outline.luma() < s.top.luma());
            assert!(s.front_outline.luma() < s.top.luma());
            // The front edge is light.
            assert_eq!(s.edge, Rgba::WHITE.alpha(71));
        }

        // A drawn box uses the three face colours, the outlines and the
        // light edge.
        let c = Rgba::hex(0xc98d55);
        let mut rec = Recorder::default();
        let mut pen = Pen::new(&mut rec, (0, 0));
        pen.prism(bx(0.0, 0.0, 1.0, 1.0, 0.0, 20.0), c, None);
        let s = Shades::new(c, None);
        for want in [
            s.left,
            s.right,
            s.top,
            s.left_outline,
            s.right_outline,
            s.edge,
        ] {
            assert!(rec.rects.iter().any(|r| r.color == want), "{want:?}");
        }
    }

    #[test]
    fn flat_roof_stays_on_its_block() {
        let mut rec = Recorder::default();
        let mut pen = Pen::new(&mut rec, (100, 100));
        flat_roof(
            &mut pen,
            (2.0, 1.0),
            40.0,
            Rgba::hex(0x9e9686),
            Rgba::hex(0xcfc7b8),
        );
        // The block's box on screen: x from the left corner (0, 1) to the
        // right corner (2, 0); y from the parapet's top to the deck's front.
        let left = 100 - 32;
        let right = 100 + 64;
        assert!(!rec.rects.is_empty());
        for r in &rec.rects {
            assert!(r.x >= left && r.x + r.w <= right + 1, "{r:?}");
            assert!(r.y >= 100 - 48 - 1 && r.y < 100 + 48 - 40 + 1, "{r:?}");
        }
    }
}
