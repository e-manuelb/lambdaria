// Book ch. 11 (test organization): the map's unit tests live in their own
// file, `map/tests.rs`, declared in `map.rs` with `#[cfg(test)] mod tests;`.
// Being a child module, it can still reach the private parts of `map`.
use super::*;

const SMALL: &str = "\
# A comment.
legend
. grass
@ cobble spawn
W wall
map
.@W
W..
";

/// A 6 × 5 grass field with a spawn, for the object-layer tests; the
/// caller appends the `objects` lines.
const FIELD: &str = "\
legend
. grass
~ water
@ grass spawn
map
@.....
......
......
......
......
objects
";

fn pos(x: u16, y: u16) -> TilePos {
    TilePos { x, y }
}

fn field(objects: &str) -> Result<Map, MapError> {
    Map::parse(&format!("{FIELD}{objects}"))
}

/// A one-room interior for the link tests: no spawn, one door back to the
/// field's map, called `"field"`.
const ROOM: &str = "\
legend
- planks
map
---
---
objects
door_interior 0,1 1x1 h=94 walk wall=w door=0,1 front=1,1 to=field:4,4
";

#[test]
fn parse_small_map() {
    let map = Map::parse(SMALL).unwrap();
    assert_eq!((map.width(), map.height()), (3, 2));
    assert_eq!(map.spawn(), Some(pos(1, 0)));
    assert_eq!(map.tile(pos(0, 0)), Some(Tile::Grass));
    assert_eq!(map.tile(pos(1, 0)), Some(Tile::Cobble));
    assert_eq!(map.tile(pos(2, 0)), Some(Tile::Wall));
    assert_eq!(map.tile(pos(0, 1)), Some(Tile::Wall));
    assert_eq!(map.tile(pos(3, 0)), None);
    assert_eq!(map.tile(pos(0, 2)), None);
    assert!(map.is_walkable(pos(0, 0)));
    assert!(!map.is_walkable(pos(2, 0)));
    assert!(!map.is_walkable(pos(9, 9)));
    assert!(map.objects().is_empty());
}

#[test]
fn unknown_symbol_is_error() {
    let text = SMALL.replace("W..", "W.?");
    assert_eq!(
        Map::parse(&text),
        Err(MapError::UnknownSymbol {
            symbol: '?',
            at: pos(2, 1)
        })
    );
}

#[test]
fn ragged_rows_are_error() {
    let text = SMALL.replace("W..", "W.");
    assert_eq!(
        Map::parse(&text),
        Err(MapError::RaggedRow {
            row: 1,
            len: 2,
            expected: 3
        })
    );
}

/// A map may have no spawn (an interior), but never two.
#[test]
fn spawn_appears_at_most_once() {
    let none = SMALL.replace(".@W", "..W");
    assert_eq!(Map::parse(&none).map(|m| m.spawn()), Ok(None));
    let two = SMALL.replace("W..", "W.@");
    assert_eq!(Map::parse(&two), Err(MapError::SeveralSpawns));
}

#[test]
fn spawn_under_a_solid_is_error() {
    assert_eq!(
        field("tree 0,0 1x1 h=84 solid"),
        Err(MapError::SpawnBlocked { at: pos(0, 0) })
    );
}

#[test]
fn bad_legend_is_error() {
    let unknown_tile = SMALL.replace(". grass", ". lava");
    assert_eq!(
        Map::parse(&unknown_tile),
        Err(MapError::UnknownTile {
            name: "lava".to_string()
        })
    );
    let duplicate = SMALL.replace("W wall", ". wall");
    assert_eq!(
        Map::parse(&duplicate),
        Err(MapError::DuplicateSymbol { symbol: '.' })
    );
    assert_eq!(Map::parse("legend\n. grass\n"), Err(MapError::NoMapSection));
    assert_eq!(
        Map::parse("legend\n. grass\nmap\n"),
        Err(MapError::EmptyMap)
    );
    assert_eq!(
        Map::parse("legend\n. grass\nmap\n\nobjects\n"),
        Err(MapError::EmptyMap)
    );
}

