//! Tile maps written as text: the floor, one character per tile, and an
//! object layer on top (buildings, trees, benches, furniture) with NPC
//! spots. The open plaza, the study room, the Duel Arena, the JVM island with
//! its arena, and the generic island with its arena (for every other island)
//! are built in.
//!
//! A map file has up to three sections: a `legend` that gives each symbol a
//! floor type, the `map` itself, one line per row, and an optional list of
//! `objects`. The format is in `docs/adr/009-text-map-format.md` and
//! `docs/adr/019-map-object-layer.md`.

mod object;

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

pub use object::{
    ArenaFlag, Door, Facing, Link, Npc, NpcFacing, NpcRole, Object, ObjectKind, Seat, WallSide,
};

/// A tile's column (`x`) and row (`y`), counted from the top-left corner.
///
/// Book ch. 5 (structs): a plain struct with named fields. `Copy` lets it be
/// passed around by value, like a number. Serde turns it into
/// `{"x":3,"y":4}` on the wire.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TilePos {
    pub x: u16,
    pub y: u16,
}

/// What a tile is. Drawing (colours, detail) is the client's job; the map
/// only says what is where.
///
/// The maps only use floors (`Grass` to `Sand`, `Soil` and `Stone`). The other
/// tiles are the looks of the M1 top-down renderer, which the isometric
/// client no longer draws; objects took their place (ADR 019).
// Book ch. 6 (enums): each kind of tile is one variant, and every `match` on
// a `Tile` must handle all of them, so adding a variant makes the compiler
// point at every place that needs updating.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tile {
    Grass,
    Flowers,
    Path,
    Cobble,
    Water,
    /// Wooden planks: the dock, and the study room's floor.
    Planks,
    Sand,
    /// Field soil with furrows (spec 11), for the fields of later regions.
    Soil,
    /// Stone slabs: the boss arena's floor (M4).
    Stone,
    Wall,
    Roof,
    Door,
    ArenaGate,
    Bench,
    /// The notice board.
    Board,
    Tree,
    Lamp,
}

impl Tile {
    /// Whether a player can stand on this tile, before objects are added.
    pub fn walkable(&self) -> bool {
        // Book ch. 19 (pattern syntax): `|` joins several patterns into one
        // arm.
        match self {
            Tile::Grass
            | Tile::Flowers
            | Tile::Path
            | Tile::Cobble
            | Tile::Planks
            | Tile::Sand
            | Tile::Soil
            | Tile::Stone => true,
            Tile::Water
            | Tile::Wall
            | Tile::Roof
            | Tile::Door
            | Tile::ArenaGate
            | Tile::Bench
            | Tile::Board
            | Tile::Tree
            | Tile::Lamp => false,
        }
    }

    /// The tile for a legend name, such as `"cobble"` or `"arena_gate"`.
    fn from_name(name: &str) -> Option<Tile> {
        let tile = match name {
            "grass" => Tile::Grass,
            "flowers" => Tile::Flowers,
            "path" => Tile::Path,
            "cobble" => Tile::Cobble,
            "water" => Tile::Water,
            "planks" => Tile::Planks,
            "sand" => Tile::Sand,
            "soil" => Tile::Soil,
            "stone" => Tile::Stone,
            "wall" => Tile::Wall,
            "roof" => Tile::Roof,
            "door" => Tile::Door,
            "arena_gate" => Tile::ArenaGate,
            "bench" => Tile::Bench,
            "board" => Tile::Board,
            "tree" => Tile::Tree,
            "lamp" => Tile::Lamp,
            _ => return None,
        };
        Some(tile)
    }
}

/// A rectangular grid of floor tiles, the objects standing on it, and at
/// most one spawn tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    width: u16,
    height: u16,
    /// Row by row: the tile at `(x, y)` is at index `y * width + x`.
    tiles: Vec<Tile>,
    /// The pathfinding grid, indexed like `tiles`: `true` where nobody can
    /// stand, because of the floor or an object's footprint. Built once at
    /// load, so A* and the server only ever read it.
    blocked: Vec<bool>,
    objects: Vec<Object>,
    /// The NPC spots, in file order. They do not block.
    npcs: Vec<Npc>,
    /// Where new players appear. Only top-level maps have one; interiors
    /// are entered through a door.
    spawn: Option<TilePos>,
}

