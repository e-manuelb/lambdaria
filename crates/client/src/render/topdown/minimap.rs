//! The minimap of the top-down view (M4.6 Task 8): the part of the map
//! around you, drawn as a small map: striped roofs, lit windows, the
//! plaza's chequered floor, beach, waves and boat. You are an amber dot
//! with a white edge and the others are teal. The masters keep their
//! marks (a gold "!", a green tick once done), and so do the doors that
//! lead somewhere, the bosses' dais and the dock's boat (spec 6.1 and 11).
//!
//! `still.rs` draws what does not move, once per map, time of day and
//! biome. Each frame copies only the piece in view and draws the masters
//! and the dots over it.
//!
//! The enlarged map (Task 9) is the same drawing with another `View`: the
//! whole place, at the largest scale that fits the dialog.
//!
//! Pure: `app.rs` holds the panel around it and its title, and `scene.rs`
//! paints it on the HUD's canvas.

pub mod still;

use lambdaria_shared::map::{Map, Object, ObjectKind, TilePos};

use super::palette::Tint;
use crate::masters::Marker;
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::palette::Palette;

/// The minimap's pixels per tile, the same in every place and on every
/// screen.
pub const TILE: i32 = 6;
/// The minimap's canvas, in CSS pixels: about 31 x 24 tiles.
pub const VIEW: (i32, i32) = (188, 142);

/// What the still picture depends on: the map's id, whether it is night,
/// and the island's biome (two islands share the generic map's id, but not
/// its colours). When one changes, the picture is drawn again.
pub type StillKey = (&'static str, bool, Option<Tint>);

/// The part of the still picture a frame copies, and where it lands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Piece {
    /// The piece's top-left corner on the still picture.
    pub from: (i32, i32),
    /// Its top-left corner on the canvas.
    pub to: (i32, i32),
    pub size: (i32, i32),
}

/// What the map marks and a legend must name.
// Book ch. 10 (derive): `Ord` compares by the order written here, which is
// the legend's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    You,
    Others,
    /// A master with a lesson to play or a review due.
    Lesson,
    /// A master whose lesson is done.
    Done,
    /// A door that leads somewhere.
    Door,
    /// The dais of an arena's boss.
    Boss,
    /// The floor mark that starts the battle.
    Fight,
    Boat,
}

impl Mark {
    /// The mark a master carries, if any.
    fn of_master(marker: Marker) -> Option<Mark> {
        // Book ch. 6 (match): every marker is named, so a new one does not
        // compile until it says how the map shows it.
        match marker {
            Marker::New | Marker::Review => Some(Mark::Lesson),
            Marker::Done => Some(Mark::Done),
            Marker::None => None,
        }
    }

    /// The mark an object is, or `None` for scenery: a tree or a sofa needs
    /// no legend.
    fn of_object(o: &Object) -> Option<Mark> {
        use ObjectKind as K;
        let door = || {
            let leads = o.door.as_ref().is_some_and(|d| d.link.is_some());
            leads.then_some(Mark::Door)
        };
        match o.kind {
            K::BuildingStudyRoom
            | K::BuildingCafe
            | K::BuildingLibrary
            | K::BuildingArena
            | K::HouseSmall
            | K::RoasterShed
            | K::DoorInterior => door(),
            K::Dais => Some(Mark::Boss),
            K::FloorMark => Some(Mark::Fight),
            K::Boat => Some(Mark::Boat),
            // No `_` here: a new kind has to say whether it needs a name.
            K::Tree
            | K::LampPost
            | K::Fountain
            | K::Bench
            | K::Fence
            | K::FlowerBed
            | K::Signpost
            | K::NoticeBoard
            | K::PortSign
            | K::Barrel
            | K::CoffeeBush
            | K::SackPile
            | K::DryingFloor
            | K::DeskStudy
            | K::DeskComputer
            | K::TableStudy
            | K::ChairWood
            | K::ChairOffice
            | K::Sofa
            | K::Bookshelf
            | K::TvStand
            | K::PlantPot
            | K::FloorLamp
            | K::Rug
            | K::Blackboard
            | K::Window
            | K::Poster
            | K::WallBanner
            | K::Brazier => None,
        }
    }

    /// How many pixels a mark that stands on a point reaches to each side
    /// of it. The others lie on their own tiles.
    fn reach(self) -> (i32, i32) {
        match self {
            Mark::You => (6, 6),
            Mark::Others => (4, 4),
            Mark::Lesson => (3, 5),
            Mark::Done => (5, 4),
            Mark::Door | Mark::Boss | Mark::Fight | Mark::Boat => (0, 0),
        }
    }

