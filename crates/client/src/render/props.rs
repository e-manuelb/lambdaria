//! Every object of the plaza and the study room, drawn on its footprint:
//! trees, lamp posts, the fountain, benches, fences, flower beds, signs,
//! the buildings (from `solid.rs`), the room's furniture and its walls. The
//! Rust port of the approved object sheet
//! (`docs/superpowers/specs/assets/plaza-objects.html`, M1.5 Task 1).
//!
//! An object is drawn with a pen whose origin is the top corner of its
//! footprint's back tile, so the same object always gives the same picture
//! wherever it stands: `cache.rs` draws each look once. Nothing here
//! touches the browser.
//!
//! Three kinds of objects, by when they are drawn:
//! - **flat** ones (a rug, the pictures on a wall, the porches) go into the
//!   floor layer, under everything;
//! - **static** ones are drawn once into their own picture;
//! - **animated** ones (the fountain) are drawn every frame, and buildings
//!   add their chimney smoke every frame over their picture.

use lambdaria_shared::map::{Facing, Map, Object, ObjectKind as K, TilePos, WallSide};

use super::color::Rgba;
use super::iso::{Rect, TILE_H, TILE_W};
use super::paint::Paint;
use super::palette::{Palette, building_colors};
use super::solid::{self, Box3, Pen, Pt, Shape, Wall, bx};
use super::tiles::hash01;

/// The room walls' height, in pixels.
const ROOM_WALL_H: f64 = 112.0;
/// How far a roof may hang past the footprint's side corners, in pixels.
pub const EAVE_PX: i32 = 8;

/// When an object is drawn (see the module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    Flat,
    Static,
    Animated,
}

/// The layer an object kind is drawn in.
pub fn layer(kind: K) -> Layer {
    match kind {
        K::Rug | K::Blackboard | K::Window | K::Poster | K::DoorInterior => Layer::Flat,
        K::Fountain => Layer::Animated,
        _ => Layer::Static,
    }
}

/// Everything an object's picture depends on. Two objects with the same
/// look give the same picture, so the cache draws each look once.
// Book ch. 8 (HashMap keys): deriving `Hash` and `Eq` is all a key needs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Look {
    pub kind: K,
    pub variant: Option<String>,
    pub facing: Option<Facing>,
    pub size: (u16, u16),
    /// The porch row and the door column, counted from the origin.
    pub porch: Option<u16>,
    pub door: Option<u16>,
    /// A fence's neighbours (see `fence_links`).
    pub links: u8,
}

impl Look {
    pub fn of(map: &Map, o: &Object) -> Look {
        Look {
            kind: o.kind,
            variant: o.variant.clone(),
            facing: o.facing,
            size: (o.width, o.depth),
            porch: o.porch.map(|p| p.saturating_sub(o.origin.y)),
            door: o.door.as_ref().map(|d| d.at.x.saturating_sub(o.origin.x)),
            links: if o.kind == K::Fence {
                fence_links(map, o)
            } else {
                0
            },
        }
    }
}

/// A fence's neighbouring fences, one bit per side: 1 = `y − 1` (north),
/// 2 = `x + 1` (east), 4 = `y + 1` (south), 8 = `x − 1` (west). The rails
/// run towards them.
pub fn fence_links(map: &Map, o: &Object) -> u8 {
    let fence_at = |dx: i32, dy: i32| {
        let x = i32::from(o.origin.x) + dx;
        let y = i32::from(o.origin.y) + dy;
        map.objects()
            .iter()
            .any(|f| f.kind == K::Fence && i32::from(f.origin.x) == x && i32::from(f.origin.y) == y)
    };
    // Book ch. 13 (iterators): `filter` keeps the sides with a fence and
    // `fold` ORs their bits together.
    [(0, -1, 1), (1, 0, 2), (0, 1, 4), (-1, 0, 8)]
        .into_iter()
        .filter(|&(dx, dy, _)| fence_at(dx, dy))
        .fold(0, |bits, (_, _, bit)| bits | bit)
}

/// How tall an object is drawn in the isometric view, in pixels.
///
/// Since M1.6 the maps' `h=` is the top-down rise above the footprint
/// (ADR 024), so the isometric drawing keeps its own table: the `h=`
/// values the maps had before (M1.5, `plaza-objects.html`), by kind and
/// variant. The isometric view looks as it did until Task 9 removes it.
pub fn iso_height(o: &Object) -> i32 {
    match (o.kind, o.variant.as_deref()) {
        (K::BuildingStudyRoom, _) => 168,
        (K::BuildingCafe, _) => 140,
        (K::BuildingArena, _) => 184,
        (K::BuildingLibrary, _) => 156,
        (K::HouseSmall, Some("rose")) => 114,
        (K::HouseSmall, _) => 132,
        (K::Tree, Some("pine")) => 78,
        (K::Tree, _) => 84,
        (K::LampPost, _) => 86,
        (K::Fountain, _) => 54,
        (K::Bench, _) => 32,
        (K::Fence, _) => 26,
        (K::FlowerBed, _) => 18,
        (K::Signpost | K::NoticeBoard, _) => 54,
        (K::DoorInterior, _) => 94,
        (K::DeskStudy, _) => 44,
        (K::DeskComputer, _) => 64,
        (K::ChairWood, _) => 48,
        (K::ChairOffice, _) => 46,
        (K::Sofa, _) => 40,
        (K::TableStudy, _) => 41,
        (K::Bookshelf, _) => 96,
        (K::TvStand, _) => 56,
        (K::PlantPot, _) => 62,
        (K::FloorLamp, _) => 88,
        (K::Rug, _) => 0,
        (K::Blackboard, _) => 104,
        (K::Window, _) => 110,
        (K::Poster, _) => 106,
    }
}

