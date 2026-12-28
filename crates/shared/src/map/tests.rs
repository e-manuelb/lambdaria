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
/// field's map, loaded as the plaza (the one map with a spawn that needs
/// no sailing point).
const ROOM: &str = "\
legend
- planks
map
---
---
objects
door_interior 0,1 1x1 h=94 walk wall=w door=0,1 front=1,1 to=plaza:4,4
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
        (Tile::Stone, true),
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
            | Tile::Stone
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
    let ok = MapSet::load([(PLAZA, field_text.as_str()), ("room", ROOM)]).unwrap();
    assert!(ok.get("room").is_some());

    // The plaza's door leads to a map that is not in the set.
    assert_eq!(
        MapSet::load([(PLAZA, field_text.as_str())]),
        Err(LoadError::UnknownLink {
            from: PLAZA.to_string(),
            door: pos(2, 2),
            to: "room".to_string()
        })
    );
    // The link lands on a tile nobody can stand on.
    let blocked = field_text.replace("to=room:1,1", "to=room:5,5");
    assert!(matches!(
        MapSet::load([(PLAZA, blocked.as_str()), ("room", ROOM)]),
        Err(LoadError::LinkTargetBlocked { .. })
    ));
    // Without the plaza's link, nothing leads into the room, which has no
    // spawn.
    let closed = field_text.replace(" to=room:1,1", "");
    assert_eq!(
        MapSet::load([(PLAZA, closed.as_str()), ("room", ROOM)]),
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
    // The sofa has two seats.
    assert_eq!(room.seat_at(pos(1, 3)).map(|s| s.facing), Some(Facing::Sw));
    assert_eq!(room.seat_at(pos(2, 6)), None);

    let door = room.door_at(pos(2, 7)).expect("the interior door");
    assert_eq!(door.front, pos(2, 6));
    assert!(room.door_at(pos(2, 6)).is_none());
    assert!(plaza().door_at(pos(10, 12)).is_some());
}

// ---- The island grammar (M4 Task 5, ADR 019 note of 2026-12-09) ----

// Book ch. 11 (tests): each rule of the grammar gets a test with a small
// map that breaks just that rule, and the real maps are checked too.

fn island() -> &'static Map {
    maps().get(ISLAND_JVM).expect("the JVM island")
}

fn arena() -> &'static Map {
    maps().get(ARENA_JVM).expect("the JVM arena")
}

#[test]
fn stone_in_walkable_table() {
    let map = Map::parse("legend\n: stone\nmap\n::\n").unwrap();
    assert_eq!(map.tile(pos(1, 0)), Some(Tile::Stone));
    assert!(map.is_walkable(pos(1, 0)));
    assert!(Tile::Stone.walkable());
    // The arena's floor is stone.
    assert_eq!(arena().tile(pos(5, 5)), Some(Tile::Stone));
}

#[test]
fn new_kinds_round_trip_names() {
    for (kind, name) in [
        (ObjectKind::CoffeeBush, "coffee_bush"),
        (ObjectKind::SackPile, "sack_pile"),
        (ObjectKind::Barrel, "barrel"),
        (ObjectKind::PortSign, "port_sign"),
        (ObjectKind::DryingFloor, "drying_floor"),
        (ObjectKind::Boat, "boat"),
        (ObjectKind::Brazier, "brazier"),
        (ObjectKind::Dais, "dais"),
        (ObjectKind::FloorMark, "floor_mark"),
        (ObjectKind::WallBanner, "wall_banner"),
        (ObjectKind::RoasterShed, "roaster_shed"),
    ] {
        assert_eq!(ObjectKind::from_name(name), Some(kind), "{name}");
        assert_eq!(kind.name(), name);
        assert_eq!(kind.to_string(), name);
    }
}

#[test]
fn island_jvm_every_walkable_reaches_spawn() {
    let island = island();
    assert_eq!((island.width(), island.height()), (48, 36));
    let spawn = island.spawn().expect("the boat drops players on the spawn");
    assert_eq!(spawn, pos(23, 30));
    assert_connected(island, spawn);
    // The arena has no spawn: players arrive through its door.
    assert_eq!(arena().spawn(), None);
    assert_eq!((arena().width(), arena().height()), (11, 9));
    assert_connected(arena(), pos(5, 7));
}

