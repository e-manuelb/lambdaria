//! A top-down scene laid out for drawing: the static floor (tiles, room
//! walls, everything flat and the wall pieces) as one picture, the
//! standing objects as one picture per look (and per frame for the trees
//! and the fountain of the layer of life), each placed and given its
//! depth key, and by night the picture of the night itself, to darken the
//! characters. Built once per scene and again when night falls or ends
//! (maps sheet, `buildWorld`), never per frame.
//!
//! Pure: `cache.rs` turns the pictures into canvases.

use std::collections::HashMap;

use lambdaria_shared::map::{Map, Object, ObjectKind};

use super::art::{Light, Pixels};
use super::objects::{self, Layers, Look};
use super::palette::{NIGHT_PLAZA, NIGHT_ROOM, Tint};
use super::{floors, night, tile_to_world};
use crate::render::life::top;
use crate::render::order::DepthKey;
use crate::render::order::Footprint;
use crate::render::rect::Rect;

/// How a standing object moves (spec 11, the layer of life). Its pictures
/// are all drawn once; a frame only picks which one to show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Anim {
    /// One picture.
    Still,
    /// A tree on `tile`: three pictures, the canopy one pixel left, in
    /// place and one pixel right, picked by `top::sway`.
    Sway { tile: (i32, i32) },
    /// The fountain: its pictures in turn (`top::fountain_frame`).
    Cycle,
    /// The island's boat, braziers and roaster smoke: their pictures in
    /// turn, one every `ms` milliseconds, `phase` pictures ahead
    /// (`top::step_frame`).
    Steps { ms: u32, phase: i32 },
}

impl Anim {
    /// Which of an object's `frames` pictures shows at `now`.
    pub fn frame(self, now: f64, frames: usize) -> usize {
        let i = match self {
            Anim::Still => 0,
            Anim::Sway { tile } => (top::sway(now, tile) + 1) as usize,
            Anim::Cycle => top::fountain_frame(now, frames),
            Anim::Steps { ms, phase } => top::step_frame(now, ms, phase, frames),
        };
        i.min(frames.saturating_sub(1))
    }
}

/// One picture of a standing object, and where its top-left pixel goes in
/// world pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    /// Its index in `Stage::pictures`.
    pub picture: usize,
    pub at: (i32, i32),
}

/// A standing object of the scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// Its index in the map's objects.
    pub object: usize,
    /// Its pictures: one, or one per frame of its animation.
    pub frames: Vec<Frame>,
    pub anim: Anim,
    /// What its pictures cover, all frames together, in world pixels (for
    /// culling).
    pub bounds: Rect,
    pub key: DepthKey,
}

/// Everything static of a scene, ready to be drawn.
#[derive(Debug, Clone)]
pub struct Stage {
    /// The floor picture, covering `floors::frame(map, interior)`.
    pub floor: Pixels,
    /// By night: what a white pixel turns into at each place of the floor
    /// picture (`night::factor`).
    pub shade: Option<Pixels>,
    /// One picture per standing look and frame, in local pixels of its
    /// object.
    pub pictures: Vec<Pixels>,
    pub placed: Vec<Placed>,
    /// Where each chimney's smoke rises from, in world pixels.
    pub smoke: Vec<(i32, i32)>,
}

/// The world pixel of an object's footprint's top-left corner.
fn origin_px(o: &Object) -> (i32, i32) {
    tile_to_world((i32::from(o.origin.x), i32::from(o.origin.y)))
}

/// The tiles an object stands on, for its depth key.
fn footprint(o: &Object) -> Footprint {
    let (x, y) = (i32::from(o.origin.x), i32::from(o.origin.y));
    Footprint {
        x0: x,
        y0: y,
        x1: x + i32::from(o.width),
        y1: y + i32::from(o.depth),
    }
}

/// How an object with `look` on `tile` moves.
fn anim_of(look: &Look, frames: usize, (x, y): (i32, i32)) -> Anim {
    // Book ch. 6 (enums and match): one way of moving per kind; the
    // `Steps` variant carries its pace and phase as data.
    match look.kind {
        _ if frames < 2 => Anim::Still,
        ObjectKind::Tree => Anim::Sway { tile: (x, y) },
        ObjectKind::Boat => Anim::Steps {
            ms: top::BOAT_STEP_MS,
            phase: 0,
        },
        // Each brazier flickers a step ahead of its neighbour (the
        // reference adds the tile to the frame).
        ObjectKind::Brazier => Anim::Steps {
            ms: top::FLAME_STEP_MS,
            phase: x + y,
        },
        ObjectKind::RoasterShed => Anim::Steps {
            ms: top::SMOKE_STEP_MS,
            phase: 0,
        },
        _ => Anim::Cycle,
    }
}