/// Why [`Map::parse`] rejected a map.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapError {
    /// The text has no `legend` line before the map.
    NoLegendSection,
    /// The text has no `map` line after the legend.
    NoMapSection,
    /// A legend line is not `<symbol> <tile> [spawn]`.
    BadLegendLine { line: String },
    /// A legend line names a tile type that does not exist.
    UnknownTile { name: String },
    /// Two legend lines use the same symbol.
    DuplicateSymbol { symbol: char },
    /// The map section has no rows.
    EmptyMap,
    /// The map is wider or taller than a `u16` can count.
    TooLarge,
    /// A row's length differs from the first row's.
    RaggedRow {
        row: usize,
        len: usize,
        expected: usize,
    },
    /// A map character is not in the legend.
    UnknownSymbol { symbol: char, at: TilePos },
    /// More than one tile is marked `spawn`.
    SeveralSpawns,
    /// The spawn tile is covered by an object that blocks it.
    SpawnBlocked { at: TilePos },
    /// A line of the `objects` section is not in the object format.
    BadObjectLine { line: String },
    /// An object line names a kind that does not exist.
    UnknownObjectKind { name: String },
    /// Part of an object's footprint is off the map.
    FootprintOutsideMap { kind: ObjectKind, origin: TilePos },
    /// Two objects that block their tiles share a tile.
    OverlappingSolids {
        first: ObjectKind,
        second: ObjectKind,
        at: TilePos,
    },
    /// A seat tile is not on its object's footprint.
    SeatOutsideFootprint { kind: ObjectKind, at: TilePos },
    /// A door tile is not on its object's footprint.
    DoorOutsideFootprint { kind: ObjectKind, door: TilePos },
    /// The tile in front of a door is not right beside it, outside the
    /// footprint (so the door is not on the footprint's edge).
    DoorFrontNotBeside { door: TilePos, front: TilePos },
    /// Nobody can stand on a door tile.
    DoorBlocked { door: TilePos },
    /// Nobody can stand on the tile in front of a door.
    DoorFrontBlocked { door: TilePos, front: TilePos },
    /// A sailing point's front tile is not right beside its footprint.
    SailingFrontNotBeside { kind: ObjectKind, front: TilePos },
    /// Nobody can stand on a sailing point's front tile.
    SailingFrontBlocked { front: TilePos },
    /// An NPC spot is on an object's footprint.
    NpcInsideFootprint { kind: ObjectKind, at: TilePos },
    /// Nobody can stand on an NPC spot.
    NpcBlocked { at: TilePos },
    /// Nobody can stand on the tile in front of an NPC, where a click on it
    /// walks to.
    NpcFrontBlocked { at: TilePos },
    /// Two NPC spots share a tile.
    NpcsShareTile { at: TilePos },
    /// A map with an arena flag needs exactly one `fight` floor mark and
    /// one `boss` dais.
    ArenaMarks {
        fight_marks: usize,
        boss_daises: usize,
    },
    /// Nobody can stand on the fight mark, so the fight could not start.
    FightMarkBlocked { at: TilePos },
}

/// One legend entry: the tile a symbol stands for, and whether it is spawn.
#[derive(Debug, Clone, Copy)]
struct Entry {
    tile: Tile,
    spawn: bool,
}

