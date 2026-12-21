//! Small pixel-art pictures drawn by code (M3 Task 18), as the approved
//! reference `m3-backpack-review` draws them: the backpack, the technique
//! tokens in each island's palette, the empty backpack, the calendar and
//! the review endings' marks. Each picture is a few rows of characters,
//! one per pixel, turned into an SVG of crisp rectangles at a whole-number
//! scale (no image files).

/// A colour for each character of a picture's rows; other characters are
/// transparent.
type Palette<'a> = &'a [(char, &'a str)];

/// The SVG of `rows` in `palette`, `scale` screen pixels per pixel.
/// Runs of the same colour on a row become one rectangle.
pub fn pix(rows: &[&str], palette: Palette<'_>, scale: u32) -> String {
    let h = rows.len();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut out = format!(
        r#"<svg class="pxi" width="{}" height="{}" viewBox="0 0 {w} {h}" shape-rendering="crispEdges" aria-hidden="true">"#,
        w as u32 * scale,
        h as u32 * scale
    );
    // One `<path>` per colour, in the palette's order.
    for (key, colour) in palette {
        let mut d = String::new();
        for (y, row) in rows.iter().enumerate() {
            let cells: Vec<char> = row.chars().collect();
            let mut x = 0;
            while x < cells.len() {
                if cells[x] != *key {
                    x += 1;
                    continue;
                }
                let start = x;
                while x < cells.len() && cells[x] == *key {
                    x += 1;
                }
                d.push_str(&format!("M{start} {y}h{}v1H{start}z", x - start));
            }
        }
        if !d.is_empty() {
            out.push_str(&format!(r#"<path fill="{colour}" d="{d}"/>"#));
        }
    }
    out.push_str("</svg>");
    out
}

/// The HUD's backpack, 12×12 (shown at 2×, as the other HUD icons).
const BAG_ROWS: [&str; 12] = [
    "....BBBB....",
    "...B....B...",
    ".oooooooooo.",
    "oLLLLLLLLLLo",
    "oFFFFFFFFFDo",
    "oFFFFkkFFFDo",
    "oBBBBkkBBBDo",
    "oBppppppBBDo",
    "oBpPPPPPBBDo",
    "oBpPPPPPBBDo",
    "oBBBBBBBBBDo",
    ".oooooooooo.",
];
const BAG_PALETTE: Palette<'static> = &[
    ('o', "#3a2a10"),
    ('L', "#ffeaa0"),
    ('F', "#ffd75e"),
    ('D', "#a8822a"),
    ('k', "#7a5a14"),
    ('B', "#d8a93a"),
    ('p', "#f2c14a"),
    ('P', "#bb8a2a"),
];

pub fn bag(scale: u32) -> String {
    pix(&BAG_ROWS, BAG_PALETTE, scale)
}

/// The empty backpack, open, 19×22 (shown at 4×).
const EMPTY_ROWS: [&str; 22] = [
    ".m...............m.",
    ".......ooooo.......",
    "......oBBBBBo......",
    "......oB...Bo......",
    "...ooooooooooooo...",
    "..oiiiiiiiiiiiiio..",
    ".oijjjjjjjjjjjjjio.",
    ".oijjjjjjjjjjjjjio.",
    "oLLLLLLLLLLLLLLLLLo",
    "oBBBBBBBBBBBBBBBBDo",
    "oBffffffffffffffBDo",
    "oBffffffffffffffBDo",
    "oBfffffffkfffffBBDo",
    "oBBfffffffffffBBBDo",
    "oBBBBBBBBBBBBBBBBDo",
    "oBBpppppppppppBBBDo",
    "oBBpPPPPPPPPPPBBBDo",
    "oBBpPPPPPPPPPPBBBDo",
    "oBBBBBBBBBBBBBBBBDo",
    "oDDDDDDDDDDDDDDDDDo",
    ".ooooooooooooooooo.",
    "..sssssssssssssss..",
];

pub fn empty_bag() -> String {
    let palette: Palette<'static> = &[
        ('o', "#3a2a10"),
        ('L', "#ffeaa0"),
        ('D', "#a8822a"),
        ('k', "#7a5a14"),
        ('B', "#d8a93a"),
        ('p', "#f2c14a"),
        ('P', "#bb8a2a"),
        ('i', "#6a4a18"),
        ('j', "#4a3210"),
        ('f', "#c8962e"),
        ('m', "#8b8299"),
        ('s', "rgba(0,0,0,0.35)"),
    ];
    pix(&EMPTY_ROWS, palette, 4)
}

/// The calendar of "no reviews due", 14×14 (shown at 4×).
const CAL_ROWS: [&str; 14] = [
    "...o......o...",
    "ooooooooooooo.",
    "oHHHHHHHHHHHo.",
    "oHHHHHHHHHHDo.",
    "oDDDDDDDDDDDo.",
    "oWWWWWWWWWWSo.",
    "oWgWgWgWgWgSo.",
    "oWWWWWWWWWWSo.",
    "oWgWgWYYWgWSo.",
    "oWWWWWYYWWWSo.",
    "oWgWgWgWgWgSo.",
    "oSSSSSSSSSSSo.",
    "ooooooooooooo.",
    ".ssssssssssss.",
];

pub fn calendar() -> String {
    let palette: Palette<'static> = &[
        ('o', "#120f18"),
        ('H', "#5aa6ee"),
        ('D', "#2c6cae"),
        ('W', "#f4efe4"),
        ('S', "#cfc7b8"),
        ('g', "#a59cb5"),
        ('Y', "#ffd75e"),
        ('s', "rgba(0,0,0,0.35)"),
    ];
    pix(&CAL_ROWS, palette, 4)
}

/// The padlock of a shut arena door's plate (M4 Task 14): the world
/// map's padlock, at 2×.
pub fn padlock() -> String {
    pix(
        &crate::render::worldmap::PADLOCK,
        &[('#', "#1d1a24"), ('c', "#cfc8dc"), ('b', "#f4efe4")],
        2,
    )
}

/// The small boat on the crossing band's route (M4 Task 12): the world
/// map's boat (`worldmap::BOAT`, 9×8), shown at 2×.
pub fn route_boat() -> String {
    pix(
        &crate::render::worldmap::BOAT,
        &[('#', "#1d1a24"), ('w', "#f4efe4"), ('r', "#ff6a5a")],
        2,
    )
}

/// The ladder's "you are here" arrow, 7×4.
pub fn here_arrow() -> String {
    pix(
        &["ooooooo", ".ooooo.", "..ooo..", "...o..."],
        &[('o', "#ffd75e")],
        2,
    )
}

/// An island's colours: fill, lit edge, shaded edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandPalette {
    pub base: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
}

