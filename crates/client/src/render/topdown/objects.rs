//! Every object kind of the maps, seen from above, as on the approved
//! object sheet (`docs/superpowers/specs/assets/top-down-objects.html`,
//! M1.6 Task 1) and placed by the maps sheet's rules
//! (`docs/superpowers/specs/assets/top-down-maps.html`, Task 2).
//!
//! An object is drawn in local pixels around its footprint's top-left
//! corner, in two layers, as on the sheets:
//! - **under**: what lies flat on the floor (a porch, a rug, a door mat,
//!   soft shadows). It goes into the floor picture.
//! - **upper**: the object itself, with a closed dark outline that is cut
//!   at the footprint's sides and bottom, plus effects (the fountain's
//!   jets). Nothing is drawn below or beside the footprint; only roofs,
//!   canopies, lamp heads, shelves and wall pieces rise above it, by at
//!   most the map's `h=`. Wall pieces (blackboard, window, poster, the
//!   arena's banners) are lifted one tile, onto the top wall's face, and
//!   go into the floor picture too; every other upper layer is a picture
//!   of its own, sorted with the characters.
//!
//! The drawings themselves are in `buildings.rs`, `outdoor.rs`,
//! `indoor.rs` and `island.rs`. Nothing here touches the browser.

use lambdaria_shared::map::{Facing, Map, Object, ObjectKind as K};

use super::art::{Light, Pixels, dark, pick};
use super::buildings::Plan;
use super::palette::Tint;
use super::{TILE, buildings, indoor, island, outdoor};

/// The room left around a footprint while drawing, to measure what (if
/// anything) strays outside it: at the sides and below, and above for the
/// rise (the tallest is a wall piece, 32 + 27 px).
const MARGIN: i32 = 16;
const HEADROOM: i32 = 72;

/// How many pictures the fountain is drawn in, its ripples and jets a
/// little further on in each (the layer of life shows them in turn).
pub const FOUNTAIN_FRAMES: u8 = 12;

/// How many pictures the island's moving things are drawn in (M4): the
/// boat bobbing, a brazier's flames, the roaster's smoke.
pub const BOAT_FRAMES: u8 = 4;
pub const BRAZIER_FRAMES: u8 = 3;
pub const SMOKE_FRAMES: u8 = 3;
/// How many drawings a drying floor has; each one picks its own by seed.
pub const DRYING_FLOORS: u8 = 4;

/// What a drawing needs to know about the light: whether it is night (the
/// lit windows, lamps and screens), and where the lights it drew shine.
/// It also collects where the chimneys' smoke rises from, for the layer of
/// life.
pub struct Lit {
    pub night: bool,
    pub lights: Vec<Light>,
    pub smoke: Vec<(i32, i32)>,
}

impl Lit {
    /// Notes a light at `(x, y)` reaching `r` pixels.
    pub fn light(&mut self, x: i32, y: i32, r: i32) {
        self.lights.push(Light { x, y, r });
    }

    /// Notes a chimney whose smoke rises from `(x, y)`.
    pub fn smoke(&mut self, x: i32, y: i32) {
        self.smoke.push((x, y));
    }
}

/// Everything an object's picture depends on. Two objects with the same
/// look share one picture, so the 132 trees of the plaza need two.
// Book ch. 8 (HashMap keys): deriving `Hash` and `Eq` is all a key needs.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Look {
    pub kind: K,
    /// The house colour, the tree, the table's direction.
    pub variant: Option<String>,
    /// The facing it is drawn in (benches, chairs, the sofa, desks).
    pub facing: Facing,
    /// The footprint, in tiles.
    pub size: (u16, u16),
    /// A building's door column, counted from its left edge.
    pub door: Option<u16>,
    /// A fence's neighbours on the left and on the right.
    pub links: (bool, bool),
    /// An interior door on the room's last row: only its mat shows.
    pub bottom_wall: bool,
    /// A tree's canopy, moved this many whole pixels sideways (-1, 0, 1).
    pub sway: i8,
    /// The frame of the layer of life: the fountain's
    /// (`0..FOUNTAIN_FRAMES`), the boat's, a brazier's or the roaster's
    /// smoke.
    pub frame: u8,
    /// Which of the drying floor's drawings, `0..DRYING_FLOORS`.
    pub drawing: u8,
    /// The island's biome tint, on a `variant=biome` building of the
    /// generic island (M4 Task 17): its roof is the tint's. `None` for
    /// everything else, so the looks of other maps are shared as before.
    pub tint: Option<Tint>,
}