/// Pins which tiles a player can stand on. The server judges moves with
/// this table, so changing it must be a deliberate edit here too.
#[test]
fn walkable_table() {
    let table = [
        (Tile::Grass, true),
        (Tile::Flowers, true),
        (Tile::Path, true),
        (Tile::Cobble, true),
        (Tile::Planks, true),
        (Tile::Sand, true),
        (Tile::Soil, true),
        (Tile::Water, false),
        (Tile::Wall, false),
        (Tile::Roof, false),
        (Tile::Door, false),
        (Tile::ArenaGate, false),
        (Tile::Bench, false),
        (Tile::Board, false),
        (Tile::Tree, false),
        (Tile::Lamp, false),
    ];
    for (tile, walkable) in table {
        assert_eq!(tile.walkable(), walkable, "{tile:?}");
    }
    // Every variant is in the table: this `match` stops compiling when a
    // variant is added, as a reminder to add it above.
    for (tile, _) in table {
        match tile {
            Tile::Grass
            | Tile::Flowers
            | Tile::Path
            | Tile::Cobble
            | Tile::Planks
            | Tile::Sand
            | Tile::Soil
            | Tile::Water
            | Tile::Wall
            | Tile::Roof
            | Tile::Door
            | Tile::ArenaGate
            | Tile::Bench
            | Tile::Board
            | Tile::Tree
            | Tile::Lamp => {}
        }
    }
}

/// Trailing spaces after a section name, and blank or whitespace-only
/// lines after the last row, are ignored.
#[test]
fn trailing_whitespace_is_ignored() {
    let text = SMALL
        .replace("legend\n", "legend \t\n")
        .replace("map\n", "map  \n")
        + "   \n\t\n";
    assert_eq!(Map::parse(&text), Map::parse(SMALL));
    assert!(Map::parse(&text).is_ok());
    let with_objects = format!("{SMALL}\n  \nobjects \n# none yet\n\n");
    assert_eq!(Map::parse(&with_objects), Map::parse(SMALL));
}

// ---- The object layer (ADR 019) ----

#[test]
fn footprint_blocks_its_tiles() {
    let map = field("fountain 2,1 2x3 h=54 solid").unwrap();
    for y in 1..4 {
        for x in 2..4 {
            assert!(
                !map.is_walkable(pos(x, y)),
                "({x}, {y}) is under the fountain"
            );
            // The floor under it is still grass: only walking changes.
            assert_eq!(map.tile(pos(x, y)), Some(Tile::Grass));
        }
    }
    for p in [pos(1, 1), pos(4, 1), pos(2, 0), pos(2, 4)] {
        assert!(map.is_walkable(p), "{p:?} is beside the fountain");
    }
    // A building's porch row stays walkable; the rest of it blocks.
    let map = field("house_small 1,1 3x3 h=114 solid porch=3 door=2,3 front=2,4").unwrap();
    assert!(!map.is_walkable(pos(2, 2)));
    assert!(map.is_walkable(pos(1, 3)) && map.is_walkable(pos(2, 3)));
    // A footprint must fit on the map.
    assert_eq!(
        field("fountain 5,4 2x2 h=54 solid"),
        Err(MapError::FootprintOutsideMap {
            kind: ObjectKind::Fountain,
            origin: pos(5, 4)
        })
    );
}

#[test]
fn walkable_object_does_not_block() {
    let map = field("rug 1,1 4x3 h=0 walk").unwrap();
    for y in 1..4 {
        for x in 1..5 {
            assert!(map.is_walkable(pos(x, y)), "({x}, {y}) is on the rug");
        }
    }
    assert_eq!(map.objects().len(), 1);
    // Nor does it make an unwalkable floor walkable.
    let text = FIELD.replace("@.....\n......", "@.....\n.~....") + "rug 1,1 2x2 h=0 walk";
    let map = Map::parse(&text).unwrap();
    assert!(!map.is_walkable(pos(1, 1)));
    assert!(map.is_walkable(pos(2, 1)));
}

#[test]
fn overlapping_solids_rejected() {
    assert_eq!(
        field("fountain 1,1 2x2 h=54 solid\ntree 2,2 1x1 h=84 solid"),
        Err(MapError::OverlappingSolids {
            first: ObjectKind::Fountain,
            second: ObjectKind::Tree,
            at: pos(2, 2)
        })
    );
    // A seat counts as solid too.
    assert!(matches!(
        field("tree 3,3 1x1 h=84 solid\nbench 3,3 1x1 h=32 seat seats=3,3:sw"),
        Err(MapError::OverlappingSolids { .. })
    ));
    // A walkable object may lie under or beside a solid one.
    assert!(field("rug 1,1 3x3 h=0 walk\ntree 2,2 1x1 h=84 solid").is_ok());
}

