//! The object layer of a map: buildings, trees, benches, furniture. Each
//! object stands on a rectangle of tiles (its footprint) and blocks them
//! unless it is walkable. The format is in `docs/adr/019-map-object-layer.md`.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{MapError, TilePos};

/// What an object is. Drawing is the client's job; the map only says which
/// kind stands where.
// Book ch. 6 (enums): one variant per kind on the approved object sheet
// (`docs/superpowers/specs/assets/plaza-objects.html`). A `match` on an
// `ObjectKind` must name every kind, so a new kind makes the compiler point
// at every place that has to learn about it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ObjectKind {
    // The plaza.
    BuildingStudyRoom,
    BuildingCafe,
    BuildingLibrary,
    BuildingArena,
    HouseSmall,
    Tree,
    LampPost,
    Fountain,
    Bench,
    Fence,
    FlowerBed,
    Signpost,
    NoticeBoard,
    // The study room.
    DoorInterior,
    DeskStudy,
    DeskComputer,
    ChairWood,
    ChairOffice,
    Sofa,
    TableStudy,
    Bookshelf,
    TvStand,
    PlantPot,
    FloorLamp,
    Rug,
    Blackboard,
    Window,
    Poster,
}

/// Every kind with its name in the map files.
// Book ch. 8 (collections): one fixed-size array is the single list of
// names; `from_name` and `name` both search it, so the two can never
// disagree.
const KIND_NAMES: [(ObjectKind, &str); 28] = [
    (ObjectKind::BuildingStudyRoom, "building_study_room"),
    (ObjectKind::BuildingCafe, "building_cafe"),
    (ObjectKind::BuildingLibrary, "building_library"),
    (ObjectKind::BuildingArena, "building_arena"),
    (ObjectKind::HouseSmall, "house_small"),
    (ObjectKind::Tree, "tree"),
    (ObjectKind::LampPost, "lamp_post"),
    (ObjectKind::Fountain, "fountain"),
    (ObjectKind::Bench, "bench"),
    (ObjectKind::Fence, "fence"),
    (ObjectKind::FlowerBed, "flower_bed"),
    (ObjectKind::Signpost, "signpost"),
    (ObjectKind::NoticeBoard, "notice_board"),
    (ObjectKind::DoorInterior, "door_interior"),
    (ObjectKind::DeskStudy, "desk_study"),
    (ObjectKind::DeskComputer, "desk_computer"),
    (ObjectKind::ChairWood, "chair_wood"),
    (ObjectKind::ChairOffice, "chair_office"),
    (ObjectKind::Sofa, "sofa"),
    (ObjectKind::TableStudy, "table_study"),
    (ObjectKind::Bookshelf, "bookshelf"),
    (ObjectKind::TvStand, "tv_stand"),
    (ObjectKind::PlantPot, "plant_pot"),
    (ObjectKind::FloorLamp, "floor_lamp"),
    (ObjectKind::Rug, "rug"),
    (ObjectKind::Blackboard, "blackboard"),
    (ObjectKind::Window, "window"),
    (ObjectKind::Poster, "poster"),
];

impl ObjectKind {
    /// The kind for a name in a map file, such as `"lamp_post"`.
    pub fn from_name(name: &str) -> Option<ObjectKind> {
        KIND_NAMES
            .iter()
            .find(|(_, n)| *n == name)
            .map(|(kind, _)| *kind)
    }

    /// The kind's name in a map file.
    pub fn name(self) -> &'static str {
        KIND_NAMES
            .iter()
            .find(|(kind, _)| *kind == self)
            .map_or("?", |(_, n)| n)
    }
}

impl fmt::Display for ObjectKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One of the four tile diagonals a seated character or an object faces.
/// On the grid: `Se` is +x, `Sw` is +y, `Ne` is −y and `Nw` is −x.
///
/// It also travels in the protocol (a seated player's facing), written as
/// in the map files: `"se"`, `"sw"`, `"ne"`, `"nw"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Facing {
    Se,
    Sw,
    Ne,
    Nw,
}

impl Facing {
    fn from_name(name: &str) -> Option<Facing> {
        match name {
            "se" => Some(Facing::Se),
            "sw" => Some(Facing::Sw),
            "ne" => Some(Facing::Ne),
            "nw" => Some(Facing::Nw),
            _ => None,
        }
    }
}

/// The room wall a wall piece (blackboard, window, poster, interior door)
/// hangs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WallSide {
    /// The wall along `x = 0`.
    West,
    /// The wall along `y = 0`.
    North,
}

/// Where a door leads: a map and the tile the player appears on there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// The target map's id, such as `"study_room"`.
    pub map: String,
    pub at: TilePos,
}

/// A door tile on an object's footprint edge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Door {
    /// The door tile itself, inside the footprint and walkable.
    pub at: TilePos,
    /// The walkable tile in front of the door, just outside the footprint.
    pub front: TilePos,
    /// Where the door leads; `None` for a closed door.
    pub link: Option<Link>,
}

