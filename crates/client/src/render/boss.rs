//! The boss figures of the battle screen (M3 Task 19), drawn by code as
//! the approved reference `m3-boss-battle` (`boss.js`) draws them, one
//! pixel at a time into a plain RGBA buffer. The battle screen hands the
//! buffer to a canvas and shows it at a whole-number zoom.
//!
//! The figure grammar (spec 11: large figures built from the world's
//! shapes, each from its topic), shared by every boss:
//! - a 96×96 frame (3×3 tiles of 32); the ground line at y = 88, with a
//!   soft stepped shadow on it;
//! - a closed 1 px outline in the world's ink, a square head with dot eyes
//!   (each with a 1 px white highlight), light from the top left, flat
//!   fills, no anti-aliasing;
//! - 6 tones per island palette;
//! - stepped states: idle (2 frames and a blink), hit (a white flash and a
//!   2 px knock-back), attack (2), defeated (3, falling apart) and
//!   victorious (2).
//!
//! Three bosses are drawn (`harbor-timeout`, `jvm-golem`,
//! `jvm-null-pointer`); every other boss is the generic sentinel in its
//! island's palette, with the initials of its name on its chest plate.
//!
//! [`FigureCache`] keeps each picture once, so a frame of the animation is
//! drawn the first time it is shown and only copied after that.
//!
//! Plain Rust, no browser API: tested on the host.

use std::collections::HashMap;

use lambdaria_shared::content::BossId;

/// The frame's side, in figure pixels.
pub const SIZE: i32 = 96;
/// The ground line: shadows sit on it.
const GROUND: i32 = 88;
/// A portrait crop's side (the catalog row and the text box).
pub const PORTRAIT: i32 = 36;

/// An RGB colour.
pub type Rgb = [u8; 3];

/// The world's ink (`top-down-village.html`): every outline.
const INK: Rgb = rgb(0x1d1a24);
const WHITE: Rgb = rgb(0xffffff);

const fn rgb(hex: u32) -> Rgb {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

/// `a` moved toward `b` by `t` (0 to 1), each channel rounded as the
/// reference does (`Math.round`).
pub fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let channel = |i: usize| {
        let v = f64::from(a[i]) + (f64::from(b[i]) - f64::from(a[i])) * t;
        (v + 0.5).floor().clamp(0.0, 255.0) as u8
    };
    [channel(0), channel(1), channel(2)]
}

/// One island's 6 tones, plus the eyes' white.
// Book ch. 5 (structs): the tones travel together, so a figure is drawn
// from one value instead of six loose colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BossPalette {
    pub outline: Rgb,
    pub shade: Rgb,
    pub base: Rgb,
    pub light: Rgb,
    pub highlight: Rgb,
    pub accent: Rgb,
    pub eye: Rgb,
}

impl BossPalette {
    /// The palette built from an island's `base` hue and its `accent`.
    pub fn new(base: Rgb, accent: Rgb) -> BossPalette {
        BossPalette {
            outline: INK,
            shade: mix(base, INK, 0.42),
            base,
            light: mix(base, WHITE, 0.3),
            highlight: mix(base, WHITE, 0.62),
            accent,
            eye: WHITE,
        }
    }
}

/// The reference's island hues: the base, then the accent.
const ISLAND_BASE: [(&str, u32, u32); 14] = [
    ("networking", 0x3f78b0, 0xf2c14a),
    ("algorithms", 0x2f9a8a, 0xffd75e),
    ("delivery", 0xcf7a34, 0x5aa6ee),
    ("data", 0xb04a7a, 0xf2c14a),
    ("http-security", 0xc0463c, 0xffd75e),
    ("architecture", 0x5f7f8f, 0xe8a23a),
    ("system-design", 0x3f5aa8, 0xff8f6b),
    ("scale-observability", 0x7a8f34, 0x7fc8ff),
    ("fintech", 0x2f8a5a, 0xffd75e),
    ("ai", 0x7a4ab0, 0x7fe0d0),
    ("career", 0x8a5a3a, 0xf2c14a),
    ("jvm", 0x6a5a8a, 0xdcaa6a),
    ("spring", 0xa8862e, 0x88cf7a),
    ("kotlin-basics", 0x8a62c8, 0xffd75e),
];

/// The island's base hue as a CSS colour, for the island chip.
pub fn island_hex(island: &str) -> String {
    let (base, _) = island_hues(island);
    format!("#{:02x}{:02x}{:02x}", base[0], base[1], base[2])
}

/// The base and accent of `island` (its last path part, `networking` of
/// `core/networking`). An island the reference has no palette for (the
/// Rust track's, a new one) gets one of the reference's, picked by its
/// id, so it always gets the same one.
fn island_hues(island: &str) -> (Rgb, Rgb) {
    let id = island.rsplit('/').next().unwrap_or(island);
    // Book ch. 13 (iterators): `find` stops at the first island with this
    // id; `map_or_else` falls back to a pick by id.
    let row = ISLAND_BASE
        .iter()
        .find(|(name, _, _)| *name == id)
        .copied()
        .unwrap_or_else(|| {
            let sum: usize = id.bytes().map(usize::from).sum();
            ISLAND_BASE[sum % ISLAND_BASE.len()]
        });
    (rgb(row.1), rgb(row.2))
}

/// The palette of `island`.
pub fn island_palette(island: &str) -> BossPalette {
    let (base, accent) = island_hues(island);
    BossPalette::new(base, accent)
}

/// Which drawing a boss gets.
// Book ch. 6 (enums): one variant per drawn boss, and `Generic` for the
// others; `draw_figure`'s `match` must handle each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Figure {
    /// `harbor-timeout`: a living wave with a harbour-clock face and an
    /// hourglass.
    Harbor,
    /// `jvm-golem`: the Heap Golem, built from heap objects.
    Golem,
    /// `jvm-null-pointer`: the hollow NullPointer.
    NullPointer,
    /// Every other boss: a square-headed sentinel with the boss's initials.
    Generic,
}

impl Figure {
    /// The top-left corner of the head crop (the portrait), in the frame.
    fn portrait_at(self) -> (i32, i32) {
        match self {
            Figure::Harbor => (28, 18),
            Figure::Golem => (30, 4),
            Figure::NullPointer => (30, 8),
            Figure::Generic => (30, 6),
        }
    }
}

/// What one boss looks like: its figure, palette and initials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BossLook {
    pub figure: Figure,
    pub palette: BossPalette,
    /// One or two letters for the generic figure's chest plate.
    pub initials: String,
}

impl BossLook {
    /// The look of boss `id`, on island `island` (`core/networking`),
    /// named `name` in the player's language.
    pub fn of(id: &str, island: &str, name: &str) -> BossLook {
        let (figure, palette) = match id {
            "harbor-timeout" => (Figure::Harbor, island_palette("networking")),
            "jvm-golem" => (Figure::Golem, island_palette("jvm")),
            // The JVM tones with a colder "void" accent.
            "jvm-null-pointer" => (
                Figure::NullPointer,
                BossPalette {
                    accent: rgb(0x8fd0ff),
                    ..island_palette("jvm")
                },
            ),
            _ => (Figure::Generic, island_palette(island)),
        };
        BossLook {
            figure,
            palette,
            initials: initials(name),
        }
    }
}

/// A figure's state; each has a fixed number of frames.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pose {
    Idle,
    Hit,
    Attack,
    Defeated,
    Victorious,
}

impl Pose {
    /// Every pose, for the debug sheet.
    #[cfg(any(test, debug_assertions))]
    pub const ALL: [Pose; 5] = [
        Pose::Idle,
        Pose::Hit,
        Pose::Attack,
        Pose::Defeated,
        Pose::Victorious,
    ];

    /// How many frames the pose has.
    pub fn frames(self) -> u8 {
        match self {
            Pose::Idle | Pose::Attack | Pose::Victorious => 2,
            Pose::Hit | Pose::Defeated => 3,
        }
    }
}

/// One picture of a figure: the pose, its frame, the blink and the
/// hourglass's sand (0 to 3, the harbour boss only).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Frame {
    pub pose: Pose,
    pub frame: u8,
    pub blink: bool,
    pub sand: u8,
}

impl Frame {
    /// A still frame of `pose` (no blink, the sand at its first step).
    pub fn still(pose: Pose, frame: u8) -> Frame {
        Frame {
            pose,
            frame,
            blink: false,
            sand: 1,
        }
    }
}

// ---------------------------------------------------------------------------
// The raster: one 96×96 layer of colour, opacity and kind.

/// What a pixel of the raster is: a fill gets the outline around it; ink,
/// overlays (reference lines, rims) and translucent fills do not.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Empty,
    Fill,
    Ink,
    Overlay,
    Translucent,
}

/// The figure being drawn, before it goes over the stage.
struct Raster {
    col: Vec<Option<Rgb>>,
    alpha: Vec<f32>,
    kind: Vec<Kind>,
    /// Where local `(0, 0)` falls: the hit's knock-back moves it.
    ox: i32,
}

/// The index of `(x, y)` in a 96×96 layer, or `None` outside it.
fn index(x: i32, y: i32) -> Option<usize> {
    ((0..SIZE).contains(&x) && (0..SIZE).contains(&y)).then(|| (y * SIZE + x) as usize)
}

const CELLS: usize = (SIZE * SIZE) as usize;

impl Raster {
    fn new() -> Raster {
        Raster {
            col: vec![None; CELLS],
            alpha: vec![1.0; CELLS],
            kind: vec![Kind::Empty; CELLS],
            ox: 0,
        }
    }

    fn set_a(&mut self, x: i32, y: i32, c: Rgb, kind: Kind, a: f32) {
        if let Some(i) = index(x + self.ox, y) {
            self.col[i] = Some(c);
            self.kind[i] = kind;
            self.alpha[i] = a;
        }
    }

    fn set(&mut self, x: i32, y: i32, c: Rgb, kind: Kind) {
        self.set_a(x, y, c, kind, 1.0);
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgb, kind: Kind) {
        for j in 0..h {
            for i in 0..w {
                self.set(x + i, y + j, c, kind);
            }
        }
    }

    /// A closed 1 px ink ring around every fill pixel (4 neighbours).
    fn outline(&mut self) {
        let fill = |k: &Vec<Kind>, x: i32, y: i32| index(x, y).is_some_and(|i| k[i] == Kind::Fill);
        let mut add = Vec::new();
        for y in 0..SIZE {
            for x in 0..SIZE {
                let i = (y * SIZE + x) as usize;
                if self.kind[i] != Kind::Empty {
                    continue;
                }
                if fill(&self.kind, x - 1, y)
                    || fill(&self.kind, x + 1, y)
                    || fill(&self.kind, x, y - 1)
                    || fill(&self.kind, x, y + 1)
                {
                    add.push(i);
                }
            }
        }
        for i in add {
            self.col[i] = Some(INK);
            self.kind[i] = Kind::Ink;
            self.alpha[i] = 1.0;
        }
    }
}