#[test]
fn door_must_face_walkable_tile() {
    let house = "house_small 1,0 3x3 h=114 solid porch=2 door=2,2 front=2,3";
    assert!(field(house).is_ok());
    // The tile in front is under a tree.
    assert_eq!(
        field(&format!("{house}\ntree 2,3 1x1 h=84 solid")),
        Err(MapError::DoorFrontBlocked {
            door: pos(2, 2),
            front: pos(2, 3)
        })
    );
    // The front must be right beside the door, outside the footprint, so
    // the door sits on the footprint's edge.
    assert!(matches!(
        field("house_small 1,0 3x3 h=114 solid porch=2 door=2,2 front=2,4"),
        Err(MapError::DoorFrontNotBeside { .. })
    ));
    assert!(matches!(
        field("house_small 1,0 3x3 h=114 solid porch=2 door=2,1 front=2,2"),
        Err(MapError::DoorFrontNotBeside { .. })
    ));
    // The door is on the footprint, and walkable (on the porch).
    assert!(matches!(
        field("house_small 1,0 3x3 h=114 solid porch=2 door=4,2 front=4,3"),
        Err(MapError::DoorOutsideFootprint { .. })
    ));
    assert_eq!(
        field("house_small 1,0 3x3 h=114 solid door=2,2 front=2,3"),
        Err(MapError::DoorBlocked { door: pos(2, 2) })
    );
}

#[test]
fn door_link_must_exist() {
    let door = "house_small 1,0 3x3 h=114 solid porch=2 door=2,2 front=2,3 to=room:1,1";
    let field_text = format!("{FIELD}{door}");
    let ok = MapSet::load([("field", field_text.as_str()), ("room", ROOM)]).unwrap();
    assert!(ok.get("room").is_some());

    // The plaza's door leads to a map that is not in the set.
    assert_eq!(
        MapSet::load([("field", field_text.as_str())]),
        Err(LoadError::UnknownLink {
            from: "field".to_string(),
            door: pos(2, 2),
            to: "room".to_string()
        })
    );
    // The link lands on a tile nobody can stand on.
    let blocked = field_text.replace("to=room:1,1", "to=room:5,5");
    assert!(matches!(
        MapSet::load([("field", blocked.as_str()), ("room", ROOM)]),
        Err(LoadError::LinkTargetBlocked { .. })
    ));
    // Without the plaza's link, nothing leads into the room, which has no
    // spawn.
    let closed = field_text.replace(" to=room:1,1", "");
    assert_eq!(
        MapSet::load([("field", closed.as_str()), ("room", ROOM)]),
        Err(LoadError::NoWayIn {
            id: "room".to_string()
        })
    );
}

/// Every walkable tile of `map` can be reached from `start`, walking one
/// tile up, down, left or right at a time. (A diagonal step never cuts a
/// corner, so eight directions reach no more than these four.)
fn assert_connected(map: &Map, start: TilePos) {
    let (w, h) = (usize::from(map.width()), usize::from(map.height()));
    let mut seen = vec![false; w * h];
    let mut todo = vec![start];
    seen[usize::from(start.y) * w + usize::from(start.x)] = true;
    while let Some(p) = todo.pop() {
        let neighbours = [
            (p.x.checked_sub(1), Some(p.y)),
            (p.x.checked_add(1), Some(p.y)),
            (Some(p.x), p.y.checked_sub(1)),
            (Some(p.x), p.y.checked_add(1)),
        ];
        for (x, y) in neighbours {
            let (Some(x), Some(y)) = (x, y) else { continue };
            let n = pos(x, y);
            if map.is_walkable(n) {
                let i = usize::from(y) * w + usize::from(x);
                if !seen[i] {
                    seen[i] = true;
                    todo.push(n);
                }
            }
        }
    }
    for y in 0..map.height() {
        for x in 0..map.width() {
            let p = pos(x, y);
            let i = usize::from(y) * w + usize::from(x);
            assert!(
                !map.is_walkable(p) || seen[i],
                "walkable tile {p:?} can't be reached from {start:?}"
            );
        }
    }
}

/// The objects of `kind` on `map`.
fn of_kind(map: &Map, kind: ObjectKind) -> Vec<&Object> {
    map.objects().iter().filter(|o| o.kind == kind).collect()
}