/// A tile a character can sit on, and the way the seated character faces.
/// The protocol sends it as is when a player sits (`ServerMsg::Sat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub at: TilePos,
    pub facing: Facing,
}

/// One object on a map.
// Book ch. 5 (structs): the fields are public because a loaded map only
// lends its objects out (`&[Object]`), so nobody can break what the loader
// checked. `Option` marks the parts only some objects have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Object {
    pub kind: ObjectKind,
    /// The footprint's back corner: its smallest `x` and `y`.
    pub origin: TilePos,
    /// The footprint size in tiles, along `x`.
    pub width: u16,
    /// The footprint size in tiles, along `y`.
    pub depth: u16,
    /// How far the top (roof, canopy) rises above the floor, in pixels.
    pub height_px: u16,
    /// Whether players can walk over the footprint (a rug, a wall piece).
    pub walkable: bool,
    /// A look picked by the renderer, such as `"pine"` or `"rose"`.
    pub variant: Option<String>,
    pub facing: Option<Facing>,
    /// Buildings: the footprint row (a `y`) that is a walkable porch. The
    /// door tile is on it.
    pub porch: Option<u16>,
    pub wall: Option<WallSide>,
    pub door: Option<Door>,
    pub seats: Vec<Seat>,
}

impl Object {
    /// Whether `p` is one of the footprint's tiles.
    pub fn covers(&self, p: TilePos) -> bool {
        // Widened to u32 so `origin + width` cannot overflow a u16.
        let (x, y) = (u32::from(p.x), u32::from(p.y));
        let (ox, oy) = (u32::from(self.origin.x), u32::from(self.origin.y));
        x >= ox && x < ox + u32::from(self.width) && y >= oy && y < oy + u32::from(self.depth)
    }

    /// Whether the object stops players from standing on `p`: a footprint
    /// tile of an object that is not walkable, except its porch row.
    pub fn blocks(&self, p: TilePos) -> bool {
        self.covers(p) && !self.walkable && self.porch != Some(p.y)
    }

    /// Every footprint tile, row by row.
    pub fn tiles(&self) -> impl Iterator<Item = TilePos> + '_ {
        // Book ch. 13 (iterators): `flat_map` turns each row into its
        // tiles, giving one flat sequence. The loader has checked the
        // footprint fits on the map, so the sums fit in a u16.
        (0..self.depth).flat_map(move |dy| {
            (0..self.width).map(move |dx| TilePos {
                x: self.origin.x + dx,
                y: self.origin.y + dy,
            })
        })
    }
}

/// Parses one line of the `objects` section:
///
/// `<kind> <x>,<y> <w>x<h> h=<px> <solid|walk|seat> [variant=<v>]
/// [facing=<f>] [porch=<y>] [wall=<w|n>] [door=<x>,<y> front=<x>,<y>
/// [to=<map>:<x>,<y>]] [seats=<x>,<y>:<f>;...]`
// Book ch. 9 (Result): a bad line is an `Err`, never a panic. The checks
// that need the whole map (footprints, doors) come later, in `Map::parse`.
pub(super) fn parse_object_line(line: &str) -> Result<Object, MapError> {
    let bad = || MapError::BadObjectLine {
        line: line.to_string(),
    };
    let mut parts = line.split_whitespace();
    let name = parts.next().ok_or_else(bad)?;
    let kind = ObjectKind::from_name(name).ok_or_else(|| MapError::UnknownObjectKind {
        name: name.to_string(),
    })?;
    let origin = parts.next().and_then(parse_pos).ok_or_else(bad)?;
    let (width, depth) = parts
        .next()
        .and_then(|s| s.split_once('x'))
        .and_then(|(w, h)| Some((w.parse::<u16>().ok()?, h.parse::<u16>().ok()?)))
        .filter(|(w, h)| *w > 0 && *h > 0)
        .ok_or_else(bad)?;

    let mut object = Object {
        kind,
        origin,
        width,
        depth,
        height_px: 0,
        walkable: false,
        variant: None,
        facing: None,
        porch: None,
        wall: None,
        door: None,
        seats: Vec::new(),
    };
    let mut height = None;
    let mut footing = None;
    let (mut door, mut front, mut link) = (None, None, None);

    for part in parts {
        // Book ch. 19 (destructuring tuples): bare words and `key=value` pairs
        // are told apart by `split_once`, then matched together.
        match part.split_once('=') {
            None => {
                let walkable = match part {
                    "solid" | "seat" => false,
                    "walk" => true,
                    _ => return Err(bad()),
                };
                if footing.replace(walkable).is_some() {
                    return Err(bad());
                }
            }
            Some(("h", v)) => height = Some(v.parse::<u16>().map_err(|_| bad())?),
            Some(("variant", v)) if !v.is_empty() => object.variant = Some(v.to_string()),
            Some(("facing", v)) => object.facing = Some(Facing::from_name(v).ok_or_else(bad)?),
            Some(("porch", v)) => object.porch = Some(v.parse::<u16>().map_err(|_| bad())?),
            Some(("wall", "w")) => object.wall = Some(WallSide::West),
            Some(("wall", "n")) => object.wall = Some(WallSide::North),
            Some(("door", v)) => door = Some(parse_pos(v).ok_or_else(bad)?),
            Some(("front", v)) => front = Some(parse_pos(v).ok_or_else(bad)?),
            Some(("to", v)) => {
                let (map, at) = v.split_once(':').ok_or_else(bad)?;
                let at = parse_pos(at).ok_or_else(bad)?;
                if map.is_empty() {
                    return Err(bad());
                }
                link = Some(Link {
                    map: map.to_string(),
                    at,
                });
            }
            Some(("seats", v)) => {
                for seat in v.split(';') {
                    let (at, facing) = seat.split_once(':').ok_or_else(bad)?;
                    object.seats.push(Seat {
                        at: parse_pos(at).ok_or_else(bad)?,
                        facing: Facing::from_name(facing).ok_or_else(bad)?,
                    });
                }
            }
            Some(_) => return Err(bad()),
        }
    }

    object.height_px = height.ok_or_else(bad)?;
    object.walkable = footing.ok_or_else(bad)?;
    // A door needs both its tile and the tile in front; a link needs a door.
    object.door = match (door, front, link) {
        (None, None, None) => None,
        (Some(at), Some(front), link) => Some(Door { at, front, link }),
        _ => return Err(bad()),
    };
    // The porch must be one of the footprint's rows.
    if let Some(row) = object.porch {
        let first = u32::from(origin.y);
        if !(first..first + u32::from(depth)).contains(&u32::from(row)) {
            return Err(bad());
        }
    }
    Ok(object)
}

