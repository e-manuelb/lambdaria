//! The minimap of the top-down view: the map seen from above, as the game
//! is, in flat colours, one square per tile, with your coral dot, the
//! others' white dots and the doors that lead somewhere in gold. It fills
//! the same corner panel as the isometric minimap (`render/minimap.rs`),
//! the biggest whole number of pixels per tile that fits, centred.
//!
//! Pure: `scene.rs` paints it on the HUD's canvas.

use lambdaria_shared::map::{Map, Tile, TilePos};

use super::palette::minimap_color;
use crate::render::minimap::{NARROW, WIDE};
use crate::render::paint::Paint;
use crate::render::palette::Palette;

/// Where each tile lands on the minimap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopMinimap {
    /// The canvas size, in pixels.
    pub w: i32,
    pub h: i32,
    /// Pixels per tile, the same across and down.
    k: i32,
    /// The top-left corner of the map on the canvas.
    ox: i32,
    oy: i32,
}

impl TopMinimap {
    /// The layout for a map of `size` tiles, in the wide or the narrow
    /// panel.
    pub fn new((map_w, map_h): (u16, u16), wide: bool) -> TopMinimap {
        let (w, h) = if wide { WIDE } else { NARROW };
        let (mw, mh) = (i32::from(map_w).max(1), i32::from(map_h).max(1));
        let k = (w / mw).min(h / mh).max(1);
        TopMinimap {
            w,
            h,
            k,
            ox: (w - mw * k) / 2,
            oy: (h - mh * k) / 2,
        }
    }

    /// The pixel in the middle of a point of the map (a player between
    /// two tiles is between their squares).
    pub fn centre(&self, x: f64, y: f64) -> (i32, i32) {
        let k = f64::from(self.k);
        (
            self.ox + ((x + 0.5) * k).floor() as i32,
            self.oy + ((y + 0.5) * k).floor() as i32,
        )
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
            let Some(c) = minimap_color(o.kind, o.variant.as_deref()) else {
                continue;
            };
            for p in o.tiles() {
                let c = if o.porch == Some(p.y) { m.cobble } else { c };
                colors[usize::from(p.y) * usize::from(w) + usize::from(p.x)] = c;
            }
        }
        // Book ch. 13 (iterators): `zip` walks the tiles and their colours
        // together.
        let tiles = (0..i32::from(h)).flat_map(|y| (0..i32::from(w)).map(move |x| (x, y)));
        for ((x, y), c) in tiles.zip(colors) {
            out.fill_rect(
                self.ox + x * self.k,
                self.oy + y * self.k,
                self.k,
                self.k,
                c,
            );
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

    /// The players: the others first, then you on top. Dots are kept
    /// inside the canvas.
    pub fn draw_dots<P: Paint>(
        &self,
        out: &mut P,
        others: impl IntoIterator<Item = (f64, f64)>,
        you: Option<(f64, f64)>,
        pal: &Palette,
    ) {
        let m = &pal.minimap;
        let inside = |(x, y): (i32, i32), r: i32| {
            (
                x.clamp(r, (self.w - r).max(r)),
                y.clamp(r, (self.h - r).max(r)),
            )
        };
        for (x, y) in others {
            let (x, y) = inside(self.centre(x, y), 2);
            out.fill_rect(x - 2, y - 2, 4, 4, m.others_ring);
            out.fill_rect(x - 1, y - 1, 2, 2, m.others);
        }
        if let Some((x, y)) = you {
            let (x, y) = inside(self.centre(x, y), 3);
            out.fill_rect(x - 3, y - 3, 6, 6, m.you_ring);
            out.fill_rect(x - 2, y - 2, 4, 4, m.you);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::minimap::{MARGIN, Minimap, is_wide};
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::{STUDY_ROOM, maps, plaza};

    #[test]
    fn minimap_scale_fits_corner() {
        let pal = Palette::plaza();
        let room = maps().get(STUDY_ROOM).expect("the study room");
        for map in [plaza(), room] {
            let (mw, mh) = (i32::from(map.width()), i32::from(map.height()));
            for wide in [true, false] {
                let mini = TopMinimap::new((map.width(), map.height()), wide);
                // The same panel as the isometric minimap, so it stays in
                // its corner on every screen.
                assert_eq!((mini.w, mini.h), if wide { WIDE } else { NARROW });
                // Square tiles, the biggest whole size that fits, centred.
                assert!(mini.k >= 1 && mw * mini.k <= mini.w && mh * mini.k <= mini.h);
                assert!(mw * (mini.k + 1) > mini.w || mh * (mini.k + 1) > mini.h);
                assert!((mini.ox - (mini.w - mw * mini.k - mini.ox)).abs() <= 1);
                assert!((mini.oy - (mini.h - mh * mini.k - mini.oy)).abs() <= 1);
                // Every tile, door and dot inside the canvas, even dots on
                // the map's corners.
                let mut rec = Recorder::default();
                mini.draw_base(&mut rec, map, &pal);
                let corners = [(0.0, 0.0), (f64::from(mw - 1), f64::from(mh - 1))];
                mini.draw_dots(&mut rec, corners, Some((f64::from(mw - 1), 0.0)), &pal);
                assert!(!rec.rects.is_empty());
                for r in &rec.rects {
                    assert!(
                        r.x >= 0 && r.y >= 0 && r.x + r.w <= mini.w && r.y + r.h <= mini.h,
                        "wide {wide}: {r:?}"
                    );
                }
                // One square per tile.
                let squares = rec.rects.iter().filter(|r| r.w == mini.k && r.h == mini.k);
                assert!(squares.count() >= (mw * mh) as usize);
            }
        }
        // On the narrowest phone and the narrowest wide window the panel
        // takes at most half the width, as the isometric one.
        for css_w in [360, 390, 699, 700, 1000] {
            let iso = Minimap::new((40, 40), false, is_wide(css_w));
            let top = TopMinimap::new((40, 40), is_wide(css_w));
            assert_eq!((top.w, top.h), (iso.w, iso.h));
            assert!(MARGIN + iso.panel().0 <= css_w / 2);
        }
    }

    #[test]
    fn you_are_drawn_on_top() {
        let pal = Palette::plaza();
        let mini = TopMinimap::new((40, 40), true);
        let mut rec = Recorder::default();
        mini.draw_dots(&mut rec, [(10.0, 10.0)], Some((10.0, 10.0)), &pal);
        assert_eq!(rec.rects.last().map(|r| r.color), Some(pal.minimap.you));
        // 2 px per tile, centred: the map starts 40 px in.
        assert_eq!(mini.centre(0.0, 0.0), (41, 1));
    }
}