impl Map {
    /// Parses a map file. See the module docs for the format.
    // Book ch. 9 (Result): every way the text can be wrong is a `MapError`
    // variant, returned as `Err`; the caller decides what to do with it.
    pub fn parse(text: &str) -> Result<Map, MapError> {
        let mut lines = text.lines();

        // Comments and blank lines may come before `legend`.
        loop {
            // Trailing spaces after a section name are ignored, so an
            // editor that leaves them does not break the file.
            match lines.next().map(str::trim_end) {
                Some("legend") => break,
                Some(line) if is_comment(line) => continue,
                _ => return Err(MapError::NoLegendSection),
            }
        }

        let mut legend: HashMap<char, Entry> = HashMap::new();
        loop {
            let Some(line) = lines.next() else {
                return Err(MapError::NoMapSection);
            };
            if line.trim_end() == "map" {
                break;
            }
            if is_comment(line) {
                continue;
            }
            // Book ch. 9 (the ? operator): `parse_legend_line` returns a
            // `Result`; `?` hands an error straight back to our caller.
            let (symbol, entry) = parse_legend_line(line)?;
            if legend.insert(symbol, entry).is_some() {
                return Err(MapError::DuplicateSymbol { symbol });
            }
        }

        // The grid runs until an `objects` line or the end of the file.
        // Book ch. 13 (iterators): `by_ref` borrows the iterator, so
        // `take_while` stops at `objects` and `lines` goes on after it.
        let rows: Vec<&str> = lines
            .by_ref()
            .take_while(|line| line.trim_end() != "objects")
            .collect();
        // Blank or whitespace-only lines at the end of the grid are not rows.
        let rows = match rows.iter().rposition(|r| !r.trim().is_empty()) {
            Some(last) => &rows[..=last],
            None => return Err(MapError::EmptyMap),
        };

        let mut objects = Vec::new();
        let mut npcs = Vec::new();
        for line in lines {
            if is_comment(line) {
                continue;
            }
            if line.split_whitespace().next() == Some("npc") {
                npcs.push(object::parse_npc_line(line)?);
            } else {
                objects.push(object::parse_object_line(line)?);
            }
        }

        let expected = rows[0].chars().count();
        let width = u16::try_from(expected).map_err(|_| MapError::TooLarge)?;
        let height = u16::try_from(rows.len()).map_err(|_| MapError::TooLarge)?;

        let mut tiles = Vec::with_capacity(expected * rows.len());
        let mut spawn = None;
        // Book ch. 13 (iterators): `enumerate` pairs each row with its index.
        for (y, row) in rows.iter().enumerate() {
            let len = row.chars().count();
            if len != expected {
                return Err(MapError::RaggedRow {
                    row: y,
                    len,
                    expected,
                });
            }
            for (x, symbol) in row.chars().enumerate() {
                // Both fit in a u16: they are below `width` and `height`.
                let at = TilePos {
                    x: x as u16,
                    y: y as u16,
                };
                let entry = legend
                    .get(&symbol)
                    .ok_or(MapError::UnknownSymbol { symbol, at })?;
                if entry.spawn {
                    if spawn.is_some() {
                        return Err(MapError::SeveralSpawns);
                    }
                    spawn = Some(at);
                }
                tiles.push(entry.tile);
            }
        }

        let blocked = tiles.iter().map(|t| !t.walkable()).collect();
        let mut map = Map {
            width,
            height,
            tiles,
            blocked,
            objects: Vec::new(),
            npcs: Vec::new(),
            spawn,
        };
        map.add_objects(objects)?;
        map.check_arena()?;
        map.add_npcs(npcs)?;
        if let Some(at) = map.spawn
            && !map.is_walkable(at)
        {
            return Err(MapError::SpawnBlocked { at });
        }
        Ok(map)
    }