#[test]
fn arena_and_island_doors_link_both_ways() {
    let island = island();
    let arena = arena();
    let outside = of_kind(island, ObjectKind::BuildingArena)[0]
        .door
        .as_ref()
        .expect("the arena building has a door");
    let inside = of_kind(arena, ObjectKind::DoorInterior)[0]
        .door
        .as_ref()
        .expect("the arena's door");
    assert_eq!(
        outside.link,
        Some(Link {
            map: ARENA_JVM.to_string(),
            at: inside.front
        })
    );
    assert_eq!(
        inside.link,
        Some(Link {
            map: ISLAND_JVM.to_string(),
            at: outside.front
        })
    );
    // The island's study room door is closed in M4: a door without a link
    // is allowed. The arena door is the island's only door with a link.
    let study = of_kind(island, ObjectKind::BuildingStudyRoom)[0]
        .door
        .as_ref()
        .expect("the study room has a door");
    assert_eq!(study.link, None);
    let links: Vec<&Link> = island
        .objects()
        .iter()
        .filter_map(|o| o.door.as_ref()?.link.as_ref())
        .collect();
    assert_eq!(links.len(), 1, "only the arena door leads somewhere");
}

#[test]
fn sailing_point_parses_and_is_not_a_door() {
    let island = island();
    let boat = island
        .sailing_point_at(pos(24, 33))
        .expect("the boat's front tile");
    assert_eq!(boat.kind, ObjectKind::Boat);
    assert_eq!(boat.sailing_front, Some(pos(24, 33)));
    assert_eq!(boat.door, None);
    assert!(island.door_at(pos(24, 33)).is_none());
    assert!(island.sailing_point_at(pos(23, 30)).is_none());

    // In a small map: the front is beside the footprint and walkable.
    let boat = "boat 2,2 2x1 h=38 solid front=1,2 to=dock";
    let map = field(boat).unwrap();
    assert!(map.sailing_point_at(pos(1, 2)).is_some());
    assert!(map.door_at(pos(1, 2)).is_none());
    assert_eq!(
        field("boat 2,2 2x1 h=38 solid front=0,2 to=dock"),
        Err(MapError::SailingFrontNotBeside {
            kind: ObjectKind::Boat,
            front: pos(0, 2)
        })
    );
    assert!(matches!(
        field("boat 2,2 2x1 h=38 solid front=2,2 to=dock"),
        Err(MapError::SailingFrontNotBeside { .. })
    ));
    assert_eq!(
        field(&format!("{boat}\ntree 1,2 1x1 h=15 solid")),
        Err(MapError::SailingFrontBlocked { front: pos(1, 2) })
    );
    // `to=dock` is never a door link, and needs a front tile.
    for bad in [
        "boat 2,2 2x1 h=38 solid door=2,2 front=1,2 to=dock",
        "boat 2,2 2x1 h=38 solid to=dock",
        "boat 2,2 2x1 h=38 solid front=1,2",
    ] {
        assert!(
            matches!(field(bad), Err(MapError::BadObjectLine { .. })),
            "{bad}"
        );
    }

    // Every map with a spawn but the plaza needs a sailing point.
    let field_text = format!("{FIELD}{boat}");
    assert!(MapSet::load([("an_island", field_text.as_str())]).is_ok());
    assert_eq!(
        MapSet::load([("an_island", FIELD)]),
        Err(LoadError::NoSailingPoint {
            id: "an_island".to_string()
        })
    );
    assert!(MapSet::load([(PLAZA, FIELD)]).is_ok());
}

#[test]
fn npc_spots_in_file_order() {
    let island = island();
    let masters = island.master_spots();
    assert_eq!(masters.len(), 14);
    assert_eq!(masters[0].at, pos(21, 23));
    assert_eq!(masters[1].at, pos(9, 16));
    assert_eq!(masters[13].at, pos(20, 29));
    assert!(masters.iter().all(|npc| npc.role == NpcRole::Master));
    // The ferryman is an NPC but not a master spot.
    let ferryman = island
        .npcs()
        .iter()
        .find(|npc| npc.role == NpcRole::Ferryman)
        .expect("the ferryman");
    assert_eq!(ferryman.at, pos(23, 33));
    assert_eq!(ferryman.facing, NpcFacing::Right);
    assert_eq!(ferryman.front(), Some(pos(24, 33)));
    // NPCs do not block.
    for npc in island.npcs() {
        assert!(island.is_walkable(npc.at), "{npc:?}");
    }

    let map =
        field("npc master 3,3 facing=up\nnpc ferryman 1,1 facing=left\nnpc master 2,3 facing=down")
            .unwrap();
    let spots: Vec<TilePos> = map.master_spots().iter().map(|npc| npc.at).collect();
    assert_eq!(spots, [pos(3, 3), pos(2, 3)]);
    assert_eq!(map.npcs()[0].front(), Some(pos(3, 2)));
    for bad in [
        "npc master 3,3",
        "npc boss 3,3 facing=up",
        "npc master 3,3 facing=sw",
        "npc master 3,3 facing=up extra",
    ] {
        assert!(
            matches!(field(bad), Err(MapError::BadObjectLine { .. })),
            "{bad}"
        );
    }
}

