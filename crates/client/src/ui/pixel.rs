//! Small pixel-art pictures drawn by code (M3 Task 18): the technique tokens
//! in each island's palette, the battle's cup and marks, and the build mode's
//! hammer. Each picture is a few rows of characters, one per pixel, turned
//! into an SVG of crisp rectangles at a whole-number scale (no image files).

/// A colour (or, in [`pix_classed`], a CSS class) for each character of a
/// picture's rows; other characters are transparent.
type Palette<'a> = &'a [(char, &'a str)];

/// The SVG of `rows` in `palette`, `scale` screen pixels per pixel.
/// Runs of the same colour on a row become one rectangle.
pub fn pix(rows: &[&str], palette: Palette<'_>, scale: u32) -> String {
    draw(rows, "fill", palette, "pxi", scale)
}

/// The same picture with a CSS class per character instead of a colour, so
/// the theme paints it (the interface's icons, `ui/icon.rs`). `name` is the
/// class of the `<svg>` itself.
pub fn pix_classed(rows: &[&str], classes: Palette<'_>, name: &str, scale: u32) -> String {
    draw(rows, "class", classes, name, scale)
}

/// Both of the above: `attribute` says what the second half of `palette`
/// is, a `fill` or a `class`.
fn draw(rows: &[&str], attribute: &str, palette: Palette<'_>, name: &str, scale: u32) -> String {
    let h = rows.len();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut out = format!(
        r#"<svg class="{name}" width="{}" height="{}" viewBox="0 0 {w} {h}" shape-rendering="crispEdges" aria-hidden="true">"#,
        w as u32 * scale,
        h as u32 * scale
    );
    // One `<path>` per colour, in the palette's order.
    for (key, paint) in palette {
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
            out.push_str(&format!(r#"<path {attribute}="{paint}" d="{d}"/>"#));
        }
    }
    out.push_str("</svg>");
    out
}

/// An island's colours: fill, lit edge, shaded edge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandPalette {
    pub base: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
}

pub const fn palette(base: &'static str, light: &'static str, dark: &'static str) -> IslandPalette {
    IslandPalette { base, light, dark }
}

/// The reference's palettes, by island id (spec 11: one palette per
/// region).
pub const ISLANDS: [(&str, IslandPalette); 8] = [
    ("networking", palette("#3f78b0", "#7fb4e6", "#244a72")),
    ("algorithms", palette("#2f9a8a", "#6fd2c0", "#1c5e55")),
    ("delivery", palette("#cf7a34", "#f2ab6a", "#834a1c")),
    ("data", palette("#b04a7a", "#e081ad", "#6c2a4a")),
    ("http-security", palette("#c0463c", "#ec8076", "#762822")),
    ("jvm", palette("#a8743a", "#dcaa6a", "#644220")),
    ("spring", palette("#4f9a45", "#88cf7a", "#2e5e28")),
    ("kotlin-basics", palette("#8a62c8", "#bb9af0", "#523882")),
];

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
/// The dark frame of a token: what keeps it visible on a light card.
pub const TOKEN_EDGE: &str = "#120f18";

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
        ('o', TOKEN_EDGE),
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
    fn classes_paint_the_same_pixels() {
        let svg = pix_classed(&["aab", ".a."], &[('a', "x"), ('b', "y")], "ico", 3);
        assert!(svg.starts_with(r#"<svg class="ico" width="9" height="6" viewBox="0 0 3 2""#));
        assert!(svg.contains(r#"<path class="x" d="M0 0h2v1H0zM1 1h1v1H1z"/>"#));
        // Only the attribute differs from the picture in fixed colours.
        let fixed = pix(&["aab", ".a."], &[('a', "x"), ('b', "y")], 3);
        assert_eq!(svg, fixed.replace("fill", "class").replace("pxi", "ico"));
    }

    #[test]
    fn hammer_is_a_whole_pixel_picture() {
        // The hammer is 12×12 at 2×; the insignias live in
        // `render::insignia`.
        assert!(hammer(2).contains(r#"width="24" height="24" viewBox="0 0 12 12""#));
    }
}