    /// Checks the objects against the floor and each other, marks the
    /// tiles they block, and keeps them.
    fn add_objects(&mut self, objects: Vec<Object>) -> Result<(), MapError> {
        // Book ch. 8 (vectors): which blocking object stands on each tile,
        // by its index in `objects`; a second one on the same tile is an
        // overlap.
        let mut owner: Vec<Option<usize>> = vec![None; self.tiles.len()];
        for (i, o) in objects.iter().enumerate() {
            let far_x = u32::from(o.origin.x) + u32::from(o.width);
            let far_y = u32::from(o.origin.y) + u32::from(o.depth);
            if far_x > u32::from(self.width) || far_y > u32::from(self.height) {
                return Err(MapError::FootprintOutsideMap {
                    kind: o.kind,
                    origin: o.origin,
                });
            }
            if let Some(seat) = o.seats.iter().find(|s| !o.covers(s.at)) {
                return Err(MapError::SeatOutsideFootprint {
                    kind: o.kind,
                    at: seat.at,
                });
            }
            if o.walkable {
                continue;
            }
            for p in o.tiles() {
                let index = self.index(p);
                if let Some(first) = owner[index] {
                    return Err(MapError::OverlappingSolids {
                        first: objects[first].kind,
                        second: o.kind,
                        at: p,
                    });
                }
                owner[index] = Some(i);
                if o.blocks(p) {
                    self.blocked[index] = true;
                }
            }
        }

        // Doors last: whether a tile is walkable depends on every object.
        for o in &objects {
            let Some(door) = &o.door else { continue };
            if !o.covers(door.at) {
                return Err(MapError::DoorOutsideFootprint {
                    kind: o.kind,
                    door: door.at,
                });
            }
            let dx = i32::from(door.front.x) - i32::from(door.at.x);
            let dy = i32::from(door.front.y) - i32::from(door.at.y);
            if dx.abs() + dy.abs() != 1 || o.covers(door.front) {
                return Err(MapError::DoorFrontNotBeside {
                    door: door.at,
                    front: door.front,
                });
            }
            if !self.is_walkable(door.at) {
                return Err(MapError::DoorBlocked { door: door.at });
            }
            if !self.is_walkable(door.front) {
                return Err(MapError::DoorFrontBlocked {
                    door: door.at,
                    front: door.front,
                });
            }
        }

        // Sailing points: the front is beside the footprint and walkable.
        for o in &objects {
            let Some(front) = o.sailing_front else {
                continue;
            };
            if !beside(o, front) {
                return Err(MapError::SailingFrontNotBeside {
                    kind: o.kind,
                    front,
                });
            }
            if !self.is_walkable(front) {
                return Err(MapError::SailingFrontBlocked { front });
            }
        }
        self.objects = objects;
        Ok(())
    }

    /// An arena (a map with an arena flag) has exactly one fight mark,
    /// which a player can stand on, and exactly one boss dais.
    fn check_arena(&self) -> Result<(), MapError> {
        let count = |flag| self.objects.iter().filter(|o| o.flag == Some(flag)).count();
        let (fight_marks, boss_daises) = (count(ArenaFlag::Fight), count(ArenaFlag::Boss));
        if fight_marks + boss_daises == 0 {
            return Ok(());
        }
        if (fight_marks, boss_daises) != (1, 1) {
            return Err(MapError::ArenaMarks {
                fight_marks,
                boss_daises,
            });
        }
        if let Some(at) = self.fight_mark()
            && !self.is_walkable(at)
        {
            return Err(MapError::FightMarkBlocked { at });
        }
        Ok(())
    }

    /// Checks the NPC spots against the objects, and keeps them. A spot is
    /// on a tile a player can stand on, outside every footprint, with a
    /// walkable front tile, and on its own tile.
    fn add_npcs(&mut self, npcs: Vec<Npc>) -> Result<(), MapError> {
        for (i, npc) in npcs.iter().enumerate() {
            let at = npc.at;
            if let Some(o) = self.objects.iter().find(|o| o.covers(at)) {
                return Err(MapError::NpcInsideFootprint { kind: o.kind, at });
            }
            if !self.is_walkable(at) {
                return Err(MapError::NpcBlocked { at });
            }
            if !npc.front().is_some_and(|front| self.is_walkable(front)) {
                return Err(MapError::NpcFrontBlocked { at });
            }
            if npcs[..i].iter().any(|other| other.at == at) {
                return Err(MapError::NpcsShareTile { at });
            }
        }
        self.npcs = npcs;
        Ok(())
    }

    /// The index of `p` in `tiles` and `blocked`. `p` must be on the map.
    fn index(&self, p: TilePos) -> usize {
        usize::from(p.y) * usize::from(self.width) + usize::from(p.x)
    }

    /// The floor tile at `p`, or `None` outside the map.
    pub fn tile(&self, p: TilePos) -> Option<Tile> {
        if p.x >= self.width || p.y >= self.height {
            return None;
        }
        // Book ch. 8 (vectors): the grid is one flat `Vec`, row after row.
        // `get` returns `None` instead of panicking on a bad index; the check
        // above already rules that out, but a map must never crash the server.
        self.tiles.get(self.index(p)).copied()
    }