/// The rectangle an object's picture may use, relative to the top corner
/// of its footprint: the footprint's diamond, widened by `EAVE_PX` for
/// roofs, and raised by the object's height. Chimney smoke, an effect,
/// rises above it and is drawn apart.
pub fn bounds(o: &Object) -> Rect {
    let (w, d) = (i32::from(o.width), i32::from(o.depth));
    let half_w = TILE_W / 2;
    let half_h = TILE_H / 2;
    let up = iso_height(o) + 2;
    Rect {
        x: -d * half_w - EAVE_PX,
        y: -up,
        w: (w + d) * half_w + 2 * EAVE_PX,
        h: up + (w + d) * half_h + 2,
    }
}

/// A turned pen: furniture is described facing `se` (+x) in a `cw` × `cw`
/// box and turned by moving its boxes, never by mirroring the picture, so
/// the light stays at the upper left. Faces turned away are skipped.
struct Turned<'p, 'a, P: Paint> {
    pen: &'p mut Pen<'a, P>,
    facing: Facing,
    cw: f64,
}

impl<P: Paint> Turned<'_, '_, P> {
    fn pt(&self, x: f64, y: f64) -> Pt {
        match self.facing {
            Facing::Se => (x, y),
            Facing::Sw => (y, x),
            Facing::Nw => (self.cw - x, y),
            Facing::Ne => (y, self.cw - x),
        }
    }

    fn turn_box(&self, x0: f64, y0: f64, x1: f64, y1: f64) -> [f64; 4] {
        let (a, b) = (self.pt(x0, y0), self.pt(x1, y1));
        [a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1)]
    }

    fn prism(&mut self, b: Box3, c: Rgba, top: Option<Rgba>) {
        let t = self.turn_box(b.x0, b.y0, b.x1, b.y1);
        self.pen
            .prism(bx(t[0], t[1], t[2], t[3], b.z0, b.z1), c, top);
    }

    /// Whether a face whose normal is `(nx, ny)` in the `se` frame faces
    /// the viewer once turned.
    fn visible(&self, nx: f64, ny: f64) -> bool {
        let (a, b) = match self.facing {
            Facing::Se => (nx, ny),
            Facing::Sw => (ny, nx),
            Facing::Nw => (-nx, ny),
            Facing::Ne => (ny, -nx),
        };
        a >= 0.0 && b >= 0.0
    }

    fn face_x(&mut self, x: f64, ys: (f64, f64), zs: (f64, f64), c: Rgba) {
        if !self.visible(1.0, 0.0) {
            return;
        }
        let b = self.turn_box(x, ys.0, x, ys.1);
        if b[0] == b[2] {
            self.pen.face_x(b[0], (b[1], b[3]), zs, c);
        } else {
            self.pen.face_y((b[0], b[2]), b[1], zs, c);
        }
    }
}

/// The parts of a turned piece of furniture, in the `se` frame: each part's
/// box on the floor (for the order the parts are drawn in) and its index.
fn parts(kind: K) -> &'static [[f64; 4]] {
    match kind {
        K::Bench => &[
            [0.45, 0.15, 0.65, 0.21],
            [0.45, 0.8, 0.65, 0.86],
            [0.4, 0.1, 0.7, 0.9],
            [0.3, 0.1, 0.4, 0.9],
        ],
        K::ChairWood => &[
            [0.3, 0.22, 0.37, 0.29],
            [0.3, 0.71, 0.37, 0.78],
            [0.72, 0.22, 0.79, 0.29],
            [0.72, 0.71, 0.79, 0.78],
            [0.25, 0.2, 0.82, 0.8],
            [0.2, 0.2, 0.3, 0.8],
        ],
        K::ChairOffice => &[
            [0.25, 0.25, 0.75, 0.75],
            [0.2, 0.2, 0.8, 0.8],
            [0.18, 0.22, 0.28, 0.78],
        ],
        K::Sofa => &[[0.04, 0.0, 0.92, 2.0], [0.04, 1.76, 0.92, 2.0]],
        K::Bookshelf => &[[0.04, 0.06, 0.5, 0.94]],
        K::DeskComputer => &[[0.06, 0.04, 0.78, 1.96]],
        K::TvStand => &[[0.08, 0.06, 0.62, 0.94]],
        K::NoticeBoard => &[[0.34, 0.06, 0.56, 0.94]],
        _ => &[],
    }
}

/// Back to front: repeatedly the first part with no other remaining part
/// behind it (ADR 018's rule, on the parts' boxes).
fn part_order(boxes: &[[f64; 4]]) -> Vec<usize> {
    let behind = |a: &[f64; 4], b: &[f64; 4]| a[2] <= b[0] + 1e-6 || a[3] <= b[1] + 1e-6;
    let mut left: Vec<usize> = (0..boxes.len()).collect();
    let mut order = Vec::with_capacity(boxes.len());
    while !left.is_empty() {
        let pos = left
            .iter()
            .position(|&i| {
                !left.iter().any(|&j| {
                    j != i && behind(&boxes[j], &boxes[i]) && !behind(&boxes[i], &boxes[j])
                })
            })
            .unwrap_or(0);
        order.push(left.remove(pos));
    }
    order
}

/// Draws one turned piece of furniture, its parts back to front.
fn turned<P: Paint>(pen: &mut Pen<P>, kind: K, facing: Facing, pal: &Palette) {
    let mut t = Turned {
        pen,
        facing,
        cw: 1.0,
    };
    let boxes: Vec<[f64; 4]> = parts(kind)
        .iter()
        .map(|b| t.turn_box(b[0], b[1], b[2], b[3]))
        .collect();
    for i in part_order(&boxes) {
        part(&mut t, kind, i, pal);
    }
}