/// A shape, built from rectangles and spans, then painted lit from the
/// top left.
#[derive(Clone)]
struct Mask(Vec<bool>);

impl Mask {
    fn new() -> Mask {
        Mask(vec![false; CELLS])
    }

    fn on(&self, x: i32, y: i32) -> bool {
        index(x, y).is_some_and(|i| self.0[i])
    }

    fn put(&mut self, x: i32, y: i32, w: i32, h: i32, value: bool) -> &mut Mask {
        for j in 0..h {
            for i in 0..w {
                if let Some(k) = index(x + i, y + j) {
                    self.0[k] = value;
                }
            }
        }
        self
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32) -> &mut Mask {
        self.put(x, y, w, h, true)
    }

    fn cut(&mut self, x: i32, y: i32, w: i32, h: i32) -> &mut Mask {
        self.put(x, y, w, h, false)
    }

    fn span(&mut self, y: i32, x0: i32, x1: i32) -> &mut Mask {
        self.rect(x0, y, x1 - x0 + 1, 1)
    }

    /// Rows `y0..=y1`, each spanning `x0..=x1`, moved by `(dx, dy)`.
    fn rows(&mut self, list: &[(i32, i32, i32, i32)], dx: i32, dy: i32) -> &mut Mask {
        for &(y0, y1, x0, x1) in list {
            for y in y0..=y1 {
                self.span(y + dy, x0 + dx, x1 + dx);
            }
        }
        self
    }
}

/// Which neighbours of a pixel are in its shape.
#[derive(Clone, Copy)]
struct Near {
    up: bool,
    lf: bool,
    rt: bool,
    dn: bool,
}

/// How [`paint`] colours a shape; `None` takes the palette's tone.
#[derive(Default)]
struct Paint<'a> {
    light: Option<Rgb>,
    base: Option<Rgb>,
    shade: Option<Rgb>,
    hi: Option<Rgb>,
    /// Two pixels of shade on the right edge.
    wide: bool,
    /// Only the part inside `(x, y, w, h)`.
    clip: Option<(i32, i32, i32, i32)>,
    /// A last word on each pixel's colour.
    // Book ch. 13 (closures as values): a borrowed closure, called for
    // every pixel; `dyn Fn` lets each caller pass its own.
    tint: Option<&'a dyn Fn(i32, i32, Rgb, Near) -> Rgb>,
}

/// Paints the shape `mask`: light on its top and left edges, shade on its
/// right and bottom ones, a highlight at its lit corners.
fn paint(r: &mut Raster, mask: &Mask, p: &BossPalette, o: &Paint) {
    let light = o.light.unwrap_or(p.light);
    let base = o.base.unwrap_or(p.base);
    let shade = o.shade.unwrap_or(p.shade);
    let hi = o.hi.unwrap_or(p.highlight);
    for y in 0..SIZE {
        for x in 0..SIZE {
            if !mask.on(x, y) {
                continue;
            }
            if let Some((cx, cy, cw, ch)) = o.clip
                && !(x >= cx && y >= cy && x < cx + cw && y < cy + ch)
            {
                continue;
            }
            let near = Near {
                up: mask.on(x, y - 1),
                lf: mask.on(x - 1, y),
                rt: mask.on(x + 1, y),
                dn: mask.on(x, y + 1),
            };
            let rt2 = mask.on(x + 2, y);
            let mut c = base;
            if !near.up && !near.lf {
                c = hi;
            } else if !near.up || !near.lf {
                c = light;
            } else if !near.rt || !near.dn || (o.wide && !rt2) {
                c = shade;
            }
            if let Some(tint) = o.tint {
                c = tint(x, y, c, near);
            }
            r.set(x, y, c, Kind::Fill);
        }
    }
}

/// How [`block`] colours a part; `None` takes the palette's tone.
#[derive(Default, Clone)]
struct Part {
    base: Option<Rgb>,
    light: Option<Rgb>,
    shade: Option<Rgb>,
    hi: Option<Rgb>,
    /// A heap object's header: a darker band under the lit top row.
    header: bool,
    /// Reference slots: small accent squares, from the part's corner.
    dots: Vec<(i32, i32)>,
}

/// A rectangular part with its own ink ring (like the world characters'
/// limbs).
fn block(r: &mut Raster, (x, y, w, h): (i32, i32, i32, i32), p: &BossPalette, o: &Part) {
    let light = o.light.unwrap_or(p.light);
    let base = o.base.unwrap_or(p.base);
    let shade = o.shade.unwrap_or(p.shade);
    let hi = o.hi.unwrap_or(p.highlight);
    r.rect(x, y, w, h, INK, Kind::Ink);
    for j in 1..h - 1 {
        for i in 1..w - 1 {
            let c = if j == 1 || i == 1 {
                light
            } else if j == h - 2 || i == w - 2 {
                shade
            } else {
                base
            };
            r.set(x + i, y + j, c, Kind::Fill);
        }
    }
    if w > 5 && h > 5 {
        r.set(x + 1, y + 1, hi, Kind::Fill);
        r.set(x + 2, y + 1, hi, Kind::Fill);
    }
    if o.header && h > 7 {
        let band = mix(shade, INK, 0.25);
        let line = mix(shade, INK, 0.55);
        for i in 2..w - 2 {
            r.set(x + i, y + 2, band, Kind::Fill);
            r.set(x + i, y + 3, band, Kind::Fill);
            r.set(x + i, y + 4, line, Kind::Fill);
        }
    }
    for &(dx, dy) in &o.dots {
        r.rect(x + dx, y + dy, 2, 2, p.accent, Kind::Fill);
        r.set(x + dx + 1, y + dy + 1, mix(p.accent, INK, 0.35), Kind::Fill);
    }
}

/// A dot eye, 3×3 ink with a 1 px white highlight at its top left; closed,
/// a 1 px line at its bottom.
fn eye(r: &mut Raster, x: i32, y: i32, closed: bool, col: Option<Rgb>) {
    let col = col.unwrap_or(INK);
    if closed {
        r.rect(x, y + 2, 3, 1, col, Kind::Ink);
        return;
    }
    r.rect(x, y, 3, 3, col, Kind::Ink);
    r.set(x, y, WHITE, Kind::Ink);
}

/// A mouth: open, turned down, or a flat line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Flat,
    Open,
    Down,
}

/// The mouth of a 28 px head whose top-left corner is `(hx, hy)`, 6 px
/// wide (the golem's and the sentinel's).
fn mouth6(r: &mut Raster, hx: i32, hy: i32, mouth: Mouth) {
    match mouth {
        Mouth::Open => r.rect(hx + 11, hy + 19, 6, 3, INK, Kind::Ink),
        Mouth::Down => {
            r.rect(hx + 11, hy + 20, 6, 1, INK, Kind::Ink);
            r.set(hx + 10, hy + 21, INK, Kind::Ink);
            r.set(hx + 17, hy + 21, INK, Kind::Ink);
        }
        Mouth::Flat => r.rect(hx + 11, hy + 20, 6, 1, INK, Kind::Ink),
    }
}

// ---------------------------------------------------------------------------
// The generic figure's initials, in a 5×5 pixel font.

/// The 5×5 glyph of `c` (`A`–`Z`, `0`–`9`, `+`), or `?`.
fn glyph(c: char) -> [&'static str; 5] {
    match c {
        'A' => [".###.", "#...#", "#####", "#...#", "#...#"],
        'B' => ["####.", "#...#", "####.", "#...#", "####."],
        'C' => [".####", "#....", "#....", "#....", ".####"],
        'D' => ["####.", "#...#", "#...#", "#...#", "####."],
        'E' => ["#####", "#....", "####.", "#....", "#####"],
        'F' => ["#####", "#....", "####.", "#....", "#...."],
        'G' => [".####", "#....", "#..##", "#...#", ".###."],
        'H' => ["#...#", "#...#", "#####", "#...#", "#...#"],
        'I' => ["#####", "..#..", "..#..", "..#..", "#####"],
        'J' => ["..###", "....#", "....#", "#...#", ".###."],
        'K' => ["#...#", "#..#.", "###..", "#..#.", "#...#"],
        'L' => ["#....", "#....", "#....", "#....", "#####"],
        'M' => ["#...#", "##.##", "#.#.#", "#...#", "#...#"],
        'N' => ["#...#", "##..#", "#.#.#", "#..##", "#...#"],
        'O' => [".###.", "#...#", "#...#", "#...#", ".###."],
        'P' => ["####.", "#...#", "####.", "#....", "#...."],
        'Q' => [".###.", "#...#", "#.#.#", "#..#.", ".##.#"],
        'R' => ["####.", "#...#", "####.", "#..#.", "#...#"],
        'S' => [".####", "#....", ".###.", "....#", "####."],
        'T' => ["#####", "..#..", "..#..", "..#..", "..#.."],
        'U' => ["#...#", "#...#", "#...#", "#...#", ".###."],
        'V' => ["#...#", "#...#", "#...#", ".#.#.", "..#.."],
        'W' => ["#...#", "#...#", "#.#.#", "##.##", "#...#"],
        'X' => ["#...#", ".#.#.", "..#..", ".#.#.", "#...#"],
        'Y' => ["#...#", ".#.#.", "..#..", "..#..", "..#.."],
        'Z' => ["#####", "...#.", "..#..", ".#...", "#####"],
        '0' => [".###.", "#..##", "#.#.#", "##..#", ".###."],
        '1' => ["..#..", ".##..", "..#..", "..#..", ".###."],
        '2' => ["####.", "....#", ".###.", "#....", "#####"],
        '3' => ["####.", "....#", ".###.", "....#", "####."],
        '4' => ["#..#.", "#..#.", "#####", "...#.", "...#."],
        '5' => ["#####", "#....", "####.", "....#", "####."],
        '6' => [".###.", "#....", "####.", "#...#", ".###."],
        '7' => ["#####", "....#", "...#.", "..#..", "..#.."],
        '8' => [".###.", "#...#", ".###.", "#...#", ".###."],
        '9' => [".###.", "#...#", ".####", "....#", ".###."],
        '+' => [".....", "..#..", ".###.", "..#..", "....."],
        _ => [".###.", "#...#", "..##.", ".....", "..#.."],
    }
}