    /// Whether a player can stand at `p`: a walkable floor that no object
    /// blocks. Outside the map is never walkable.
    pub fn is_walkable(&self, p: TilePos) -> bool {
        if p.x >= self.width || p.y >= self.height {
            return false;
        }
        self.blocked.get(self.index(p)) == Some(&false)
    }

    /// Width in tiles.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Height in tiles.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Where new players appear, if this is a top-level map. Interiors
    /// have none: players arrive through a door.
    pub fn spawn(&self) -> Option<TilePos> {
        self.spawn
    }

    /// The objects, in file order.
    pub fn objects(&self) -> &[Object] {
        &self.objects
    }

    /// The seat on tile `p`, if some object has one there.
    // Book ch. 13 (iterators): `flat_map` walks every seat of every object
    // as one sequence, and `find` stops at the first one on `p`.
    pub fn seat_at(&self, p: TilePos) -> Option<Seat> {
        self.objects
            .iter()
            .flat_map(|o| o.seats.iter())
            .find(|seat| seat.at == p)
            .copied()
    }

    /// The door on tile `p`, if some object has one there.
    pub fn door_at(&self, p: TilePos) -> Option<&Door> {
        self.objects
            .iter()
            .filter_map(|o| o.door.as_ref())
            .find(|door| door.at == p)
    }

    /// The sailing point whose front tile is `p` (the island's boat), if
    /// any. Standing there lets a player sail; it is not a door.
    pub fn sailing_point_at(&self, p: TilePos) -> Option<&Object> {
        self.objects.iter().find(|o| o.sailing_front == Some(p))
    }

    /// The NPC spots, in file order.
    pub fn npcs(&self) -> &[Npc] {
        &self.npcs
    }

    /// The master spots, in file order: the k-th hosts the island's k-th
    /// master in content order.
    // Book ch. 8 (vectors): `collect` gathers the borrowed spots into a new
    // `Vec`; the order of `npcs` is kept, which is what gives each master
    // its spot.
    pub fn master_spots(&self) -> Vec<&Npc> {
        self.npcs
            .iter()
            .filter(|npc| npc.role == NpcRole::Master)
            .collect()
    }

    /// The tile of the arena's fight mark, where stepping starts the boss.
    pub fn fight_mark(&self) -> Option<TilePos> {
        self.objects
            .iter()
            .find(|o| o.flag == Some(ArenaFlag::Fight))
            .map(|o| o.origin)
    }

    /// The arena's boss dais, where the island's next boss stands.
    pub fn boss_dais(&self) -> Option<&Object> {
        self.objects
            .iter()
            .find(|o| o.flag == Some(ArenaFlag::Boss))
    }

    /// A copy of this map with some floor tiles swapped for others, for a
    /// renderer that shows objects as tiles. What is walkable stays exactly
    /// as on this map. Positions off the map are ignored.
    pub fn with_tiles(&self, swaps: impl IntoIterator<Item = (TilePos, Tile)>) -> Map {
        let mut copy = self.clone();
        for (p, tile) in swaps {
            if p.x < self.width && p.y < self.height {
                let index = self.index(p);
                copy.tiles[index] = tile;
            }
        }
        copy
    }
}

/// Whether `p` is just outside `o`'s footprint, sharing a side with it.
fn beside(o: &Object, p: TilePos) -> bool {
    let (x, y) = (i32::from(p.x), i32::from(p.y));
    let neighbours = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
    !o.covers(p)
        && neighbours.iter().any(|&(nx, ny)| {
            // Book ch. 9 (Result): `try_from` gives `Err` for -1, so a
            // neighbour off the grid's top or left edge does not count.
            match (u16::try_from(nx), u16::try_from(ny)) {
                (Ok(x), Ok(y)) => o.covers(TilePos { x, y }),
                _ => false,
            }
        })
}

/// Comments (`#`) and blank lines, allowed outside the grid.
fn is_comment(line: &str) -> bool {
    line.starts_with('#') || line.trim().is_empty()
}