impl Look {
    /// The look of object `o` on `map`.
    pub fn of(map: &Map, o: &Object) -> Look {
        let wide = o.width >= o.depth;
        let facing = o
            .facing
            .or_else(|| o.seats.first().map(|s| s.facing))
            .unwrap_or(match o.kind {
                // A sofa or desk lying along y faces right.
                K::Sofa | K::DeskComputer if !wide => Facing::Se,
                _ => Facing::Sw,
            });
        let variant = match o.kind {
            K::TableStudy => Some(
                o.variant
                    .clone()
                    .unwrap_or_else(|| if wide { "along_x" } else { "along_y" }.into()),
            ),
            _ => o.variant.clone(),
        };
        let fence_at = |dx: i32| {
            let x = i32::from(o.origin.x) + dx;
            map.objects().iter().any(|f| {
                f.kind == K::Fence && i32::from(f.origin.x) == x && f.origin.y == o.origin.y
            })
        };
        Look {
            kind: o.kind,
            variant,
            facing,
            size: (o.width, o.depth),
            door: o
                .door
                .as_ref()
                .filter(|_| buildings::is_building(o.kind))
                .map(|d| d.at.x.saturating_sub(o.origin.x)),
            links: if o.kind == K::Fence {
                (fence_at(-1), fence_at(1))
            } else {
                (false, false)
            },
            bottom_wall: o.kind == K::DoorInterior && o.origin.y + 1 >= map.height(),
            sway: 0,
            frame: 0,
            // Each drying floor picks one of its drawings from its tile,
            // so neighbours differ (the reference's seed).
            drawing: if o.kind == K::DryingFloor {
                let (x, y) = (i32::from(o.origin.x), i32::from(o.origin.y));
                pick(x, y, 77, i32::from(DRYING_FLOORS)) as u8
            } else {
                0
            },
            tint: None,
        }
    }

    /// Whether its drawing follows the island's tint: a building of the
    /// generic island with `variant=biome`.
    pub fn is_biome(&self) -> bool {
        self.variant() == Some("biome") && buildings::is_building(self.kind)
    }

    /// The pictures an object with this look is shown in, in order: the
    /// trees' canopy one pixel left, in place and one pixel right; the
    /// frames of the fountain, the boat, a brazier and the roaster's smoke;
    /// one picture for everything else.
    pub fn frames(&self) -> Vec<Look> {
        // Book ch. 13 (closures): one closure makes the looks of `n`
        // frames, for every kind that moves in frames.
        let numbered = |n: u8| -> Vec<Look> {
            (0..n)
                .map(|frame| Look {
                    frame,
                    ..self.clone()
                })
                .collect()
        };
        match self.kind {
            K::Tree => [-1, 0, 1]
                .into_iter()
                .map(|sway| Look {
                    sway,
                    ..self.clone()
                })
                .collect(),
            K::Fountain => numbered(FOUNTAIN_FRAMES),
            K::Boat => numbered(BOAT_FRAMES),
            K::Brazier => numbered(BRAZIER_FRAMES),
            K::RoasterShed => numbered(SMOKE_FRAMES),
            _ => vec![self.clone()],
        }
    }

    /// Whether it hangs on the top wall's face (maps sheet, wall rule).
    pub fn on_wall(&self) -> bool {
        matches!(
            self.kind,
            K::Blackboard | K::Window | K::Poster | K::WallBanner
        )
    }

    fn variant(&self) -> Option<&str> {
        self.variant.as_deref()
    }

    fn door(&self) -> Option<i32> {
        self.door.map(i32::from)
    }

    /// What `buildings.rs` needs to draw it, if it is a building.
    fn plan(&self) -> Plan<'_> {
        Plan {
            kind: self.kind,
            variant: self.variant(),
            door: self.door(),
            smoke: self.frame,
            tint: self.tint,
        }
    }
}