/// `c` without its accent (the Latin letters of PT and EN names).
fn plain(c: char) -> char {
    match c {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'Á' | 'À' | 'Â' | 'Ã' | 'Ä' => 'A',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'É' | 'È' | 'Ê' | 'Ë' => 'E',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'Í' | 'Ì' | 'Î' | 'Ï' => 'I',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'Ó' | 'Ò' | 'Ô' | 'Õ' | 'Ö' => 'O',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'Ú' | 'Ù' | 'Û' | 'Ü' => 'U',
        'ç' => 'c',
        'Ç' => 'C',
        'ñ' => 'n',
        'Ñ' => 'N',
        _ => c,
    }
}

/// Small words an initial skips.
const STOP: [&str; 24] = [
    "do", "da", "de", "dos", "das", "du", "the", "of", "a", "o", "e", "and", "an", "at", "in",
    "on", "to", "for", "no", "na", "nos", "nas", "em", "ao",
];

/// One or two letters from a boss's name, accents stripped and small
/// words skipped: "Contexto do Vale" is "CV", "Sphinx" is "S".
pub fn initials(name: &str) -> String {
    let upper: String = name.chars().map(plain).collect::<String>().to_uppercase();
    // Book ch. 13 (iterators): split on anything but letters, digits and
    // `+`, drop the empty pieces and the small words.
    let words: Vec<&str> = upper
        .split(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '+'))
        .filter(|w| !w.is_empty() && !STOP.contains(&w.to_lowercase().as_str()))
        .collect();
    // Book ch. 6 (match on a slice): none, one or several words.
    match words.as_slice() {
        [] => "?".to_string(),
        [one] => one.chars().take(1).collect(),
        [first, second, ..] => first
            .chars()
            .take(1)
            .chain(second.chars().take(1))
            .collect(),
    }
}

/// Writes `text` in the 5×5 font, centred on `cx`.
fn text5(r: &mut Raster, text: &str, cx: i32, y: i32, col: Rgb) {
    let n = text.chars().count() as i32;
    let mut x = cx - (n * 6 - 1) / 2;
    for c in text.chars() {
        for (j, row) in glyph(c).iter().enumerate() {
            for (i, cell) in row.chars().enumerate() {
                if cell == '#' {
                    r.set(x + i as i32, y + j as i32, col, Kind::Ink);
                }
            }
        }
        x += 6;
    }
}

/// The shadow under a figure: its centre, radii and darkness.
struct Shadow {
    sx: i32,
    rx: i32,
    ry: i32,
    alpha: f64,
}

const fn shadow(rx: i32, ry: i32) -> Shadow {
    Shadow {
        sx: 48,
        rx,
        ry,
        alpha: 0.3,
    }
}

// ---------------------------------------------------------------------------
// Figure 1: harbor-timeout, a living wave with a harbour-clock face and an
// hourglass.

/// The hourglass bulbs' half-width minus 1, for each of their 18 rows.
const GLASS: [i32; 18] = [6, 6, 6, 5, 4, 3, 2, 1, 1, 2, 3, 4, 5, 6, 6, 6, 6, 6];

/// The hourglass caps' tones.
fn caps(p: &BossPalette) -> Part {
    let light = mix(p.accent, WHITE, 0.35);
    Part {
        base: Some(mix(p.accent, INK, 0.25)),
        light: Some(light),
        shade: Some(mix(p.accent, INK, 0.5)),
        hi: Some(light),
        ..Part::default()
    }
}

/// The glass's own tones: pale, lit from the top left.
fn glass(p: &BossPalette) -> Paint<'static> {
    Paint {
        base: Some(p.highlight),
        light: Some(WHITE),
        shade: Some(p.light),
        hi: Some(WHITE),
        ..Paint::default()
    }
}

/// The hourglass upright, 17×26; the sand falls in 4 steps (`sand`).
fn hourglass(
    r: &mut Raster,
    p: &BossPalette,
    (x, y): (i32, i32),
    sand: i32,
    f: i32,
    all_down: bool,
) {
    let cap = caps(p);
    block(r, (x, y, 17, 4), p, &cap);
    block(r, (x, y + 22, 17, 4), p, &cap);
    let mut g = Mask::new();
    for (j, hw) in GLASS.iter().enumerate() {
        g.span(y + 4 + j as i32, x + 8 - hw, x + 8 + hw);
    }
    paint(r, &g, p, &glass(p));
    r.rect(x + 1, y + 4, 1, 18, INK, Kind::Ink);
    r.rect(x + 15, y + 4, 1, 18, INK, Kind::Ink);
    let sd = p.accent;
    let sd_dark = mix(p.accent, INK, 0.3);
    let (top, bottom) = if all_down {
        (99, y + 13)
    } else {
        (y + 7 + sand, y + 19 - sand)
    };
    for (j, hw) in GLASS.iter().enumerate() {
        let j = j as i32;
        let yy = y + 4 + j;
        if (yy >= top && j <= 7) || (yy >= bottom && j >= 10) {
            for i in -hw + 1..=hw - 1 {
                r.set(
                    x + 8 + i,
                    yy,
                    if i == hw - 1 { sd_dark } else { sd },
                    Kind::Fill,
                );
            }
        }
    }
    if !all_down && sand < 4 {
        // The falling grains, stepped.
        for yy in y + 11..bottom {
            if (yy + f) % 2 == 0 {
                r.set(x + 8, yy, sd, Kind::Fill);
            }
        }
    }
    for yy in y + 4..y + 22 {
        for xx in x..x + 17 {
            if !g.on(xx, yy)
                && (g.on(xx - 1, yy) || g.on(xx + 1, yy))
                && xx != x + 1
                && xx != x + 15
            {
                r.set(xx, yy, INK, Kind::Ink);
            }
        }
    }
}

/// The hourglass lying on its side, 26×17, its sand settled low.
fn hourglass_flat(r: &mut Raster, p: &BossPalette, (x, y): (i32, i32)) {
    let cap = caps(p);
    block(r, (x, y, 4, 17), p, &cap);
    block(r, (x + 22, y, 4, 17), p, &cap);
    let mut g = Mask::new();
    for (j, hw) in GLASS.iter().enumerate() {
        g.rect(x + 4 + j as i32, y + 8 - hw, 1, hw * 2 + 1);
    }
    paint(r, &g, p, &glass(p));
    for (j, hw) in GLASS.iter().enumerate() {
        for i in 0..*hw {
            r.set(x + 4 + j as i32, y + 8 + i, p.accent, Kind::Fill);
        }
    }
    r.rect(x + 4, y + 1, 18, 1, INK, Kind::Ink);
    r.rect(x + 4, y + 15, 18, 1, INK, Kind::Ink);
    for yy in y..y + 17 {
        for xx in x + 4..x + 22 {
            if !g.on(xx, yy)
                && (g.on(xx, yy - 1) || g.on(xx, yy + 1))
                && yy != y + 1
                && yy != y + 15
            {
                r.set(xx, yy, INK, Kind::Ink);
            }
        }
    }
}

/// The square head: a 28×27 harbour clock with a brass frame, dot eyes
/// and one hand.
fn clock_face(
    r: &mut Raster,
    p: &BossPalette,
    (x, y): (i32, i32),
    blink: bool,
    mouth: Mouth,
    hand: bool,
) {
    let frame = p.accent;
    let frame_light = mix(p.accent, WHITE, 0.35);
    let frame_dark = mix(p.accent, INK, 0.4);
    r.rect(x, y, 28, 27, INK, Kind::Ink);
    for j in 1..26 {
        for i in 1..27 {
            let on_frame = i <= 2 || j <= 2 || i >= 25 || j >= 24;
            let c = if on_frame {
                if j == 1 || i == 1 {
                    frame_light
                } else if j == 25 || i == 26 {
                    frame_dark
                } else {
                    frame
                }
            } else if j == 3 || i == 3 {
                WHITE
            } else if j == 23 || i == 24 {
                p.light
            } else {
                p.highlight
            };
            r.set(x + i, y + j, c, Kind::Fill);
        }
    }
    // One tick at 12 (more ticks next to the eyes read as extra eyes).
    r.rect(x + 13, y + 4, 2, 2, INK, Kind::Ink);
    eye(r, x + 7, y + 9, blink, None);
    eye(r, x + 18, y + 9, blink, None);
    if hand {
        for (i, j) in [(15, 14), (15, 13), (16, 12), (16, 11), (17, 10), (17, 9)] {
            r.set(x + i, y + j, INK, Kind::Ink);
        }
        r.rect(x + 13, y + 14, 2, 2, frame_dark, Kind::Ink);
    }
    match mouth {
        Mouth::Open => r.rect(x + 12, y + 18, 4, 3, INK, Kind::Ink),
        Mouth::Down => {
            r.rect(x + 12, y + 19, 4, 1, INK, Kind::Ink);
            r.set(x + 11, y + 20, INK, Kind::Ink);
            r.set(x + 16, y + 20, INK, Kind::Ink);
        }
        Mouth::Flat => r.rect(x + 12, y + 19, 4, 1, INK, Kind::Ink),
    }
}

/// The glints on the water, as `(x, y)`.
const GLINTS: [(i32, i32); 12] = [
    (34, 52),
    (35, 52),
    (62, 49),
    (44, 71),
    (45, 71),
    (66, 75),
    (28, 62),
    (52, 58),
    (53, 58),
    (72, 83),
    (24, 83),
    (25, 83),
];

/// The water's colour at `(x, y)`: foam on exposed tops, stepped wave
/// lines across the body, glints, and the dark inside of the curl
/// (`tube`).
fn water(
    p: &BossPalette,
    w: &Mask,
    tube: Option<&Mask>,
    lines: &[i32],
    (x, y): (i32, i32),
    c: Rgb,
    n: Near,
) -> Rgb {
    if let Some(tube) = tube
        && tube.on(x, y)
    {
        return if n.up && n.lf && n.rt && n.dn {
            if y % 4 == 0 && (x >> 2) % 2 == 0 {
                mix(p.shade, p.base, 0.5)
            } else {
                p.shade
            }
        } else {
            c
        };
    }
    if !n.up {
        return if x % 4 == 1 { p.highlight } else { WHITE };
    }
    if !w.on(x, y - 2) && w.on(x, y - 1) {
        return match x % 4 {
            3 => WHITE,
            1 => p.light,
            _ => p.highlight,
        };
    }
    if GLINTS.contains(&(x, y)) {
        return p.highlight;
    }
    if c == p.base {
        let step = [0, -1, 0, 1][((x >> 2) % 4) as usize];
        if lines.iter().any(|line| y == line + step) {
            return p.light;
        }
    }
    c
}

/// The crest's lip: rows that are water, not the curl's inside.
const LIP: [(i32, i32, i32, i32); 4] = [
    (14, 15, 29, 41),
    (16, 17, 27, 36),
    (18, 19, 26, 32),
    (20, 21, 26, 30),
];