/// Part `i` of a turned piece, in the `se` frame.
fn part<P: Paint>(t: &mut Turned<P>, kind: K, i: usize, pal: &Palette) {
    let c = &pal.objects;
    match (kind, i) {
        (K::Bench, 0) => t.prism(bx(0.45, 0.15, 0.65, 0.21, 0.0, 12.0), c.metal, None),
        (K::Bench, 1) => t.prism(bx(0.45, 0.8, 0.65, 0.86, 0.0, 12.0), c.metal, None),
        (K::Bench, 2) => t.prism(bx(0.4, 0.1, 0.7, 0.9, 12.0, 16.0), c.wood, None),
        (K::Bench, _) => {
            t.prism(bx(0.33, 0.12, 0.37, 0.18, 12.0, 16.0), c.metal, None);
            t.prism(bx(0.33, 0.82, 0.37, 0.88, 12.0, 16.0), c.metal, None);
            t.prism(bx(0.3, 0.1, 0.4, 0.9, 16.0, 32.0), c.wood, None);
            t.face_x(0.4, (0.1, 0.9), (23.0, 24.0), c.wood_dark);
        }
        (K::ChairWood, 0..=3) => {
            let b = parts(K::ChairWood)[i];
            t.prism(bx(b[0], b[1], b[2], b[3], 0.0, 16.0), c.red_leg, None);
        }
        (K::ChairWood, 4) => t.prism(bx(0.25, 0.2, 0.82, 0.8, 16.0, 20.0), c.red, None),
        (K::ChairWood, _) => t.prism(bx(0.2, 0.2, 0.3, 0.8, 20.0, 48.0), c.red, None),
        (K::ChairOffice, 0) => {
            t.prism(bx(0.25, 0.25, 0.75, 0.75, 0.0, 2.0), c.metal, None);
            t.prism(bx(0.44, 0.44, 0.56, 0.56, 2.0, 15.0), c.metal, None);
        }
        (K::ChairOffice, 1) => t.prism(bx(0.2, 0.2, 0.8, 0.8, 15.0, 20.0), c.office, None),
        (K::ChairOffice, _) => t.prism(
            bx(0.18, 0.22, 0.28, 0.78, 20.0, 46.0),
            c.office,
            Some(c.office_top),
        ),
        (K::Sofa, 0) => {
            t.prism(bx(0.04, 0.0, 0.92, 0.24, 0.0, 26.0), c.fabric_dark, None);
            t.prism(bx(0.12, 0.06, 0.92, 1.94, 0.0, 14.0), c.fabric, None);
            t.prism(bx(0.04, 0.06, 0.3, 1.94, 0.0, 40.0), c.fabric, None);
            t.prism(bx(0.3, 0.24, 0.9, 0.98, 14.0, 19.0), c.cushion, None);
            t.prism(bx(0.3, 1.02, 0.9, 1.76, 14.0, 19.0), c.cushion, None);
        }
        (K::Sofa, _) => t.prism(bx(0.04, 1.76, 0.92, 2.0, 0.0, 26.0), c.fabric_dark, None),
        (K::Bookshelf, _) => {
            t.prism(
                bx(0.04, 0.06, 0.5, 0.94, 0.0, 96.0),
                c.shelf,
                Some(c.shelf_top),
            );
            for s in 0..4 {
                let z = 4.0 + f64::from(s) * 23.0;
                t.face_x(0.5, (0.1, 0.9), (z, z + 3.0), c.door_frame);
                let (mut ya, mut i) = (0.12, 0);
                while ya < 0.84 {
                    let w = 0.05 + hash01(s, i, 3) * 0.05;
                    let h = 13.0 + (hash01(i, s, 5) * 6.0).floor();
                    if hash01(i, s, 9) > 0.15 {
                        let book = c.books[((i * 3 + s) % 7) as usize];
                        t.face_x(0.5, (ya, (ya + w).min(0.86)), (z + 3.0, z + 3.0 + h), book);
                    }
                    ya += w + 0.008;
                    i += 1;
                }
            }
        }
        (K::DeskComputer, _) => {
            for (a, b) in [(0.1, 0.08), (0.66, 0.08)] {
                t.prism(bx(a, b, a + 0.08, b + 0.08, 0.0, 26.0), c.leg_dark, None);
            }
            t.prism(bx(0.1, 1.3, 0.74, 1.92, 0.0, 26.0), c.wood_dark, None);
            t.face_x(0.74, (1.36, 1.86), (15.0, 23.0), c.wood_light);
            t.face_x(0.74, (1.36, 1.86), (4.0, 12.0), c.wood_light);
            t.prism(bx(0.06, 0.04, 0.78, 1.96, 26.0, 30.0), c.wood, None);
            t.prism(bx(0.3, 0.92, 0.4, 1.08, 30.0, 38.0), c.metal, None);
            t.prism(
                bx(0.28, 0.5, 0.4, 1.5, 38.0, 64.0),
                c.metal,
                Some(c.monitor_top),
            );
            t.face_x(0.4, (0.56, 1.44), (41.0, 61.0), c.screen);
            // A few lines of code on the screen.
            for l in 0..6 {
                let w = 0.15 + hash01(l, l, 2) * 0.45;
                let y = 0.62 + f64::from(l % 3) * 0.04;
                let z = 56.0 - f64::from(l) * 3.0;
                let ink = c.screen_lit[((2 * l) % 4) as usize];
                t.face_x(0.4, (y, y + w), (z, z + 1.5), ink);
            }
            t.prism(bx(0.5, 0.6, 0.66, 1.2, 30.0, 32.0), c.keys, None);
            t.prism(bx(0.42, 0.2, 0.54, 0.32, 30.0, 38.0), c.paper, None);
        }
        (K::TvStand, _) => {
            t.prism(bx(0.08, 0.06, 0.62, 0.94, 0.0, 20.0), c.wood, None);
            t.face_x(0.62, (0.12, 0.48), (3.0, 17.0), c.wood_dark);
            t.face_x(0.62, (0.52, 0.88), (3.0, 17.0), c.wood_dark);
            t.prism(bx(0.2, 0.4, 0.36, 0.6, 20.0, 24.0), c.metal, None);
            t.prism(
                bx(0.16, 0.12, 0.36, 0.88, 24.0, 56.0),
                c.metal,
                Some(c.monitor_top),
            );
            t.face_x(0.36, (0.17, 0.83), (27.0, 53.0), c.screen);
            for i in 0..8u8 {
                let y = 0.17 + f64::from(i) * 0.0825;
                let stripe = c.screen_lit[usize::from(i % 4)];
                t.face_x(0.36, (y, y + 0.0825), (27.0, 53.0), stripe);
            }
        }
        (K::NoticeBoard, _) => {
            t.prism(bx(0.42, 0.15, 0.5, 0.23, 0.0, 50.0), c.wood_deep, None);
            t.prism(bx(0.42, 0.77, 0.5, 0.85, 0.0, 50.0), c.wood_deep, None);
            t.prism(
                bx(0.4, 0.1, 0.5, 0.9, 22.0, 50.0),
                c.door,
                Some(c.board_top),
            );
            t.face_x(0.5, (0.18, 0.4), (30.0, 44.0), c.paper);
            t.face_x(0.5, (0.46, 0.66), (34.0, 46.0), c.brights[2]);
            t.face_x(0.5, (0.7, 0.84), (27.0, 40.0), c.glass);
            t.face_x(0.5, (0.27, 0.3), (40.0, 42.0), c.brights[0]);
            t.face_x(0.5, (0.55, 0.58), (42.0, 44.0), c.brights[0]);
            t.prism(
                bx(0.34, 0.06, 0.56, 0.94, 50.0, 54.0),
                c.door_frame,
                Some(c.wood_deep),
            );
        }
        _ => {}
    }
}

