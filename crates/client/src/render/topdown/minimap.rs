//! The minimap of the top-down view: the map seen from above, as the game
//! is, in flat colours, one square per tile, with your coral dot, the
//! others' white dots, the masters (a gold "!", green once done), the doors
//! that lead somewhere in cyan and the dock's boat (spec 6.1 and 11; HUD
//! sheet of M1.5 Task 3, choice 2; the M4 reference's `minimap`). The panel
//! is 4:3 in every place, and the map fills it with the biggest whole
//! number of pixels per tile that fits, centred.
//!
//! Pure: `app.rs` holds the button around it and its title, and
//! `scene.rs` paints it on the HUD's canvas.

use lambdaria_shared::map::{Map, ObjectKind, Tile, TilePos};

use super::buildings::is_building;
use super::palette::{Tint, minimap_color};
use crate::masters::Marker;
use crate::render::paint::Paint;
use crate::render::palette::{Palette, minimap_night};

/// The panel's canvas on a wide screen and on a phone, in CSS pixels: 4:3
/// everywhere (the M4 plan's open question 3).
pub const WIDE: (i32, i32) = (144, 108);
pub const NARROW: (i32, i32) = (96, 72);
/// From this window width on (CSS pixels), the wide minimap is used.
pub const WIDE_FROM: i32 = 700;
/// The panel around the canvas, as `styles/minimap.css` styles it: 12 px from
/// the window's corner, 6 px of padding, a 2 px border and the title under
/// the map, up to two 14 px lines (6 + 3 + 2 * 14 + 4). Only the tests measure
/// it.
#[cfg(test)]
const MARGIN: i32 = 12;
#[cfg(test)]
const PAD_X: i32 = 6 + 2;
#[cfg(test)]
const TITLE_H: i32 = 6 + 3 + 2 * 14 + 4 + 2 * 2;

