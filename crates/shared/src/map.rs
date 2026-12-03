//! Tile maps written as text, one character per tile, and the lobby plaza.
//!
//! A map file has two sections: a `legend` that gives each symbol a tile
//! type, then the `map` itself, one line per row. The format and why it is
//! text are in `docs/adr/009-text-map-format.md`.

use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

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
    Dock,
    Wall,
    Roof,
    /// A study-room door. Decoration only in M1.
    Door,
    /// The Duel Arena entrance. Decoration only in M1.
    ArenaGate,
    Bench,
    /// The notice board.
    Board,
    Tree,
    Lamp,
}

impl Tile {
    /// Whether a player can stand on this tile.
    pub fn walkable(&self) -> bool {
        // Book ch. 6 (match): `|` joins several patterns into one arm.
        match self {
            Tile::Grass | Tile::Flowers | Tile::Path | Tile::Cobble | Tile::Dock => true,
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
            "dock" => Tile::Dock,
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

/// A rectangular grid of tiles with one spawn tile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Map {
    width: u16,
    height: u16,
    /// Row by row: the tile at `(x, y)` is at index `y * width + x`.
    tiles: Vec<Tile>,
    spawn: TilePos,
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
    /// No tile is marked `spawn`.
    NoSpawn,
    /// More than one tile is marked `spawn`.
    SeveralSpawns,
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
                Some(line) if line.starts_with('#') || line.trim().is_empty() => continue,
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
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            // Book ch. 9 (the ? operator): `parse_legend_line` returns a
            // `Result`; `?` hands an error straight back to our caller.
            let (symbol, entry) = parse_legend_line(line)?;
            if legend.insert(symbol, entry).is_some() {
                return Err(MapError::DuplicateSymbol { symbol });
            }
        }

        // Blank or whitespace-only lines at the end of the file are not rows.
        let rows: Vec<&str> = lines.collect();
        let rows = match rows.iter().rposition(|r| !r.trim().is_empty()) {
            Some(last) => &rows[..=last],
            None => return Err(MapError::EmptyMap),
        };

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

        Ok(Map {
            width,
            height,
            tiles,
            spawn: spawn.ok_or(MapError::NoSpawn)?,
        })
    }

    /// The tile at `p`, or `None` outside the map.
    pub fn tile(&self, p: TilePos) -> Option<Tile> {
        if p.x >= self.width || p.y >= self.height {
            return None;
        }
        // Book ch. 8 (vectors): the grid is one flat `Vec`, row after row.
        // `get` returns `None` instead of panicking on a bad index; the check
        // above already rules that out, but a map must never crash the server.
        let index = usize::from(p.y) * usize::from(self.width) + usize::from(p.x);
        self.tiles.get(index).copied()
    }

    /// Whether a player can stand at `p`. Outside the map is never walkable.
    pub fn is_walkable(&self, p: TilePos) -> bool {
        // Book ch. 6 (Option): `is_some_and` is true only for `Some` with a
        // walkable tile.
        self.tile(p).is_some_and(|t| t.walkable())
    }

    /// Width in tiles.
    pub fn width(&self) -> u16 {
        self.width
    }

    /// Height in tiles.
    pub fn height(&self) -> u16 {
        self.height
    }

    /// Where new players appear.
    pub fn spawn(&self) -> TilePos {
        self.spawn
    }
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
                write!(
                    f,
                    "symbol {symbol:?} at ({}, {}) is not in the legend",
                    at.x, at.y
                )
            }
            MapError::NoSpawn => write!(f, "no tile is marked spawn"),
            MapError::SeveralSpawns => write!(f, "more than one tile is marked spawn"),
        }
    }
}

impl std::error::Error for MapError {}

/// The lobby plaza, where every player spawns (spec 6.2).
///
/// The map text is built into the binary, and parsed the first time this is
/// called.
pub fn plaza() -> &'static Map {
    // Book ch. 16 (shared state): `OnceLock` runs the closure once, even if
    // several threads call `plaza()` at the same time, and hands every caller
    // a reference to the same `Map`. That is why the result can be
    // `&'static`: the map lives as long as the program.
    static PLAZA: OnceLock<Map> = OnceLock::new();
    PLAZA.get_or_init(|| {
        // `include_str!` reads the file at compile time. A broken plaza is a
        // bug in this repository, caught by the tests, so `expect` is right.
        Map::parse(include_str!("../maps/plaza.map")).expect("maps/plaza.map is valid")
    })
}

#[cfg(test)]
mod tests {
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

    fn pos(x: u16, y: u16) -> TilePos {
        TilePos { x, y }
    }

    #[test]
    fn parse_small_map() {
        let map = Map::parse(SMALL).unwrap();
        assert_eq!((map.width(), map.height()), (3, 2));
        assert_eq!(map.spawn(), pos(1, 0));
        assert_eq!(map.tile(pos(0, 0)), Some(Tile::Grass));
        assert_eq!(map.tile(pos(1, 0)), Some(Tile::Cobble));
        assert_eq!(map.tile(pos(2, 0)), Some(Tile::Wall));
        assert_eq!(map.tile(pos(0, 1)), Some(Tile::Wall));
        assert_eq!(map.tile(pos(3, 0)), None);
        assert_eq!(map.tile(pos(0, 2)), None);
        assert!(map.is_walkable(pos(0, 0)));
        assert!(!map.is_walkable(pos(2, 0)));
        assert!(!map.is_walkable(pos(9, 9)));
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

    #[test]
    fn spawn_must_appear_once() {
        let none = SMALL.replace(".@W", "..W");
        assert_eq!(Map::parse(&none), Err(MapError::NoSpawn));
        let two = SMALL.replace("W..", "W.@");
        assert_eq!(Map::parse(&two), Err(MapError::SeveralSpawns));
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
            (Tile::Dock, true),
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
                | Tile::Dock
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
    }

    #[test]
    fn plaza_spawn_is_walkable() {
        let map = plaza();
        assert!(map.is_walkable(map.spawn()));
    }

    #[test]
    fn plaza_is_about_40_by_30() {
        let map = plaza();
        assert_eq!((map.width(), map.height()), (40, 30));
    }

    /// Every walkable tile can be reached from spawn, walking one tile up,
    /// down, left or right at a time.
    #[test]
    fn plaza_is_connected() {
        let map = plaza();
        let (w, h) = (usize::from(map.width()), usize::from(map.height()));
        let mut seen = vec![false; w * h];
        let mut todo = vec![map.spawn()];
        seen[usize::from(map.spawn().y) * w + usize::from(map.spawn().x)] = true;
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
                    "walkable tile {p:?} can't be reached from spawn"
                );
            }
        }
    }

    #[test]
    fn plaza_has_the_spec_6_2_elements() {
        let map = plaza();
        let mut found = Vec::new();
        for y in 0..map.height() {
            for x in 0..map.width() {
                found.push(map.tile(pos(x, y)).unwrap());
            }
        }
        for tile in [
            Tile::Dock,
            Tile::ArenaGate,
            Tile::Board,
            Tile::Bench,
            Tile::Door,
            Tile::Grass,
            Tile::Path,
            Tile::Cobble,
            Tile::Water,
        ] {
            assert!(found.contains(&tile), "{tile:?} missing from the plaza");
        }
        assert_eq!(found.iter().filter(|t| **t == Tile::Door).count(), 2);
    }
}