    /// Draws the mark around `(0, 0)`: on the map and in the legend, so the
    /// two never look different. The masters' marks are told apart by shape
    /// as well as by colour: a gold "!" for a lesson, a green tick once
    /// done, both on ink. The others' teal is lighter by `night`, over the
    /// darker map.
    pub fn draw<P: Paint>(self, out: &mut P, pal: &Palette, night: bool) {
        let m = &pal.minimap;
        let half = self.reach();
        let ink = (-half.0, -half.1, 2 * half.0 + 1, 2 * half.1 + 1);
        match self {
            Mark::You => {
                out.fill_rect(-6, -6, 13, 13, m.ring);
                out.fill_rect(-5, -5, 11, 11, m.you_ring);
                out.fill_rect(-3, -3, 7, 7, m.you);
            }
            Mark::Others => {
                let teal = if night { m.others_night } else { m.others };
                out.fill_rect(-4, -4, 8, 8, m.ring);
                out.fill_rect(-2, -2, 4, 4, teal);
            }
            Mark::Lesson => {
                out.fill_rect(ink.0, ink.1, ink.2, ink.3, pal.ink);
                out.fill_rect(-1, -4, 3, 5, m.master);
                out.fill_rect(-1, 2, 3, 2, m.master);
            }
            Mark::Done => {
                out.fill_rect(ink.0, ink.1, ink.2, ink.3, pal.ink);
                for (dx, dy) in [(-3, 0), (-2, 1), (-1, 2), (0, 1), (1, 0), (2, -1), (3, -2)] {
                    out.fill_rect(dx, dy - 1, 1, 2, m.master_done);
                }
            }
            Mark::Door | Mark::Boss | Mark::Fight | Mark::Boat => {
                still::draw_mark(out, self, pal, night);
            }
        }
    }
}

/// The marks the legend of `map` names, with the marks of its `masters`.
/// You and the others are always there, also in an empty place: people come
/// and go, and the legend must not jump each time.
pub fn marks(map: &Map, masters: impl IntoIterator<Item = Marker>) -> Vec<Mark> {
    let mut found = vec![Mark::You, Mark::Others];
    let objects = map.objects().iter().filter_map(Mark::of_object);
    let masters = masters.into_iter().filter_map(Mark::of_master);
    for mark in objects.chain(masters) {
        // Book ch. 8 (vectors): `Err` holds where a missing mark belongs, so
        // the list stays sorted with each mark once. A `BTreeSet` does the
        // same, with about 3 KB more of code to download.
        if let Err(at) = found.binary_search(&mark) {
            found.insert(at, mark);
        }
    }
    found
}

/// A surface that moves a mark to its spot, each of its pixels `zoom` wide.
struct Stamp<'a, P> {
    out: &'a mut P,
    at: (i32, i32),
    zoom: i32,
}

impl<P: Paint> Paint for Stamp<'_, P> {
    fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Rgba) {
        // The middle of the mark's pixel `(0, 0)` stays on the spot.
        let along = |at: i32, from: i32| at + from * self.zoom - self.zoom / 2;
        self.out.fill_rect(
            along(self.at.0, x),
            along(self.at.1, y),
            w * self.zoom,
            h * self.zoom,
            color,
        );
    }
}

/// Which part of the map a canvas shows, and how large: the map's pixel at
/// the canvas's top-left corner. A map smaller than the canvas starts
/// further in, so there it is negative.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct View {
    x: i32,
    y: i32,
    /// Pixels per tile.
    px: i32,
    /// The canvas, in pixels.
    size: (i32, i32),
}

/// The map's pixel in the middle of a point, in tiles (a player between two
/// tiles is between their squares), at `px` pixels per tile.
// Book ch. 3 (integer arithmetic): the point is rounded down to a whole
// pixel here, once. The view and the dots both start from this number, so
// your dot never shakes against the map as you walk.
fn pixel(at: f64, px: i32) -> i32 {
    ((at + 0.5) * f64::from(px)).floor() as i32
}

/// What a whole map leaves around its tiles: a room shows its walls, and an
/// open map ends at its last tile.
fn margin(map: &Map, px: i32) -> i32 {
    // A map with no arrival tile is a room behind a door.
    if map.spawn().is_none() {
        still::pad(px)
    } else {
        0
    }
}

/// The canvas that shows `map` whole at `px` pixels per tile.
fn whole_size(map: &Map, px: i32) -> (i32, i32) {
    let side = |tiles: u16| i32::from(tiles) * px + 2 * margin(map, px);
    (side(map.width()), side(map.height()))
}

/// The most pixels per tile at which `map` fits whole in `room`, always a
/// whole number. A map too large even for one pixel per tile keeps one: it
/// is wider than the room, and the dialog scrolls.
pub fn fit(map: &Map, room: (i32, i32)) -> i32 {
    // Book ch. 13 (iterators): `take_while` stops at the first scale that
    // does not fit, so the endless `1..` ends there.
    (1..)
        .take_while(|&px| {
            let (w, h) = whole_size(map, px);
            w <= room.0 && h <= room.1
        })
        .last()
        .unwrap_or(1)
}

/// Where a view `view` pixels long starts, along a map `tiles` long, with
/// you at pixel `you`: in the middle of a map that fits whole, and around
/// you on a longer one, never past its ends.
fn start(tiles: u16, view: i32, you: i32) -> i32 {
    let spare = i32::from(tiles) * TILE - view;
    if spare <= 0 {
        // Book ch. 3 (integer arithmetic): `/` rounds towards zero, so half
        // of an odd space is still a whole pixel.
        spare / 2
    } else {
        (you - view / 2).clamp(0, spare)
    }
}

impl View {
    /// The view of a map of `size` tiles with you at `you` (the map's
    /// middle until the server says where you are).
    pub fn new(size: (u16, u16), you: Option<(f64, f64)>) -> View {
        let middle = |tiles: u16| f64::from(tiles) / 2.0;
        let (x, y) = you.unwrap_or((middle(size.0), middle(size.1)));
        View {
            x: start(size.0, VIEW.0, pixel(x, TILE)),
            y: start(size.1, VIEW.1, pixel(y, TILE)),
            px: TILE,
            size: VIEW,
        }
    }