fn tree<P: Paint>(pen: &mut Pen<P>, pine: bool, pal: &Palette) {
    let c = &pal.objects;
    let (sx, sy) = pen.w(0.5, 0.5, 0.0);
    pen.blob((sx as i32 + 3, sy as i32), 20, 7, c.ground_shadow, None);
    if pine {
        pen.prism(bx(0.44, 0.44, 0.56, 0.56, 0.0, 18.0), c.wood_deep, None);
        let (cx, cy) = pen.w(0.5, 0.5, 30.0);
        // Four tiers, widest at the bottom: (lift, half width, peak).
        for (k, (dz, rx, peak)) in [
            (0.0, 22.0, 26.0),
            (-14.0, 17.0, 20.0),
            (-28.0, 12.0, 14.0),
            (-40.0, 6.0, 8.0),
        ]
        .into_iter()
        .enumerate()
        {
            let (l, r) = ((cx - rx, cy + dz + 6.0), (cx + rx, cy + dz + 6.0));
            let top = (cx, cy + dz - peak);
            pen.poly(&[l, r, top], c.pine[k]);
            pen.line(l, top, c.pine_edge);
            pen.line(r, top, c.pine_edge);
            pen.line(l, r, c.pine_edge);
        }
        return;
    }
    pen.prism(bx(0.44, 0.44, 0.56, 0.56, 0.0, 30.0), c.bark, None);
    let (cx, cy) = pen.w(0.5, 0.5, 54.0);
    let (cx, cy) = (cx as i32, cy as i32);
    pen.blob((cx, cy), 23, 18, c.leaves[0], Some(c.canopy_edge));
    pen.blob(
        (cx - 2, cy - 16),
        17,
        13,
        c.leaves[1],
        Some(c.canopy_edge_top),
    );
    pen.blob((cx - 6, cy - 22), 8, 6, c.leaves[3], None);
    pen.blob((cx + 9, cy + 4), 8, 6, c.leaves[2], None);
}

fn lamp_post<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    pen.prism(bx(0.38, 0.38, 0.62, 0.62, 0.0, 6.0), c.metal, None);
    pen.prism(bx(0.46, 0.46, 0.54, 0.54, 6.0, 70.0), c.metal, None);
    pen.prism(
        bx(0.34, 0.34, 0.66, 0.66, 70.0, 82.0),
        c.lamp,
        Some(c.lamp_top),
    );
    pen.prism(bx(0.3, 0.3, 0.7, 0.7, 82.0, 86.0), c.metal, None);
}

/// The fountain at time `t` seconds: the basin, ripples on its water, the
/// pillar, and the jets falling back.
fn fountain<P: Paint>(pen: &mut Pen<P>, t: f64, pal: &Palette) {
    let c = &pal.objects;
    pen.prism(bx(0.1, 0.1, 1.9, 1.9, 0.0, 16.0), c.stone, None);
    let water = [
        pen.w(0.28, 0.28, 16.0),
        pen.w(1.72, 0.28, 16.0),
        pen.w(1.72, 1.72, 16.0),
        pen.w(0.28, 1.72, 16.0),
    ];
    pen.poly(&water, c.pool);
    for i in 0..14 {
        let a = 0.35 + hash01(i, 1, 3) * 1.3;
        let b = 0.35 + hash01(i, 2, 3) * 1.3;
        let ph = (t * 0.8 + hash01(i, 3, 3)).rem_euclid(1.0);
        if ph < 0.6 {
            let (px, py) = pen.w(a, b, 16.0);
            pen.rect(px, py, 4 + (ph * 4.0).round() as i32, 1, c.ripple);
        }
    }
    pen.prism(bx(0.88, 0.88, 1.12, 1.12, 16.0, 48.0), c.stone, None);
    pen.prism(bx(0.66, 0.66, 1.34, 1.34, 48.0, 54.0), c.stone, None);
    for i in 0..12 {
        let ph = (t * 1.1 + f64::from(i) / 12.0).rem_euclid(1.0);
        let ang = f64::from(i) * std::f64::consts::PI / 6.0;
        let r = ph * 0.75;
        let z = 56.0 + ph * 16.0 - ph * ph * 56.0;
        let (px, py) = pen.w(1.0 + ang.cos() * r, 1.0 + ang.sin() * r, z);
        pen.rect(px, py, 2, 3, c.jet);
    }
}