/// Parses `<symbol> <tile>` or `<symbol> <tile> spawn`.
fn parse_legend_line(line: &str) -> Result<(char, Entry), MapError> {
    let bad = || MapError::BadLegendLine {
        line: line.to_string(),
    };
    let mut parts = line.split_whitespace();
    let symbol = parts.next().ok_or_else(bad)?;
    let mut chars = symbol.chars();
    let (Some(symbol), None) = (chars.next(), chars.next()) else {
        return Err(bad());
    };
    let name = parts.next().ok_or_else(bad)?;
    let tile = Tile::from_name(name).ok_or_else(|| MapError::UnknownTile {
        name: name.to_string(),
    })?;
    let spawn = match parts.next() {
        None => false,
        Some("spawn") => true,
        Some(_) => return Err(bad()),
    };
    if parts.next().is_some() {
        return Err(bad());
    }
    Ok((symbol, Entry { tile, spawn }))
}

// Book ch. 10 (traits): `Display` gives each error a readable message, and
// with it `std::error::Error` needs no methods of its own.
impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MapError::NoLegendSection => write!(f, "no `legend` line"),
            MapError::NoMapSection => write!(f, "no `map` line after the legend"),
            MapError::BadLegendLine { line } => write!(f, "bad legend line: {line:?}"),
            MapError::UnknownTile { name } => write!(f, "unknown tile type {name:?}"),
            MapError::DuplicateSymbol { symbol } => {
                write!(f, "symbol {symbol:?} is in the legend twice")
            }
            MapError::EmptyMap => write!(f, "the map has no rows"),
            MapError::TooLarge => write!(f, "the map is too large"),
            MapError::RaggedRow { row, len, expected } => {
                write!(f, "row {row} has {len} tiles, expected {expected}")
            }
            MapError::UnknownSymbol { symbol, at } => {
                write!(f, "symbol {symbol:?} at {} is not in the legend", xy(*at))
            }
            MapError::SeveralSpawns => write!(f, "more than one tile is marked spawn"),
            MapError::SpawnBlocked { at } => {
                write!(f, "an object blocks the spawn tile {}", xy(*at))
            }
            MapError::BadObjectLine { line } => write!(f, "bad object line: {line:?}"),
            MapError::UnknownObjectKind { name } => write!(f, "unknown object kind {name:?}"),
            MapError::FootprintOutsideMap { kind, origin } => {
                write!(f, "{kind} at {} does not fit on the map", xy(*origin))
            }
            MapError::OverlappingSolids { first, second, at } => {
                write!(f, "{first} and {second} both stand on {}", xy(*at))
            }
            MapError::SeatOutsideFootprint { kind, at } => {
                write!(f, "seat {} is not on the {kind}", xy(*at))
            }
            MapError::DoorOutsideFootprint { kind, door } => {
                write!(f, "door {} is not on the {kind}", xy(*door))
            }
            MapError::DoorFrontNotBeside { door, front } => write!(
                f,
                "the front {} of door {} is not beside it, outside the footprint",
                xy(*front),
                xy(*door)
            ),
            MapError::DoorBlocked { door } => {
                write!(f, "nobody can stand on door {}", xy(*door))
            }
            MapError::DoorFrontBlocked { door, front } => write!(
                f,
                "nobody can stand on {}, in front of door {}",
                xy(*front),
                xy(*door)
            ),
            MapError::SailingFrontNotBeside { kind, front } => write!(
                f,
                "the sailing front {} is not beside the {kind}",
                xy(*front)
            ),
            MapError::SailingFrontBlocked { front } => {
                write!(f, "nobody can stand on the sailing front {}", xy(*front))
            }
            MapError::NpcInsideFootprint { kind, at } => {
                write!(f, "npc spot {} is on the {kind}", xy(*at))
            }
            MapError::NpcBlocked { at } => {
                write!(f, "nobody can stand on npc spot {}", xy(*at))
            }
            MapError::NpcFrontBlocked { at } => {
                write!(f, "nobody can stand in front of npc spot {}", xy(*at))
            }
            MapError::NpcsShareTile { at } => write!(f, "two npc spots on {}", xy(*at)),
            MapError::ArenaMarks {
                fight_marks,
                boss_daises,
            } => write!(
                f,
                "an arena needs one fight mark and one boss dais, \
                 found {fight_marks} and {boss_daises}"
            ),
            MapError::FightMarkBlocked { at } => {
                write!(f, "nobody can stand on the fight mark {}", xy(*at))
            }
        }
    }
}