/// An object's two layers and its lights, in local pixels.
#[derive(Debug, Clone)]
pub struct Layers {
    pub under: Pixels,
    /// The standing part, cropped to what is drawn; `None` for an object
    /// that lies flat (a rug, a door mat).
    pub upper: Option<Pixels>,
    pub lights: Vec<Light>,
    /// Where its chimney's smoke rises from, if it has one.
    pub smoke: Vec<(i32, i32)>,
}

/// Draws `look` by day or by night (`renderLayers` of the maps sheet).
pub fn render(look: &Look, night: bool) -> Layers {
    let (w, h) = (i32::from(look.size.0) * TILE, i32::from(look.size.1) * TILE);
    let mut under = Pixels::new(w + 2 * MARGIN, h + 2 * MARGIN, (MARGIN, MARGIN));
    draw_under(&mut under, look);
    let mut upper = Pixels::new(w + 2 * MARGIN, HEADROOM + h + MARGIN, (MARGIN, HEADROOM));
    let mut lit = Lit {
        night,
        lights: Vec::new(),
        smoke: Vec::new(),
    };
    draw_upper(&mut upper, &mut lit, look);
    upper.outline(w, h);
    if look.kind == K::Fountain {
        outdoor::fountain_jets(&mut upper, fountain_phase(look));
    }
    let mut upper = upper.drawn_bounds().map(|b| upper.crop(b));
    if look.on_wall() {
        // Book ch. 6 (`if let`): only a picture that exists is lifted.
        if let Some(p) = upper.as_mut() {
            p.oy += TILE;
        }
        for l in &mut lit.lights {
            l.y -= TILE;
        }
    }
    Layers {
        under,
        upper,
        lights: lit.lights,
        smoke: lit.smoke,
    }
}

/// How far through its cycle the fountain's frame is, `0.0..1.0`.
fn fountain_phase(look: &Look) -> f64 {
    f64::from(look.frame) / f64::from(FOUNTAIN_FRAMES)
}

/// The flat layer: porches, mats, the rug and the soft shadows.
fn draw_under(px: &mut Pixels, look: &Look) {
    let wide = look.size.0 >= look.size.1;
    match look.kind {
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingArena
        | K::BuildingLibrary
        | K::HouseSmall
        | K::RoasterShed => buildings::under(px, &look.plan()),
        K::Tree if look.variant() == Some("pine") => outdoor::tree_under(px, 11),
        K::Tree => outdoor::tree_under(px, 12),
        K::LampPost => px.blob(16, 28, 9, dark(0.2), 2),
        K::Fountain => px.blob(32, 40, 29, dark(0.2), 21),
        K::Bench => outdoor::bench_under(px),
        K::Fence => outdoor::fence_under(px, look.links.0, look.links.1),
        K::FlowerBed | K::NoticeBoard => indoor::shadow(px, 3, 27, 26, 0.18),
        K::Signpost => indoor::shadow(px, 11, 27, 10, 0.2),
        K::DoorInterior if look.bottom_wall => indoor::door_mat(px),
        K::DoorInterior => {}
        K::DeskStudy => indoor::shadow(px, 2, 27, 28, 0.2),
        K::DeskComputer if look.facing == Facing::Se => indoor::shadow(px, 2, 59, 28, 0.2),
        K::DeskComputer => indoor::shadow(px, 2, 27, 60, 0.2),
        K::ChairWood => indoor::shadow(px, 6, 27, 20, 0.18),
        K::ChairOffice => px.blob(16, 28, 10, dark(0.18), 2),
        K::Sofa if look.facing == Facing::Se => indoor::shadow(px, 2, 60, 28, 0.2),
        K::Sofa => indoor::shadow(px, 2, 28, 60, 0.2),
        K::TableStudy if along_y(look, wide) => indoor::shadow(px, 4, 59, 24, 0.2),
        K::TableStudy => indoor::shadow(px, 2, 27, 60, 0.2),
        K::Bookshelf | K::TvStand => indoor::shadow(px, 2, 28, 28, 0.2),
        K::PlantPot => indoor::shadow(px, 8, 28, 16, 0.2),
        K::FloorLamp => px.blob(16, 28, 8, dark(0.2), 2),
        K::Rug => indoor::rug(px),
        K::Blackboard | K::Window | K::Poster => {}
        // The islands and the arena (M4).
        K::CoffeeBush => px.blob(16, 27, 12, dark(0.22), 3),
        K::SackPile => px.rect(2, 27, 28, 3, dark(0.2)),
        K::Barrel => px.blob(16, 28, 10, dark(0.22), 2),
        K::PortSign => indoor::shadow(px, 4, 27, 24, 0.2),
        K::DryingFloor => island::drying_floor(px, look.drawing),
        K::Boat => island::boat_waterline(px),
        K::Brazier => px.blob(16, 28, 10, dark(0.25), 2),
        K::Dais => px.rect(0, 60, 96, 3, dark(0.25)),
        K::FloorMark => island::floor_mark(px),
        K::WallBanner => {}
    }
}