fn flower_bed<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    let f = &pal.floor;
    pen.prism(bx(0.1, 0.1, 0.9, 0.9, 0.0, 10.0), c.bed, Some(c.bed_top));
    let petals = [f.petals[0], f.petals[1], f.petals[2], c.brights[0]];
    for i in 0..10 {
        let (px, py) = pen.w(
            0.2 + hash01(3, i, 4) * 0.6,
            0.2 + hash01(i, 5, 4) * 0.6,
            10.0,
        );
        pen.rect(px, py - 5.0, 1, 5, f.stem);
        pen.rect(px - 1.0, py - 8.0, 3, 3, petals[(i % 4) as usize]);
    }
}

fn signpost<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    pen.prism(bx(0.46, 0.46, 0.56, 0.56, 0.0, 54.0), c.bark, None);
    pen.prism(bx(0.2, 0.48, 0.9, 0.54, 40.0, 52.0), c.wood, None);
    pen.prism(bx(0.1, 0.48, 0.8, 0.54, 26.0, 38.0), c.wood_light, None);
    pen.face_y((0.25, 0.85), 0.54, (43.0, 45.0), c.bark);
    pen.face_y((0.15, 0.75), 0.54, (30.0, 32.0), c.bark);
}

/// A fence piece: a post in the middle and rails towards each side with a
/// neighbour fence (`fence_links`), the back rails before the post.
fn fence<P: Paint>(pen: &mut Pen<P>, links: u8, pal: &Palette) {
    let c = &pal.objects;
    // Book ch. 13 (closures): `rail` borrows the pen mutably only while it
    // runs, so the post can be drawn between two calls.
    let rail = |pen: &mut Pen<P>, b: [f64; 4]| {
        pen.prism(bx(b[0], b[1], b[2], b[3], 8.0, 11.0), c.fence, None);
        pen.prism(bx(b[0], b[1], b[2], b[3], 16.0, 19.0), c.fence, None);
    };
    if links & 1 != 0 {
        rail(pen, [0.47, 0.0, 0.53, 0.47]);
    }
    if links & 8 != 0 {
        rail(pen, [0.0, 0.47, 0.47, 0.53]);
    }
    pen.prism(
        bx(0.43, 0.43, 0.57, 0.57, 0.0, 24.0),
        c.fence,
        Some(c.fence_top),
    );
    pen.prism(bx(0.41, 0.41, 0.59, 0.59, 24.0, 26.0), c.fence_cap, None);
    if links & 2 != 0 {
        rail(pen, [0.53, 0.47, 1.0, 0.53]);
    }
    if links & 4 != 0 {
        rail(pen, [0.47, 0.53, 0.53, 1.0]);
    }
}

fn plant_pot<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    pen.prism(bx(0.3, 0.3, 0.7, 0.7, 0.0, 18.0), c.clay, None);
    pen.prism(bx(0.27, 0.27, 0.73, 0.73, 18.0, 21.0), c.clay_rim, None);
    let (cx, cy) = pen.w(0.5, 0.5, 40.0);
    let (cx, cy) = (cx as i32, cy as i32);
    pen.blob((cx, cy), 19, 16, c.plant[0], Some(c.plant_edge));
    pen.blob((cx - 6, cy - 6), 10, 8, c.plant[2], None);
    pen.blob((cx + 8, cy + 7), 8, 6, c.plant[1], None);
    pen.blob((cx - 2, cy - 12), 4, 3, c.plant[3], None);
}

fn floor_lamp<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    pen.prism(bx(0.36, 0.36, 0.64, 0.64, 0.0, 3.0), c.metal, None);
    pen.prism(bx(0.47, 0.47, 0.53, 0.53, 3.0, 70.0), c.metal, None);
    pen.prism(bx(0.3, 0.3, 0.7, 0.7, 70.0, 88.0), c.lamp, Some(c.lamp_top));
}

fn desk_study<P: Paint>(pen: &mut Pen<P>, pal: &Palette) {
    let c = &pal.objects;
    for (a, b) in [(0.15, 0.15), (0.77, 0.15), (0.15, 0.77), (0.77, 0.77)] {
        pen.prism(bx(a, b, a + 0.08, b + 0.08, 0.0, 26.0), c.wood_deep, None);
    }
    pen.prism(bx(0.1, 0.1, 0.9, 0.9, 26.0, 30.0), c.wood, None);
    pen.prism(bx(0.3, 0.32, 0.62, 0.68, 30.0, 31.0), c.paper, None);
    let (a, b) = (pen.w(0.46, 0.32, 31.0), pen.w(0.46, 0.68, 31.0));
    pen.line(a, b, c.paper_line);
    pen.prism(bx(0.66, 0.2, 0.78, 0.32, 30.0, 38.0), c.brights[1], None);
    pen.prism(bx(0.7, 0.24, 0.72, 0.26, 38.0, 44.0), c.brass, None);
}