#[test]
fn npc_spot_inside_footprint_is_an_error() {
    assert_eq!(
        field("tree 3,3 1x1 h=15 solid\nnpc master 3,3 facing=down"),
        Err(MapError::NpcInsideFootprint {
            kind: ObjectKind::Tree,
            at: pos(3, 3)
        })
    );
    // A walkable footprint counts too: the NPC would stand on the rug.
    assert!(matches!(
        field("rug 1,1 3x3 h=0 walk\nnpc master 2,2 facing=down"),
        Err(MapError::NpcInsideFootprint { .. })
    ));
    // On water, nobody can stand.
    let wet = FIELD.replace("@.....\n......", "@.....\n.~....") + "npc master 1,1 facing=down";
    assert_eq!(
        Map::parse(&wet),
        Err(MapError::NpcBlocked { at: pos(1, 1) })
    );
    // The front tile is where a click walks to: it must be walkable.
    assert_eq!(
        field("tree 3,4 1x1 h=15 solid\nnpc master 3,3 facing=down"),
        Err(MapError::NpcFrontBlocked { at: pos(3, 3) })
    );
    assert_eq!(
        field("npc master 0,2 facing=left"),
        Err(MapError::NpcFrontBlocked { at: pos(0, 2) })
    );
    assert_eq!(
        field("npc master 3,3 facing=down\nnpc ferryman 3,3 facing=up"),
        Err(MapError::NpcsShareTile { at: pos(3, 3) })
    );
}

#[test]
fn arena_needs_one_fight_mark() {
    let arena = arena();
    assert_eq!(arena.fight_mark(), Some(pos(5, 3)));
    let dais = arena.boss_dais().expect("the boss dais");
    assert_eq!((dais.kind, dais.origin), (ObjectKind::Dais, pos(4, 1)));
    assert!(!arena.is_walkable(pos(5, 1)), "the dais is solid");
    assert!(arena.is_walkable(pos(5, 3)), "the mark is walked onto");
    assert_eq!(island().fight_mark(), None);

    let text = include_str!("../../maps/arena_jvm.map");
    let mark = "floor_mark 5,3 1x1 h=0 walk fight";
    assert!(text.contains(mark));
    assert_eq!(
        Map::parse(&text.replace(mark, "")),
        Err(MapError::ArenaMarks {
            fight_marks: 0,
            boss_daises: 1
        })
    );
    assert_eq!(
        Map::parse(&text.replace(mark, &format!("{mark}\nfloor_mark 5,4 1x1 h=0 walk fight"))),
        Err(MapError::ArenaMarks {
            fight_marks: 2,
            boss_daises: 1
        })
    );
    // A floor mark without the flag is only a drawing; the arena still
    // needs its one fight mark.
    assert!(matches!(
        Map::parse(&text.replace(mark, "floor_mark 5,3 1x1 h=0 walk")),
        Err(MapError::ArenaMarks { .. })
    ));
    assert!(matches!(
        Map::parse(&text.replace("dais 4,1 3x2 h=0 solid boss", "dais 4,1 3x2 h=0 solid")),
        Err(MapError::ArenaMarks { .. })
    ));
    // A solid fight mark could never be stepped on.
    assert_eq!(
        Map::parse(&text.replace(mark, "floor_mark 5,3 1x1 h=0 solid fight")),
        Err(MapError::FightMarkBlocked { at: pos(5, 3) })
    );
    // The flags belong to their own kinds, once.
    for bad in [
        "tree 1,1 1x1 h=10 solid boss",
        "dais 1,1 1x1 h=0 solid fight",
        "floor_mark 1,1 1x1 h=0 walk fight fight",
    ] {
        assert!(
            matches!(field(bad), Err(MapError::BadObjectLine { .. })),
            "{bad}"
        );
    }
}

// ---- The generic island and arena (M4 Task 17) ----