/// The smallest rectangle around both `a` and `b`.
fn union(a: Rect, b: Rect) -> Rect {
    let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
    let (x1, y1) = ((a.x + a.w).max(b.x + b.w), (a.y + a.h).max(b.y + b.h));
    Rect {
        x: x0,
        y: y0,
        w: x1 - x0,
        h: y1 - y0,
    }
}

/// Lays out `map` (a room if `interior`) by day or by night, in the
/// colours of `biome` when it is the generic island or arena of a track
/// (M4 Task 17): its swaps recolour the floor and every picture, and its
/// `variant=biome` buildings take its roof.
pub fn stage(map: &Map, interior: bool, night: bool, biome: Option<Tint>) -> Stage {
    let tint = if interior { NIGHT_ROOM } else { NIGHT_PLAZA };
    let swaps = biome.map(|b| b.swaps()).unwrap_or_default();
    // Each object's look, and every picture it is shown in (one, or one
    // per frame of the layer of life); the look itself is the still one.
    let looks: Vec<Look> = map
        .objects()
        .iter()
        .map(|o| {
            let mut look = Look::of(map, o);
            if look.is_biome() {
                look.tint = biome;
            }
            look
        })
        .collect();
    let frames: Vec<Vec<Look>> = looks.iter().map(Look::frames).collect();
    // Each look is drawn once, however many objects share it.
    let mut drawn: HashMap<&Look, Layers> = HashMap::new();
    for look in looks.iter().chain(frames.iter().flatten()) {
        // Book ch. 13 (closures): `or_insert_with` runs the closure, and so
        // draws the look, only the first time it is met.
        drawn.entry(look).or_insert_with(|| {
            let mut layers = objects::render(look, night);
            layers.under.swap(&swaps);
            if let Some(upper) = layers.upper.as_mut() {
                upper.swap(&swaps);
            }
            layers
        });
    }
    // The floor is tinted before the objects lie on it, so their shadows
    // fall on the tinted ground (as in the reference).
    let mut floor = floors::draw_floor(map, interior);
    floor.swap(&swaps);
    // 1. What lies flat: porches, mats, the rug, the soft shadows.
    for (o, look) in map.objects().iter().zip(&looks) {
        let (x, y) = origin_px(o);
        floor.draw(&drawn[look].under, x, y);
    }
    // 2. The wall pieces, on the top wall's face.
    for (o, look) in map.objects().iter().zip(&looks) {
        if let (true, Some(upper)) = (look.on_wall(), &drawn[look].upper) {
            let (x, y) = origin_px(o);
            floor.draw(upper, x, y);
        }
    }
    // 3. The standing objects: one picture per look and frame, placed and
    // keyed.
    let mut pictures = Vec::new();
    let mut index: HashMap<&Look, usize> = HashMap::new();
    let mut placed = Vec::new();
    for (i, (o, look)) in map.objects().iter().zip(&looks).enumerate() {
        if look.on_wall() || drawn[look].upper.is_none() {
            continue;
        }
        let (x, y) = origin_px(o);
        let mut shown = Vec::new();
        let mut bounds: Option<Rect> = None;
        for frame in &frames[i] {
            let Some(upper) = &drawn[frame].upper else {
                continue;
            };
            let picture = *index.entry(frame).or_insert_with(|| {
                let mut p = upper.clone();
                if night {
                    // Each picture is lit by its own lights; the floor
                    // around it by all of them.
                    night::apply(&mut p, &drawn[frame].lights, tint);
                }
                pictures.push(p);
                pictures.len() - 1
            });
            let p = &pictures[picture];
            let at = (x - p.ox, y - p.oy);
            let covers = Rect {
                x: at.0,
                y: at.1,
                w: p.w,
                h: p.h,
            };
            bounds = Some(bounds.map_or(covers, |b| union(b, covers)));
            shown.push(Frame { picture, at });
        }
        let Some(bounds) = bounds else {
            continue;
        };
        let tile = (i32::from(o.origin.x), i32::from(o.origin.y));
        placed.push(Placed {
            object: i,
            anim: anim_of(look, shown.len(), tile),
            frames: shown,
            bounds,
            // The footprint's bottom edge, or a building's porch.
            key: DepthKey {
                y: objects::sort_edge(o),
                ..DepthKey::object(footprint(o), i as u64)
            },
        });
    }
    // Book ch. 13 (iterators): every chimney, moved from its object's own
    // pixels to the world's.
    let smoke = map
        .objects()
        .iter()
        .zip(&looks)
        .flat_map(|(o, look)| {
            let (x, y) = origin_px(o);
            drawn[look]
                .smoke
                .iter()
                .map(move |&(sx, sy)| (sx + x, sy + y))
        })
        .collect();
    let shade = night.then(|| {
        // Book ch. 13 (iterators): every object's lights, moved from its
        // own pixels to the world's.
        let lights: Vec<Light> = map
            .objects()
            .iter()
            .zip(&looks)
            .flat_map(|(o, look)| {
                let (x, y) = origin_px(o);
                drawn[look].lights.iter().map(move |l| Light {
                    x: l.x + x,
                    y: l.y + y,
                    r: l.r,
                })
            })
            .collect();
        night::apply(&mut floor, &lights, tint);
        night::factor(&floor, &lights, tint)
    });
    Stage {
        floor,
        shade,
        pictures,
        placed,
        smoke,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::color::Rgba;
    use crate::render::topdown::TILE;
    use lambdaria_shared::map::{ObjectKind, STUDY_ROOM, maps, plaza};

    #[test]
    fn each_look_is_drawn_once() {
        let map = plaza();
        let s = stage(map, false, false, None);
        // 132 trees in two looks, 30 fence pieces in three, and so on: far
        // fewer pictures than objects (the dock's boat adds its 4 frames).
        assert!(s.pictures.len() < 46, "{}", s.pictures.len());
        let trees = s
            .placed
            .iter()
            .filter(|p| map.objects()[p.object].kind == ObjectKind::Tree);
        // The still picture (the canopy in place) of each tree.
        let mut pics: Vec<usize> = trees.map(|p| p.frames[1].picture).collect();
        pics.sort_unstable();
        pics.dedup();
        assert_eq!(pics.len(), 2, "round and pine");
        assert!(s.shade.is_none());
        assert_eq!(s.floor.w, 40 * TILE);
    }

    /// The generic island in Rust's tint (M4 Task 17): no base grass is
    /// left on its floor, Rust's grass is there, and a `variant=biome`
    /// house wears Rust's roof, unlike the same house untinted.
    #[test]
    fn generic_island_takes_its_tint() {
        use crate::render::topdown::palette::{GRASS, tint};
        use lambdaria_shared::content::Track;
        use lambdaria_shared::map::ISLAND_GENERIC;

        let map = maps().get(ISLAND_GENERIC).expect("the generic island");
        let rust = tint(Track::Rust);
        let s = stage(map, false, false, Some(rust));
        let colours = |px: &Pixels| -> Vec<Rgba> {
            (0..px.h)
                .flat_map(|y| (0..px.w).map(move |x| (x, y)))
                .map(|(x, y)| px.get_buf(x, y))
                .collect()
        };
        let floor = colours(&s.floor);
        assert!(!floor.contains(&GRASS), "base grass left");
        assert!(floor.contains(&rust.grass[0]));
        let house = map
            .objects()
            .iter()
            .position(|o| o.kind == ObjectKind::HouseSmall)
            .expect("a house");
        let picture = |s: &Stage| {
            let p = s.placed.iter().find(|p| p.object == house).unwrap();
            colours(&s.pictures[p.frames[0].picture])
        };
        assert!(picture(&s).contains(&rust.roof));
        let plain = stage(map, false, false, None);
        assert!(!picture(&plain).contains(&rust.roof));
    }

    #[test]
    fn flat_things_go_into_the_floor() {
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let s = stage(room, true, true, None);
        let kinds: Vec<ObjectKind> = s
            .placed
            .iter()
            .map(|p| room.objects()[p.object].kind)
            .collect();
        for flat in [
            ObjectKind::Rug,
            ObjectKind::Window,
            ObjectKind::Blackboard,
            ObjectKind::Poster,
            ObjectKind::DoorInterior,
        ] {
            assert!(!kinds.contains(&flat), "{flat} stands");
        }
        assert!(kinds.contains(&ObjectKind::ChairWood));
        // By night, the shade covers the floor picture exactly.
        let shade = s.shade.expect("night");
        assert_eq!(
            (shade.w, shade.h, shade.ox, shade.oy),
            (s.floor.w, s.floor.h, s.floor.ox, s.floor.oy)
        );
    }
}