fn harbor(r: &mut Raster, p: &BossPalette, pose: Pose, f: i32, o: &Frame) -> Shadow {
    let (mut dy, mut crest_dy, mut crest_dx) = (0, 0, 0);
    let mut head = (32, 22);
    let (mut raised, mut all_down) = (false, false);
    let mut mouth = Mouth::Flat;
    let mut blink = o.blink;
    // Book ch. 6 (match): each pose moves the parts its own way.
    match pose {
        Pose::Idle | Pose::Hit => dy = i32::from(f == 1),
        Pose::Attack => {
            raised = true;
            crest_dx = if f == 1 { -2 } else { 0 };
            mouth = Mouth::Open;
        }
        Pose::Victorious => {
            raised = true;
            all_down = true;
            crest_dy = -2;
            dy = if f == 1 { -1 } else { 0 };
            mouth = Mouth::Open;
        }
        Pose::Defeated => {
            if f == 2 {
                return harbor_puddle(r, p);
            }
            crest_dy = if f == 0 { 6 } else { 16 };
            dy = if f == 0 { 4 } else { 14 };
            head.1 += if f == 0 { 4 } else { 14 };
            mouth = Mouth::Down;
            blink = f == 1;
        }
    }
    let defeated = pose == Pose::Defeated;
    let mut w = Mask::new();
    let mut tube = Mask::new();
    // The base mound on the ground (it does not bob).
    w.rows(
        &[
            (74, 74, 22, 74),
            (75, 75, 20, 76),
            (76, 77, 18, 78),
            (78, 87, 16, 80),
        ],
        0,
        0,
    );
    // The column.
    w.rows(
        &[(40, 49, 28, 70), (50, 61, 26, 72), (62, 73, 24, 74)],
        0,
        dy,
    );
    // The crest: rises on the right, arcs over and curls down to the left.
    let show_crest = !defeated || f == 0;
    let cdy = dy + crest_dy;
    if show_crest {
        w.rows(
            &[
                (3, 3, 54, 66),
                (4, 4, 50, 70),
                (5, 5, 47, 72),
                (6, 7, 43, 74),
                (8, 9, 39, 75),
                (10, 11, 35, 76),
                (12, 13, 32, 76),
                (14, 15, 29, 41),
                (16, 17, 27, 36),
                (18, 19, 26, 32),
                (20, 21, 26, 30),
                (22, 22, 27, 29),
                (14, 39, 57, 76),
                (40, 44, 57, 72),
            ],
            crest_dx,
            cdy,
        );
        tube.rect(33 + crest_dx, 14 + cdy, 24, 11);
        tube.rows(&LIP, crest_dx, cdy);
        let mut lip = Mask::new();
        lip.rows(&LIP, crest_dx, cdy);
        for i in 0..CELLS {
            if tube.0[i] && !w.0[i] {
                tube.0[i] = false;
            }
            if lip.0[i] {
                tube.0[i] = false;
            }
            if tube.0[i] {
                w.0[i] = true;
            }
        }
    }
    // The arms: the left tendril holds the hourglass at its neck; the right
    // one curls up.
    if raised {
        w.rows(&[(36, 41, 18, 28), (26, 41, 18, 23)], 0, dy);
    } else if !(defeated && f == 1) {
        w.rows(&[(51, 56, 12, 28)], 0, dy);
    }
    if !defeated {
        w.rows(
            &[(54, 58, 72, 82), (48, 53, 79, 84), (47, 47, 80, 83)],
            0,
            dy,
        );
    }
    let lines = [57 + dy, 66 + dy, 81];
    let shape = w.clone();
    let tint =
        |x: i32, y: i32, c: Rgb, n: Near| water(p, &shape, Some(&tube), &lines, (x, y), c, n);
    let wave = |clip| Paint {
        wide: true,
        clip,
        tint: Some(&tint),
        ..Paint::default()
    };
    // 1) the water, 2) the hourglass, 3) the clock face, 4) the lip again
    // in front of the face, 5) the hand over the hourglass neck.
    paint(r, &w, p, &wave(None));
    if defeated && f == 1 {
        hourglass_flat(r, p, (4, 71));
    } else if raised {
        hourglass(r, p, (4, 15 + dy), i32::from(o.sand), f, all_down);
    } else {
        hourglass(r, p, (4, 41 + dy), i32::from(o.sand), f, false);
    }
    let head_y = head.1 + if defeated { 0 } else { dy };
    clock_face(r, p, (head.0, head_y), blink, mouth, true);
    if show_crest {
        paint(r, &w, p, &wave(Some((25 + crest_dx, 14 + cdy, 13, 10))));
    }
    if !(defeated && f == 1) {
        let clip = if raised {
            (10, 26 + dy, 14, 6)
        } else {
            (9, 51 + dy, 12, 6)
        };
        paint(r, &w, p, &wave(Some(clip)));
    }
    r.outline();
    if show_crest {
        // Spray, 1 px, no outline.
        for (x, y) in [(60, 0), (47, 1), (68, 1), (41, 4), (34, 7), (77, 5)] {
            r.set(x + crest_dx, y + cdy, WHITE, Kind::Overlay);
        }
    }
    shadow(32, 3)
}

/// Defeated, last frame: the wave has run out into a puddle; the clock
/// sinks into it and the hourglass lies on its side.
fn harbor_puddle(r: &mut Raster, p: &BossPalette) -> Shadow {
    let mut w = Mask::new();
    w.rows(&[(80, 80, 14, 82), (81, 81, 10, 86), (82, 87, 6, 90)], 0, 0);
    clock_face(r, p, (40, 64), true, Mouth::Down, false);
    let shape = w.clone();
    let lines = [85];
    let tint = |x: i32, y: i32, c: Rgb, n: Near| water(p, &shape, None, &lines, (x, y), c, n);
    paint(
        r,
        &w,
        p,
        &Paint {
            wide: true,
            tint: Some(&tint),
            ..Paint::default()
        },
    );
    hourglass_flat(r, p, (6, 70));
    r.outline();
    shadow(42, 3)
}

// ---------------------------------------------------------------------------
// Figure 2: jvm-golem, the Heap Golem, built from heap objects.

/// The golem's parts, in the drawing order of a standing golem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum GolemPart {
    LegL,
    LegR,
    Pelvis,
    Belly,
    UarmL,
    FarmL,
    FistL,
    UarmR,
    FarmR,
    FistR,
    Chest,
    Head,
}

impl GolemPart {
    const STANDING: [GolemPart; 12] = [
        GolemPart::LegL,
        GolemPart::LegR,
        GolemPart::Pelvis,
        GolemPart::Belly,
        GolemPart::UarmL,
        GolemPart::FarmL,
        GolemPart::FistL,
        GolemPart::UarmR,
        GolemPart::FarmR,
        GolemPart::FistR,
        GolemPart::Chest,
        GolemPart::Head,
    ];
    /// The order of the heap on the ground.
    const PILE: [GolemPart; 12] = [
        GolemPart::LegL,
        GolemPart::LegR,
        GolemPart::Pelvis,
        GolemPart::UarmL,
        GolemPart::FarmL,
        GolemPart::Chest,
        GolemPart::UarmR,
        GolemPart::FarmR,
        GolemPart::FistR,
        GolemPart::Belly,
        GolemPart::FistL,
        GolemPart::Head,
    ];

    /// Where the part stands, `(x, y, w, h)`.
    fn rest(self) -> (i32, i32, i32, i32) {
        match self {
            GolemPart::LegL => (27, 70, 16, 19),
            GolemPart::LegR => (53, 70, 16, 19),
            GolemPart::Pelvis => (30, 61, 36, 11),
            GolemPart::Belly => (28, 48, 40, 15),
            GolemPart::Chest => (24, 34, 48, 16),
            GolemPart::UarmL => (12, 36, 14, 14),
            GolemPart::FarmL => (10, 49, 14, 14),
            GolemPart::FistL => (9, 62, 16, 12),
            GolemPart::UarmR => (70, 36, 14, 14),
            GolemPart::FarmR => (72, 49, 14, 14),
            GolemPart::FistR => (71, 62, 16, 12),
            GolemPart::Head => (34, 8, 28, 27),
        }
    }

    /// The part's reference slots.
    fn dots(self) -> &'static [(i32, i32)] {
        match self {
            GolemPart::LegL => &[(4, 8)],
            GolemPart::LegR => &[(9, 8)],
            GolemPart::Belly => &[(6, 7), (30, 7)],
            GolemPart::Chest => &[(8, 7), (22, 6), (37, 7)],
            GolemPart::UarmL => &[(5, 6)],
            GolemPart::FistL => &[(6, 6)],
            GolemPart::UarmR => &[(6, 6)],
            GolemPart::FistR => &[(7, 6)],
            _ => &[],
        }
    }

    fn right_side(self) -> bool {
        matches!(
            self,
            GolemPart::LegR | GolemPart::UarmR | GolemPart::FarmR | GolemPart::FistR
        )
    }
}

