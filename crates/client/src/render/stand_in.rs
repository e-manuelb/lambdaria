//! Shows the map's objects with the M1 tiles until the isometric renderer
//! draws objects itself.
//!
//! Since ADR 019 the map holds floors only, and buildings, trees and
//! benches are objects with a footprint. The top-down tile renderer
//! (`tiles.rs`) knows nothing about objects, so this module paints each
//! object's footprint with the M1 tile that looks most like it: a building
//! becomes roof rows, wall rows and a door, a lamp post a lamp, and so on.
//! What is walkable is untouched: it always comes from the real map.
//!
//! No browser APIs here, so the tests run on the host.

use lambdaria_shared::map::{Map, Object, ObjectKind, Tile, TilePos};

/// A copy of `map` whose object footprints show M1 tiles, for drawing.
pub fn display_map(map: &Map) -> Map {
    // Book ch. 13 (iterators): `flat_map` turns every object into its list
    // of (tile, look) pairs, one flat sequence for `with_tiles`.
    map.with_tiles(map.objects().iter().flat_map(looks))
}

/// The M1 tile shown on each footprint tile of `object`. Tiles it leaves
/// out keep their floor (a building's porch, a rug).
fn looks(object: &Object) -> Vec<(TilePos, Tile)> {
    // Book ch. 6 (match): every kind is named, so a new kind on the sheet
    // stops this from compiling until it gets a stand-in.
    let tile = match object.kind {
        ObjectKind::BuildingStudyRoom
        | ObjectKind::BuildingCafe
        | ObjectKind::BuildingLibrary
        | ObjectKind::BuildingArena
        | ObjectKind::HouseSmall => return building(object),
        ObjectKind::Tree | ObjectKind::PlantPot => Tile::Tree,
        // A fence reads as a hedge: the M1 tiles have no fence.
        ObjectKind::Fence => Tile::Tree,
        ObjectKind::LampPost | ObjectKind::FloorLamp => Tile::Lamp,
        ObjectKind::Fountain => Tile::Water,
        ObjectKind::Bench | ObjectKind::ChairWood | ObjectKind::ChairOffice | ObjectKind::Sofa => {
            Tile::Bench
        }
        ObjectKind::NoticeBoard
        | ObjectKind::Signpost
        | ObjectKind::DeskStudy
        | ObjectKind::DeskComputer
        | ObjectKind::TableStudy
        | ObjectKind::Bookshelf
        | ObjectKind::TvStand => Tile::Board,
        ObjectKind::FlowerBed => Tile::Flowers,
        ObjectKind::DoorInterior => Tile::Door,
        // Flat or on a wall: the floor shows through.
        ObjectKind::Rug | ObjectKind::Blackboard | ObjectKind::Window | ObjectKind::Poster => {
            return Vec::new();
        }
    };
    object.tiles().map(|p| (p, tile)).collect()
}

/// A building seen from above, as the M1 houses: roof rows at the back,
/// wall rows in front of them, the porch row left as floor, and the door
/// (or the arena's gate) in the wall right behind the door tile.
fn building(object: &Object) -> Vec<(TilePos, Tile)> {
    let body_rows = object.depth - u16::from(object.porch.is_some());
    // At least one wall row; the back half (rounded up) is roof.
    let wall_rows = (body_rows / 2).max(1);
    let first_wall = object.origin.y + body_rows - wall_rows;
    let door = object.door.as_ref().and_then(|d| {
        // One step from the door tile away from its front tile.
        let x = 2 * i32::from(d.at.x) - i32::from(d.front.x);
        let y = 2 * i32::from(d.at.y) - i32::from(d.front.y);
        Some(TilePos {
            x: u16::try_from(x).ok()?,
            y: u16::try_from(y).ok()?,
        })
    });
    let door_tile = if object.kind == ObjectKind::BuildingArena {
        Tile::ArenaGate
    } else {
        Tile::Door
    };
    object
        .tiles()
        .filter(|p| object.porch != Some(p.y))
        .map(|p| {
            let tile = if Some(p) == door {
                door_tile
            } else if p.y >= first_wall {
                Tile::Wall
            } else {
                Tile::Roof
            };
            (p, tile)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use lambdaria_shared::map::plaza;

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    #[test]
    fn the_academy_shows_roof_walls_door_and_porch() {
        let map = display_map(plaza());
        // building_study_room 8,8 5x5, porch row 12, door (10, 12).
        assert_eq!(map.tile(pos(8, 8)), Some(Tile::Roof));
        assert_eq!(map.tile(pos(8, 9)), Some(Tile::Roof));
        assert_eq!(map.tile(pos(8, 10)), Some(Tile::Wall));
        assert_eq!(map.tile(pos(8, 11)), Some(Tile::Wall));
        assert_eq!(map.tile(pos(10, 11)), Some(Tile::Door));
        assert_eq!(map.tile(pos(10, 12)), Some(Tile::Cobble), "the porch");
        // The arena's door is a gate.
        assert_eq!(map.tile(pos(19, 9)), Some(Tile::ArenaGate));
    }

    #[test]
    fn walking_is_unchanged() {
        let real = plaza();
        let shown = display_map(real);
        for y in 0..real.height() {
            for x in 0..real.width() {
                let p = pos(x, y);
                assert_eq!(shown.is_walkable(p), real.is_walkable(p), "{p:?}");
            }
        }
    }

    #[test]
    fn every_blocked_object_tile_shows_something_solid() {
        // So nobody bumps into an invisible wall: each tile an object
        // blocks shows a tile that is not walkable (or flowers, the bed).
        let real = plaza();
        let shown = display_map(real);
        for o in real.objects() {
            for p in o.tiles().filter(|p| o.blocks(*p)) {
                let t = shown.tile(p).unwrap();
                assert!(
                    !t.walkable() || t == Tile::Flowers,
                    "{:?} at {p:?}: {t:?}",
                    o.kind
                );
            }
        }
    }
}
