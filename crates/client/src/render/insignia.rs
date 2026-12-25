//! The build-mode insignias (M4.5 Task 11), drawn by code as the approved
//! reference `m4-5-build-mode/insignia.js` draws them: a 16×16 plaque with
//! two hanging tails for each project stage and each incident, and a 24×24
//! gold frame with a star for the portfolio. Each one is a grid of
//! characters, one per pixel, turned into an SVG by [`pix`] at a
//! whole-number scale; an insignia not earned yet is one grey silhouette.
//!
//! The same few pictures show again and again (the project screen, the
//! profile, every player card), so [`picture`] keeps each one it
//! made in a small capped cache.

use std::cell::RefCell;

use lambdaria_shared::build::Insignia;
use lambdaria_shared::content::Track;

use super::cache::Capped;
use crate::ui::pixel::{IslandPalette, island_palette, palette, pix};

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

/// The incident plaque's glyph: a siren.
const SIREN: [&str; 7] = [
    "#..#..#", ".#...#.", "..###..", ".##.##.", ".#####.", "#######", "#######",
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

/// The check an incident plaque has in the digit's slot.
const CHECK: [&str; 5] = ["...", "..#", "..#", "#.#", ".#."];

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

/// The incident plaque's yellow and dark hazard stripes, and its green
/// check (over the body's digit colours).
const HAZARD: [(char, &str); 7] = [
    ('L', "#ffe07e"),
    ('B', "#ffd75e"),
    ('D', "#b8962e"),
    ('h', "#2a2433"),
    ('k', "#1d1a24"),
    ('N', "#7fe08a"),
    ('n', "#245e2e"),
];

/// An insignia not earned yet: one dark grey silhouette.
const PLAQUE_GREY: [(char, &str); 16] = [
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
    ('h', "#3a3644"),
    ('k', "#34303d"),
    ('Y', "#3a3644"),
    ('F', "#34303d"),
    ('K', "#2a2730"),
];

/// The portfolio frame's gold: lit, face and shaded.
const GOLD: [(char, &str); 3] = [('Y', "#ffeaa0"), ('F', "#ffd75e"), ('K', "#a8822a")];

/// A track's band colours on its insignias. Rust and Python have the
/// reference's own colours (not a language logo's palette); the other
/// tracks borrow an island palette until they get theirs.
pub fn track_band(track: Track) -> IslandPalette {
    match track {
        Track::Rust => palette("#d0663a", "#f2a072", "#8a3a1c"),
        Track::Python => palette("#3fae8f", "#86e0c4", "#1f6a54"),
        other => island_palette(other.id()),
    }
}

/// Copies the `#` pixels of `rows` into `grid` at `(ox, oy)` as `key`.
fn stamp(grid: &mut [Vec<char>], rows: &[&str], (ox, oy): (usize, usize), key: char) {
    for (y, row) in rows.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                grid[oy + y][ox + x] = key;
            }
        }
    }
}

/// A grid of pixels back to the rows [`pix`] reads.
fn into_rows(grid: Vec<Vec<char>>) -> Vec<String> {
    grid.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

/// The rows of a 16×16 plaque: a chamfered plate (band on rows 1 to 3,
/// stone on rows 4 to 11), two hanging tails, `glyph` with its shadow one
/// pixel down and right, and `mark` in the digit's slot. A `hazard` band
/// is striped diagonally (`L`/`B`/`D` and `h`/`k`), as on an incident.
fn plaque(glyph: &[&str], mark: &[&str], hazard: bool) -> Vec<String> {
    // Book ch. 8 (vectors): a `Vec` of `Vec<char>` is the pixel grid,
    // indexed `grid[y][x]`.
    let mut grid = vec![vec!['.'; 16]; 16];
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
                    let lit = !hazard || (x + y) % 4 < 2;
                    match (lit, y) {
                        (true, _) => ['L', 'B', 'D'][y - 1],
                        (false, 3) => 'k',
                        (false, _) => 'h',
                    }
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
    stamp(&mut grid, glyph, (4, 5), 'S');
    stamp(&mut grid, glyph, (3, 4), 'G');
    stamp(&mut grid, mark, (12, 6), 'n');
    stamp(&mut grid, mark, (11, 5), 'N');
    into_rows(grid)
}

/// The rows of stage `n`'s plaque (8 for anything above).
fn plaque_rows(n: u8) -> Vec<String> {
    let n = usize::from(n.min(8));
    plaque(&STAGE_GLYPHS[n], &DIGITS[n], false)
}

/// The rows of the incident plaque: hazard band, siren and check.
fn incident_rows() -> Vec<String> {
    plaque(&SIREN, &CHECK, true)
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
    stamp(&mut grid, &STAR, (8, 8), 'n');
    for (y, row) in STAR.iter().enumerate() {
        for (x, c) in row.chars().enumerate() {
            if c == '#' {
                grid[7 + y][7 + x] = if y < 3 || x < 4 { 'Y' } else { 'F' };
            }
        }
    }
    into_rows(grid)
}

/// The colours of an earned plaque in `track`'s band.
fn earned_palette(track: Track) -> Vec<(char, &'static str)> {
    let band = track_band(track);
    let mut colours = PLAQUE_BODY.to_vec();
    colours.extend([('L', band.light), ('B', band.base), ('D', band.dark)]);
    colours
}

/// One insignia picture, as the cache knows it: what it shows, and
/// whether it is earned. Copied freely, so it can be a cache key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Picture {
    Stage { track: Track, n: u8, earned: bool },
    Portfolio { track: Track, earned: bool },
    Incident { earned: bool },
}