fn golem(r: &mut Raster, p: &BossPalette, pose: Pose, f: i32, o: &Frame, portrait: bool) -> Shadow {
    use GolemPart as G;
    // Book ch. 8 (HashMap): each part's box, changed by the pose.
    let mut at: HashMap<GolemPart, (i32, i32, i32, i32)> =
        G::STANDING.iter().map(|&k| (k, k.rest())).collect();
    let shift =
        |at: &mut HashMap<_, (i32, i32, i32, i32)>, keys: &[GolemPart], dx: i32, dy: i32| {
            for k in keys {
                if let Some(b) = at.get_mut(k) {
                    b.0 += dx;
                    b.1 += dy;
                }
            }
        };
    let upper = [
        G::Pelvis,
        G::Belly,
        G::Chest,
        G::UarmL,
        G::FarmL,
        G::FistL,
        G::UarmR,
        G::FarmR,
        G::FistR,
        G::Head,
    ];
    let mut blink = o.blink;
    let mut mouth = Mouth::Flat;
    // The portrait crop shows the head block only: no reference lines.
    let mut lines = !portrait;
    let mut pile = false;
    match pose {
        Pose::Idle | Pose::Hit if f == 1 => {
            let moved: Vec<GolemPart> = upper.iter().copied().filter(|k| *k != G::Pelvis).collect();
            shift(&mut at, &moved, 0, 1);
        }
        Pose::Attack | Pose::Victorious => {
            if f == 0 && pose == Pose::Attack {
                at.insert(G::UarmR, (70, 36, 14, 14));
                at.insert(G::FarmR, (83, 37, 13, 12));
                at.insert(G::FistR, (83, 25, 13, 13));
            } else {
                at.insert(G::UarmR, (70, 23, 14, 14));
                at.insert(G::FarmR, (72, 11, 14, 13));
                at.insert(G::FistR, (71, 1, 16, 11));
            }
            if pose == Pose::Victorious {
                at.insert(G::UarmL, (12, 23, 14, 14));
                at.insert(G::FarmL, (10, 11, 14, 13));
                at.insert(G::FistL, (9, 1, 16, 11));
                if f == 1 {
                    shift(&mut at, &upper, 0, -1);
                }
            }
            mouth = Mouth::Open;
        }
        Pose::Defeated => {
            mouth = Mouth::Down;
            match f {
                0 => {
                    shift(&mut at, &[G::Head], 0, 3);
                    shift(&mut at, &[G::UarmL, G::FarmL, G::FistL], -1, 2);
                    shift(&mut at, &[G::UarmR, G::FarmR, G::FistR], 1, 2);
                    shift(&mut at, &[G::Chest], 0, 1);
                }
                1 => {
                    blink = true;
                    lines = false;
                    for (k, b) in [
                        (G::Head, (36, 24, 28, 27)),
                        (G::Chest, (25, 46, 48, 16)),
                        (G::Belly, (28, 58, 40, 15)),
                        (G::UarmL, (8, 58, 14, 14)),
                        (G::FarmL, (6, 71, 14, 14)),
                        (G::FistL, (12, 77, 16, 12)),
                        (G::UarmR, (74, 58, 14, 14)),
                        (G::FarmR, (78, 71, 14, 14)),
                        (G::FistR, (68, 77, 16, 12)),
                    ] {
                        at.insert(k, b);
                    }
                }
                _ => {
                    // Collected: the objects lie in a heap on the ground.
                    blink = true;
                    lines = false;
                    pile = true;
                    for (k, b) in [
                        (G::LegL, (14, 75, 19, 14)),
                        (G::LegR, (62, 75, 19, 14)),
                        (G::Pelvis, (30, 78, 36, 11)),
                        (G::Belly, (34, 66, 30, 13)),
                        (G::Chest, (26, 72, 9, 8)),
                        (G::UarmL, (4, 76, 12, 13)),
                        (G::FarmL, (80, 76, 12, 13)),
                        (G::FistL, (44, 52, 13, 12)),
                        (G::UarmR, (22, 64, 13, 12)),
                        (G::FarmR, (64, 63, 13, 13)),
                        (G::FistR, (78, 64, 12, 12)),
                        (G::Head, (34, 40, 28, 27)),
                    ] {
                        at.insert(k, b);
                    }
                }
            }
        }
        _ => {}
    }
    let order = if pile { G::PILE } else { G::STANDING };
    for k in order {
        let (x, y, w, h) = at[&k];
        let mut dots: Vec<(i32, i32)> = k.dots().to_vec();
        if pile && k != G::Head {
            dots.retain(|(dx, dy)| dx + 2 < w - 1 && dy + 2 < h - 1);
        }
        if k == G::FarmR && pose == Pose::Attack && f == 0 {
            dots.clear();
        }
        let part = Part {
            header: true,
            dots,
            // Right-hand parts sit one tone darker (light from the top left).
            base: k.right_side().then(|| mix(p.base, p.shade, 0.25)),
            ..Part::default()
        };
        block(r, (x, y, w, h), p, &part);
    }
    let (hx, hy, _, _) = at[&G::Head];
    eye(r, hx + 8, hy + 11, blink, None);
    eye(r, hx + 17, hy + 11, blink, None);
    mouth6(r, hx, hy, mouth);
    r.outline();
    if lines {
        // References: thin 1 px lines from slot to slot, drawn over.
        let rf = p.accent;
        let (cx, cy, _, _) = at[&G::Chest];
        let (_, by, _, _) = at[&G::Belly];
        let (ux, uy, _, _) = at[&G::UarmL];
        let (vx, vy, _, _) = at[&G::UarmR];
        for y in cy + 8..=by + 7 {
            r.set(cx + 9, y, rf, Kind::Overlay);
        }
        if uy + 7 == cy + 8 || uy + 6 == cy + 8 || (uy - G::UarmL.rest().1).abs() <= 3 {
            for x in ux + 6..=cx + 9 {
                r.set(x, cy + 8, rf, Kind::Overlay);
            }
        }
        if (vy - G::UarmR.rest().1).abs() <= 3 {
            for x in cx + 38..=vx + 7 {
                r.set(x, cy + 8, rf, Kind::Overlay);
            }
        }
        for y in hy + 26..=cy + 7 {
            r.set(cx + 23, y, rf, Kind::Overlay);
        }
    }
    shadow(if pile { 42 } else { 36 }, 3)
}

// ---------------------------------------------------------------------------
// Figure 3: jvm-null-pointer, the hollow NullPointer.

/// Where the NullPointer's arrow points.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arrow {
    Side,
    Thrust,
    Up45,
    Up,
}

/// How much of its outline is left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Dash {
    Left,
    All,
    Most,
}

fn null_pointer(r: &mut Raster, p: &BossPalette, pose: Pose, f: i32, o: &Frame) -> Shadow {
    let (mut dy, mut flare) = (0, 0);
    let mut blink = o.blink;
    let mut arrow = Arrow::Side;
    let mut dash = Dash::Left;
    let mut fill_a = 0.3_f32;
    let mut frag = false;
    match pose {
        Pose::Idle | Pose::Hit => dy = if f == 1 { -1 } else { 0 },
        Pose::Attack => arrow = if f == 0 { Arrow::Up45 } else { Arrow::Thrust },
        Pose::Victorious => {
            arrow = Arrow::Up;
            flare = 2;
            dy = if f == 1 { -1 } else { 0 };
        }
        Pose::Defeated => {
            dash = if f == 0 { Dash::All } else { Dash::Most };
            let k = f.clamp(0, 2) as usize;
            dy = [2, 5, 10][k];
            fill_a = [0.25, 0.14, 0.0][k];
            frag = f == 2;
            blink = f >= 1;
        }
    }
    let mut c = Mask::new();
    c.rows(
        &[
            (8, 8, 40, 56),
            (9, 9, 37, 59),
            (10, 10, 35, 61),
            (11, 11, 33, 63),
            (12, 13, 32, 64),
            (14, 36, 31, 65),
            (37, 40, 29, 67),
            (41, 44, 27, 69),
            (45, 56, 26 - flare, 70 + flare),
            (57, 66, 25 - flare, 71 + flare),
            (67, 72, 24 - flare, 72 + flare),
        ],
        0,
        dy,
    );
    let teeth = [3, 5, 2, 4, 1, 5, 3, 4, 2, 5, 3, 4, 2];
    for (k, tooth) in teeth.iter().enumerate() {
        let x0 = 24 - flare + k as i32 * 4;
        c.rect(x0, 73 + dy, 4.min(73 + flare - x0), tooth + 1);
    }
    // The sleeve of the pointing arm.
    match arrow {
        Arrow::Side => {
            c.rect(64, 44 + dy, 16, 6);
        }
        Arrow::Thrust => {
            c.rect(64, 44 + dy, 19, 6);
        }
        Arrow::Up45 => {
            c.rect(64, 42 + dy, 8, 6)
                .rect(68, 38 + dy, 7, 6)
                .rect(72, 34 + dy, 6, 6);
        }
        Arrow::Up => {
            c.rect(66, 18 + dy, 6, 28);
        }
    }
    // Off the ground: nothing below y 86.
    c.cut(0, 86, 96, 10);
    let head = (35, 14 + dy);
    // 1) the hollow: a faint fill, the stage shows through.
    if fill_a > 0.0 {
        for y in 0..SIZE {
            for x in 0..SIZE {
                if c.on(x, y) {
                    r.set_a(x, y, p.base, Kind::Translucent, fill_a);
                }
            }
        }
    }
    // 2) the double line: ink outside, a lit rim inside.
    let keep = |x: i32, y: i32| -> bool {
        if frag {
            return false;
        }
        match dash {
            Dash::All => ((x + y) >> 2) % 2 == 0,
            Dash::Most => ((x + y) >> 2) % 3 == 0,
            // The dashed segment, the figure's motif.
            Dash::Left if x < 40 && y > 44 + dy && y < 72 + dy => (y - dy).div_euclid(3) % 2 == 0,
            Dash::Left => true,
        }
    };
    for y in 0..SIZE {
        for x in 0..SIZE {
            if c.on(x, y) {
                let (u, l, d, rr) = (
                    !c.on(x, y - 1),
                    !c.on(x - 1, y),
                    !c.on(x, y + 1),
                    !c.on(x + 1, y),
                );
                if (u || l || d || rr) && keep(x, y) {
                    r.set(
                        x,
                        y,
                        if u || l { p.highlight } else { p.light },
                        Kind::Overlay,
                    );
                }
            } else if (c.on(x - 1, y) || c.on(x + 1, y) || c.on(x, y - 1) || c.on(x, y + 1))
                && keep(x, y)
            {
                r.set(x, y, INK, Kind::Ink);
            }
        }
    }
    // 3) the head: an empty square frame, two dot eyes floating inside.
    if !frag {
        let (hx, hy) = head;
        let keep_head = |x: i32, y: i32| dash != Dash::Most || keep(x, y);
        let inside = mix(INK, p.shade, 0.25);
        let inside_a = if pose == Pose::Defeated { 0.5 } else { 0.85 };
        for j in 0..24 {
            for i in 0..26 {
                let edge = i == 0 || j == 0 || i == 25 || j == 23;
                let rim = i == 1 || j == 1 || i == 24 || j == 22;
                if edge {
                    if keep_head(hx + i, hy + j) {
                        r.set(hx + i, hy + j, INK, Kind::Ink);
                    }
                } else if rim {
                    if keep_head(hx + i, hy + j) {
                        let c = if i == 1 || j == 1 {
                            p.highlight
                        } else {
                            p.light
                        };
                        r.set(hx + i, hy + j, c, Kind::Overlay);
                    }
                } else {
                    r.set_a(hx + i, hy + j, inside, Kind::Translucent, inside_a);
                }
            }
        }
        // A cold blue dot, dark enough for the white highlight to read.
        let eye_c = if blink {
            p.accent
        } else {
            mix(p.accent, rgb(0x1c4f8f), 0.45)
        };
        eye(r, hx + 7, hy + 9, blink, Some(eye_c));
        eye(r, hx + 16, hy + 9, blink, Some(eye_c));
    } else {
        // Only broken dashes of the outline and the two eyes remain.
        for (x, y, w, h) in [
            (22, 84, 4, 1),
            (30, 86, 3, 1),
            (38, 83, 1, 3),
            (57, 85, 4, 1),
            (66, 83, 3, 1),
            (73, 86, 4, 1),
            (27, 80, 1, 3),
            (70, 79, 1, 3),
            (48, 86, 3, 1),
        ] {
            r.rect(x, y, w, h, p.light, Kind::Overlay);
            r.rect(x, y + h, w, 1, INK, Kind::Ink);
        }
        eye(r, 42, 79, true, Some(p.accent));
        eye(r, 51, 79, true, Some(p.accent));
    }
    // 4) the arrow: a solid pointer at the end of the sleeve, pointing at
    // nothing.
    let mut a = Mask::new();
    match arrow {
        Arrow::Side | Arrow::Thrust => {
            let ax = if arrow == Arrow::Side { 80 } else { 83 };
            for j in -6_i32..=6 {
                let extra = i32::from(j.abs() < 1);
                a.span(47 + dy + j, ax, ax + 11 - 2 * j.abs() + extra);
            }
            a.rect(ax - 2, 46 + dy, 3, 3);
        }
        Arrow::Up45 => {
            let (tx, ty, len) = (90, 20 + dy, 11);
            for j in 0..=len {
                a.span(ty + j, tx - (len - j), tx);
            }
            for k in 0..6 {
                a.rect(77 + k, 33 + dy - k, 3, 3);
            }
        }
        Arrow::Up => {
            for j in -6_i32..=6 {
                a.rect(69 + j, 6 + dy + 2 * j.abs(), 1, 12 - 2 * j.abs());
            }
            a.rect(67, 16 + dy, 4, 3);
        }
    }
    if !frag {
        if dash == Dash::Most {
            for y in 0..SIZE {
                for x in 0..SIZE {
                    if !keep(x, y) {
                        a.cut(x, y, 1, 1);
                    }
                }
            }
        }
        let tones = Paint {
            base: Some(p.accent),
            light: Some(mix(p.accent, WHITE, 0.45)),
            shade: Some(mix(p.accent, INK, 0.4)),
            hi: Some(WHITE),
            ..Paint::default()
        };
        paint(r, &a, p, &tones);
        r.outline();
    }
    Shadow {
        sx: 48,
        rx: 18,
        ry: 2,
        alpha: 0.22,
    }
}