const fn palette(base: &'static str, light: &'static str, dark: &'static str) -> IslandPalette {
    IslandPalette { base, light, dark }
}

/// The reference's palettes, by island id (spec 11: one palette per
/// region).
const ISLANDS: [(&str, IslandPalette); 8] = [
    ("networking", palette("#3f78b0", "#7fb4e6", "#244a72")),
    ("algorithms", palette("#2f9a8a", "#6fd2c0", "#1c5e55")),
    ("delivery", palette("#cf7a34", "#f2ab6a", "#834a1c")),
    ("data", palette("#b04a7a", "#e081ad", "#6c2a4a")),
    ("http-security", palette("#c0463c", "#ec8076", "#762822")),
    ("jvm", palette("#a8743a", "#dcaa6a", "#644220")),
    ("spring", palette("#4f9a45", "#88cf7a", "#2e5e28")),
    ("kotlin-basics", palette("#8a62c8", "#bb9af0", "#523882")),
];

/// The green of a passed review and the orange of a failed one.
pub const PASSED: IslandPalette = palette("#3f9a4f", "#7fe08a", "#245e2e");
pub const FAILED: IslandPalette = palette("#c8783a", "#f2ab6a", "#7a4418");

/// A number from `text`, the same every time: an island or technique
/// without its own palette or glyph keeps the one it gets.
fn pick(text: &str, n: usize) -> usize {
    text.bytes().map(usize::from).sum::<usize>() % n
}

/// The palette of island `id` (the reference's, or one of them by id).
pub fn island_palette(id: &str) -> IslandPalette {
    // Book ch. 13 (iterators): `find` stops at the first island with
    // this id.
    ISLANDS
        .iter()
        .find(|(island, _)| *island == id)
        .map_or_else(|| ISLANDS[pick(id, ISLANDS.len())].1, |(_, p)| *p)
}