    /// The whole of `map` at `px` pixels per tile.
    pub fn whole(map: &Map, px: i32) -> View {
        let margin = margin(map, px);
        View {
            x: -margin,
            y: -margin,
            px,
            size: whole_size(map, px),
        }
    }

    /// Pixels per tile.
    pub fn px(self) -> i32 {
        self.px
    }

    /// The canvas's size, in pixels.
    pub fn size(self) -> (i32, i32) {
        self.size
    }

    /// How many pixels a mark's pixel takes: more on a larger map, in whole
    /// steps so the marks stay sharp, and at most three, or a player would
    /// cover half of a small room.
    fn zoom(self) -> i32 {
        (self.px / TILE).clamp(1, 3)
    }

    /// The piece of a still picture of `size` pixels, whose map starts
    /// `pad` pixels in, that this view shows.
    pub fn piece(self, size: (i32, i32), pad: i32) -> Piece {
        // One direction at a time: where to read, where to write, how much.
        let along = |start: i32, size: i32, view: i32| {
            let from = start + pad;
            let to = (-from).max(0);
            let from = from.max(0);
            (from, to, (size - from).min(view - to).max(0))
        };
        let (from_x, to_x, w) = along(self.x, size.0, self.size.0);
        let (from_y, to_y, h) = along(self.y, size.1, self.size.1);
        Piece {
            from: (from_x, from_y),
            to: (to_x, to_y),
            size: (w, h),
        }
    }

    /// The canvas pixel of a point of the map, or `None` outside the view.
    /// A mark reaching `half` of its pixels to each side is moved just
    /// enough to stay whole.
    fn spot(self, (x, y): (f64, f64), half: (i32, i32)) -> Option<(i32, i32)> {
        let (x, y) = (pixel(x, self.px) - self.x, pixel(y, self.px) - self.y);
        let seen = (0..self.size.0).contains(&x) && (0..self.size.1).contains(&y);
        let zoom = self.zoom();
        // `min` and `max`, not `clamp`: a canvas smaller than the mark has
        // its ends the other way round, and there `clamp` would panic.
        let inside = |at: i32, half: i32, size: i32| {
            let first = half * zoom + zoom / 2;
            let last = size - (half + 1) * zoom + zoom / 2;
            at.min(last).max(first)
        };
        // Book ch. 6 (`Option`): no spot, no mark; the callers skip it.
        seen.then(|| {
            (
                inside(x, half.0, self.size.0),
                inside(y, half.1, self.size.1),
            )
        })
    }

    /// Draws `mark` on a point of the map, if the view shows it.
    fn stamp<P: Paint>(self, out: &mut P, mark: Mark, at: (f64, f64), pal: &Palette, night: bool) {
        if let Some(at) = self.spot(at, mark.reach()) {
            let zoom = self.zoom();
            mark.draw(&mut Stamp { out, at, zoom }, pal, night);
        }
    }

    /// The masters on their spots, and nothing for a master without a
    /// marker. Their marks are the same by night.
    pub fn draw_masters<P: Paint>(
        self,
        out: &mut P,
        masters: impl IntoIterator<Item = (TilePos, Marker)>,
        pal: &Palette,
    ) {
        for (at, marker) in masters {
            if let Some(mark) = Mark::of_master(marker) {
                self.stamp(out, mark, (at.x.into(), at.y.into()), pal, false);
            }
        }
    }

    /// The players in view: the others first, then you on top.
    pub fn draw_dots<P: Paint>(
        self,
        out: &mut P,
        others: impl IntoIterator<Item = (f64, f64)>,
        you: Option<(f64, f64)>,
        pal: &Palette,
        night: bool,
    ) {
        for at in others {
            self.stamp(out, Mark::Others, at, pal, night);
        }
        if let Some(at) = you {
            self.stamp(out, Mark::You, at, pal, night);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use super::super::cache::MiniStill;
    use super::super::palette::mini;
    use super::still::{self, PAD};
    use super::*;
    use crate::render::paint::{Recorder, Rect};
    use crate::render::topdown::art::Pixels;
    use crate::render::topdown::palette::tint;
    use lambdaria_shared::content::Track;
    use lambdaria_shared::map::{
        ARENA_JVM, ISLAND_GENERIC, ISLAND_JVM, PLAZA, STUDY_ROOM, Tile, maps, plaza,
    };

    fn map(id: &str) -> &'static Map {
        maps().get(id).expect("a built-in map")
    }

    fn size(map: &Map) -> (u16, u16) {
        (map.width(), map.height())
    }

    /// Every map of the repository, read from its folder: a new map is
    /// tested by being there.
    pub(crate) fn every_map() -> Vec<(String, Map)> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../shared/maps");
        let files = std::fs::read_dir(folder).expect("the maps' folder");
        let found: Vec<_> = files
            .map(|file| file.expect("a file").path())
            .filter(|path| path.extension().is_some_and(|e| e == "map"))
            .map(|path| {
                let text = std::fs::read_to_string(&path).expect("a text file");
                let map = Map::parse(&text).unwrap_or_else(|e| panic!("{path:?}: {e}"));
                (path.display().to_string(), map)
            })
            .collect();
        assert!(found.len() >= 6, "{} maps", found.len());
        found
    }

