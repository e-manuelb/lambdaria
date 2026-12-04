//! The minimap in the top-right corner (spec 11; HUD sheet of M1.5 Task 3,
//! choice 2): the map in flat colours, one small diamond per tile, with you
//! as a coral dot, the others as white dots and the doors that lead
//! somewhere in gold. Inside a room it shows the room, with bigger tiles in
//! the same panel.
//!
//! This module is the pure part (sizes, where each tile goes, the
//! drawing); `app.rs` holds the button around it and `scene.rs` paints it.

use lambdaria_shared::map::{Map, ObjectKind, Tile, TilePos};

use super::paint::Paint;
use super::palette::{Palette, building_colors, minimap_object};

/// The panel's canvas on a wide screen and on a phone, in CSS pixels.
pub const WIDE: (i32, i32) = (160, 80);
pub const NARROW: (i32, i32) = (120, 60);
/// From this window width on (CSS pixels), the wide minimap is used.
pub const WIDE_FROM: i32 = 700;
/// The panel around the canvas, as `index.html` styles it: 12 px from the
/// window's corner, 6 px of padding, a 2 px border and the title line under
/// the map (16 + 3 + 4). Only the tests measure it.
#[cfg(test)]
pub const MARGIN: i32 = 12;
#[cfg(test)]
const PAD_X: i32 = 6 + 2;
#[cfg(test)]
const TITLE_H: i32 = 6 + 3 + 16 + 4 + 2 * 2;

/// Where each tile of a map lands on the minimap.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Minimap {
    /// The canvas size, in pixels.
    pub w: i32,
    pub h: i32,
    /// One tile's diamond: its width and height.
    cw: f64,
    ch: f64,
    /// The offset that centres the map, and the map's depth in tiles.
    ox: f64,
    oy: f64,
    map_h: f64,
    /// A room: bigger, real diamonds instead of 2 × 2 dots.
    big: bool,
}

impl Minimap {
    /// The layout for a map of `size` tiles, on a wide screen or not. A
    /// room's tiles grow to fill the same panel.
    pub fn new((map_w, map_h): (u16, u16), room: bool, wide: bool) -> Minimap {
        let ((w, h), cw, ch) = if wide {
            (WIDE, 4.0, 2.0)
        } else {
            (NARROW, 3.0, 1.5)
        };
        let n = f64::from(map_w) + f64::from(map_h);
        let base = Minimap {
            w,
            h,
            cw,
            ch,
            ox: 0.0,
            oy: 0.0,
            map_h: f64::from(map_h),
            big: false,
        };
        if !room {
            return base;
        }
        let k = (f64::from(w) * 2.0 / n)
            .floor()
            .min((f64::from(h) * 4.0 / n).floor());
        Minimap {
            cw: k,
            ch: k / 2.0,
            ox: ((f64::from(w) - n * k / 2.0) / 2.0).floor(),
            oy: ((f64::from(h) - n * k / 4.0) / 2.0).floor(),
            big: true,
            ..base
        }
    }

    /// The panel's whole size on screen, border and title included.
    #[cfg(test)]
    pub fn panel(&self) -> (i32, i32) {
        (self.w + 2 * PAD_X, self.h + TITLE_H)
    }

    /// The top corner of tile `(x, y)`'s diamond.
    fn top(&self, x: f64, y: f64) -> (f64, f64) {
        (
            self.ox + (x - y) * self.cw / 2.0 + self.map_h * self.cw / 2.0,
            self.oy + (x + y) * self.ch / 2.0,
        )
    }

    /// The pixel in the middle of a point of the map (a player between two
    /// tiles is between their dots).
    pub fn centre(&self, x: f64, y: f64) -> (i32, i32) {
        let (tx, ty) = self.top(x + 0.5, y + 0.5);
        (tx.round() as i32, ty.floor() as i32)
    }

    /// The rectangles of tile `(x, y)` on the minimap.
    fn tile<P: Paint>(&self, out: &mut P, x: u16, y: u16, c: super::color::Rgba) {
        let (tx, ty) = self.top(f64::from(x), f64::from(y));
        if !self.big {
            // A 2 × 2 dot per tile: the rows of dots interlock into a
            // diamond with no gaps.
            out.fill_rect(tx.floor() as i32 - 1, ty.floor() as i32, 2, 2, c);
            return;
        }
        let rows = self.ch.ceil() as i32;
        for r in 0..rows {
            let yc = f64::from(r) + 0.5;
            let half = if yc < self.ch / 2.0 { yc } else { self.ch - yc } * 2.0 + 1.0;
            // Kept inside the canvas: the outermost corners may reach one
            // pixel past it.
            let a = ((tx - half).round() as i32).max(0);
            let b = ((tx + half).round() as i32).min(self.w);
            if b > a {
                out.fill_rect(a, ty.round() as i32 + r, b - a, 1, c);
            }
        }
    }