/// The 7×7 glyphs of the technique tokens.
const GLYPHS: [[&str; 7]; 12] = [
    [
        "#######", ".#...#.", "..#.#..", "...#...", "..#.#..", ".#.#.#.", "#######",
    ],
    [
        ".##....", "#..#...", "#..###.", ".###..#", "...#..#", "....##.", ".......",
    ],
    [
        ".#####.", ".#...#.", ".#...#.", ".#..##.", ".#...#.", ".#...#.", "#######",
    ],
    [
        "#######", "#.....#", "#..#..#", "#.###.#", ".#.#.#.", "..#.#..", "...#...",
    ],
    [
        ".#####.", ".......", "#######", ".......", ".#####.", ".......", "#######",
    ],
    [
        "..####.", ".#...##", "#####.#", "#...#.#", "#...#.#", "#...##.", "#####..",
    ],
    [
        ".....##", "....##.", "...##..", ".###...", "#####..", "#.#.#..", ".......",
    ],
    [
        "...####", "..#...#", ".#...##", ".#..#.#", ".#.#..#", ".##..#.", "#.###..",
    ],
    [
        "...###.", "..###..", ".###...", "######.", "...###.", "..###..", ".##....",
    ],
    [
        "...#...", "..###..", ".##.##.", ".#####.", "#######", ".#####.", "..###..",
    ],
    [
        ".#####.", "#.....#", "#.###.#", "#.#.#.#", "#.###.#", "#.....#", ".#####.",
    ],
    [
        "..#.#..", ".#####.", "##...##", ".#.#.#.", "##...##", ".#####.", "..#.#..",
    ],
];
/// The tick and the circling arrow of the review endings.
const CHECK_GLYPH: [&str; 7] = [
    ".......", "......#", ".....##", "#...##.", "##.##..", ".###...", "..#....",
];
const RETRY_GLYPH: [&str; 7] = [
    "..###.#", ".#...##", "#...###", "#......", "#.....#", ".#...#.", "..###..",
];

/// A 12×12 token in `colours`, lit from the top left, with a cream 7×7
/// glyph and its shadow toward the bottom right.
fn token(glyph: &[&str; 7], colours: IslandPalette, scale: u32) -> String {
    // Book ch. 8 (Vec of Vec): a 12×12 grid of characters, filled in
    // layers: the frame and its edges, then the shadow, then the glyph.
    let mut grid = vec![vec!['B'; 12]; 12];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let edge = x == 0 || y == 0 || x == 11 || y == 11;
            let corner = (x == 0 || x == 11) && (y == 0 || y == 11);
            *cell = if corner {
                '.'
            } else if edge {
                'o'
            } else if (y == 1 && x < 10) || (x == 1 && y < 10) {
                'L'
            } else if (y == 10 && x > 1) || (x == 10 && y > 1) {
                'D'
            } else {
                'B'
            };
        }
    }
    for (offset, mark) in [(3, 'S'), (2, 'G')] {
        for (y, row) in glyph.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    grid[offset + y][offset + x] = mark;
                }
            }
        }
    }
    let rows: Vec<String> = grid.iter().map(|r| r.iter().collect()).collect();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let palette = [
        ('o', "#120f18"),
        ('L', colours.light),
        ('B', colours.base),
        ('D', colours.dark),
        ('S', colours.dark),
        ('G', "#fff3c4"),
    ];
    pix(&rows, &palette, scale)
}

/// The token of technique `id` in its island's colours, at 3×.
pub fn technique(id: &str, colours: IslandPalette) -> String {
    token(&GLYPHS[pick(id, GLYPHS.len())], colours, 3)
}

/// The mark of a review ending at 4×: a green tick, or an orange arrow.
pub fn ending(passed: bool) -> String {
    if passed {
        token(&CHECK_GLYPH, PASSED, 4)
    } else {
        token(&RETRY_GLYPH, FAILED, 4)
    }
}

/// The token of technique `id` at `scale` (the battle's buttons use 2×).
pub fn technique_at(id: &str, colours: IslandPalette, scale: u32) -> String {
    token(&GLYPHS[pick(id, GLYPHS.len())], colours, scale)
}