    /// The rectangles of `draw`.
    fn rects(draw: impl FnOnce(&mut Recorder)) -> Vec<Rect> {
        let mut rec = Recorder::default();
        draw(&mut rec);
        rec.rects
    }

    fn whole_on_canvas(r: &Rect) -> bool {
        r.w > 0 && r.h > 0 && r.x >= 0 && r.y >= 0 && r.x + r.w <= VIEW.0 && r.y + r.h <= VIEW.1
    }

    #[test]
    fn view_follows_the_player() {
        let big = (100, 100);
        // In the middle of a big map you are in the middle of the view.
        let view = View::new(big, Some((50.0, 50.0)));
        assert_eq!(view.spot((50.0, 50.0), (0, 0)), Some((94, 71)));
        // One tile to the right moves the view by one tile, and you stay.
        let next = View::new(big, Some((51.0, 50.0)));
        assert_eq!((next.x - view.x, next.y - view.y), (TILE, 0));
        // Between two tiles too: you never shake against the map.
        for step in 0..=60 {
            let at = (50.0 + f64::from(step) / 60.0, 50.0 - f64::from(step) / 60.0);
            let view = View::new(big, Some(at));
            assert_eq!(view.spot(at, (0, 0)), Some((94, 71)), "step {step}");
        }
        // About 31 x 24 tiles.
        assert_eq!((VIEW.0 / TILE, (VIEW.1 + TILE / 2) / TILE), (31, 24));
    }

    #[test]
    fn view_stops_at_the_edges() {
        let (w, h) = (40, 40);
        let end = |tiles: i32, view: i32| tiles * TILE - view;
        let (right, bottom) = (end(40, VIEW.0), end(40, VIEW.1));
        // The first and the last tile, on both sides.
        for (you, corner) in [
            ((0.0, 0.0), (0, 0)),
            ((39.0, 0.0), (right, 0)),
            ((0.0, 39.0), (0, bottom)),
            ((39.0, 39.0), (right, bottom)),
        ] {
            let view = View::new((w, h), Some(you));
            assert_eq!((view.x, view.y), corner, "{you:?}");
            // You leave the middle, but your dot stays whole.
            let dot = rects(|r| view.draw_dots(r, [], Some(you), &Palette::plaza(), false));
            assert_eq!(dot.len(), 3);
            assert!(dot.iter().all(whole_on_canvas), "{you:?}: {dot:?}");
        }
        // Nowhere on any map does the view show anything past its ends.
        for (name, map) in every_map() {
            let ends = [
                (i32::from(map.width()) * TILE, VIEW.0),
                (i32::from(map.height()) * TILE, VIEW.1),
            ];
            for y in 0..map.height() {
                for x in 0..map.width() {
                    let view = View::new(size(&map), Some((x.into(), y.into())));
                    for (start, (map, canvas)) in [view.x, view.y].into_iter().zip(ends) {
                        let whole = map <= canvas && start <= 0 && start + canvas >= map;
                        let inside = start >= 0 && start + canvas <= map;
                        assert!(whole || inside, "{name} {x},{y}: {start}");
                    }
                }
            }
        }
    }

    #[test]
    fn small_room_is_centred() {
        let room = map(STUDY_ROOM);
        assert_eq!(size(room), (9, 8));
        // 188 - 9 * 6 = 134 and 142 - 8 * 6 = 94: half on each side, and
        // the room stays there wherever you stand.
        for you in [None, Some((0.0, 0.0)), Some((8.0, 7.0)), Some((2.5, 6.0))] {
            let view = View::new(size(room), you);
            assert_eq!((-view.x, -view.y), (67, 47), "{you:?}");
        }
        // Smaller on one side only: centred there, and following you on the
        // other.
        let wide = View::new((60, 10), Some((30.0, 9.0)));
        assert_eq!((wide.x, wide.y), (pixel(30.0, TILE) - 94, -41));
        let tall = View::new((10, 60), Some((0.0, 59.0)));
        assert_eq!((tall.x, tall.y), (-64, 60 * TILE - VIEW.1));
        // As long as the view, or one tile longer: no jump between the two
        // rules.
        assert_eq!(start(31, 186, 0), 0);
        assert_eq!(start(32, 186, 0), 0);
        assert_eq!(start(32, 186, 32 * TILE), TILE);
        // Before the server says where you are: the map's middle.
        let lost = View::new((40, 40), None);
        assert_eq!(lost, View::new((40, 40), Some((20.0, 20.0))));
    }