// ---------------------------------------------------------------------------
// The generic figure: a square-headed sentinel with the boss's initials on
// a crest plate.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SentPart {
    LegL,
    LegR,
    ArmL,
    ArmR,
    Torso,
    PadL,
    PadR,
    Head,
    Crest,
}

impl SentPart {
    const STANDING: [SentPart; 9] = [
        SentPart::LegL,
        SentPart::LegR,
        SentPart::ArmL,
        SentPart::ArmR,
        SentPart::Torso,
        SentPart::PadL,
        SentPart::PadR,
        SentPart::Head,
        SentPart::Crest,
    ];
    const PILE: [SentPart; 9] = [
        SentPart::LegL,
        SentPart::LegR,
        SentPart::PadL,
        SentPart::PadR,
        SentPart::Torso,
        SentPart::Crest,
        SentPart::ArmL,
        SentPart::ArmR,
        SentPart::Head,
    ];

    fn rest(self) -> (i32, i32, i32, i32) {
        match self {
            SentPart::LegL => (35, 73, 11, 16),
            SentPart::LegR => (50, 73, 11, 16),
            SentPart::ArmL => (19, 51, 11, 22),
            SentPart::ArmR => (66, 51, 11, 22),
            SentPart::Torso => (28, 42, 40, 34),
            SentPart::PadL => (16, 38, 19, 15),
            SentPart::PadR => (61, 38, 19, 15),
            SentPart::Head => (34, 13, 28, 28),
            SentPart::Crest => (45, 4, 6, 10),
        }
    }
}

fn sentinel(
    r: &mut Raster,
    p: &BossPalette,
    pose: Pose,
    f: i32,
    o: &Frame,
    initials: &str,
) -> Shadow {
    use SentPart as S;
    let mut at: HashMap<SentPart, (i32, i32, i32, i32)> =
        S::STANDING.iter().map(|&k| (k, k.rest())).collect();
    let shift = |at: &mut HashMap<_, (i32, i32, i32, i32)>, keys: &[SentPart], dx: i32, dy: i32| {
        for k in keys {
            if let Some(b) = at.get_mut(k) {
                b.0 += dx;
                b.1 += dy;
            }
        }
    };
    let up = [
        S::ArmL,
        S::ArmR,
        S::Torso,
        S::PadL,
        S::PadR,
        S::Head,
        S::Crest,
    ];
    let mut blink = o.blink;
    let mut mouth = Mouth::Flat;
    let mut pile = false;
    match pose {
        Pose::Idle | Pose::Hit if f == 1 => shift(&mut at, &up, 0, 1),
        Pose::Attack => {
            at.insert(
                S::ArmR,
                if f == 0 {
                    (72, 45, 22, 11)
                } else {
                    (66, 20, 11, 22)
                },
            );
            mouth = Mouth::Open;
        }
        Pose::Victorious => {
            at.insert(S::ArmR, (66, 20, 11, 22));
            at.insert(S::ArmL, (19, 20, 11, 22));
            if f == 1 {
                shift(&mut at, &up, 0, -1);
            }
            mouth = Mouth::Open;
        }
        Pose::Defeated => {
            mouth = Mouth::Down;
            match f {
                0 => {
                    shift(&mut at, &up, 0, 3);
                    shift(&mut at, &[S::Head, S::Crest], 0, 2);
                }
                1 => {
                    shift(&mut at, &up, 0, 12);
                    shift(&mut at, &[S::Head, S::Crest], 2, 4);
                    at.insert(S::LegL, (33, 79, 12, 10));
                    at.insert(S::LegR, (51, 79, 12, 10));
                    blink = true;
                }
                _ => {
                    pile = true;
                    blink = true;
                    for (k, b) in [
                        (S::LegL, (8, 78, 16, 11)),
                        (S::LegR, (72, 78, 16, 11)),
                        (S::Torso, (26, 66, 44, 23)),
                        (S::PadL, (10, 66, 19, 13)),
                        (S::PadR, (66, 64, 19, 13)),
                        (S::ArmL, (4, 84, 20, 5)),
                        (S::ArmR, (70, 84, 22, 5)),
                        (S::Head, (36, 40, 28, 28)),
                        (S::Crest, (16, 77, 10, 6)),
                    ] {
                        at.insert(k, b);
                    }
                }
            }
        }
        _ => {}
    }
    let order = if pile { S::PILE } else { S::STANDING };
    for k in order {
        let (x, y, w, h) = at[&k];
        match k {
            S::Crest => {
                // A stepped fin on the helm, with its own outline, laid
                // over by index (as the reference does).
                let mut m = Mask::new();
                if w > h {
                    m.rect(x, y + 2, w, h - 2).rect(x + 2, y, w - 4, 2);
                } else {
                    m.rect(x + 2, y, 2, 2)
                        .rect(x + 1, y + 2, 4, 3)
                        .rect(x, y + 5, w, h - 5);
                }
                let mut fin = Raster::new();
                let tones = Paint {
                    base: Some(p.accent),
                    light: Some(mix(p.accent, WHITE, 0.4)),
                    shade: Some(mix(p.accent, INK, 0.35)),
                    hi: Some(WHITE),
                    ..Paint::default()
                };
                paint(&mut fin, &m, p, &tones);
                fin.outline();
                for i in 0..CELLS {
                    if let Some(c) = fin.col[i] {
                        r.col[i] = Some(c);
                        r.kind[i] = Kind::Ink;
                        r.alpha[i] = 1.0;
                    }
                }
            }
            S::PadL | S::PadR => {
                let part = if k == S::PadR {
                    Part {
                        base: Some(mix(p.light, p.base, 0.4)),
                        light: Some(p.highlight),
                        ..Part::default()
                    }
                } else {
                    Part {
                        base: Some(p.light),
                        light: Some(p.highlight),
                        ..Part::default()
                    }
                };
                block(r, (x, y, w, h), p, &part);
            }
            _ => {
                let right = matches!(k, S::LegR | S::ArmR);
                let part = Part {
                    base: right.then(|| mix(p.base, p.shade, 0.25)),
                    ..Part::default()
                };
                block(r, (x, y, w, h), p, &part);
                if matches!(k, S::ArmL | S::ArmR) && !pile {
                    let hand = Part {
                        base: Some(p.light),
                        light: Some(p.highlight),
                        ..Part::default()
                    };
                    if h > w {
                        let hy = if y < 38 { y - 4 } else { y + h - 4 };
                        block(r, (x - 1, hy, w + 2, 7), p, &hand);
                    } else {
                        block(r, (x + w - 4, y - 1, 7, h + 2), p, &hand);
                    }
                }
                if matches!(k, S::LegL | S::LegR) && h > 9 {
                    // Boots.
                    r.rect(
                        x + 1,
                        y + h - 5,
                        w - 2,
                        4,
                        mix(p.shade, INK, 0.3),
                        Kind::Fill,
                    );
                    r.rect(
                        x + 1,
                        y + h - 5,
                        w - 2,
                        1,
                        mix(p.shade, p.base, 0.3),
                        Kind::Fill,
                    );
                }
                if k == S::Torso && !pile {
                    // The belt and its buckle.
                    r.rect(x + 1, y + h - 6, w - 2, 3, p.shade, Kind::Fill);
                    r.rect(x + w / 2 - 3, y + h - 7, 6, 5, INK, Kind::Ink);
                    r.rect(x + w / 2 - 2, y + h - 6, 4, 3, p.accent, Kind::Fill);
                }
            }
        }
    }
    // The crest plate on the chest: a shield with a stepped point, with the
    // initials.
    let (tx, ty, _, _) = at[&S::Torso];
    let (px, py) = if pile {
        (tx + 11, ty + 2)
    } else {
        (tx + 9, ty + 3)
    };
    let rows = if pile { 16 } else { 22 };
    let mut plate = Mask::new();
    for j in 0..rows {
        let inset = if j < rows - 7 {
            0.0
        } else {
            f64::from(j - (rows - 7)) * 1.5
        };
        // `Math.round` of the reference: halves go up.
        let inset = (inset + 0.5).floor() as i32;
        plate.span(py + j, px + inset, px + 22 - inset);
    }
    let rim_light = mix(p.accent, WHITE, 0.4);
    let rim_dark = mix(p.accent, INK, 0.3);
    for y in 0..SIZE {
        for x in 0..SIZE {
            if !plate.on(x, y) {
                continue;
            }
            let edge = !plate.on(x - 1, y)
                || !plate.on(x + 1, y)
                || !plate.on(x, y - 1)
                || !plate.on(x, y + 1);
            let rim = !edge
                && (!plate.on(x - 2, y)
                    || !plate.on(x + 2, y)
                    || !plate.on(x, y - 2)
                    || !plate.on(x, y + 2));
            let (c, kind) = if edge {
                (INK, Kind::Ink)
            } else if rim {
                let lit = !plate.on(x - 2, y) || !plate.on(x, y - 2);
                (if lit { rim_light } else { rim_dark }, Kind::Fill)
            } else {
                (p.highlight, Kind::Fill)
            };
            r.set(x, y, c, kind);
        }
    }
    let shown: String = initials.chars().take(2).collect();
    text5(
        r,
        if shown.is_empty() { "?" } else { &shown },
        px + 11,
        py + 5,
        INK,
    );
    let (hx, hy, _, _) = at[&S::Head];
    eye(r, hx + 7, hy + 11, blink, None);
    eye(r, hx + 18, hy + 11, blink, None);
    mouth6(r, hx, hy, mouth);
    // A visor band: one darker row across the brow.
    for i in 2..26 {
        r.set(hx + i, hy + 7, p.shade, Kind::Fill);
    }
    r.outline();
    shadow(if pile { 42 } else { 30 }, 3)
}