/// The battle's coffee cup, 12×12: full with its steam, or empty and grey
/// (M3 Task 19, the reference `m3-boss-battle`).
const CUP_ROWS: [&str; 12] = [
    "...w..w.....",
    "..w..w......",
    "...w..w.....",
    "oooooooooo..",
    "occcccccco..",
    "oLWWWWWWDooo",
    "oLWWWWWWDo.o",
    "oLWWWWWWDooo",
    "oLWWWWWWDo..",
    ".oLWWWWDo...",
    "..oooooo....",
    "............",
];

/// A coffee cup at `scale`: full, or drunk.
pub fn cup(full: bool, scale: u32) -> String {
    if full {
        let palette = [
            ('o', "#1d1a24"),
            ('W', "#f4efe4"),
            ('L', "#ffffff"),
            ('D', "#cfc7b8"),
            ('c', "#7a4a2a"),
            ('w', "#cfc8dc"),
        ];
        pix(&CUP_ROWS, &palette, scale)
    } else {
        let palette = [
            ('o', "#1d1a24"),
            ('W', "#5a5168"),
            ('L', "#6e6680"),
            ('D', "#3a3346"),
            ('c', "#241e30"),
        ];
        // No steam over an empty cup.
        let mut rows = CUP_ROWS;
        for row in rows.iter_mut().take(3) {
            *row = "............";
        }
        pix(&rows, &palette, scale)
    }
}

/// The victory's trophy, 20×20: a cup, two handles, a stem and a base.
const TROPHY_ROWS: [&str; 20] = [
    "....oooooooooooo....",
    "....oWLLLLLLLLBo....",
    "oooooLWBBBBBBBDooooo",
    "oBBooLWBBBBBBBDooBDo",
    "oBo.oLBBBBBBBBDo.oDo",
    "oBo.oLBBBBBBBBDo.oDo",
    "oBBooLBBBBBBBBDooDDo",
    ".oBBoLBBBBBBBBDoDDo.",
    "..oooLBBBBBBBBDooo..",
    "....ooLBBBBBBDoo....",
    ".....ooLBBBBDoo.....",
    "......ooLBBDoo......",
    "........oBDo........",
    "........oBDo........",
    "........oBDo........",
    ".......oLBDDo.......",
    ".....ooLBBBBDoo.....",
    "....oLLBBBBBBDDo....",
    "....oBBBBBBBBDDo....",
    "....oooooooooooo....",
];

/// The "fight again" arrow, 20×20: an open ring with an arrowhead, worked
/// out as the reference does (a ring between two radii, minus the top
/// right, then the head and the ink around it).
fn retry_rows() -> Vec<String> {
    const N: usize = 20;
    let mut g = vec![vec!['.'; N]; N];
    let (cx, cy) = (9.5_f64, 11.0_f64);
    for (y, row) in g.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            let (dx, dy) = (x as f64 - cx, y as f64 - cy);
            let d = dx.hypot(dy);
            let a = dy.atan2(dx).to_degrees();
            if (4.6..=7.8).contains(&d) && !(a > -95.0 && a < 10.0) {
                *cell = if dx + dy < -4.0 {
                    'L'
                } else if dx + dy > 4.0 {
                    'D'
                } else {
                    'B'
                };
            }
        }
    }
    // The arrow's head: a triangle pointing right, from column 9 to 15.
    for (y, row) in g.iter_mut().enumerate().take(N - 1).skip(1) {
        for (x, cell) in row.iter_mut().enumerate().take(16).skip(9) {
            let hh = 4.min(15 - x);
            if (5 - hh..=5 + hh).contains(&y) {
                *cell = if y < 5 { 'L' } else { 'B' };
            }
        }
    }
    let mut out = g.clone();
    for y in 0..N {
        for x in 0..N {
            let near = [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)]
                .iter()
                .any(|(u, v)| {
                    let (nx, ny) = (x as i32 + u, y as i32 + v);
                    (0..N as i32).contains(&nx)
                        && (0..N as i32).contains(&ny)
                        && g[ny as usize][nx as usize] != '.'
                });
            if g[y][x] == '.' && near {
                out[y][x] = 'o';
            }
        }
    }
    out.iter().map(|r| r.iter().collect()).collect()
}