    #[test]
    fn whole_pixels_everywhere() {
        let still = |tiles: u16| i32::from(tiles) * TILE + 2 * PAD;
        for (name, map) in every_map() {
            let (w, h) = (still(map.width()), still(map.height()));
            // Every tenth of a tile across the whole map.
            for tenth in 0..=10 * i32::from(map.width().max(map.height()) - 1) {
                let at = f64::from(tenth) / 10.0;
                let you = (
                    at.min(f64::from(map.width() - 1)),
                    at.min(f64::from(map.height() - 1)),
                );
                let view = View::new(size(&map), Some(you));
                let piece = view.piece((w, h), PAD);
                // One pixel of the picture is one pixel of the canvas, and
                // the piece is inside both.
                let (from, to, size) = (piece.from, piece.to, piece.size);
                assert!(from.0 >= 0 && from.1 >= 0, "{name} {piece:?}");
                assert!(from.0 + size.0 <= w && from.1 + size.1 <= h, "{name}");
                assert!(to.0 + size.0 <= VIEW.0 && to.1 + size.1 <= VIEW.1);
                assert!(size.0 > 0 && size.1 > 0);
                // The map's pixels land where the marks expect them.
                assert_eq!(from.0 - PAD - view.x, to.0, "{name}");
                assert_eq!(from.1 - PAD - view.y, to.1, "{name}");
                // A map longer than the view fills it.
                if i32::from(map.width()) * TILE >= VIEW.0 {
                    assert_eq!((to.0, size.0), (0, VIEW.0), "{name}");
                }
                if i32::from(map.height()) * TILE >= VIEW.1 {
                    assert_eq!((to.1, size.1), (0, VIEW.1), "{name}");
                }
            }
        }
    }

    // Book ch. 11 (tests): the loop asks the same of every map file, day
    // and night, so a map added later is tested without a line here.
    #[test]
    fn every_map_draws() {
        let pal = Palette::plaza();
        for (name, map) in every_map() {
            for biome in [None, Some(tint(Track::Rust))] {
                let day = still::picture(&map, &pal, false, biome);
                let night = still::picture(&map, &pal, true, biome);
                let (w, h) = (i32::from(map.width()), i32::from(map.height()));
                assert_eq!((day.w, day.h), (w * TILE + 2 * PAD, h * TILE + 2 * PAD));
                assert_eq!((night.w, night.h), (day.w, day.h));
                let pixels = || (0..day.h).flat_map(|y| (0..day.w).map(move |x| (x, y)));
                for (x, y) in pixels() {
                    // No hole, by day or by night.
                    assert_eq!(day.get_buf(x, y).a, 255, "{name} {x},{y}");
                    assert_eq!(night.get_buf(x, y).a, 255, "{name} {x},{y}");
                }
                // The night is darker as a whole.
                let light = |p: &Pixels| pixels().map(|(x, y)| p.get_buf(x, y).luma()).sum::<f64>();
                assert!(light(&night) < 0.75 * light(&day), "{name}");
                // Every object shows: without it the picture is another one,
                // so a neighbour's pixels do not count as its own.
                for o in map.objects() {
                    assert!(
                        day != still::picture_without(o, &map, &pal, biome),
                        "{name}: {} at {},{}",
                        o.kind,
                        o.origin.x,
                        o.origin.y
                    );
                }
            }
        }
    }

    #[test]
    fn windows_light_up_at_night() {
        let pal = Palette::plaza();
        let lit = |map: &Map, night: bool| {
            let p = still::picture(map, &pal, night, None);
            (0..p.h)
                .flat_map(|y| (0..p.w).map(move |x| (x, y)))
                .filter(|&(x, y)| p.get_buf(x, y) == mini::LIGHT)
                .count()
        };
        for id in [PLAZA, ISLAND_JVM, ISLAND_GENERIC] {
            assert_eq!(lit(map(id), false), 0, "{id} by day");
            assert!(lit(map(id), true) >= 16 * 10, "{id} by night");
        }
        // The library's front wall (5 tiles wide, porch on row 26): a
        // window on each side of its door, 4 px wide.
        let night = still::picture(plaza(), &pal, true, None);
        let row = 26 * TILE - 7;
        let windows: Vec<i32> = (5 * TILE..10 * TILE)
            .filter(|&x| night.get(x, row) == mini::LIGHT)
            .collect();
        assert_eq!(windows, [32, 33, 34, 35, 53, 54, 55, 56]);
        // A linked door stays bright by night, so it is still found.
        let door = night.get(10 * TILE + 2, 12 * TILE - 4);
        assert_eq!(door, pal.minimap.door);
    }

    #[test]
    fn the_map_shows_its_own_floors() {
        let pal = Palette::plaza();
        let day = still::picture(plaza(), &pal, false, None);
        let at = |x: i32, y: i32| day.get(x * TILE + 5, y * TILE + 5);
        // The plaza's chequered floor: two neighbours never match.
        assert_ne!(at(15, 20), at(16, 20));
        assert_ne!(at(15, 20), at(15, 21));
        assert_eq!(at(15, 20), at(16, 21));
        // The beach's foam, only where the water meets the sand.
        assert_eq!(plaza().tile(TilePos { x: 5, y: 33 }), Some(Tile::Water));
        assert_eq!(day.get(5 * TILE, 33 * TILE), mini::FOAM);
        assert_ne!(day.get(5 * TILE, 34 * TILE), mini::FOAM);
        // Stripes on the roofs: more than one tone on the academy's.
        let roof: Vec<Rgba> = (2..18)
            .map(|y| day.get(8 * TILE + 3, 8 * TILE + y))
            .collect();
        assert!(roof.iter().any(|c| *c != roof[1]), "{roof:?}");
        // A biome gives a generic island its own grass and roofs.
        let generic = map(ISLAND_GENERIC);
        let of = |t: Track| still::picture(generic, &pal, false, Some(tint(t)));
        let (rust, core) = (of(Track::Rust), of(Track::Core));
        assert_eq!(
            rust.get(6 * TILE + 5, 6 * TILE + 5),
            tint(Track::Rust).grass[1]
        );
        assert_eq!(
            core.get(6 * TILE + 5, 6 * TILE + 5),
            tint(Track::Core).grass[1]
        );
    }