impl std::error::Error for MapError {}

/// `(x, y)`, for error messages.
fn xy(p: TilePos) -> String {
    format!("({}, {})", p.x, p.y)
}

/// Every map of the game, by id, checked together: the door links between
/// them point at maps that exist and at tiles a player can stand on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MapSet {
    // Book ch. 8 (HashMap): maps are looked up by id, the name a door link
    // uses (`to=study_room:1,6`).
    maps: HashMap<String, Map>,
}

/// Why [`MapSet::load`] rejected a set of maps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// One map file is wrong on its own.
    Map { id: String, error: MapError },
    /// Two maps have the same id.
    DuplicateId { id: String },
    /// A door leads to a map that is not in the set.
    UnknownLink {
        from: String,
        door: TilePos,
        to: String,
    },
    /// A door leads to a tile nobody can stand on.
    LinkTargetBlocked {
        from: String,
        door: TilePos,
        to: String,
        at: TilePos,
    },
    /// A map has no spawn and no door leads into it, so nobody could ever
    /// get there.
    NoWayIn { id: String },
    /// A map with a spawn, other than the plaza (an island), has no
    /// sailing point, so nobody could ever leave it.
    NoSailingPoint { id: String },
}

impl MapSet {
    /// Parses every `(id, text)` pair and checks the links between them.
    pub fn load<'a>(
        files: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<MapSet, LoadError> {
        let mut maps = HashMap::new();
        for (id, text) in files {
            // Book ch. 9 (map_err): wraps the `MapError` with the map's id,
            // so the message says which file is wrong.
            let map = Map::parse(text).map_err(|error| LoadError::Map {
                id: id.to_string(),
                error,
            })?;
            if maps.insert(id.to_string(), map).is_some() {
                return Err(LoadError::DuplicateId { id: id.to_string() });
            }
        }
        let set = MapSet { maps };
        set.check_links()?;
        Ok(set)
    }

    /// Every door link points at an existing map and a walkable tile,
    /// every map without a spawn has a door leading in, and every map with
    /// a spawn other than the plaza has a sailing point to leave by. A door
    /// without a link (the island's study room in M4) is closed, which is
    /// allowed.
    // Book ch. 9 (error handling): each broken rule is its own `LoadError`
    // variant, so a test (or the panic in `maps()`) says exactly which.
    fn check_links(&self) -> Result<(), LoadError> {
        let mut entered: Vec<&str> = Vec::new();
        for (from, map) in &self.maps {
            for door in map.objects().iter().filter_map(|o| o.door.as_ref()) {
                let Some(link) = &door.link else { continue };
                let Some(target) = self.maps.get(&link.map) else {
                    return Err(LoadError::UnknownLink {
                        from: from.clone(),
                        door: door.at,
                        to: link.map.clone(),
                    });
                };
                if !target.is_walkable(link.at) {
                    return Err(LoadError::LinkTargetBlocked {
                        from: from.clone(),
                        door: door.at,
                        to: link.map.clone(),
                        at: link.at,
                    });
                }
                entered.push(&link.map);
            }
        }
        for (id, map) in &self.maps {
            let shut = NOT_OPEN_YET.contains(&id.as_str());
            if map.spawn().is_none() && !entered.contains(&id.as_str()) && !shut {
                return Err(LoadError::NoWayIn { id: id.clone() });
            }
            let sails = map.objects().iter().any(|o| o.sailing_front.is_some());
            if map.spawn().is_some() && id != PLAZA && !sails {
                return Err(LoadError::NoSailingPoint { id: id.clone() });
            }
        }
        Ok(())
    }