/// The long study table, `w` tiles along x: legs, top, an open notebook and
/// a mug.
fn table_study<P: Paint>(pen: &mut Pen<P>, w: f64, pal: &Palette) {
    let c = &pal.objects;
    let far = w - 0.2;
    for (a, b) in [(0.14, 0.16), (far, 0.16), (0.14, 0.76), (far, 0.76)] {
        pen.prism(bx(a, b, a + 0.07, b + 0.07, 0.0, 28.0), c.wood_deep, None);
    }
    pen.prism(bx(0.1, 0.12, w - 0.1, 0.88, 28.0, 32.0), c.wood, None);
    pen.prism(bx(0.4, 0.35, 0.75, 0.62, 32.0, 33.0), c.paper, None);
    pen.prism(bx(0.48, 0.42, 0.66, 0.56, 33.0, 35.0), c.brass, None);
    pen.prism(bx(1.3, 0.4, 1.45, 0.55, 32.0, 41.0), c.screen_lit[1], None);
}

/// Draws a standing object (static or animated) at time `t` seconds;
/// `night` lights the windows. The pen's origin is the object's top corner.
pub fn draw_standing<P: Paint>(
    pen: &mut Pen<P>,
    o: &Object,
    links: u8,
    night: bool,
    t: f64,
    pal: &Palette,
) {
    let facing = o.facing.unwrap_or(Facing::Se);
    // Book ch. 6 (match): every kind is named, so a new kind on the sheet
    // does not compile until it is drawn.
    match o.kind {
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingLibrary
        | K::BuildingArena
        | K::HouseSmall => {
            let look = building_colors(o.kind, o.variant.as_deref());
            solid::building(pen, &Shape::of(o), look, night, pal);
        }
        K::Tree => tree(pen, o.variant.as_deref() == Some("pine"), pal),
        K::LampPost => lamp_post(pen, pal),
        K::Fountain => fountain(pen, t, pal),
        K::FlowerBed => flower_bed(pen, pal),
        K::Signpost => signpost(pen, pal),
        K::Fence => fence(pen, links, pal),
        K::Bench
        | K::NoticeBoard
        | K::ChairWood
        | K::ChairOffice
        | K::Sofa
        | K::Bookshelf
        | K::DeskComputer
        | K::TvStand => turned(pen, o.kind, facing, pal),
        K::PlantPot => plant_pot(pen, pal),
        K::FloorLamp => floor_lamp(pen, pal),
        K::DeskStudy => desk_study(pen, pal),
        K::TableStudy => table_study(pen, f64::from(o.width), pal),
        // Flat pieces are drawn with the floor (`draw_flat`).
        K::Rug | K::Blackboard | K::Window | K::Poster | K::DoorInterior => {}
    }
}

/// The animated part of a static object, drawn every frame over its
/// picture: a building's chimney smoke.
pub fn draw_effects<P: Paint>(pen: &mut Pen<P>, o: &Object, t: f64, pal: &Palette) {
    if matches!(
        o.kind,
        K::BuildingStudyRoom
            | K::BuildingCafe
            | K::BuildingLibrary
            | K::BuildingArena
            | K::HouseSmall
    ) {
        solid::chimney_smoke(pen, &Shape::of(o), t, pal);
    }
}

/// Where a tree's picture is cut so its canopy can sway: the screen row,
/// relative to the object's top corner, between the still trunk below and
/// the canopy above (`tree`: a broadleaf canopy hangs down to 35 px over
/// the floor and its trunk ends at 30; a pine's lowest tier at 24, its
/// trunk at 18). `None` for what does not sway.
pub fn sway_split(o: &Object) -> Option<i32> {
    let z = match (o.kind, o.variant.as_deref()) {
        (K::Tree, Some("pine")) => 21,
        (K::Tree, _) => 33,
        _ => return None,
    };
    Some(TILE_H / 2 - z)
}

/// How high the top of the seat on tile `at` is, in pixels above the floor:
/// where a seated character's hips go. The heights are the seat parts
/// drawn in `part`.
pub fn seat_height(map: &Map, at: TilePos) -> i32 {
    let kind = map
        .objects()
        .iter()
        .find(|o| o.seats.iter().any(|s| s.at == at))
        .map(|o| o.kind);
    // Book ch. 6 (match on `Option`): a seat the map does not know (a bad
    // server) still gets a height, the bench's.
    match kind {
        Some(K::ChairWood | K::ChairOffice) => 20,
        Some(K::Sofa) => 19,
        _ => 16,
    }
}

/// Whether an object has an animated part (`draw_effects`).
pub fn has_effects(o: &Object) -> bool {
    matches!(
        o.kind,
        K::BuildingStudyRoom
            | K::BuildingCafe
            | K::BuildingLibrary
            | K::BuildingArena
            | K::HouseSmall
    ) && Shape::of(o).chimney.is_some()
}