/// The generic island and arena load, and everything on them can be
/// walked to: every island without its own map is played on them.
#[test]
fn generic_maps_load_and_reach_spawn() {
    let island = maps().get(ISLAND_GENERIC).expect("the generic island");
    let arena = maps().get(ARENA_GENERIC).expect("the generic arena");
    // The JVM island's outline, dock and spawn.
    assert_eq!((island.width(), island.height()), (48, 36));
    let spawn = island.spawn().expect("the boat drops players on the spawn");
    assert_eq!(spawn, pos(23, 30));
    assert_connected(island, spawn);
    assert!(island.sailing_point_at(pos(24, 33)).is_some(), "the boat");
    // The pinned count of master spots (bump it when a spot is added at
    // the end; see docs/maps.md), numbered from the dock up to the arena:
    // an island with n masters fills the first n, so even a small one has
    // masters right by the dock.
    let spots = island.master_spots();
    assert_eq!(spots.len(), 29);
    assert_eq!(spots[0].at, pos(19, 28));
    assert_eq!(spots[28].at, pos(26, 10));
    // Its buildings take the island's biome colours on the client.
    for kind in [
        ObjectKind::BuildingArena,
        ObjectKind::BuildingStudyRoom,
        ObjectKind::HouseSmall,
    ] {
        let found = of_kind(island, kind);
        assert!(!found.is_empty(), "{kind}");
        for o in found {
            assert_eq!(o.variant.as_deref(), Some("biome"), "{kind}");
        }
    }

    // The arena: no spawn, entered through its door, one fight mark.
    assert_eq!(arena.spawn(), None);
    assert_eq!((arena.width(), arena.height()), (11, 9));
    assert_connected(arena, pos(5, 7));
    assert_eq!(arena.fight_mark(), Some(pos(5, 3)));
    assert!(arena.boss_dais().is_some());

    // The doors lead to each other, and to nowhere else.
    let outside = of_kind(island, ObjectKind::BuildingArena)[0]
        .door
        .as_ref()
        .expect("the arena building has a door");
    let inside = of_kind(arena, ObjectKind::DoorInterior)[0]
        .door
        .as_ref()
        .expect("the arena's door");
    assert_eq!(
        outside.link,
        Some(Link {
            map: ARENA_GENERIC.to_string(),
            at: inside.front
        })
    );
    assert_eq!(
        inside.link,
        Some(Link {
            map: ISLAND_GENERIC.to_string(),
            at: outside.front
        })
    );
}

/// The bounded-steps property of the click walk (ADR 038) over every pair
/// of walkable tiles of the islands and the arenas: each walk arrives, is
/// legal, and costs at most `BOUND_EXTRA` over the cheapest. Too slow for a
/// debug build, so CI runs it in release ("Walk property" step in
/// `.github/workflows/ci.yml`):
///   cargo test --release -p lambdaria-shared --lib -- --ignored --exact map::tests::bounded_steps_on_every_island_pair --nocapture
#[test]
#[ignore = "about a million walks; CI runs it in a release build"]
fn bounded_steps_on_every_island_pair() {
    for id in [ISLAND_JVM, ARENA_JVM, ISLAND_GENERIC, ARENA_GENERIC] {
        let map = maps().get(id).expect("built in");
        let (tiles, worst, pair) = crate::walk::tests::bounded_on_every_pair(map);
        println!(
            "{id}: {tiles} tiles; at most {worst} octile units over the cheapest walk, {pair:?}"
        );
    }
}

/// The plaza changes only on purpose: M4 Task 10 added the dock (the
/// reference's `plaza_dock.diff`) and updated this pin. FNV-1a of the
/// file's bytes.
#[test]
fn plaza_map_unchanged() {
    let text = include_str!("../../maps/plaza.map");
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    assert_eq!((hash, text.len()), (0x494e_c55d_3cd6_0502, 10_402));
    // The dock: one sailing point, the boat, boarded from the pier, and
    // the ferryman beside it; no arena flags and no master spots.
    let plaza = plaza();
    let boats: Vec<_> = plaza
        .objects()
        .iter()
        .filter(|o| o.sailing_front.is_some())
        .collect();
    assert_eq!(boats.len(), 1);
    assert_eq!(boats[0].kind, ObjectKind::Boat);
    assert_eq!(boats[0].sailing_front, Some(pos(20, 36)));
    assert!(plaza.sailing_point_at(pos(20, 36)).is_some());
    assert!(plaza.objects().iter().all(|o| o.flag.is_none()));
    assert!(plaza.master_spots().is_empty());
    let ferryman = plaza.npcs().iter().find(|n| n.role == NpcRole::Ferryman);
    assert_eq!(ferryman.map(|n| n.at), Some(pos(19, 36)));
}

/// M6 Task 11: the Duel Arena is ready, with its way out to the plaza, and
/// the plaza's arena door still leads nowhere, until the client half.
#[test]
fn the_duel_arena_is_ready_behind_a_door_still_shut() {
    let set = maps();
    let arena = set.get(DUEL_ARENA).expect("the Duel Arena");
    assert_eq!((arena.width(), arena.height()), (11, 9));
    assert_eq!(arena.spawn(), None);
    assert_eq!(of_kind(arena, ObjectKind::NoticeBoard).len(), 1);

    let building = of_kind(plaza(), ObjectKind::BuildingArena);
    let outside = building[0].door.as_ref().expect("the arena has a door");
    assert_eq!(outside.link, None);

    let inside = of_kind(arena, ObjectKind::DoorInterior)[0]
        .door
        .as_ref()
        .expect("the way out");
    assert_eq!(
        inside.link,
        Some(Link {
            map: PLAZA.to_string(),
            at: outside.front
        })
    );
    assert_connected(arena, inside.front);
}