    /// The map with this id.
    pub fn get(&self, id: &str) -> Option<&Map> {
        self.maps.get(id)
    }
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoadError::Map { id, error } => write!(f, "map {id:?}: {error}"),
            LoadError::DuplicateId { id } => write!(f, "two maps are called {id:?}"),
            LoadError::UnknownLink { from, door, to } => write!(
                f,
                "map {from:?}: door {} leads to {to:?}, which does not exist",
                xy(*door)
            ),
            LoadError::LinkTargetBlocked { from, door, to, at } => write!(
                f,
                "map {from:?}: door {} leads to {} on {to:?}, where nobody can stand",
                xy(*door),
                xy(*at)
            ),
            LoadError::NoWayIn { id } => {
                write!(f, "map {id:?} has no spawn and no door leads into it")
            }
            LoadError::NoSailingPoint { id } => {
                write!(f, "map {id:?} has a spawn but no sailing point")
            }
        }
    }
}

impl std::error::Error for LoadError {}

/// The id of the lobby plaza, where every player spawns.
pub const PLAZA: &str = "plaza";
/// The id of the study room, the interior behind the Rust Academy's door.
pub const STUDY_ROOM: &str = "study_room";
/// The id of the Duel Arena, the interior of the plaza's arena building
/// (M6).
pub const DUEL_ARENA: &str = "duel_arena";
/// Interiors the server has ready but no door leads into yet, so the rule
/// that every interior needs a way in skips them. The Duel Arena waits for
/// the client half of M6 Task 11, which links the plaza's arena door to it
/// and empties this list.
const NOT_OPEN_YET: [&str; 1] = [DUEL_ARENA];
/// The id of the Java track's first island, JVM (spec 6.3).
pub const ISLAND_JVM: &str = "island_jvm";
/// The id of the JVM island's boss arena, behind its arena door.
pub const ARENA_JVM: &str = "arena_jvm";
/// The id of the generic island (M4 Task 17): every island without a map
/// of its own is played on it, tinted by its track's biome.
pub const ISLAND_GENERIC: &str = "island_generic";
/// The id of the generic island's boss arena, behind its arena door.
pub const ARENA_GENERIC: &str = "arena_generic";

/// Every map of the game, built into the binary and loaded the first time
/// this is called.
pub fn maps() -> &'static MapSet {
    // Book ch. 16 (shared state): `OnceLock` runs the closure once, even if
    // several threads call `maps()` at the same time, and hands every caller
    // a reference to the same `MapSet`. That is why the result can be
    // `&'static`: the maps live as long as the program.
    static MAPS: OnceLock<MapSet> = OnceLock::new();
    MAPS.get_or_init(|| {
        // `include_str!` reads the files at compile time. A broken map is a
        // bug in this repository, caught by the tests, so `expect` is right.
        MapSet::load([
            (PLAZA, include_str!("../maps/plaza.map")),
            (STUDY_ROOM, include_str!("../maps/study_room.map")),
            (DUEL_ARENA, include_str!("../maps/duel_arena.map")),
            (ISLAND_JVM, include_str!("../maps/island_jvm.map")),
            (ARENA_JVM, include_str!("../maps/arena_jvm.map")),
            (ISLAND_GENERIC, include_str!("../maps/island_generic.map")),
            (ARENA_GENERIC, include_str!("../maps/arena_generic.map")),
        ])
        .unwrap_or_else(|e| panic!("the built-in maps are invalid: {e}"))
    })
}

/// The lobby plaza, where every player spawns (spec 6.2).
pub fn plaza() -> &'static Map {
    maps()
        .get(PLAZA)
        .expect("the plaza is in the built-in maps")
}

/// Where a player appears on `map` when nothing says otherwise: its spawn,
/// or, on a map without one (an interior, entered through a door's link),
/// the first walkable tile, row by row. It never panics: a map with no
/// walkable tile at all gives (0, 0), which the server's checks then treat
/// like any other tile nobody can stand on.
pub fn spawn_of(map: &Map) -> TilePos {
    // Book ch. 6 (`Option`): `or_else` runs the search only when there is
    // no spawn, and `unwrap_or` gives the last fallback without a panic.
    map.spawn()
        .or_else(|| {
            (0..map.height())
                .flat_map(|y| (0..map.width()).map(move |x| TilePos { x, y }))
                .find(|&p| map.is_walkable(p))
        })
        .unwrap_or(TilePos { x: 0, y: 0 })
}

#[cfg(test)]
mod tests;