/// The mark of a battle's ending at `scale`: the gold trophy of a victory,
/// or the orange "again" arrow of a defeat.
pub fn battle_end(won: bool, scale: u32) -> String {
    let (light, base, dark) = if won {
        ("#ffe07e", "#d8a93a", "#8a6d1c")
    } else {
        ("#f2ab6a", "#c8783a", "#7a4418")
    };
    let palette = [
        ('o', "#120f18"),
        ('W', "#fff3c4"),
        ('L', light),
        ('B', base),
        ('D', dark),
    ];
    if won {
        pix(&TROPHY_ROWS, &palette, scale)
    } else {
        let rows = retry_rows();
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        pix(&rows, &palette, scale)
    }
}

/// Build mode's HUD icon (M4.5 Task 10): a mallet over a pair of code
/// brackets, 12×12 (shown at 2×, as the book and the backpack), from the
/// approved reference `m4-5-build-mode`.
const HAMMER_ROWS: [&str; 12] = [
    "..oooooooo..",
    ".oLLLLLLLDo.",
    ".oFFFFFFFDo.",
    ".oBBBBBBBDo.",
    "..oooHhooo..",
    "....oHho....",
    "..WWoHhoWW..",
    ".WWsoHho.WWs",
    "WWs.oHho..WW",
    ".WWsoHho.WWs",
    "..WWoHhoWWs.",
    "...soooo.s..",
];

const HAMMER_PALETTE: Palette<'static> = &[
    ('o', "#3a2a10"),
    ('L', "#ffeaa0"),
    ('F', "#ffd75e"),
    ('B', "#d8a93a"),
    ('D', "#a8822a"),
    ('H', "#d39a5e"),
    ('h', "#8a5a2e"),
    ('W', "#bfe6ff"),
    ('s', "#2c5a80"),
];

/// The build mode hammer at `scale`.
pub fn hammer(scale: u32) -> String {
    pix(&HAMMER_ROWS, HAMMER_PALETTE, scale)
}

/// The 7×7 glyph of each project stage, 0 to 8 (the reference's: a
/// pulse, a ticket, pages, a database, a lock, a letter, a shield, a
/// graph and a flag).
const STAGE_GLYPHS: [[&str; 7]; 9] = [
    [
        "..#....", "..#....", ".#.#...", "#..#..#", "...#.#.", "....#..", ".......",
    ],
    [
        ".......", "#######", "#...#.#", ".#...#.", "#...#.#", "#######", ".......",
    ],
    [
        "..#####", "..#...#", "#####.#", "#...#.#", "#.#.###", "#...#..", "#####..",
    ],
    [
        ".#####.", "#.....#", "#######", "#.....#", "#######", "#.....#", ".#####.",
    ],
    [
        "..###..", ".#...#.", ".#...#.", "#######", "###.###", "###.###", "#######",
    ],
    [
        ".......", "#######", "##...##", "#.#.#.#", "#..#..#", "#######", ".......",
    ],
    [
        "#######", "#..#..#", "#.##..#", "###...#", ".#.#.#.", "..#.#..", "...#...",
    ],
    [
        "......#", "#....#.", "#.#.#..", "##.#...", "#......", "#......", "#######",
    ],
    [
        "##.....", "######.", "#######", "#####..", "#......", "#......", "##.....",
    ],
];

/// The 3×5 digits on the stage plaques.
const DIGITS: [[&str; 5]; 9] = [
    ["###", "#.#", "#.#", "#.#", "###"],
    [".#.", "##.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", ".##", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", ".#.", ".#.", ".#."],
    ["###", "#.#", "###", "#.#", "###"],
];

/// The plaque's stone, glyph and digit; the band (`L`, `B`, `D`) comes
/// from the track.
const PLAQUE_BODY: [(char, &str); 8] = [
    ('o', "#120f18"),
    ('l', "#6a5e80"),
    ('b', "#4a3f5c"),
    ('d', "#2a2433"),
    ('S', "#1a1622"),
    ('G', "#fff3c4"),
    ('n', "#5a4210"),
    ('N', "#ffd75e"),
];

/// An insignia not earned yet: one dark grey silhouette.
const PLAQUE_GREY: Palette<'static> = &[
    ('o', "#120f18"),
    ('l', "#34303d"),
    ('b', "#2c2934"),
    ('d', "#221f28"),
    ('S', "#2c2934"),
    ('G', "#3d3848"),
    ('n', "#2c2934"),
    ('N', "#3d3848"),
    ('L', "#3a3644"),
    ('B', "#34303d"),
    ('D', "#2a2730"),
    ('Y', "#3a3644"),
    ('F', "#34303d"),
    ('K', "#2a2730"),
];