/// Whether a window `css_w` CSS pixels wide gets the wide minimap.
pub fn is_wide(css_w: i32) -> bool {
    css_w >= WIDE_FROM
}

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
        // Book ch. 3 (integer arithmetic): `/` on integers rounds down, so
        // `w / mw` is the biggest whole number of pixels per tile that fits
        // across (144 / 48 = 3; 96 / 11 = 8, not 8.7). The smaller of the
        // two directions fits both, and the leftover pixels, halved (again
        // rounding down), centre the map.
        let k = (w / mw).min(h / mh).max(1);
        TopMinimap {
            w,
            h,
            k,
            ox: (w - mw * k) / 2,
            oy: (h - mh * k) / 2,
        }
    }

    /// The panel's whole size on screen, border and title included.
    #[cfg(test)]
    fn panel(&self) -> (i32, i32) {
        (self.w + 2 * PAD_X, self.h + TITLE_H)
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

    /// `(x, y)` moved just enough for a marker reaching `left`/`up` and
    /// `right`/`down` pixels from it to stay inside the canvas.
    fn inside(
        &self,
        (x, y): (i32, i32),
        (left, up): (i32, i32),
        (right, down): (i32, i32),
    ) -> (i32, i32) {
        (
            x.clamp(left, (self.w - right).max(left)),
            y.clamp(up, (self.h - down).max(up)),
        )
    }

    /// The still part, drawn once per map, panel size, time of day and
    /// biome: the ground around the map, floors, objects and doors. By
    /// `night` the ground and objects darken; the doors stay bright. On a
    /// generic island, `biome` gives the grass and the `variant=biome`
    /// roofs their track's colours.
    pub fn draw_base<P: Paint>(
        &self,
        out: &mut P,
        map: &Map,
        pal: &Palette,
        night: bool,
        biome: Option<Tint>,
    ) {
        let m = &pal.minimap;
        // The reference shows a biome's grass in its second, darker tone.
        let grass = biome.map_or(m.grass, |b| b.grass[1]);
        let tint = |c| if night { minimap_night(c) } else { c };
        // An island floats in its sea, so the sea fills the panel; a room
        // sits on the dark of the panel.
        let ground = match map.tile(TilePos { x: 0, y: 0 }) {
            Some(Tile::Water) => m.water,
            _ => m.void,
        };
        out.fill_rect(0, 0, self.w, self.h, tint(ground));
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
                Some(Tile::Stone) => m.stone,
                _ => grass,
            })
            .collect();
        for o in map.objects() {
            let variant = o.variant.as_deref();
            let color = match biome {
                _ if o.kind == ObjectKind::Boat => Some(m.boat),
                Some(b) if variant == Some("biome") && is_building(o.kind) => {
                    Some(b.roof_of(o.kind))
                }
                _ => minimap_color(o.kind, variant),
            };
            let Some(c) = color else {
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
                tint(c),
            );
        }
        // The doors that lead somewhere: a cyan square in an ink ring.
        let doors = map
            .objects()
            .iter()
            .filter_map(|o| o.door.as_ref())
            .filter(|d| d.link.is_some());
        for d in doors {
            let at = self.centre(f64::from(d.at.x), f64::from(d.at.y));
            let (x, y) = self.inside(at, (2, 2), (2, 2));
            out.fill_rect(x - 2, y - 2, 4, 4, pal.ink);
            out.fill_rect(x - 1, y - 1, 2, 2, m.door);
        }
    }

    /// The masters on their spots, each with the colour of its marker: a
    /// gold "!" (a dot over a bar, on an ink outline 5 x 7 px) for a lesson
    /// to play or a review due, green once done, and nothing for a master
    /// without a marker.
    pub fn draw_masters<P: Paint>(
        &self,
        out: &mut P,
        masters: impl IntoIterator<Item = (TilePos, Marker)>,
        pal: &Palette,
    ) {
        let m = &pal.minimap;
        for (at, marker) in masters {
            // Book ch. 6 (match): every marker is named, so a new one does
            // not compile until it says how the minimap shows it.
            let c = match marker {
                Marker::New | Marker::Review => m.master,
                Marker::Done => m.master_done,
                Marker::None => continue,
            };
            let at = self.centre(f64::from(at.x), f64::from(at.y));
            let (x, y) = self.inside(at, (2, 3), (3, 4));
            out.fill_rect(x - 2, y - 3, 5, 7, pal.ink);
            out.fill_rect(x - 1, y - 2, 3, 3, c);
            out.fill_rect(x - 1, y + 2, 3, 1, c);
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
        for (x, y) in others {
            let (x, y) = self.inside(self.centre(x, y), (2, 2), (2, 2));
            out.fill_rect(x - 2, y - 2, 4, 4, m.others_ring);
            out.fill_rect(x - 1, y - 1, 2, 2, m.others);
        }
        if let Some((x, y)) = you {
            let (x, y) = self.inside(self.centre(x, y), (3, 3), (3, 3));
            out.fill_rect(x - 3, y - 3, 6, 6, m.you_ring);
            out.fill_rect(x - 2, y - 2, 4, 4, m.you);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::paint::Recorder;
    use lambdaria_shared::map::{ARENA_JVM, ISLAND_JVM, PLAZA, STUDY_ROOM, maps, plaza};

    #[test]
    fn minimap_scale_fits_corner() {
        let pal = Palette::plaza();
        let room = maps().get(STUDY_ROOM).expect("the study room");
        for map in [plaza(), room] {
            let (mw, mh) = (i32::from(map.width()), i32::from(map.height()));
            for wide in [true, false] {
                let mini = TopMinimap::new((map.width(), map.height()), wide);
                // The panel's canvas size, so it stays in its corner on
                // every screen.
                assert_eq!((mini.w, mini.h), if wide { WIDE } else { NARROW });
                // Square tiles, the biggest whole size that fits, centred.
                assert!(mini.k >= 1 && mw * mini.k <= mini.w && mh * mini.k <= mini.h);
                assert!(mw * (mini.k + 1) > mini.w || mh * (mini.k + 1) > mini.h);
                assert!((mini.ox - (mini.w - mw * mini.k - mini.ox)).abs() <= 1);
                assert!((mini.oy - (mini.h - mh * mini.k - mini.oy)).abs() <= 1);
                // Every tile, door and dot inside the canvas, even dots on
                // the map's corners.
                let mut rec = Recorder::default();
                mini.draw_base(&mut rec, map, &pal, false, None);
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
        // takes at most half the width, and stays short.
        for css_w in [360, 390, WIDE_FROM - 1, WIDE_FROM, 1000] {
            let (pw, ph) = TopMinimap::new((40, 40), is_wide(css_w)).panel();
            assert!(MARGIN + pw <= css_w / 2, "{css_w}: {pw}");
            assert!(MARGIN + ph <= 200, "{css_w}: {ph}");
        }
    }

    // Book ch. 11 (tests): each test below names one promise of the
    // minimap; `assert_eq!` prints both sides when it breaks.
    #[test]
    fn panel_is_four_by_three() {
        assert_eq!(WIDE, (144, 108));
        assert_eq!(NARROW, (96, 72));
        for (w, h) in [WIDE, NARROW] {
            assert_eq!(w * 3, h * 4, "{w}x{h}");
        }
        // Every place gets the same panel, plaza included.
        for id in [PLAZA, STUDY_ROOM, ISLAND_JVM, ARENA_JVM] {
            let map = maps().get(id).expect("a built-in map");
            for wide in [true, false] {
                let mini = TopMinimap::new((map.width(), map.height()), wide);
                assert_eq!((mini.w, mini.h), if wide { WIDE } else { NARROW }, "{id}");
            }
        }
    }

    #[test]
    fn whole_pixels_per_tile_on_phone_island() {
        let island = maps().get(ISLAND_JVM).expect("the JVM island");
        assert_eq!((island.width(), island.height()), (48, 36));
        // 96 / 48 = 2 and 72 / 36 = 2: two whole pixels per tile, and the
        // island fills the phone panel exactly.
        let phone = TopMinimap::new((island.width(), island.height()), false);
        assert_eq!((phone.k, phone.ox, phone.oy), (2, 0, 0));
        let desktop = TopMinimap::new((island.width(), island.height()), true);
        assert_eq!((desktop.k, desktop.ox, desktop.oy), (3, 0, 0));
        // The 11 x 9 arena: 8 px per tile on the phone, centred.
        let arena = maps().get(ARENA_JVM).expect("the JVM arena");
        let phone = TopMinimap::new((arena.width(), arena.height()), false);
        assert_eq!((phone.k, phone.ox, phone.oy), (8, 4, 0));
    }

    #[test]
    fn master_dots_new_and_done() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        let mini = TopMinimap::new((48, 36), true);
        let fills = |marker: Marker| {
            let mut rec = Recorder::default();
            mini.draw_masters(&mut rec, [(TilePos { x: 10, y: 10 }, marker)], &pal);
            rec.rects
        };
        // A new lesson: the gold "!" (a dot and a bar) on an ink outline.
        let new = fills(Marker::New);
        assert_eq!(new.first().map(|r| r.color), Some(pal.ink));
        assert_eq!(new.iter().filter(|r| r.color == m.master).count(), 2);
        // Done: the same shape in green.
        let done = fills(Marker::Done);
        assert_eq!(done.iter().filter(|r| r.color == m.master_done).count(), 2);
        assert!(done.iter().all(|r| r.color != m.master));
        // A review due is still a lesson to play: gold.
        assert!(fills(Marker::Review).iter().any(|r| r.color == m.master));
        // No marker over the master's head, no dot on the map.
        assert!(fills(Marker::None).is_empty());
        assert_ne!(m.master, m.master_done);
    }

    #[test]
    fn door_colour_differs_from_master() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        // Cyan, never the masters' gold or green, nor the dots' colours.
        for other in [m.master, m.master_done, m.you, m.others] {
            assert_ne!(m.door, other);
        }
        // The arena door of the JVM island (23,8): a cyan square in an
        // ink ring, centred on the door's tile.
        let island = maps().get(ISLAND_JVM).expect("the JVM island");
        let mini = TopMinimap::new((island.width(), island.height()), true);
        let mut rec = Recorder::default();
        mini.draw_base(&mut rec, island, &pal, false, None);
        let (cx, cy) = mini.centre(23.0, 8.0);
        let door = rec.rects.iter().position(|r| r.color == m.door);
        let door = door.map(|i| (rec.rects[i - 1], rec.rects[i]));
        assert_eq!(
            door.map(|(ring, fill)| (ring.color, ring.x, ring.y, ring.w, fill.x, fill.y, fill.w)),
            Some((pal.ink, cx - 2, cy - 2, 4, cx - 1, cy - 1, 2))
        );
        // The dock's boat (25,33, 4 x 2) shows in its pale hull colour.
        let (bx, by) = (mini.ox + 26 * mini.k, mini.oy + 33 * mini.k);
        assert!(
            rec.rects
                .iter()
                .any(|r| (r.x, r.y) == (bx, by) && r.color == m.boat)
        );
    }

    #[test]
    fn you_are_drawn_on_top() {
        let pal = Palette::plaza();
        let mini = TopMinimap::new((40, 40), true);
        let mut rec = Recorder::default();
        mini.draw_dots(&mut rec, [(10.0, 10.0)], Some((10.0, 10.0)), &pal);
        assert_eq!(rec.rects.last().map(|r| r.color), Some(pal.minimap.you));
        // 2 px per tile (108 / 40 rounds down to 2), centred: the map
        // starts 32 px across and 14 px down.
        assert_eq!(mini.centre(0.0, 0.0), (33, 15));
    }
}