// ---------------------------------------------------------------------------
// The stage and the whole picture.

/// A 96×96 RGBA picture (or a crop of one).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    data: Vec<u8>,
}

impl Picture {
    fn filled(w: i32, h: i32, c: Rgb) -> Picture {
        let mut data = Vec::with_capacity((w * h * 4) as usize);
        for _ in 0..w * h {
            data.extend_from_slice(&[c[0], c[1], c[2], 255]);
        }
        Picture { w, h, data }
    }

    /// A picture with nothing on it: every pixel transparent.
    fn transparent(w: i32, h: i32) -> Picture {
        Picture {
            w,
            h,
            data: vec![0; (w * h * 4) as usize],
        }
    }

    /// The bytes, ready for `ImageData`.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The colour at `(x, y)`.
    pub fn at(&self, x: i32, y: i32) -> Rgb {
        let i = ((y * self.w + x) * 4) as usize;
        [self.data[i], self.data[i + 1], self.data[i + 2]]
    }

    /// Lays `c` over a rectangle at opacity `a` (a canvas `fillRect`).
    fn fill(&mut self, (x, y, w, h): (i32, i32, i32, i32), c: Rgb, a: f64) {
        for yy in y.max(0)..(y + h).min(self.h) {
            for xx in x.max(0)..(x + w).min(self.w) {
                self.blend(xx, yy, c, a);
            }
        }
    }

    fn blend(&mut self, x: i32, y: i32, c: Rgb, a: f64) {
        let i = ((y * self.w + x) * 4) as usize;
        for k in 0..3 {
            let v = f64::from(self.data[i + k]) * (1.0 - a) + f64::from(c[k]) * a;
            self.data[i + k] = v.round().clamp(0.0, 255.0) as u8;
        }
    }

    /// The opacity at `(x, y)`, 0 (nothing) to 255 (tests only).
    #[cfg(test)]
    pub fn alpha_at(&self, x: i32, y: i32) -> u8 {
        self.data[((y * self.w + x) * 4 + 3) as usize]
    }

    /// Lays `c` at opacity `a` over what is at `(x, y)`, which may itself
    /// be see-through (a canvas's "source-over" on straight alpha).
    fn over(&mut self, x: i32, y: i32, c: Rgb, a: f64) {
        let i = ((y * self.w + x) * 4) as usize;
        let below = f64::from(self.data[i + 3]) / 255.0;
        let out = a + below * (1.0 - a);
        if out <= 0.0 {
            return;
        }
        for k in 0..3 {
            let v = (f64::from(c[k]) * a + f64::from(self.data[i + k]) * below * (1.0 - a)) / out;
            self.data[i + k] = v.round().clamp(0.0, 255.0) as u8;
        }
        self.data[i + 3] = (out * 255.0).round().clamp(0.0, 255.0) as u8;
    }

    /// The `side`×`side` square whose top-left corner is `(x, y)`.
    fn crop(&self, (x, y): (i32, i32), side: i32) -> Picture {
        let mut out = Picture::filled(side, side, [0, 0, 0]);
        for j in 0..side {
            for i in 0..side {
                let c = self.at(x + i, y + j);
                let k = ((j * side + i) * 4) as usize;
                out.data[k..k + 3].copy_from_slice(&c);
            }
        }
        out
    }
}

/// The stage behind a figure: a plain dark floor of 32×32 tiles in the
/// island's palette, a stepped vignette, and the night's blue when
/// `night`.
fn stage(p: &BossPalette, night: bool) -> Picture {
    let back = mix(p.shade, INK, 0.72);
    let back_light = mix(p.shade, INK, 0.6);
    let tile = mix(p.shade, INK, 0.38);
    let tile_light = mix(p.shade, INK, 0.2);
    let seam = mix(p.shade, INK, 0.7);
    let mut pic = Picture::filled(SIZE, SIZE, back);
    // Faint courses on the back wall.
    pic.fill((0, 8, SIZE, 1), back_light, 1.0);
    pic.fill((0, 24, SIZE, 1), back_light, 1.0);
    pic.fill((0, 46, SIZE, 2), seam, 1.0);
    for ty in (32..SIZE).step_by(32) {
        let off = if (ty / 32) % 2 == 1 { 16 } else { 0 };
        if ty + 32 <= 48 {
            continue;
        }
        for tx in (-32..SIZE).step_by(32) {
            let x = tx + off;
            let y0 = ty.max(48);
            let h = ty + 32 - y0;
            pic.fill((x, y0, 32, h), tile, 1.0);
            if ty >= 48 {
                pic.fill((x, ty, 32, 1), tile_light, 1.0);
            }
            pic.fill((x, y0, 1, h), tile_light, 1.0);
            pic.fill((x + 31, y0, 1, h), seam, 1.0);
            pic.fill((x, ty + 31, 32, 1), seam, 1.0);
            // A few fixed specks per tile.
            pic.fill((x + 7, y0 + 5, 1, 1), tile_light, 1.0);
            pic.fill((x + 21, y0 + 11, 2, 1), seam, 1.0);
            pic.fill((x + 13, (ty + 25).min(SIZE - 1), 1, 1), tile_light, 1.0);
        }
    }
    // A stepped vignette: two rings, then the corners once more.
    let dark = [8, 6, 14];
    for (i, a) in [(0, 0.24), (5, 0.12)] {
        pic.fill((i, i, SIZE - 2 * i, 5), dark, a);
        pic.fill((i, SIZE - i - 5, SIZE - 2 * i, 5), dark, a);
        pic.fill((i, i + 5, 5, SIZE - 2 * i - 10), dark, a);
        pic.fill((SIZE - i - 5, i + 5, 5, SIZE - 2 * i - 10), dark, a);
    }
    for (x, y) in [
        (0, 0),
        (SIZE - 12, 0),
        (0, SIZE - 12),
        (SIZE - 12, SIZE - 12),
    ] {
        pic.fill((x, y, 12, 12), dark, 0.12);
    }
    if night {
        pic.fill((0, 0, SIZE, SIZE), [10, 12, 40], 0.32);
    }
    pic
}

/// What to draw: the boss, one frame, by day or night, whole or as the
/// head crop.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ArtKey {
    pub boss: String,
    pub frame: Frame,
    pub night: bool,
    pub portrait: bool,
}

impl ArtKey {
    pub fn new(boss: &BossId, frame: Frame, night: bool, portrait: bool) -> ArtKey {
        ArtKey {
            boss: boss.to_string(),
            frame,
            night,
            portrait,
        }
    }
}

/// The figure of `look` in `frame` on its stage: 96×96, or the 36×36 head
/// crop when `portrait` (idle frame 0, no reference lines).
pub fn draw(look: &BossLook, frame: Frame, night: bool, portrait: bool) -> Picture {
    let frame = if portrait {
        Frame::still(Pose::Idle, 0)
    } else {
        frame
    };
    let (r, sh, dx) = figure(look, frame, portrait);
    let mut pic = stage(&look.palette, night);
    lay_down(&mut pic, &r, &sh, dx, Picture::blend);
    if portrait {
        pic.crop(look.figure.portrait_at(), PORTRAIT)
    } else {
        pic
    }
}

/// The figure of `look` in `frame` with its shadow and nothing behind
/// them: 96×96, transparent around the figure, for the arena's dais (M4
/// Task 14), where the floor and the night are the scene's own. The feet
/// stand on row 88 (`STANDING_FEET`), like on the stage.
pub fn standing(look: &BossLook, frame: Frame) -> Picture {
    let (r, sh, dx) = figure(look, frame, false);
    let mut pic = Picture::transparent(SIZE, SIZE);
    lay_down(&mut pic, &r, &sh, dx, Picture::over);
    pic
}

/// The row of a 96×96 picture the figure stands on.
pub const STANDING_FEET: i32 = GROUND;

/// Draws the figure of `look` in `frame`: the raster, its shadow and how
/// far the hit's knock-back moved it.
fn figure(look: &BossLook, frame: Frame, portrait: bool) -> (Raster, Shadow, i32) {
    let p = &look.palette;
    let pose = frame.pose;
    let f = i32::from(frame.frame.min(pose.frames() - 1));
    let mut r = Raster::new();
    // The hit is the idle frame 0, knocked back 1, 2, 1 px, flashing white
    // on its first frame.
    let dx = if pose == Pose::Hit {
        [1, 2, 1][f as usize]
    } else {
        0
    };
    r.ox = dx;
    let (pose_drawn, f_drawn) = if pose == Pose::Hit {
        (Pose::Idle, 0)
    } else {
        (pose, f)
    };
    let sh = match look.figure {
        Figure::Harbor => harbor(&mut r, p, pose_drawn, f_drawn, &frame),
        Figure::Golem => golem(&mut r, p, pose_drawn, f_drawn, &frame, portrait),
        Figure::NullPointer => null_pointer(&mut r, p, pose_drawn, f_drawn, &frame),
        Figure::Generic => sentinel(&mut r, p, pose_drawn, f_drawn, &frame, &look.initials),
    };
    if pose == Pose::Hit && f == 0 {
        for i in 0..CELLS {
            match r.kind[i] {
                Kind::Fill | Kind::Overlay => r.col[i] = Some(WHITE),
                Kind::Translucent => {
                    r.col[i] = Some(WHITE);
                    r.alpha[i] = r.alpha[i].max(0.7);
                }
                _ => {}
            }
        }
    }
    (r, sh, dx)
}