#[test]
fn plaza_and_interior_load() {
    let set = maps();
    let plaza = set.get(PLAZA).expect("the plaza");
    let room = set.get(STUDY_ROOM).expect("the study room");

    // The open plaza is larger than a desktop screen (Task 2: 40 × 40);
    // the study room is 9 × 8 and has no spawn.
    assert_eq!((plaza.width(), plaza.height()), (40, 40));
    assert_eq!((room.width(), room.height()), (9, 8));
    let spawn = plaza.spawn().expect("the plaza has a spawn");
    assert_eq!(spawn, pos(21, 22));
    assert!(plaza.is_walkable(spawn));
    assert_eq!(room.spawn(), None);

    // The study room's door and the room's door lead to each other.
    let academy = of_kind(plaza, ObjectKind::BuildingStudyRoom);
    let outside = academy[0].door.as_ref().expect("the academy has a door");
    let inside = of_kind(room, ObjectKind::DoorInterior)[0]
        .door
        .as_ref()
        .expect("the interior door");
    assert_eq!(
        outside.link,
        Some(Link {
            map: STUDY_ROOM.to_string(),
            at: inside.front
        })
    );
    assert_eq!(
        inside.link,
        Some(Link {
            map: PLAZA.to_string(),
            at: outside.front
        })
    );
    // Top-down (M1.6): the room's door is on the bottom wall, at (2, 7),
    // and players arrive on (2, 6); the plaza side is unchanged.
    assert_eq!((outside.at, outside.front), (pos(10, 12), pos(10, 13)));
    assert_eq!((inside.at, inside.front), (pos(2, 7), pos(2, 6)));

    // Every walkable tile is reachable: from spawn on the plaza, from the
    // entry tile in the room.
    assert_connected(plaza, spawn);
    assert_connected(room, inside.front);

    // The chairs are seats facing a direction, and nobody walks over them.
    let chairs = of_kind(room, ObjectKind::ChairWood);
    assert_eq!(chairs.len(), 8);
    for chair in chairs {
        assert_eq!(chair.seats.len(), 1);
        assert!(!room.is_walkable(chair.seats[0].at));
    }
}

/// The spec 6.2 elements are on the plaza: dock, Duel Arena, notice board,
/// benches, the study room building, grass, paths, cobblestones and water.
#[test]
fn plaza_has_the_spec_6_2_elements() {
    let map = plaza();
    let mut floors = Vec::new();
    for y in 0..map.height() {
        for x in 0..map.width() {
            floors.push(map.tile(pos(x, y)).unwrap());
        }
    }
    for tile in [
        Tile::Planks,
        Tile::Grass,
        Tile::Path,
        Tile::Cobble,
        Tile::Water,
        Tile::Sand,
    ] {
        assert!(floors.contains(&tile), "{tile:?} missing from the plaza");
    }
    for kind in [
        ObjectKind::BuildingArena,
        ObjectKind::BuildingStudyRoom,
        ObjectKind::NoticeBoard,
        ObjectKind::Bench,
        ObjectKind::Fountain,
    ] {
        assert!(
            !of_kind(map, kind).is_empty(),
            "{kind} missing from the plaza"
        );
    }
    assert_eq!(of_kind(map, ObjectKind::Bench).len(), 8);
    // Only the study room's door is open in M1.5.
    let links: Vec<&Link> = map
        .objects()
        .iter()
        .filter_map(|o| o.door.as_ref()?.link.as_ref())
        .collect();
    assert_eq!(links.len(), 1);
}

/// A renderer's copy changes how tiles look, never what is walkable.
#[test]
fn with_tiles_keeps_walkability() {
    let map = field("tree 3,3 1x1 h=84 solid").unwrap();
    let copy = map.with_tiles([
        (pos(3, 3), Tile::Tree),
        (pos(1, 1), Tile::Wall),
        (pos(99, 0), Tile::Wall),
    ]);
    assert_eq!(copy.tile(pos(3, 3)), Some(Tile::Tree));
    assert_eq!(copy.tile(pos(1, 1)), Some(Tile::Wall));
    assert!(
        copy.is_walkable(pos(1, 1)),
        "walking comes from the original map"
    );
    assert!(!copy.is_walkable(pos(3, 3)));
}

/// Board row 69: an interior has no spawn, and asking for one must not
/// panic. It gives the first walkable tile; a map with none gives (0, 0).
#[test]
fn spawn_of_a_map_without_spawn_does_not_panic() {
    let room = maps().get(STUDY_ROOM).expect("the study room");
    assert_eq!(room.spawn(), None);
    let p = spawn_of(room);
    assert!(room.is_walkable(p), "{p:?}");
    assert_eq!(spawn_of(plaza()), pos(21, 22), "the plaza keeps its spawn");

    let walls = Map::parse("legend\nW wall\nmap\nWW\nWW\n").expect("valid");
    assert_eq!(spawn_of(&walls), pos(0, 0));
}

#[test]
fn seats_and_doors_are_found_by_tile() {
    let room = maps().get(STUDY_ROOM).expect("the study room");
    assert_eq!(
        room.seat_at(pos(3, 2)),
        Some(Seat {
            at: pos(3, 2),
            facing: Facing::Ne
        })
    );
    // The sofa has two seats, side by side along x.
    assert_eq!(room.seat_at(pos(1, 3)).map(|s| s.facing), Some(Facing::Sw));
    assert_eq!(room.seat_at(pos(2, 6)), None);

    // The door is on the bottom wall; players arrive on the tile above it.
    let door = room.door_at(pos(2, 7)).expect("the interior door");
    assert_eq!(door.front, pos(2, 6));
    assert!(room.door_at(pos(2, 6)).is_none());
    assert!(plaza().door_at(pos(10, 12)).is_some());
}