/// A track's band colours on its insignias. Rust and Python have the
/// reference's own colours (not a language logo's palette); the other
/// tracks borrow an island palette until they get theirs.
pub fn track_band(track: lambdaria_shared::content::Track) -> IslandPalette {
    use lambdaria_shared::content::Track;
    match track {
        Track::Rust => palette("#d0663a", "#f2a072", "#8a3a1c"),
        Track::Python => palette("#3fae8f", "#86e0c4", "#1f6a54"),
        other => island_palette(other.id()),
    }
}

/// The rows of stage `n`'s 16×16 plaque: a chamfered plate (band on rows
/// 1 to 3, stone on rows 4 to 11), two hanging tails, the glyph with its
/// shadow one pixel down and right, and the stage digit.
fn plaque_rows(n: u8) -> Vec<String> {
    let mut grid = vec![vec!['.'; 16]; 16];
    // Book ch. 8 (vectors): a `Vec` of `Vec<char>` is the pixel grid,
    // indexed `grid[y][x]`.
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            *cell = if y <= 12 {
                let edge_x = x == 0 || x == 15;
                let edge_y = y == 0 || y == 12;
                if edge_x && edge_y {
                    '.'
                } else if edge_x || edge_y {
                    'o'
                } else if y <= 3 {
                    ['L', 'B', 'D'][y - 1]
                } else if y == 11 || x == 14 {
                    'd'
                } else if y == 4 || x == 1 {
                    'l'
                } else {
                    'b'
                }
            } else {
                let tail = (3..=5).contains(&x) || (10..=12).contains(&x);
                let side = matches!(x, 3 | 5 | 10 | 12);
                match (tail, side, y) {
                    (true, true, _) => 'o',
                    (true, false, 13) => 'B',
                    (true, false, 14) => 'D',
                    _ => '.',
                }
            };
        }
    }
    let n = usize::from(n.min(8));
    let mut stamp = |rows: &[&str], (ox, oy): (usize, usize), key: char| {
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                if c == '#' {
                    grid[oy + y][ox + x] = key;
                }
            }
        }
    };
    stamp(&STAGE_GLYPHS[n], (4, 5), 'S');
    stamp(&STAGE_GLYPHS[n], (3, 4), 'G');
    stamp(&DIGITS[n], (12, 6), 'n');
    stamp(&DIGITS[n], (11, 5), 'N');
    grid.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

/// The colours of an earned insignia in `track`'s band.
fn earned_palette(track: lambdaria_shared::content::Track) -> Vec<(char, &'static str)> {
    let band = track_band(track);
    let mut colours = PLAQUE_BODY.to_vec();
    colours.extend([('L', band.light), ('B', band.base), ('D', band.dark)]);
    colours
}

/// Stage `n`'s insignia of `track` at `scale`: in the track's band when
/// earned, a grey silhouette when not.
pub fn stage_insignia(
    track: lambdaria_shared::content::Track,
    n: u8,
    earned: bool,
    scale: u32,
) -> String {
    let rows = plaque_rows(n);
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    if earned {
        pix(&rows, &earned_palette(track), scale)
    } else {
        pix(&rows, PLAQUE_GREY, scale)
    }
}

/// The star on the portfolio insignia, 9×9.
const STAR: [&str; 9] = [
    "....#....",
    "...###...",
    "...###...",
    "#########",
    ".#######.",
    "..#####..",
    "..#####..",
    ".###.###.",
    ".##...##.",
];