/// Draws what of an object lies flat with the floor: a rug, a picture or a
/// door on a room wall, a building's porch.
pub fn draw_flat<P: Paint>(pen: &mut Pen<P>, o: &Object, night: bool, pal: &Palette) {
    let c = &pal.objects;
    let (w, d) = (f64::from(o.width), f64::from(o.depth));
    match o.kind {
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingLibrary
        | K::BuildingArena
        | K::HouseSmall
            if o.porch.is_some() =>
        {
            solid::porch(pen, &Shape::of(o), pal);
        }
        K::Rug => {
            pen.prism(
                bx(0.15, 0.15, w - 0.15, d - 0.15, 0.0, 0.0),
                c.rug[0],
                Some(c.rug[2]),
            );
            pen.prism(
                bx(0.35, 0.35, w - 0.35, d - 0.35, 0.0, 0.0),
                c.rug[1],
                Some(c.rug[1]),
            );
            pen.prism(
                bx(0.6, 0.6, w - 0.6, d - 0.6, 0.0, 0.0),
                c.rug[2],
                Some(c.rug[2]),
            );
        }
        K::DoorInterior => {
            // Since M1.6 the room's door sits on the bottom wall with no
            // `wall=` (top-down view); the isometric room has no wall there,
            // so it only shows the mat. A door on the west wall keeps its
            // frame.
            if o.wall == Some(WallSide::West) {
                pen.face_x(0.0, (0.04, 0.96), (0.0, 94.0), c.bark);
                pen.face_x(0.0, (0.1, 0.9), (0.0, 88.0), c.doorway[0]);
                pen.face_x(0.0, (0.1, 0.9), (82.0, 88.0), c.doorway[1]);
            }
            pen.prism(
                bx(0.05, 0.15, 0.7, 0.85, 0.0, 0.0),
                c.door_mat.scale(0.87),
                Some(c.door_mat),
            );
        }
        K::Blackboard => {
            // On the west wall it runs along y; since M1.6 the map hangs it
            // on the north wall (`wall=n`), where it runs along x.
            let north = o.wall == Some(WallSide::North);
            let len = if north { w } else { d };
            let mut face = |pen: &mut Pen<P>, (a, b): (f64, f64), z: (f64, f64), col: Rgba| {
                if north {
                    pen.face_y((a, b), 0.0, z, col);
                } else {
                    pen.face_x(0.0, (a, b), z, col);
                }
            };
            face(pen, (0.05, len - 0.05), (56.0, 104.0), c.bark);
            face(pen, (0.12, len - 0.12), (60.0, 100.0), c.chalkboard);
            for (a, b, z) in [
                (0.3, 0.9, 90.0),
                (0.3, 1.5, 84.0),
                (0.3, 1.1, 78.0),
                (0.5, 1.3, 70.0),
            ] {
                face(pen, (a, b), (z, z + 2.0), c.chalk);
            }
            face(pen, (0.1, len - 0.1), (58.0, 60.0), c.door_frame);
        }
        K::Window => window(pen, night, pal),
        K::Poster => {
            pen.face_y((0.1, 0.9), 0.0, (56.0, 106.0), c.poster[0]);
            pen.face_y((0.14, 0.86), 0.0, (60.0, 102.0), c.poster[1]);
            let a = [
                pen.w(0.34, 0.0, 98.0),
                pen.w(0.44, 0.0, 98.0),
                pen.w(0.74, 0.0, 64.0),
                pen.w(0.64, 0.0, 64.0),
            ];
            pen.poly(&a, c.poster[2]);
            let b = [
                pen.w(0.5, 0.0, 82.0),
                pen.w(0.58, 0.0, 78.0),
                pen.w(0.4, 0.0, 64.0),
                pen.w(0.32, 0.0, 64.0),
            ];
            pen.poly(&b, c.poster[2]);
        }
        _ => {}
    }
}

/// The window on the room's north wall: frame, glass (sky and stars at
/// night), mullions, the glints by day, curtains and the rod.
fn window<P: Paint>(pen: &mut Pen<P>, night: bool, pal: &Palette) {
    let c = &pal.objects;
    // The reference draws it 0.7 tile left of its own origin.
    let o = -0.7;
    let f = |pen: &mut Pen<P>, a: f64, b: f64, za: f64, zb: f64, col: Rgba| {
        pen.face_y((a + o, b + o), 0.0, (za, zb), col);
    };
    f(pen, 1.05, 2.35, 46.0, 104.0, c.frame);
    let (glass, high) = if night {
        (c.sky_night[0], c.sky_night[1])
    } else {
        (c.glass, c.glass_top)
    };
    f(pen, 1.12, 2.28, 50.0, 100.0, glass);
    f(pen, 1.12, 2.28, 88.0, 100.0, high);
    f(pen, 1.68, 1.72, 50.0, 100.0, c.frame);
    f(pen, 1.12, 2.28, 73.0, 76.0, c.frame);
    if night {
        for (a, z) in [(1.3, 92.0), (1.9, 84.0), (2.1, 95.0), (1.5, 60.0)] {
            f(pen, a, a + 0.03, z, z + 2.0, c.star);
        }
    } else {
        f(pen, 1.3, 1.45, 80.0, 82.0, Rgba::WHITE);
        f(pen, 1.85, 2.05, 60.0, 62.0, Rgba::WHITE);
    }
    f(pen, 0.9, 1.12, 40.0, 108.0, c.curtain);
    f(pen, 2.28, 2.5, 40.0, 108.0, c.curtain);
    f(pen, 0.86, 2.54, 106.0, 110.0, c.wood_deep);
}

/// The study room's two walls, along `y = 0` (north) and `x = 0` (west),
/// with their panels, skirting and rail. Drawn with the floor: nothing in
/// the room is ever behind them.
pub fn room_walls<P: Paint>(pen: &mut Pen<P>, (w, h): (f64, f64), pal: &Palette) {
    let c = &pal.objects;
    let wh = ROOM_WALL_H;
    let t = 0.14;
    pen.prism(
        bx(-t, -t, w, 0.0, 0.0, wh),
        c.room_wall_north,
        Some(c.room_wall_top),
    );
    let mut x = -t;
    while x < w {
        pen.face_y((x, x + 0.08), 0.0, (30.0, wh), c.room_panel_north);
        x += 0.25;
    }
    pen.face_y((-t, w), 0.0, (0.0, 30.0), c.skirting_north);
    pen.face_y((-t, w), 0.0, (28.0, 32.0), c.rail_north);
    pen.prism(
        bx(-t, 0.0, 0.0, h, 0.0, wh),
        c.room_wall_west,
        Some(c.room_wall_top),
    );
    let mut y = 0.0;
    while y < h {
        pen.face_x(0.0, (y, y + 0.08), (30.0, wh), c.room_panel_west);
        y += 0.25;
    }
    pen.face_x(0.0, (0.0, h), (0.0, 30.0), c.skirting_west);
    pen.face_x(0.0, (0.0, h), (28.0, 32.0), c.rail_west);
}