impl Picture {
    /// The picture of an earned insignia.
    pub fn earned(insignia: &Insignia) -> Picture {
        // Book ch. 6 (match): each variant's fields are taken apart in its
        // arm; an incident's picture does not depend on its id or track.
        match insignia {
            Insignia::Stage { track, n } => Picture::Stage {
                track: *track,
                n: *n,
                earned: true,
            },
            Insignia::Portfolio { track } => Picture::Portfolio {
                track: *track,
                earned: true,
            },
            Insignia::Incident { .. } => Picture::Incident { earned: true },
        }
    }

    /// The SVG of this picture at `scale`, drawn fresh.
    fn draw(self, scale: u32) -> String {
        let (rows, colours) = match self {
            Picture::Stage { track, n, earned } => {
                (plaque_rows(n), earned.then(|| earned_palette(track)))
            }
            Picture::Portfolio { track, earned } => {
                let colours = earned.then(|| {
                    let mut colours = earned_palette(track);
                    colours.extend(GOLD);
                    colours
                });
                (portfolio_rows(), colours)
            }
            Picture::Incident { earned } => {
                // `pix` paints each key once, so the body's digit colours
                // give way to the check's green: no key is listed twice.
                let colours = earned.then(|| {
                    PLAQUE_BODY
                        .iter()
                        .filter(|(key, _)| HAZARD.iter().all(|(h, _)| h != key))
                        .chain(HAZARD.iter())
                        .copied()
                        .collect::<Vec<_>>()
                });
                (incident_rows(), colours)
            }
        };
        let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
        match colours {
            Some(colours) => pix(&rows, &colours, scale),
            None => pix(&rows, &PLAQUE_GREY, scale),
        }
    }
}

thread_local! {
    // Book ch. 15 (`RefCell`): the views share this cache and fill it as
    // they draw; `thread_local!` gives the browser's one thread its own,
    // so no lock is needed. 11 insignias of a track, earned and not, at
    // two or three scales: the cap holds a few tracks' worth.
    static PICTURES: RefCell<Capped<(Picture, u32), String>> = RefCell::new(Capped::new(128));
}

/// The SVG of `picture` at `scale`, from the cache when it was drawn
/// before.
pub fn picture(picture: Picture, scale: u32) -> String {
    PICTURES.with(|cache| {
        cache
            .borrow_mut()
            .get_or_make((picture, scale), || Some(picture.draw(scale)))
            .cloned()
            .unwrap_or_default()
    })
}

/// Stage `n`'s insignia of `track` at `scale`: in the track's band when
/// earned, a grey silhouette when not.
// Only the debug sheet and the tests draw it alone.
#[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
pub fn stage_insignia(track: Track, n: u8, earned: bool, scale: u32) -> String {
    picture(Picture::Stage { track, n, earned }, scale)
}

/// The portfolio insignia of `track` (every stage passed), at `scale`.
// Only the debug sheet and the tests draw it alone.
#[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
pub fn portfolio_insignia(track: Track, earned: bool, scale: u32) -> String {
    picture(Picture::Portfolio { track, earned }, scale)
}

/// The incident insignia, at `scale`: in colour once the incident is
/// fixed, a grey silhouette before.
pub fn incident_insignia(earned: bool, scale: u32) -> String {
    picture(Picture::Incident { earned }, scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insignias_are_whole_pixel_pictures() {
        // A plaque 16×16; the portfolio 24×24.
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
        assert!(earned.contains(r#"width="32" height="32" viewBox="0 0 16 16""#));
        let grey = stage_insignia(Track::Rust, 3, false, 2);
        assert!(!grey.contains("#d0663a") && grey.contains("#3d3848"));
        let portfolio = portfolio_insignia(Track::Python, true, 2);
        assert!(portfolio.contains(r#"viewBox="0 0 24 24""#) && portfolio.contains("#ffd75e"));
        let grey = portfolio_insignia(Track::Python, false, 1);
        assert!(!grey.contains("#ffd75e") && !grey.contains("#3fae8f"));
    }

    #[test]
    fn incident_has_hazard_stripes_and_a_check() {
        let rows = incident_rows();
        // The band alternates two pixels lit, two dark, along a diagonal.
        // A pixel is lit when (x + y) % 4 < 2: on row 1, x 1 and 2 are
        // dark, 3 and 4 lit.
        assert_eq!(&rows[1][1..9], "hhLLhhLL");
        assert!(rows[1].contains('L') && rows[1].contains('h'));
        assert!(rows[3].contains('D') && rows[3].contains('k'));
        // The check is in the digit's slot.
        assert_eq!(&rows[6][11..14], "bbN");
        let earned = incident_insignia(true, 2);
        assert!(earned.contains("#7fe08a"), "the green check");
        assert!(earned.contains("#ffe07e"), "the yellow stripes");
        let grey = incident_insignia(false, 2);
        assert!(!grey.contains("#7fe08a") && !grey.contains("#ffe07e"));
    }

    #[test]
    fn pictures_come_from_the_cache() {
        let first = picture(Picture::Incident { earned: true }, 3);
        let again = picture(Picture::Incident { earned: true }, 3);
        assert_eq!(first, again);
        PICTURES.with(|cache| assert!(cache.borrow().len() >= 1));
        let stage = Insignia::Stage {
            track: Track::Go,
            n: 2,
        };
        assert_eq!(
            Picture::earned(&stage),
            Picture::Stage {
                track: Track::Go,
                n: 2,
                earned: true
            }
        );
    }
}