    #[test]
    fn still_picture_is_kept_until_place_or_hour_change() {
        let pal = Palette::plaza();
        // The game's own cache, keeping the pixels instead of a canvas.
        let mut still = MiniStill::<Pixels>::default();
        let mut drawn = 0;
        let mut show = |id: &'static str, night: bool, biome: Option<Tint>| {
            let picture = still.get((id, night, biome), TILE, map(id), &pal, |p| {
                drawn += 1;
                Some(p)
            });
            // Never a picture of the last place, hour or island.
            let right = still::picture(map(id), &pal, night, biome);
            assert!(picture == Some(&right), "{id}, night {night}, {biome:?}");
            drawn
        };
        // Sixty frames of one place and one hour: one picture.
        for _ in 0..60 {
            assert_eq!(show(PLAZA, false, None), 1);
        }
        // Night falls, then you sail, then you visit another island of the
        // same map: one more each.
        assert_eq!(show(PLAZA, true, None), 2);
        let (rust, core) = (Some(tint(Track::Rust)), Some(tint(Track::Core)));
        assert_eq!(show(ISLAND_GENERIC, true, rust), 3);
        assert_eq!(show(ISLAND_GENERIC, true, core), 4);
        assert_eq!(show(ISLAND_GENERIC, true, core), 4);
        // Only the last one is kept: one step back, it is drawn again.
        assert_eq!(show(ISLAND_GENERIC, true, rust), 5);
    }

    #[test]
    fn master_dots_new_and_done() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        let at = TilePos { x: 10, y: 10 };
        let view = View::new((48, 36), Some((10.0, 10.0)));
        let fills = |marker: Marker| rects(|r| view.draw_masters(r, [(at, marker)], &pal));
        // A new lesson: the gold "!" (a bar and a dot) on ink.
        let new = fills(Marker::New);
        assert_eq!(new.first().map(|r| r.color), Some(pal.ink));
        assert_eq!(new.iter().filter(|r| r.color == m.master).count(), 2);
        // Done: a green tick, another shape and not only another colour.
        let done = fills(Marker::Done);
        assert_eq!(done.first().map(|r| r.color), Some(pal.ink));
        assert!(done.iter().any(|r| r.color == m.master_done));
        assert!(done.iter().all(|r| r.color != m.master));
        let shape =
            |rects: &[Rect]| -> Vec<_> { rects.iter().map(|r| (r.x, r.y, r.w, r.h)).collect() };
        assert_ne!(shape(&new), shape(&done));
        // The ink is centred on the master's tile, and all is inside it.
        let (cx, cy) = view.spot((10.0, 10.0), (0, 0)).expect("in view");
        for mark in [&new, &done] {
            let ink = mark[0];
            assert_eq!((ink.x + ink.w / 2, ink.y + ink.h / 2), (cx, cy));
            for r in mark.iter() {
                assert!(r.x >= ink.x && r.x + r.w <= ink.x + ink.w, "{r:?}");
                assert!(r.y >= ink.y && r.y + r.h <= ink.y + ink.h, "{r:?}");
            }
        }
        // A review due is still a lesson to play: gold.
        assert_eq!(fills(Marker::Review), new);
        // No marker over the master's head, no dot on the map.
        assert!(fills(Marker::None).is_empty());
        assert_ne!(m.master, m.master_done);
    }

    #[test]
    fn door_colour_differs_from_master() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        // Cyan, never the masters' gold or green, nor the dots' colours.
        for other in [m.master, m.master_done, m.you, m.others, m.others_night] {
            assert_ne!(m.door, other);
        }
        // The arena door of the JVM island (23,8): a cyan leaf in an ink
        // frame, at the foot of the wall over the door's tile.
        let island = map(ISLAND_JVM);
        let door = |o: &&lambdaria_shared::map::Object| o.kind == ObjectKind::BuildingArena;
        let arena = island.objects().iter().find(door).expect("the arena");
        assert_eq!(arena.door.as_ref().map(|d| (d.at.x, d.at.y)), Some((23, 8)));
        let drawn = rects(|r| still::draw(r, island, &pal, false, None));
        let leaf = drawn.iter().position(|r| r.color == m.door);
        let leaf = leaf.map(|i| (drawn[i - 1], drawn[i]));
        let (x, y) = (23 * TILE, 8 * TILE);
        assert_eq!(
            leaf.map(|(ring, leaf)| (ring.color, ring.x, ring.y, ring.w, leaf.x, leaf.y, leaf.w)),
            Some((pal.ink, x, y - 8, 6, x + 1, y - 7, 4))
        );
        // A closed door is wooden: no cyan where nothing opens.
        let linked = |map: &Map| {
            let doors = map.objects().iter().filter_map(|o| o.door.as_ref());
            doors.filter(|d| d.link.is_some()).count()
        };
        for (name, map) in every_map() {
            let drawn = rects(|r| still::draw(r, &map, &pal, false, None));
            let cyan = drawn.iter().filter(|r| r.color == m.door).count();
            assert_eq!(cyan, linked(&map), "{name}");
        }
        // The dock's boat (25,33, 4 x 2) shows in its pale hull colour, with
        // a mast and a sail above it.
        let day = still::picture(island, &pal, false, None);
        assert_eq!(day.get(26 * TILE, 33 * TILE + 5), mini::HULL);
        assert_eq!(day.get(25 * TILE + 14, 33 * TILE - 5), mini::SAIL);
    }

    #[test]
    fn boss_dais_has_its_own_mark() {
        let pal = Palette::plaza();
        let day = still::picture(map(ARENA_JVM), &pal, false, None);
        // The dais (4,1, 3 x 2): an ink edge around pale stone.
        assert_eq!(day.get(4 * TILE, TILE), pal.ink);
        assert_eq!(day.get(4 * TILE + 3, TILE + 3), mini::DAIS);
    }

    #[test]
    fn you_are_drawn_on_top() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        let view = View::new((40, 40), Some((10.0, 10.0)));
        let dots = |night: bool| {
            rects(|r| view.draw_dots(r, [(10.0, 10.0)], Some((10.0, 10.0)), &pal, night))
        };
        let day = dots(false);
        let colors: Vec<Rgba> = day.iter().map(|r| r.color).collect();
        assert_eq!(colors, [m.ring, m.others, m.ring, m.you_ring, m.you]);
        // Your dot is the bigger one, so size tells you apart too.
        assert!(day[2].w > day[0].w && day[2].h > day[0].h);
        // The teal is lighter by night; you are the same.
        assert_eq!(dots(true)[1].color, m.others_night);
        assert!(m.others_night.luma() > m.others.luma());
        assert_eq!(dots(true)[4].color, m.you);
    }

    #[test]
    fn marks_outside_the_view_are_not_drawn() {
        let pal = Palette::plaza();
        let view = View::new((100, 100), Some((50.0, 50.0)));
        let far = [(0.0, 0.0), (99.0, 50.0), (50.0, 99.0), (50.0, 0.0)];
        assert!(rects(|r| view.draw_dots(r, far, None, &pal, false)).is_empty());
        let masters = far.map(|(x, y)| {
            (
                TilePos {
                    x: x as u16,
                    y: y as u16,
                },
                Marker::New,
            )
        });
        assert!(rects(|r| view.draw_masters(r, masters, &pal)).is_empty());
        // On the view's first and last tiles they are whole.
        let edge = [(35.0, 38.5), (65.4, 61.5), (35.0, 61.5), (65.4, 38.5)];
        let drawn = rects(|r| view.draw_dots(r, edge, None, &pal, false));
        assert_eq!(drawn.len(), 2 * edge.len());
        assert!(drawn.iter().all(whole_on_canvas), "{drawn:?}");
        let near = [(35, 39), (65, 61)].map(|(x, y)| (TilePos { x, y }, Marker::Done));
        let drawn = rects(|r| view.draw_masters(r, near, &pal));
        assert!(drawn.iter().all(whole_on_canvas), "{drawn:?}");
    }

    #[test]
    fn two_marks_on_one_tile() {
        let pal = Palette::plaza();
        let m = &pal.minimap;
        let view = View::new((40, 40), Some((20.0, 20.0)));
        // Two masters: the last one is on top, both are there.
        let here = TilePos { x: 20, y: 20 };
        let two = [(here, Marker::Done), (here, Marker::New)];
        let drawn = rects(|r| view.draw_masters(r, two, &pal));
        assert_eq!(drawn.last().map(|r| r.color), Some(m.master));
        assert!(drawn.iter().any(|r| r.color == m.master_done));
        // A player on a master's tile leaves the top of its "!" in sight.
        let mark = rects(|r| view.draw_masters(r, [(here, Marker::New)], &pal));
        let dot = rects(|r| view.draw_dots(r, [(20.0, 20.0)], None, &pal, false));
        assert!(mark[0].y < dot[0].y);
        // Two players on one tile: two dots in one place, nothing else.
        let both = [(20.0, 20.0), (20.0, 20.0)];
        let drawn = rects(|r| view.draw_dots(r, both, None, &pal, false));
        assert_eq!(drawn[..2], drawn[2..]);
    }

    #[test]
    fn still_picture_has_no_hole_at_any_scale() {
        let pal = Palette::plaza();
        for (name, map) in every_map() {
            for px in 1..=13 {
                let p = still::picture_at(&map, &pal, false, None, px);
                let side = |tiles: u16| i32::from(tiles) * px + 2 * still::pad(px);
                assert_eq!((p.w, p.h), (side(map.width()), side(map.height())));
                for (x, y) in (0..p.h).flat_map(|y| (0..p.w).map(move |x| (x, y))) {
                    assert_eq!(p.get_buf(x, y).a, 255, "{name} {px} px: {x},{y}");
                }
            }
        }
        assert_eq!(still::pad(TILE), PAD);
        // The same drawing: at twice the scale, the middle of each pair of
        // pixels is the minimap's pixel.
        let small = still::picture(plaza(), &pal, false, None);
        let large = still::picture_at(plaza(), &pal, false, None, 2 * TILE);
        for (x, y) in (0..small.h).flat_map(|y| (0..small.w).map(move |x| (x, y))) {
            assert_eq!(small.get_buf(x, y), large.get_buf(2 * x, 2 * y), "{x},{y}");
        }
    }

    #[test]
    fn whole_map_is_all_in_view() {
        let pal = Palette::plaza();
        for (name, map) in every_map() {
            for px in 1..=20 {
                let view = View::whole(&map, px);
                let (w, h) = view.size();
                let still = |tiles: u16| i32::from(tiles) * px + 2 * still::pad(px);
                let picture = (still(map.width()), still(map.height()));
                let piece = view.piece(picture, still::pad(px));
                // The picture covers the canvas, corner to corner.
                assert_eq!((piece.to, piece.size), ((0, 0), (w, h)), "{name} {px}");
                // A player on any corner is seen, and the mark is whole
                // wherever the canvas can hold it.
                let far = (f64::from(map.width() - 1), f64::from(map.height() - 1));
                let corners = [(0.0, 0.0), (far.0, 0.0), (0.0, far.1), far];
                let drawn = rects(|r| view.draw_dots(r, corners, Some(far), &pal, false));
                assert_eq!(drawn.len(), 2 * 4 + 3, "{name} {px}");
                if w.min(h) >= 13 * view.zoom() {
                    for r in &drawn {
                        let whole = r.x >= 0 && r.y >= 0 && r.x + r.w <= w && r.y + r.h <= h;
                        assert!(whole, "{name} {px}: {r:?} on {w} x {h}");
                    }
                }
            }
        }
    }

    #[test]
    fn marks_grow_in_whole_steps() {
        let pal = Palette::plaza();
        let you = |px: i32| {
            let view = View::whole(plaza(), px);
            let drawn = rects(|r| view.draw_dots(r, [], Some((20.0, 20.0)), &pal, false));
            let (r, (x, y)) = (drawn[0], view.spot((20.0, 20.0), (6, 6)).expect("in view"));
            assert!(r.x <= x && x < r.x + r.w && r.y <= y && y < r.y + r.h);
            (r.w, r.h)
        };
        for (px, side) in [(1, 13), (6, 13), (11, 13), (12, 26), (18, 39), (60, 39)] {
            assert_eq!(you(px), (side, side), "{px} px per tile");
        }
    }

    #[test]
    fn fit_is_the_largest_whole_scale() {
        for (name, map) in every_map() {
            for room in [(948, 700), (342, 600), (312, 560), (780, 200), (272, 400)] {
                let px = fit(&map, room);
                let fits = |px| {
                    let (w, h) = View::whole(&map, px).size();
                    w <= room.0 && h <= room.1
                };
                assert!(px >= 1 && fits(px), "{name} in {room:?}: {px}");
                assert!(!fits(px + 1), "{name} in {room:?}: {px} is not the largest");
            }
            // No room for one pixel per tile: still one, and never zero.
            for none in [(0, 0), (-40, 300), (5, 5)] {
                assert_eq!(fit(&map, none), 1, "{name}");
            }
        }
    }

    #[test]
    fn marks_are_those_of_the_place() {
        use Mark::{Boat, Boss, Done, Door, Fight, Lesson, Others, You};
        // No master: only what the place itself has.
        assert_eq!(marks(map(ARENA_JVM), []), [You, Others, Door, Boss, Fight]);
        assert_eq!(marks(map(STUDY_ROOM), []), [You, Others, Door]);
        // The masters' marks, once each and in the legend's order.
        let crew = [Marker::Done, Marker::None, Marker::Review, Marker::New];
        assert_eq!(
            marks(map(ISLAND_JVM), crew),
            [You, Others, Lesson, Done, Door, Boat]
        );
        assert!(!marks(map(ISLAND_JVM), [Marker::None]).contains(&Lesson));
        // What the legend names is what the picture shows: cyan only with a
        // door, the boat's sail only with a boat, on every map.
        let pal = Palette::plaza();
        for (name, map) in every_map() {
            let named = marks(&map, []);
            let drawn = rects(|r| still::draw(r, &map, &pal, false, None));
            for (mark, color) in [
                (Door, pal.minimap.door),
                (Boat, mini::SAIL),
                (Boss, mini::DAIS),
                (Fight, mini::RING),
            ] {
                let shown = drawn.iter().any(|r| r.color == color);
                assert_eq!(named.contains(&mark), shown, "{name}: {mark:?}");
            }
        }
    }

    #[test]
    fn minimap_and_large_map_keep_their_own_picture() {
        let pal = Palette::plaza();
        let (mut small, mut large) = (MiniStill::<Pixels>::default(), MiniStill::default());
        let mut drawn = 0;
        for _ in 0..60 {
            for (still, px) in [(&mut small, TILE), (&mut large, 14)] {
                let picture = still.get((PLAZA, false, None), px, plaza(), &pal, |p| {
                    drawn += 1;
                    Some(p)
                });
                let width = i32::from(plaza().width()) * px + 2 * still::pad(px);
                assert_eq!(picture.map(|p| p.w), Some(width));
            }
        }
        assert_eq!(drawn, 2);
        // A resize is another scale, so another picture.
        let resized = large.get((PLAZA, false, None), 7, plaza(), &pal, Some);
        assert_eq!(
            resized.map(|p| p.h),
            Some(i32::from(plaza().height()) * 7 + 2 * still::pad(7))
        );
    }
}