/// How tall the room walls are, for the floor layer's top margin.
pub fn room_wall_height() -> i32 {
    ROOM_WALL_H as i32
}

/// A light at night: where it glows, relative to its object's top corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Glow {
    Lamp(Pt),
    Window(Pt, Wall),
}

/// The lights of an object: a lamp's glass, a building's windows.
pub fn glows(o: &Object) -> Vec<Glow> {
    let at = |x: f64, y: f64, z: f64| {
        (
            (x - y) * f64::from(TILE_W / 2),
            (x + y) * f64::from(TILE_H / 2) - z,
        )
    };
    match o.kind {
        K::LampPost => vec![Glow::Lamp(at(0.5, 0.5, 76.0))],
        K::FloorLamp => vec![Glow::Lamp(at(0.5, 0.5, 78.0))],
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingLibrary
        | K::BuildingArena
        | K::HouseSmall => solid::window_glows(&Shape::of(o))
            .into_iter()
            .map(|(p, wall)| Glow::Window(p, wall))
            .collect(),
        _ => Vec::new(),
    }
}

/// The footprint an object takes in the depth order: its tiles, except a
/// building's porch row, which is drawn with the floor so that anyone
/// standing on it is in front of the walls.
pub fn depth_box(o: &Object) -> (TilePos, (u16, u16)) {
    let rows = o
        .porch
        .map_or(o.depth, |p| p.saturating_sub(o.origin.y).max(1));
    (o.origin, (o.width, rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::{STUDY_ROOM, maps, plaza};

    /// Every object of both maps, day and night, at a few times: no pixel
    /// outside its footprint's diamond (plus the eaves) or above its height.
    #[test]
    fn object_draw_bounds_inside_footprint_plus_height() {
        let pal = Palette::plaza();
        let room = maps().get(STUDY_ROOM).expect("the study room");
        for map in [plaza(), room] {
            for o in map.objects() {
                let b = bounds(o);
                let (w, d) = (i32::from(o.width), i32::from(o.depth));
                let left = -d * TILE_W / 2;
                let right = w * TILE_W / 2;
                let bottom = (w + d) * TILE_H / 2;
                // The bounds are the rule: footprint plus eaves, up to the
                // object's height.
                assert!(b.x <= left - EAVE_PX && b.x + b.w >= right + EAVE_PX);
                assert!(b.y <= -iso_height(o));
                for night in [false, true] {
                    for t in [0.0, 0.37, 1.9] {
                        let mut rec = Recorder::default();
                        let mut pen = Pen::new(&mut rec, (0, 0));
                        draw_standing(&mut pen, o, fence_links(map, o), night, t, &pal);
                        draw_flat(&mut pen, o, night, &pal);
                        for r in &rec.rects {
                            let what = format!("{:?} at {:?}: {r:?}", o.kind, o.origin);
                            assert!(r.x >= left - EAVE_PX, "left of {what}");
                            assert!(r.x + r.w <= right + EAVE_PX, "right of {what}");
                            assert!(r.y + r.h <= bottom + 1, "below {what}");
                            assert!(r.y >= -iso_height(o) - 1, "above {what}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn fences_join_their_neighbours() {
        let map = plaza();
        let at = |x, y| {
            map.objects()
                .iter()
                .find(|o| o.kind == K::Fence && o.origin == TilePos { x, y })
                .expect("a fence")
        };
        // The row at y = 30 runs along x: an end, then the middle pieces.
        assert_eq!(fence_links(map, at(3, 30)), 2);
        assert_eq!(fence_links(map, at(5, 30)), 2 | 8);
        assert_eq!(fence_links(map, at(17, 30)), 8);
    }

    #[test]
    fn back_parts_are_drawn_first() {
        // A bench facing se has its backrest at the back (low x): first.
        let b = parts(K::Bench);
        let order = part_order(b);
        let pos = |i| order.iter().position(|&j| j == i).unwrap();
        assert!(pos(3) < pos(2), "backrest before the seat");
    }

    #[test]
    fn a_porch_is_not_in_the_depth_box() {
        let map = plaza();
        let academy = map
            .objects()
            .iter()
            .find(|o| o.kind == K::BuildingStudyRoom)
            .unwrap();
        assert_eq!(depth_box(academy), (TilePos { x: 8, y: 8 }, (5, 4)));
        let lamp = map
            .objects()
            .iter()
            .find(|o| o.kind == K::LampPost)
            .unwrap();
        assert_eq!(depth_box(lamp).1, (1, 1));
    }

    #[test]
    fn trees_are_cut_between_trunk_and_canopy() {
        let pal = Palette::plaza();
        let trees: Vec<&Object> = plaza()
            .objects()
            .iter()
            .filter(|o| o.kind == K::Tree)
            .collect();
        assert!(!trees.is_empty());
        for o in trees {
            let cut = sway_split(o).expect("a tree sways");
            let r = bounds(o);
            assert!(cut > r.y && cut < r.y + r.h, "{cut} in {r:?}");
            // On the cut row, only the narrow trunk is drawn: nothing as
            // wide as a canopy crosses it.
            let mut rec = Recorder::default();
            draw_standing(&mut Pen::new(&mut rec, (0, 0)), o, 0, false, 0.0, &pal);
            for q in rec.rects.iter().filter(|q| q.y < cut && q.y + q.h > cut) {
                assert!(q.w <= 8, "{q:?} crosses the cut at {cut}");
            }
        }
        assert_eq!(
            sway_split(&plaza().objects()[0]).is_some(),
            plaza().objects()[0].kind == K::Tree
        );
    }
}