/// Whether a study table's long side runs along y.
fn along_y(look: &Look, wide: bool) -> bool {
    match look.variant() {
        Some("along_y") => true,
        Some("along_x") => false,
        _ => !wide,
    }
}

/// The standing layer, before its outline.
fn draw_upper(px: &mut Pixels, o: &mut Lit, look: &Look) {
    let wide = look.size.0 >= look.size.1;
    // Book ch. 6 (match): every kind is named, so a new kind on the sheet
    // does not compile until it gets a drawing here.
    match look.kind {
        K::BuildingStudyRoom
        | K::BuildingCafe
        | K::BuildingArena
        | K::BuildingLibrary
        | K::HouseSmall
        | K::RoasterShed => buildings::draw(px, o, &look.plan()),
        K::Tree if look.variant() == Some("pine") => {
            outdoor::tree_pine(px, i32::from(look.sway));
        }
        K::Tree => outdoor::tree_round(px, i32::from(look.sway)),
        K::LampPost => outdoor::lamp_post(px, o),
        K::Fountain => outdoor::fountain(px, fountain_phase(look)),
        K::Bench => outdoor::bench(px, look.facing),
        K::Fence => outdoor::fence(px, look.links.0, look.links.1),
        K::FlowerBed => outdoor::flower_bed(px),
        K::Signpost => outdoor::signpost(px),
        K::NoticeBoard => outdoor::notice_board(px),
        K::DoorInterior if look.bottom_wall => {}
        K::DoorInterior => indoor::door_top(px),
        K::DeskStudy => indoor::desk_study(px),
        K::DeskComputer => indoor::desk_computer(px, o, look.facing),
        K::ChairWood => indoor::chair_wood(px, look.facing),
        K::ChairOffice => indoor::chair_office(px, look.facing),
        K::Sofa => indoor::sofa(px, look.facing),
        K::TableStudy => indoor::table_study(px, along_y(look, wide)),
        K::Bookshelf => indoor::bookshelf(px),
        K::TvStand => indoor::tv_stand(px, o),
        K::PlantPot => indoor::plant_pot(px),
        K::FloorLamp => indoor::floor_lamp(px, o),
        K::Rug => {}
        K::Blackboard => indoor::blackboard(px),
        K::Window => indoor::window(px, o),
        K::Poster => indoor::poster(px),
        K::CoffeeBush => island::coffee_bush(px),
        K::SackPile => island::sack_pile(px),
        K::Barrel => island::barrel(px),
        K::PortSign => island::port_sign(px),
        K::Boat => island::boat(px, o, look.frame),
        K::Brazier => island::brazier(px, o, look.frame),
        K::Dais => island::dais(px),
        K::WallBanner => island::wall_banner(px),
        K::DryingFloor | K::FloorMark => {}
    }
}