    /// The still part, drawn once per map: floors, objects, doors.
    pub fn draw_base<P: Paint>(&self, out: &mut P, map: &Map, pal: &Palette) {
        let m = &pal.minimap;
        let (w, h) = (map.width(), map.height());
        // Book ch. 8 (vectors): one colour per tile, row by row, then the
        // objects paint over their footprints.
        let mut colors: Vec<_> = (0..h)
            .flat_map(|y| (0..w).map(move |x| TilePos { x, y }))
            .map(|p| match map.tile(p) {
                Some(Tile::Path) => m.path,
                Some(Tile::Cobble) => m.cobble,
                Some(Tile::Sand) => m.sand,
                Some(Tile::Water) => m.water,
                Some(Tile::Planks) => m.planks,
                Some(Tile::Soil) => m.soil,
                _ => m.grass,
            })
            .collect();
        for o in map.objects() {
            let building = matches!(
                o.kind,
                ObjectKind::BuildingStudyRoom
                    | ObjectKind::BuildingCafe
                    | ObjectKind::BuildingLibrary
                    | ObjectKind::BuildingArena
                    | ObjectKind::HouseSmall
            );
            let roof = building_colors(o.kind, o.variant.as_deref()).roof;
            let Some(c) = minimap_object(o.kind).or(building.then_some(roof)) else {
                continue;
            };
            for p in o.tiles() {
                let c = if o.porch == Some(p.y) { m.cobble } else { c };
                colors[usize::from(p.y) * usize::from(w) + usize::from(p.x)] = c;
            }
        }
        for y in 0..h {
            for x in 0..w {
                self.tile(
                    out,
                    x,
                    y,
                    colors[usize::from(y) * usize::from(w) + usize::from(x)],
                );
            }
        }
        let doors = map
            .objects()
            .iter()
            .filter_map(|o| o.door.as_ref())
            .filter(|d| d.link.is_some());
        for d in doors {
            let (x, y) = self.centre(f64::from(d.at.x), f64::from(d.at.y));
            out.fill_rect(x - 1, y - 1, 2, 2, m.door);
        }
    }

    /// The players: the others first, then you on top.
    pub fn draw_dots<P: Paint>(
        &self,
        out: &mut P,
        others: impl IntoIterator<Item = (f64, f64)>,
        you: Option<(f64, f64)>,
        pal: &Palette,
    ) {
        let m = &pal.minimap;
        for (x, y) in others {
            let (x, y) = self.centre(x, y);
            out.fill_rect(x - 2, y - 2, 4, 4, m.others_ring);
            out.fill_rect(x - 1, y - 1, 2, 2, m.others);
        }
        if let Some((x, y)) = you {
            let (x, y) = self.centre(x, y);
            out.fill_rect(x - 3, y - 3, 6, 6, m.you_ring);
            out.fill_rect(x - 2, y - 2, 4, 4, m.you);
        }
    }
}

/// Whether a window `css_w` CSS pixels wide gets the wide minimap.
pub fn is_wide(css_w: i32) -> bool {
    css_w >= WIDE_FROM
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::{STUDY_ROOM, maps, plaza};

    #[test]
    fn minimap_scale_fits_corner() {
        let pal = Palette::plaza();
        let room = maps().get(STUDY_ROOM).expect("the study room");
        for (map, is_room) in [(plaza(), false), (room, true)] {
            for wide in [true, false] {
                let mini = Minimap::new((map.width(), map.height()), is_room, wide);
                assert_eq!((mini.w, mini.h), if wide { WIDE } else { NARROW });
                // Every tile, door and dot inside the canvas.
                let mut rec = Recorder::default();
                mini.draw_base(&mut rec, map, &pal);
                let middle = (f64::from(map.width() / 2), f64::from(map.height() / 2));
                mini.draw_dots(&mut rec, [middle, (2.0, 2.0)], Some((1.0, 6.0)), &pal);
                assert!(!rec.rects.is_empty());
                for r in &rec.rects {
                    assert!(
                        r.x >= 0 && r.y >= 0 && r.x + r.w <= mini.w && r.y + r.h <= mini.h,
                        "room {is_room} wide {wide}: {r:?}"
                    );
                }
                // The map fills the panel: it spans most of its width.
                let left = rec.rects.iter().map(|r| r.x).min().unwrap();
                let right = rec.rects.iter().map(|r| r.x + r.w).max().unwrap();
                assert!(right - left >= mini.w * 3 / 4, "room {is_room} wide {wide}");
            }
        }
        // The panel stays in its corner: on the narrowest phone (360 px) and
        // on the narrowest wide window, at most half the width.
        for css_w in [360, 390, WIDE_FROM - 1, WIDE_FROM, 1000] {
            let mini = Minimap::new((40, 40), false, is_wide(css_w));
            let (pw, ph) = mini.panel();
            assert!(MARGIN + pw <= css_w / 2, "{css_w}: {pw}");
            assert!(MARGIN + ph <= 200, "{css_w}: {ph}");
        }
    }

    #[test]
    fn you_are_drawn_on_top() {
        let pal = Palette::plaza();
        let mini = Minimap::new((40, 40), false, true);
        let mut rec = Recorder::default();
        mini.draw_dots(&mut rec, [(10.0, 10.0)], Some((10.0, 10.0)), &pal);
        assert_eq!(rec.rects.last().map(|r| r.color), Some(pal.minimap.you));
        assert_eq!(mini.centre(0.0, 0.0), (80, 1));
    }
}