/// Lays the shadow, then the figure, on `pic` with `paint` (blending onto
/// an opaque stage, or laying over a transparent picture).
// Book ch. 13 (closures and function pointers): `Picture::blend` and
// `Picture::over` are both `fn(&mut Picture, i32, i32, Rgb, f64)`, so the
// caller picks how each pixel is laid by passing the method itself.
fn lay_down(
    pic: &mut Picture,
    r: &Raster,
    sh: &Shadow,
    dx: i32,
    paint: fn(&mut Picture, i32, i32, Rgb, f64),
) {
    // The shadow on the ground: a stepped ellipse (it stays on the ground
    // under a floating figure).
    let cx = sh.sx + dx;
    let ry = f64::from(sh.ry) + 0.5;
    for j in -sh.ry..=sh.ry {
        let half = (f64::from(sh.rx) * (1.0 - f64::from(j * j) / (ry * ry)).max(0.0).sqrt()).floor()
            as i32;
        let y = GROUND + j;
        if !(0..SIZE).contains(&y) {
            continue;
        }
        for x in (cx - half).max(0)..=(cx + half).min(SIZE - 1) {
            paint(pic, x, y, [0, 0, 0], sh.alpha);
        }
    }
    for y in 0..SIZE {
        for x in 0..SIZE {
            let i = (y * SIZE + x) as usize;
            if let Some(c) = r.col[i] {
                paint(pic, x, y, c, f64::from(r.alpha[i]));
            }
        }
    }
}

/// Each picture made once. `T` is what the caller keeps per picture (a
/// canvas in the browser, the picture itself in the tests).
// Book ch. 10 (generics): the cache does not care what it holds, so the
// host tests can count how often it draws without a browser.
#[derive(Debug)]
pub struct FigureCache<T> {
    made: HashMap<ArtKey, T>,
}

impl<T> Default for FigureCache<T> {
    fn default() -> FigureCache<T> {
        FigureCache {
            made: HashMap::new(),
        }
    }
}

impl<T: Clone> FigureCache<T> {
    /// The picture for `key`: made by `make` the first time, the kept one
    /// after that.
    pub fn get_or_make(&mut self, key: ArtKey, make: impl FnOnce() -> T) -> T {
        // Book ch. 8 (the entry API): one lookup finds the slot, and
        // `or_insert_with` runs `make` only when it is empty.
        self.made.entry(key).or_insert_with(make).clone()
    }

    /// How many pictures are kept.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.made.len()
    }
}

/// The figure's frame `ms` milliseconds into the pose `pose` started at
/// `started` (stepped, no easing); `still` (reduced motion, screenshots)
/// stops the idle loop on frame 0 and an ending on its last pose.
pub fn frame_at(pose: Pose, since: f64, now: f64, still: bool) -> Frame {
    let t = (now - since).max(0.0);
    let idle = Frame {
        pose: Pose::Idle,
        frame: if still {
            0
        } else {
            ((now / 500.0) as u64 % 2) as u8
        },
        blink: !still && now.rem_euclid(3600.0) < 160.0,
        sand: if still {
            1
        } else {
            ((now / 600.0) as u64 % 4) as u8
        },
    };
    match pose {
        Pose::Defeated => Frame::still(
            Pose::Defeated,
            if still { 2 } else { ((t / 320.0) as u8).min(2) },
        ),
        Pose::Victorious => Frame::still(
            Pose::Victorious,
            if still {
                0
            } else {
                ((now / 500.0) as u64 % 2) as u8
            },
        ),
        _ if still => idle,
        Pose::Hit if t < 330.0 => Frame::still(Pose::Hit, (t / 110.0) as u8),
        Pose::Attack if t < 520.0 => Frame::still(Pose::Attack, (t / 260.0) as u8),
        _ => idle,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has_colour(pic: &Picture, c: Rgb) -> bool {
        (0..pic.h).any(|y| (0..pic.w).any(|x| pic.at(x, y) == c))
    }

    #[test]
    fn standing_figure_has_no_stage() {
        // The dais's figure: the golem with its shadow, and nothing around
        // them, so the arena's floor shows through.
        let golem = BossLook::of("jvm-golem", "java/jvm", "Golem");
        let pic = standing(&golem, Frame::still(Pose::Idle, 0));
        assert_eq!((pic.w, pic.h), (SIZE, SIZE));
        assert_eq!(pic.alpha_at(0, 0), 0, "a corner is see-through");
        assert_eq!(pic.alpha_at(SIZE - 1, SIZE - 1), 0);
        let opaque = (0..SIZE)
            .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
            .filter(|&(x, y)| pic.alpha_at(x, y) == 255)
            .count();
        assert!(opaque > 500, "the figure itself is solid: {opaque} px");
        // The shadow under the feet is half see-through.
        let shade = pic.alpha_at(48 - 10, STANDING_FEET + 1);
        assert!((1..255).contains(&shade), "shadow alpha {shade}");
        // The same pixels as on the stage where the figure is solid.
        let staged = draw(&golem, Frame::still(Pose::Idle, 0), false, false);
        let (x, y) = (0..SIZE)
            .flat_map(|y| (0..SIZE).map(move |x| (x, y)))
            .find(|&(x, y)| pic.alpha_at(x, y) == 255 && y < STANDING_FEET - 8)
            .unwrap();
        assert_eq!(pic.at(x, y), staged.at(x, y));
    }

    #[test]
    fn generic_figure_uses_island_palette() {
        // A boss with no figure of its own is the sentinel, in its island's
        // palette.
        let library = BossLook::of("library-n1", "core/data", "N+1 Librarian");
        assert_eq!(library.figure, Figure::Generic);
        assert_eq!(library.palette, island_palette("data"));
        assert_eq!(library.palette.base, rgb(0xb04a7a));
        let pic = draw(&library, Frame::still(Pose::Idle, 0), false, false);
        assert!(
            has_colour(&pic, library.palette.base),
            "the body in the island's base"
        );
        assert!(
            has_colour(&pic, library.palette.accent),
            "the crest in its accent"
        );

        // Another island, another palette.
        let valley = BossLook::of("valley-context", "java/spring", "Contexto do Vale");
        assert_eq!(valley.figure, Figure::Generic);
        assert_eq!(valley.palette.base, rgb(0xa8862e));
        assert_eq!(valley.initials, "CV");

        // A Rust track boss: no palette in the reference, so one picked by
        // the island's id, always the same.
        let gate = BossLook::of("rust-compiler-gate", "rust/fundamentals", "Compiler Gate");
        assert_eq!(gate.figure, Figure::Generic);
        assert_eq!(gate.palette, island_palette("rust/fundamentals"));
        assert_eq!(gate.palette, island_palette("fundamentals"));
        let warden = BossLook::of("rust-borrow-warden", "rust/ownership", "Borrow Warden");
        assert_eq!(warden.figure, Figure::Generic);

        // The three drawn bosses keep their own figures.
        assert_eq!(
            BossLook::of("harbor-timeout", "core/networking", "x").figure,
            Figure::Harbor
        );
        assert_eq!(
            BossLook::of("jvm-golem", "java/jvm", "x").figure,
            Figure::Golem
        );
        let null = BossLook::of("jvm-null-pointer", "java/jvm", "x");
        assert_eq!(null.figure, Figure::NullPointer);
        assert_eq!(null.palette.accent, rgb(0x8fd0ff));
    }

    #[test]
    fn figure_cached_once() {
        let look = BossLook::of("jvm-golem", "java/jvm", "Heap Golem");
        let mut cache: FigureCache<Picture> = FigureCache::default();
        let mut draws = 0;
        let key = ArtKey {
            boss: "jvm-golem".to_string(),
            frame: Frame::still(Pose::Idle, 0),
            night: false,
            portrait: false,
        };
        for _ in 0..5 {
            cache.get_or_make(key.clone(), || {
                draws += 1;
                draw(&look, key.frame, false, false)
            });
        }
        assert_eq!(draws, 1, "the same picture is drawn once");
        // Another frame, or the portrait, is its own picture.
        let mut other = key.clone();
        other.portrait = true;
        cache.get_or_make(other, || {
            draws += 1;
            draw(&look, key.frame, false, true)
        });
        assert_eq!(draws, 2);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn every_pose_and_frame_draws_inside_the_frame() {
        for (id, island) in [
            ("harbor-timeout", "core/networking"),
            ("jvm-golem", "java/jvm"),
            ("jvm-null-pointer", "java/jvm"),
            ("library-n1", "core/data"),
        ] {
            let look = BossLook::of(id, island, "Ab Cd");
            for pose in Pose::ALL {
                for f in 0..pose.frames() {
                    let pic = draw(&look, Frame::still(pose, f), true, false);
                    assert_eq!((pic.w, pic.h), (SIZE, SIZE));
                    assert!(has_colour(&pic, INK), "{id} {pose:?} {f} has its outline");
                }
            }
            let head = draw(&look, Frame::still(Pose::Idle, 0), false, true);
            assert_eq!((head.w, head.h), (PORTRAIT, PORTRAIT));
        }
    }

    #[test]
    fn hit_flashes_white_and_steps_back() {
        let look = BossLook::of("library-n1", "core/data", "Ab");
        let flash = draw(&look, Frame::still(Pose::Hit, 0), false, false);
        assert!(!has_colour(&flash, look.palette.base));
        let after = draw(&look, Frame::still(Pose::Hit, 1), false, false);
        assert!(has_colour(&after, look.palette.base));
    }

    #[test]
    fn initials_skip_accents_and_small_words() {
        assert_eq!(initials("Contexto do Vale"), "CV");
        assert_eq!(initials("Sphinx"), "S");
        assert_eq!(initials("Élan da Ópera"), "EO");
        assert_eq!(initials("The N+1 Librarian"), "NL");
        assert_eq!(initials("…"), "?");
        assert_eq!(initials("The Compiler at the Gate"), "CG");
        assert_eq!(initials("Guardião no Portão"), "GP");
    }

    #[test]
    fn frames_step_through_each_pose() {
        assert_eq!(
            frame_at(Pose::Hit, 1000.0, 1120.0, false),
            Frame::still(Pose::Hit, 1)
        );
        assert_eq!(frame_at(Pose::Hit, 1000.0, 1400.0, false).pose, Pose::Idle);
        assert_eq!(frame_at(Pose::Defeated, 0.0, 5000.0, false).frame, 2);
        assert_eq!(frame_at(Pose::Defeated, 0.0, 0.0, true).frame, 2);
        assert_eq!(
            frame_at(Pose::Attack, 0.0, 10.0, true),
            Frame::still(Pose::Idle, 0)
        );
        assert_eq!(island_hex("core/networking"), "#3f78b0");
    }
}