/// The screen height an object sorts by, in world pixels: the bottom edge
/// of its footprint (spec 11). A building sorts by the top of its porch
/// row, which is walkable, so whoever stands on the porch is drawn in
/// front of the wall (maps sheet, depth).
pub fn sort_edge(o: &Object) -> i32 {
    let bottom = (i32::from(o.origin.y) + i32::from(o.depth)) * TILE;
    if buildings::is_building(o.kind) {
        bottom - TILE
    } else {
        bottom
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::map::{STUDY_ROOM, maps, plaza};

    #[test]
    fn object_draw_bounds_inside_footprint_plus_rise() {
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let mut kinds = std::collections::HashSet::new();
        for map in [plaza(), room] {
            for o in map.objects() {
                let look = Look::of(map, o);
                let (w, h) = (i32::from(o.width) * TILE, i32::from(o.depth) * TILE);
                let rise = i32::from(o.height_px);
                let what = format!("{} at {:?}", o.kind, o.origin);
                let mut top = 0;
                for night in [false, true] {
                    let layers = render(&look, night);
                    // The flat layer stays on the footprint.
                    if let Some((x, y, bw, bh)) = layers.under.drawn_bounds() {
                        assert!(x >= 0 && y >= 0, "under {what}");
                        assert!(x + bw <= w && y + bh <= h, "under {what}");
                    }
                    // The standing part: nothing beside or below the
                    // footprint, nothing higher than `h=` above it.
                    if let Some(p) = &layers.upper {
                        let (x, y, bw, bh) = p.drawn_bounds().expect("cropped to its pixels");
                        assert!(x >= 0 && x + bw <= w, "beside {what}: {x} {bw}");
                        assert!(y + bh <= h, "below {what}");
                        assert!(y >= -rise, "{what} rises {} > h={rise}", -y);
                        top = top.min(y);
                    }
                }
                // Every frame of the layer of life (sway, fountain, the
                // boat's bob) keeps to the same footprint and rise.
                for frame in look.frames() {
                    if let Some(p) = render(&frame, false).upper {
                        let (x, y, bw, bh) = p.drawn_bounds().expect("cropped");
                        assert!(x >= 0 && x + bw <= w && y + bh <= h, "frame of {what}");
                        assert!(y >= -rise, "frame of {what} rises {}", -y);
                        top = top.min(y);
                    }
                }
                // And `h=` is the drawing's real rise, as the sheet measured:
                // the tallest frame's, as for the island (the boat's mast at
                // the top of its bob, since M4 Task 10 put it on the plaza).
                assert_eq!(-top, rise, "{what}: drawn rise vs h=");
                kinds.insert(o.kind);
            }
        }
        // Both maps together use most kinds; the three proposed ones (not in
        // the maps yet) are checked on their own below.
        assert!(kinds.len() >= 24, "{kinds:?}");
    }

    #[test]
    fn proposed_kinds_stay_on_their_footprint() {
        // desk_computer, chair_office and tv_stand are not in the maps yet:
        // the sheet's footprints and rises (maps sheet, "outside the maps").
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let base = room.objects()[0].clone();
        for (kind, size, facing, rise) in [
            (K::DeskComputer, (2, 1), Facing::Sw, 0),
            (K::DeskComputer, (1, 2), Facing::Se, 0),
            (K::ChairOffice, (1, 1), Facing::Sw, 10),
            (K::ChairOffice, (1, 1), Facing::Ne, 0),
            (K::TvStand, (1, 1), Facing::Sw, 0),
        ] {
            let o = Object {
                kind,
                width: size.0,
                depth: size.1,
                facing: Some(facing),
                door: None,
                wall: None,
                seats: Vec::new(),
                ..base.clone()
            };
            let look = Look::of(room, &o);
            for night in [false, true] {
                let p = render(&look, night).upper.expect("a standing part");
                let (x, y, bw, bh) = p.drawn_bounds().unwrap();
                let (w, h) = (i32::from(size.0) * TILE, i32::from(size.1) * TILE);
                assert!(x >= 0 && x + bw <= w && y + bh <= h, "{kind}");
                assert_eq!((-y).max(0), rise, "{kind} {facing:?}");
            }
        }
    }

    #[test]
    fn lights_only_at_night() {
        let lamp = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == K::LampPost)
            .unwrap();
        let look = Look::of(plaza(), lamp);
        assert!(render(&look, false).lights.is_empty());
        assert_eq!(
            render(&look, true).lights,
            [Light {
                x: 16,
                y: -23,
                r: 56
            }]
        );
    }

    #[test]
    fn buildings_sort_by_their_porch() {
        let academy = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == K::BuildingStudyRoom)
            .unwrap();
        // 8,8 5x5 with the porch on row 12: sorts by row 12's top edge.
        assert_eq!(sort_edge(academy), 12 * TILE);
        let lamp = plaza()
            .objects()
            .iter()
            .find(|o| o.kind == K::LampPost)
            .unwrap();
        assert_eq!(sort_edge(lamp), (i32::from(lamp.origin.y) + 1) * TILE);
    }
}