/// The rows of the 24×24 portfolio insignia: a bevelled gold frame, the
/// track band inside its top, a big star and the plaque's tails.
fn portfolio_rows() -> Vec<String> {
    let mut grid = vec![vec!['.'; 24]; 24];
    for (y, row) in grid.iter_mut().enumerate() {
        for (x, cell) in row.iter_mut().enumerate() {
            // `i32` so the corner sums can be written as on paper.
            let (xi, yi) = (x as i32, y as i32);
            *cell = if y <= 20 {
                let corners = [
                    xi + yi,
                    (23 - xi) + yi,
                    xi + (20 - yi),
                    (23 - xi) + (20 - yi),
                ];
                if corners.iter().any(|&c| c < 2) {
                    '.'
                } else if x == 0 || x == 23 || y == 0 || y == 20 || corners.contains(&2) {
                    'o'
                } else if x <= 3 || x >= 20 || y <= 3 || y >= 17 {
                    let inner = ((x == 3 || x == 20) && (3..=17).contains(&y))
                        || ((y == 3 || y == 17) && (3..=20).contains(&x));
                    if inner {
                        'o'
                    } else if x >= 20 || y >= 17 {
                        'K'
                    } else if x <= 1 || y <= 1 {
                        'Y'
                    } else {
                        'F'
                    }
                } else if y <= 5 {
                    if y == 4 { 'L' } else { 'D' }
                } else if y == 16 || x == 19 {
                    'd'
                } else if y == 6 || x == 4 {
                    'l'
                } else {
                    'b'
                }
            } else {
                let tail = (5..=8).contains(&x) || (15..=18).contains(&x);
                let edge = matches!(x, 5 | 8 | 15 | 18);
                match (tail, edge, y) {
                    (true, true, _) => 'o',
                    (true, false, 21) => 'B',
                    (true, false, 22) => 'D',
                    _ => '.',
                }
            };
        }
    }
    for (y, row) in STAR.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                grid[8 + y][8 + x] = 'n';
            }
        }
    }
    for (y, row) in STAR.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                grid[7 + y][7 + x] = if y < 3 || x < 4 { 'Y' } else { 'F' };
            }
        }
    }
    grid.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

/// The portfolio insignia of `track` (every stage passed), at `scale`.
pub fn portfolio_insignia(track: lambdaria_shared::content::Track, scale: u32) -> String {
    let rows = portfolio_rows();
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    let mut colours = earned_palette(track);
    colours.extend([('Y', "#ffeaa0"), ('F', "#ffd75e"), ('K', "#a8822a")]);
    pix(&rows, &colours, scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pixels_become_runs_at_a_whole_scale() {
        let svg = pix(&["aab", ".a."], &[('a', "#111"), ('b', "#222")], 3);
        assert!(svg.starts_with(r#"<svg class="pxi" width="9" height="6" viewBox="0 0 3 2""#));
        assert!(svg.contains(r##"<path fill="#111" d="M0 0h2v1H0zM1 1h1v1H1z"/>"##));
        assert!(svg.contains(r##"<path fill="#222" d="M2 0h1v1H2z"/>"##));
        // The same id always gets the same palette.
        assert_eq!(island_palette("jvm").base, "#a8743a");
        assert_eq!(island_palette("golang"), island_palette("golang"));
    }

    #[test]
    fn insignias_are_whole_pixel_pictures() {
        use lambdaria_shared::content::Track;
        // The hammer is 12×12 at 2×; a plaque 16×16; the portfolio 24×24.
        assert!(hammer(2).contains(r#"width="24" height="24" viewBox="0 0 12 12""#));
        for n in 0..=8 {
            let rows = plaque_rows(n);
            assert_eq!(rows.len(), 16);
            assert!(rows.iter().all(|r| r.chars().count() == 16));
            // The digit sits in its slot (x 11 to 13, y 5 to 9).
            let digit = rows[5..10].iter().any(|r| r[11..14].contains('N'));
            assert!(digit, "stage {n}");
        }
        let earned = stage_insignia(Track::Rust, 3, true, 2);
        assert!(earned.contains("#d0663a"), "the Rust band");
        let grey = stage_insignia(Track::Rust, 3, false, 2);
        assert!(!grey.contains("#d0663a") && grey.contains("#3d3848"));
        assert!(portfolio_insignia(Track::Python, 2).contains(r#"viewBox="0 0 24 24""#));
    }
}