/// Parses `"<x>,<y>"`.
fn parse_pos(s: &str) -> Option<TilePos> {
    let (x, y) = s.split_once(',')?;
    Some(TilePos {
        x: x.parse().ok()?,
        y: y.parse().ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    #[test]
    fn every_kind_name_round_trips() {
        for (kind, name) in KIND_NAMES {
            assert_eq!(ObjectKind::from_name(name), Some(kind));
            assert_eq!(kind.name(), name);
        }
        assert_eq!(ObjectKind::from_name("dragon"), None);
    }

    #[test]
    fn parse_a_building_line() {
        let o = parse_object_line(
            "building_study_room 8,8 5x5 h=168 solid porch=12 \
             door=10,12 front=10,13 to=study_room:1,6",
        )
        .unwrap();
        assert_eq!(o.kind, ObjectKind::BuildingStudyRoom);
        assert_eq!((o.origin, o.width, o.depth), (pos(8, 8), 5, 5));
        assert_eq!(o.height_px, 168);
        assert!(!o.walkable);
        assert_eq!(o.porch, Some(12));
        let door = o.door.unwrap();
        assert_eq!((door.at, door.front), (pos(10, 12), pos(10, 13)));
        assert_eq!(
            door.link,
            Some(Link {
                map: "study_room".to_string(),
                at: pos(1, 6)
            })
        );
    }

    #[test]
    fn parse_seats_and_wall() {
        let sofa =
            parse_object_line("sofa 0,3 1x2 h=40 seat facing=se seats=0,3:se;0,4:se").unwrap();
        assert_eq!(
            sofa.seats,
            [
                Seat {
                    at: pos(0, 3),
                    facing: Facing::Se
                },
                Seat {
                    at: pos(0, 4),
                    facing: Facing::Se
                }
            ]
        );
        let board = parse_object_line("blackboard 0,1 1x2 h=104 walk wall=w").unwrap();
        assert!(board.walkable);
        assert_eq!(board.wall, Some(WallSide::West));
    }

    #[test]
    fn bad_object_lines_are_errors() {
        for line in [
            "tree",
            "tree 1,1",
            "tree 1,1 1x1 solid",
            "tree 1,1 1x1 h=10",
            "tree 1,1 0x1 h=10 solid",
            "tree 1,1 1x1 h=10 solid walk",
            "tree 1,1 1x1 h=10 solid colour=red",
            "tree 1,1 1x1 h=10 solid door=1,1",
            "tree 1,1 1x1 h=10 solid to=plaza:1,1",
            "house_small 1,1 3x4 h=10 solid porch=9",
        ] {
            assert!(
                matches!(parse_object_line(line), Err(MapError::BadObjectLine { .. })),
                "{line}"
            );
        }
        assert_eq!(
            parse_object_line("dragon 1,1 1x1 h=10 solid"),
            Err(MapError::UnknownObjectKind {
                name: "dragon".to_string()
            })
        );
    }

    #[test]
    fn porch_row_does_not_block() {
        let house = parse_object_line("house_small 2,2 3x4 h=114 solid porch=5").unwrap();
        assert!(house.blocks(pos(2, 2)));
        assert!(house.blocks(pos(4, 4)));
        assert!(!house.blocks(pos(3, 5)), "the porch");
        assert!(!house.blocks(pos(5, 2)), "outside the footprint");
        assert_eq!(house.tiles().count(), 12);
    }
}
