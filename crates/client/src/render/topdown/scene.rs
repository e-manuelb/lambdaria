//! A top-down scene laid out for drawing: the static floor (tiles, room
//! walls, everything flat and the wall pieces) as one picture, the
//! standing objects as one picture per look, each placed and given its
//! depth key, and by night the picture of the night itself, to darken the
//! characters. Built once per scene and again when night falls or ends
//! (maps sheet, `buildWorld`), never per frame.
//!
//! Pure: `cache.rs` turns the pictures into canvases.

use std::collections::HashMap;

use lambdaria_shared::map::{Map, Object};

use super::art::{Light, Pixels};
use super::objects::{self, Layers, Look};
use super::palette::{NIGHT_PLAZA, NIGHT_ROOM};
use super::{floors, night, tile_to_world};
use crate::render::depth::Footprint;
use crate::render::iso::Rect;
use crate::render::order::DepthKey;

/// A standing object of the scene.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Placed {
    /// Its index in the map's objects.
    pub object: usize,
    /// Its picture in `Stage::pictures`.
    pub picture: usize,
    /// Where the picture's top-left pixel goes, and what it covers, in
    /// world pixels (for culling).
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
    /// One picture per standing look, in local pixels of its object.
    pub pictures: Vec<Pixels>,
    pub placed: Vec<Placed>,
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

/// Lays out `map` (a room if `interior`) by day or by night.
pub fn stage(map: &Map, interior: bool, night: bool) -> Stage {
    let tint = if interior { NIGHT_ROOM } else { NIGHT_PLAZA };
    let looks: Vec<Look> = map.objects().iter().map(|o| Look::of(map, o)).collect();
    // Each look is drawn once, however many objects share it.
    let mut drawn: HashMap<&Look, Layers> = HashMap::new();
    for look in &looks {
        // Book ch. 13 (closures): `or_insert_with` runs the closure, and so
        // draws the look, only the first time it is met.
        drawn
            .entry(look)
            .or_insert_with(|| objects::render(look, night));
    }
    let mut floor = floors::draw_floor(map, interior);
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
    // 3. The standing objects: one picture per look, placed and keyed.
    let mut pictures = Vec::new();
    let mut index: HashMap<&Look, usize> = HashMap::new();
    let mut placed = Vec::new();
    for (i, (o, look)) in map.objects().iter().zip(&looks).enumerate() {
        if look.on_wall() {
            continue;
        }
        let Some(upper) = &drawn[look].upper else {
            continue;
        };
        let picture = *index.entry(look).or_insert_with(|| {
            let mut p = upper.clone();
            if night {
                // Each picture is lit by its own lights; the floor around
                // it by all of them.
                night::apply(&mut p, &drawn[look].lights, tint);
            }
            pictures.push(p);
            pictures.len() - 1
        });
        let (x, y) = origin_px(o);
        let p = &pictures[picture];
        placed.push(Placed {
            object: i,
            picture,
            bounds: Rect {
                x: x - p.ox,
                y: y - p.oy,
                w: p.w,
                h: p.h,
            },
            // The footprint's bottom edge, or a building's porch.
            key: DepthKey {
                y: objects::sort_edge(o),
                ..DepthKey::object(footprint(o), i as u64)
            },
        });
    }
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::topdown::TILE;
    use lambdaria_shared::map::{ObjectKind, STUDY_ROOM, maps, plaza};

    #[test]
    fn each_look_is_drawn_once() {
        let map = plaza();
        let s = stage(map, false, false);
        // 132 trees in two looks, 30 fence pieces in three, and so on: far
        // fewer pictures than objects.
        assert!(s.pictures.len() < 40, "{}", s.pictures.len());
        let trees = s
            .placed
            .iter()
            .filter(|p| map.objects()[p.object].kind == ObjectKind::Tree);
        let mut pics: Vec<usize> = trees.map(|p| p.picture).collect();
        pics.sort_unstable();
        pics.dedup();
        assert_eq!(pics.len(), 2, "round and pine");
        assert!(s.shade.is_none());
        assert_eq!(s.floor.w, 40 * TILE);
    }

    #[test]
    fn flat_things_go_into_the_floor() {
        let room = maps().get(STUDY_ROOM).expect("the study room");
        let s = stage(room, true, true);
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
