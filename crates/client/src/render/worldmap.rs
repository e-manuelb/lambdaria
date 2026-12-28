//! The world map of the dock panel (M4 Task 11), as the approved reference
//! `m4-world-islands` draws it (`world.html?screen=world-map`): the shared
//! core in the middle (Santorini's caldera, the plaza on its young cone)
//! and one real archipelago per language track around it, each with its
//! own shallows framed in the track's colour, a boat route from the plaza
//! to its island 1, and its islands linked in the order they open.
//!
//! The shapes are data (`worldmap_outlines.rs`, OpenStreetMap coastlines
//! fitted to the 480 × 320 grid); everything else is a rule ported from the
//! reference's `m4-art.js`: the colours of sea, shallows and islands, the
//! biome of each track, the island states (open, visited, the next locked
//! one with a padlock, the ones further on as silhouettes, the planned ones
//! dotted), the links, the routes, the markers and where the banners go.
//!
//! Pure Rust, no browser APIs: the tests look at the very pixels and
//! banners the game shows. `ui/dock/map.rs` hands them to a canvas.

use std::sync::OnceLock;

use lambdaria_shared::content::Track;

use super::color::Rgba;
use super::paint::Paint;
use super::topdown::art::{INK, Pixels, hash};
use super::worldmap_outlines as baked;
use crate::sorting::sorted;
use crate::theme::Theme;

/// The map's size in map pixels; it is shown at a whole-number zoom.
pub const MAP_W: i32 = 480;
pub const MAP_H: i32 = 320;
const N: usize = (MAP_W * MAP_H) as usize;
/// The plaza, in the middle of the caldera.
const PLAZA: (i32, i32) = (240, 160);

/// The deep sea, also behind the legend's small pictures.
pub const SEA: Rgba = Rgba::hex(0x2f6f9e);
const FOAM: Rgba = Rgba::hex(0xd6eef7);
/// What is yours: the frame and the routes of your tracks.
pub const GOLD: Rgba = Rgba::hex(0xffd75e);

// --- The baked shapes ---

/// How an island's land rises, which decides its relief colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Relief {
    /// The plaza's island: a square with a fountain and a pier.
    Plaza,
    /// A piece of the caldera rim, with cliffs facing the plaza.
    Rim,
    /// A big volcanic island: green slopes, brown and dark top.
    Shield,
    Rock,
    Low,
    Drumlin,
    Flat,
    /// A long thin barrier island, sand along its length.
    Strip,
    /// A motu of the atoll.
    Islet,
    /// A volcano with a crater.
    Cone,
    Block,
    Round,
}

/// What a link between two islands is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkKind {
    /// A wooden bridge (the core's rim).
    Bridge,
    /// A sandbar.
    Sand,
    /// A wider spit of sand (the Isles of Scilly).
    Tombolo,
}

/// One island as baked: its track, relief, the point farthest from its
/// shore (`pole`), where its few houses or trees stand, and its outline.
pub struct BakedIsland {
    pub track: Track,
    pub plaza: bool,
    pub relief: Relief,
    pub pole: (i32, i32),
    pub spots: &'static [(i32, i32)],
    pub shape: &'static [i16],
}

/// One link: from island `from` to island `to` (indexes into the baked
/// islands), a quadratic curve from `a` to `b` bent towards `c`, sampled
/// in `steps` steps.
pub struct BakedLink {
    pub from: usize,
    pub to: usize,
    pub kind: LinkKind,
    pub a: (f32, f32),
    pub c: (f32, f32),
    pub b: (f32, f32),
    pub steps: u32,
}

/// The water zones inside a track's shallows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zone {
    Lagoon,
    Reef,
    Sound,
    Channel,
    Plume,
}

impl Zone {
    /// In the order of `worldmap_outlines::ZONES`.
    pub const ALL: [Zone; 5] = [
        Zone::Lagoon,
        Zone::Reef,
        Zone::Sound,
        Zone::Channel,
        Zone::Plume,
    ];
}

/// Fills a baked shape on a `w` × `h` grid: `true` on its pixels.
///
/// A shape is a list of rings, each written as its number of pairs `n`
/// and then `n` corners `x y`. The ring goes from each corner along x to
/// the next corner's x, then along y to its y, so the corners given are
/// every other turn of a polygon whose edges are all horizontal or
/// vertical. Filling it by the even-odd rule only needs its vertical
/// edges: each one flips every pixel to its right on the rows it spans.
///
/// A ring's first corner is where it is on the grid; each next one is its
/// distance from the corner before. A coast moves a pixel or two at a time,
/// so the same small numbers repeat, which is what compression looks for:
/// written as positions, the shapes added about 7 KB to the download.
pub fn fill_shape(shape: &[i16], w: usize, h: usize) -> Vec<bool> {
    let mut mask = vec![false; w * h];
    let mut rest = shape;
    // Book ch. 19 (patterns): a slice pattern takes the count off the front
    // and leaves the rest; on an empty slice it does not match, and the loop
    // ends.
    while let [n, tail @ ..] = rest {
        let (steps, next) = tail.split_at(2 * *n as usize);
        rest = next;
        let (mut x, mut y) = (0, 0);
        let ring: Vec<(usize, usize)> = steps
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[dx, dy]| {
                x += dx;
                y += dy;
                (x as usize, y as usize)
            })
            .collect();
        // Each vertical edge comes from the corner before; the first
        // corner's comes from the last one, which closes the ring.
        let mut before = ring.last().map_or(0, |corner| corner.1);
        for (x, y) in ring {
            for row in before.min(y)..before.max(y).min(h) {
                // Book ch. 4 (slices): a row of the mask is a slice;
                // `iter_mut` lends each cell to flip.
                for cell in mask[row * w + x..(row + 1) * w].iter_mut() {
                    *cell = !*cell;
                }
            }
            before = y;
        }
    }
    mask
}

// --- Tracks, islands, biomes ---

/// The index of a track in `Track::ALL`, the order of every baked table.
pub fn track_index(track: Track) -> usize {
    Track::ALL.iter().position(|t| *t == track).unwrap_or(0)
}

/// How many islands the map draws for a track: one per piece of the core's
/// rim (12), 8 for each language track's curriculum (spec 6.1).
pub fn island_count(track: Track) -> usize {
    // Book ch. 3 (constants): `CORE_PIECES` is a `const` the bake writes
    // next to the outlines, so a new rim piece is one re-bake, not a hunt
    // for literals.
    if track == Track::Core {
        baked::CORE_PIECES
    } else {
        8
    }
}

/// The map's island for island `i` (from 0) of `track`, as an index into
/// the baked islands (0 is the plaza).
pub fn island_index(track: Track, i: usize) -> Option<usize> {
    if i >= island_count(track) {
        return None;
    }
    match track_index(track) {
        0 => Some(1 + i),
        // The plaza, then the core's pieces, then 8 per language track.
        t => Some(1 + baked::CORE_PIECES + 8 * (t - 1) + i),
    }
}

/// A track's colour on the map: its shallows' frame and its banner.
pub fn tint(track: Track) -> Rgba {
    // Book ch. 6 (match): no `_` arm, so when Ruby took Swift's variant
    // this table, like every other keyed by track, did not compile until
    // it answered for Ruby.
    Rgba::hex(match track {
        Track::Core => 0xe8dcb8,
        Track::Java => 0xc8865a,
        Track::Kotlin => 0xd08ae0,
        Track::Python => 0x4fc08a,
        Track::JsTs => 0xf29a3a,
        Track::Go => 0xe8f4ff,
        Track::Rust => 0xe0503c,
        Track::CCpp => 0xaeb4c2,
        Track::CSharp => 0x5ad8e8,
        Track::Php => 0x6f86f0,
        Track::Ruby => 0xe0407e,
    })
}

/// A small thing standing on an island, drawn by `detail`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Detail {
    House,
    Tree,
    Palm,
    Lighthouse,
    Windmill,
    Forge,
    Tower,
    Crystal,
    Coffee,
    Lilac,
    /// A steaming hot-spring pool (Ruby).
    Spring,
}

/// A track's biome (spec 6.1), drawn by rule with no logo: the ground,
/// its darker tone, the beach, the roofs, what stands on the islands, a
/// wider beach (the atoll) and cliffs (Madeira).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Biome {
    pub ground: Rgba,
    pub dark: Rgba,
    pub sand: Rgba,
    /// A rocky shore instead of sand (granite and cliff coasts).
    pub shore: Option<Rgba>,
    pub roof: Rgba,
    pub details: &'static [Detail],
    pub wide_beach: bool,
    pub cliff: bool,
    /// The cliffs' dark and light tones, if not the shared brown ones.
    pub cliff_colors: Option<[Rgba; 2]>,
    /// A shield island's upland (terrace, two rock tones, top), if not
    /// the shared green and browns.
    pub upland: Option<[Rgba; 4]>,
}

/// The biome rule: one per track, the core included.
pub fn biome(track: Track) -> Biome {
    use Detail::*;
    const SAND: Rgba = Rgba::hex(0xe2cf96);
    let base = |ground: u32, dark: u32, roof: u32, details: &'static [Detail]| Biome {
        ground: Rgba::hex(ground),
        dark: Rgba::hex(dark),
        sand: SAND,
        shore: None,
        roof: Rgba::hex(roof),
        details,
        wide_beach: false,
        cliff: false,
        cliff_colors: None,
        upland: None,
    };
    // Book ch. 6 (match): every track has an arm, so a new track would not
    // compile until it has a biome.
    match track {
        Track::Core => base(0x7aa84c, 0x64923c, 0xc46a52, &[House, Tree, House]),
        Track::Java => base(0x7aa84c, 0x64923c, 0xc0603a, &[Coffee, House, House, Tree]),
        Track::Kotlin => base(0x86a65e, 0x6e8e4a, 0x6a5a9a, &[Lilac, House, Lilac]),
        Track::Python => base(0x6aa84a, 0x56923a, 0xa8603a, &[Palm, House, Palm, Palm]),
        Track::JsTs => Biome {
            sand: Rgba::hex(0xf2e2a0),
            ..base(0xe6cf72, 0xcfb658, 0xc8603a, &[Lighthouse, House, Palm])
        },
        Track::Go => Biome {
            sand: Rgba::hex(0xf8f4ea),
            wide_beach: true,
            ..base(0x7aa84c, 0x64923c, 0x5a7aa8, &[Windmill, House, Windmill])
        },
        Track::Rust => base(0x6a5a50, 0x54463e, 0x4a3a3a, &[Forge, Forge, House]),
        Track::CCpp => base(0x8a9286, 0x737a70, 0x5a5a66, &[Tower, Tower, House]),
        Track::CSharp => base(0x5e9a7a, 0x4a8264, 0x4a6a8a, &[Crystal, Crystal, House]),
        Track::Php => Biome {
            shore: Some(Rgba::hex(0x8e8c84)),
            ..base(0x33603e, 0x264a30, 0x3a3a4a, &[House, House, Tree, House])
        },
        // Red sandstone and hot springs (spec 6.1), on Swift's old shapes:
        // the south cliffs stay, in red, and the big island's upland too.
        Track::Ruby => Biome {
            sand: Rgba::hex(0xecc8a0),
            cliff: true,
            cliff_colors: Some([Rgba::hex(0x5e2620), Rgba::hex(0x84402e)]),
            upland: Some([
                Rgba::hex(0xc87a52),
                Rgba::hex(0xa4553a),
                Rgba::hex(0x8a4030),
                Rgba::hex(0x5e2a22),
            ]),
            ..base(0xb4623e, 0x984c30, 0x7a2e3e, &[Spring, House, Spring])
        },
    }
}

/// What stands on the plaza's island.
const PLAZA_DETAILS: &[Detail] = &[Detail::House, Detail::Tree, Detail::House, Detail::House];

/// The cliffs' shared tones (dark, light), for biomes with none of their own.
const CLIFF: [Rgba; 2] = [Rgba::hex(0x5a4a3a), Rgba::hex(0x7a6a58)];

/// A shield island's shared upland tones: terrace, two rocks, top.
const UPLAND: [Rgba; 4] = [
    Rgba::hex(0x5e8a3a),
    Rgba::hex(0x8a7458),
    Rgba::hex(0x7a6448),
    Rgba::hex(0x5a4a3a),
];

/// The spots of Ruby's big island. The bake placed two there, one per
/// Swift detail; Ruby has three, and the reference's prototype puts the
/// third at (45, 147). Kept here as data, so the baked outlines need no
/// new bake (ADR 040, "Ruby takes Swift's slot").
const RUBY_BIG_ISLAND_SPOTS: &[(i32, i32)] = &[(38, 148), (42, 139), (45, 147)];

/// Where the details of baked island `k` stand.
pub fn island_spots(k: usize) -> &'static [(i32, i32)] {
    if island_index(Track::Ruby, 0) == Some(k) {
        RUBY_BIG_ISLAND_SPOTS
    } else {
        baked::ISLANDS[k].spots
    }
}

// --- States ---

/// Where an island is for this player, from the game's rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reach {
    /// Open, and visited from this browser.
    Visited,
    /// Open.
    Open,
    /// Open by progress, but with no map to land on yet.
    Soon,
    /// Not open (a boss to beat, or a guest beyond island 1).
    Locked,
    /// Not in the content yet.
    Planned,
}

/// How an island is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Look {
    Open,
    /// Open, with a flag.
    Visited,
    /// The next locked island: no colour, a padlock.
    Locked,
    /// Further on: a dim silhouette, no sand, no houses, no padlock.
    Far,
    /// Coming soon: a dotted outline.
    Planned,
}

/// The looks of one track's islands, in order: only the first locked one
/// after an open one keeps its padlock ("the one the current boss opens");
/// the ones after it are silhouettes.
pub fn looks(reach: &[Reach]) -> Vec<Look> {
    // Book ch. 13 (iterators): `enumerate` gives each island's place, so
    // the closure can look at the island before it.
    reach
        .iter()
        .enumerate()
        .map(|(i, r)| match r {
            Reach::Visited => Look::Visited,
            Reach::Open => Look::Open,
            Reach::Soon | Reach::Planned => Look::Planned,
            Reach::Locked => {
                let before = i.checked_sub(1).map(|j| reach[j]);
                match before {
                    Some(Reach::Visited | Reach::Open | Reach::Soon) => Look::Locked,
                    _ => Look::Far,
                }
            }
        })
        .collect()
}

/// Where the player is: the small boat "You are here".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Here {
    /// At the plaza's dock.
    Plaza,
    /// On an island (an index into the baked islands).
    Island(usize),
}

/// Everything the map's picture depends on. Two equal views draw the same
/// pixels, so the picture is cached by it.
// Book ch. 5 (structs): one struct holds every input of the drawing;
// deriving `Hash` and `Eq` lets the whole of it be a cache key.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MapView {
    /// One look per baked island (the plaza's is always open).
    pub looks: Vec<Look>,
    /// "Your" tracks: gold frames and gold routes.
    pub mine: Vec<Track>,
    /// The track chosen in the dock panel: a dashed gold outline.
    pub selected: Option<Track>,
    /// The island picked in the panel: a dotted red ring.
    pub pick: Option<usize>,
    pub here: Here,
    pub night: bool,
}

impl MapView {
    /// A view with every island of each track given by `reach` (tracks
    /// left out are all planned).
    pub fn new(reach: &[(Track, Vec<Reach>)]) -> MapView {
        let mut looks = vec![Look::Planned; baked::ISLANDS.len()];
        looks[0] = Look::Open;
        for track in Track::ALL {
            let mut r = reach
                .iter()
                .find(|(t, _)| *t == track)
                .map(|(_, r)| r.clone())
                .unwrap_or_default();
            r.resize(island_count(track), Reach::Planned);
            for (i, look) in self::looks(&r).into_iter().enumerate() {
                if let Some(k) = island_index(track, i) {
                    looks[k] = look;
                }
            }
        }
        MapView {
            looks,
            mine: Vec::new(),
            selected: None,
            pick: None,
            here: Here::Plaza,
            night: false,
        }
    }

    fn look(&self, k: usize) -> Look {
        if baked::ISLANDS[k].plaza {
            Look::Open
        } else {
            self.looks.get(k).copied().unwrap_or(Look::Planned)
        }
    }

    fn is_mine(&self, track: Track) -> bool {
        track != Track::Core && self.mine.contains(&track)
    }
}

// --- The geometry, worked out once ---

/// One island's land on a small grid around it (4 pixels of sea on each
/// side), with how deep each land pixel is inside the shore and how far
/// each sea pixel is from it.
pub struct IslandGeo {
    pub x0: i32,
    pub y0: i32,
    pub w: i32,
    pub h: i32,
    land: Vec<bool>,
    depth: Vec<f32>,
    out: Vec<f32>,
    /// The deepest land pixel's depth.
    pub max_depth: f32,
    /// The land's bounding box, inclusive: (x0, y0, x1, y1).
    pub bounds: (i32, i32, i32, i32),
}

impl IslandGeo {
    fn new(mask: &[bool]) -> IslandGeo {
        let (mut a, mut b, mut c, mut d) = (i32::MAX, i32::MAX, -1, -1);
        for (i, _) in mask.iter().enumerate().filter(|(_, on)| **on) {
            let (x, y) = ((i % MAP_W as usize) as i32, (i / MAP_W as usize) as i32);
            (a, b, c, d) = (a.min(x), b.min(y), c.max(x), d.max(y));
        }
        if c < 0 {
            (a, b, c, d) = (0, 0, 0, 0);
        }
        let m = 4;
        let (x0, y0, w, h) = (a - m, b - m, c - a + 1 + 2 * m, d - b + 1 + 2 * m);
        let mut land = vec![false; (w * h) as usize];
        for y in 0..h {
            for x in 0..w {
                let (mx, my) = (x0 + x, y0 + y);
                if (0..MAP_W).contains(&mx) && (0..MAP_H).contains(&my) {
                    land[(y * w + x) as usize] = mask[(my * MAP_W + mx) as usize];
                }
            }
        }
        let sea: Vec<bool> = land.iter().map(|on| !on).collect();
        let depth = chamfer(&sea, w as usize, h as usize);
        let out = chamfer(&land, w as usize, h as usize);
        let max_depth = land
            .iter()
            .zip(&depth)
            .filter(|(on, _)| **on)
            .map(|(_, d)| *d)
            .fold(0.0, f32::max);
        IslandGeo {
            x0,
            y0,
            w,
            h,
            land,
            depth,
            out,
            max_depth,
            bounds: (a, b, c, d),
        }
    }

    /// Whether map pixel `(x, y)` is this island's land.
    pub fn land(&self, x: i32, y: i32) -> bool {
        self.local(x - self.x0, y - self.y0)
    }

    fn local(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.w && y < self.h && self.land[(y * self.w + x) as usize]
    }

    /// The top row of land in column `x` (the top of the box if none).
    pub fn top_at(&self, x: i32) -> i32 {
        let (_, b, _, d) = self.bounds;
        (b..=d).find(|y| self.land(x, *y)).unwrap_or(b)
    }

    /// How far map pixel `(x, y)` is from this island's land (huge off
    /// its small grid).
    fn gap(&self, x: i32, y: i32) -> f32 {
        let (lx, ly) = (x - self.x0, y - self.y0);
        if lx >= 0 && ly >= 0 && lx < self.w && ly < self.h {
            self.out[(ly * self.w + lx) as usize]
        } else {
            f32::MAX
        }
    }

    /// Half the width and the height of the land.
    fn radii(&self) -> (f32, f32) {
        let (a, b, c, d) = self.bounds;
        ((c - a + 1) as f32 / 2.0, (d - b + 1) as f32 / 2.0)
    }
}

/// One track's shallows: their box, middle, and the pixels along their
/// outer edge where a banner may sit.
pub struct Group {
    pub centre: (i32, i32),
    edge: Vec<(i32, i32)>,
}

/// The whole map's layout, worked out once from the baked shapes.
pub struct Geometry {
    /// The island on each pixel (index into the baked islands), or -1.
    own: Vec<i16>,
    /// The track whose small islet is on each pixel, or -1.
    islet: Vec<i8>,
    /// The track whose shallows each pixel is, or -1.
    shallows: Vec<i8>,
    /// The water zone of each pixel (0 = none, else `Zone::ALL[z - 1]`).
    zone: Vec<u8>,
    pub islands: Vec<IslandGeo>,
    /// Distance to the nearest land or islet.
    land_d: Vec<f32>,
    /// Distance to the nearest shallows.
    sea_d: Vec<f32>,
    /// Inside a track's shallows: distance to their edge.
    edge_d: Vec<f32>,
    pub groups: Vec<Group>,
    /// Pixels under a boat route (banners avoid them).
    route_px: Vec<bool>,
    /// Each link's points along its curve.
    link_pts: Vec<Vec<(f32, f32)>>,
}

/// The map's layout, built on first use.
// Book ch. 16 (shared state): `OnceLock` runs the closure once, the first
// time anyone asks, and hands out a shared reference ever after.
pub fn geometry() -> &'static Geometry {
    static GEOMETRY: OnceLock<Geometry> = OnceLock::new();
    GEOMETRY.get_or_init(Geometry::build)
}

/// The chamfer distance (in pixels, diagonals √2) from each cell to the
/// nearest `true` cell of `mask`, in two passes over the grid (the
/// reference's `dt`). Far from any, it stays huge.
pub fn chamfer(mask: &[bool], w: usize, h: usize) -> Vec<f32> {
    const INF: f32 = 1e6;
    let s2 = std::f32::consts::SQRT_2;
    let mut d: Vec<f32> = mask.iter().map(|on| if *on { 0.0 } else { INF }).collect();
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            let mut v = d[i];
            if v == 0.0 {
                continue;
            }
            if x > 0 {
                v = v.min(d[i - 1] + 1.0);
            }
            if y > 0 {
                v = v.min(d[i - w] + 1.0);
                if x > 0 {
                    v = v.min(d[i - w - 1] + s2);
                }
                if x + 1 < w {
                    v = v.min(d[i - w + 1] + s2);
                }
            }
            d[i] = v;
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            let i = y * w + x;
            let mut v = d[i];
            if v == 0.0 {
                continue;
            }
            if x + 1 < w {
                v = v.min(d[i + 1] + 1.0);
            }
            if y + 1 < h {
                v = v.min(d[i + w] + 1.0);
                if x + 1 < w {
                    v = v.min(d[i + w + 1] + s2);
                }
                if x > 0 {
                    v = v.min(d[i + w - 1] + s2);
                }
            }
            d[i] = v;
        }
    }
    d
}

/// A point of a quadratic curve from `a` to `b` bent towards `c`.
fn bezier(a: (f32, f32), c: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    let u = 1.0 - t;
    (
        u * u * a.0 + 2.0 * t * u * c.0 + t * t * b.0,
        u * u * a.1 + 2.0 * t * u * c.1 + t * t * b.1,
    )
}

/// `spots` with the nearest to `anchor` first; equally near ones from top to
/// bottom, then from left to right.
fn nearest_first(spots: Vec<(i32, i32)>, anchor: (i32, i32)) -> Vec<(i32, i32)> {
    sorted(spots, |&(x, y)| {
        // The distance squared: it gives the same order, with whole numbers.
        let far = (x - anchor.0).pow(2) + (y - anchor.1).pow(2);
        [i64::from(far), i64::from(y), i64::from(x), 0]
    })
}

/// JavaScript's `Math.round`: halves go up, also below zero.
fn js_round(v: f32) -> i32 {
    (v + 0.5).floor() as i32
}

impl Geometry {
    fn build() -> Geometry {
        let (w, h) = (MAP_W as usize, MAP_H as usize);
        let mut own = vec![-1i16; N];
        // Book ch. 8 (vectors): one `IslandGeo` per baked island, in order.
        let mut islands = Vec::with_capacity(baked::ISLANDS.len());
        for (k, island) in baked::ISLANDS.iter().enumerate() {
            let mask = fill_shape(island.shape, w, h);
            for (cell, on) in own.iter_mut().zip(&mask) {
                if *on {
                    *cell = k as i16;
                }
            }
            islands.push(IslandGeo::new(&mask));
        }
        // A layer of one value per track (or zone) from its shapes.
        let layer = |shapes: &[&[i16]]| {
            let mut out = vec![-1i8; N];
            for (g, shape) in shapes.iter().enumerate() {
                for (cell, on) in out.iter_mut().zip(fill_shape(shape, w, h)) {
                    if on {
                        *cell = g as i8;
                    }
                }
            }
            out
        };
        let islet = layer(baked::ISLETS);
        let shallows = layer(baked::SHALLOWS);
        let zone: Vec<u8> = layer(baked::ZONES).iter().map(|z| (*z + 1) as u8).collect();

        let solid: Vec<bool> = (0..N).map(|i| own[i] >= 0 || islet[i] >= 0).collect();
        let land_d = chamfer(&solid, w, h);
        let any: Vec<bool> = shallows.iter().map(|g| *g >= 0).collect();
        let sea_d = chamfer(&any, w, h);
        let mut edge_d = vec![0.0f32; N];
        let mut groups = Vec::new();
        for g in 0..Track::ALL.len() {
            let not_g: Vec<bool> = shallows.iter().map(|s| *s != g as i8).collect();
            let ed = chamfer(&not_g, w, h);
            let (mut a, mut b, mut c, mut d) = (i32::MAX, i32::MAX, -1, -1);
            let mut edge = Vec::new();
            for y in 0..MAP_H {
                for x in 0..MAP_W {
                    let i = (y * MAP_W + x) as usize;
                    if shallows[i] != g as i8 {
                        continue;
                    }
                    edge_d[i] = ed[i];
                    (a, b, c, d) = (a.min(x), b.min(y), c.max(x), d.max(y));
                    let inside = x > 1 && y > 1 && x < MAP_W - 2 && y < MAP_H - 2;
                    if ed[i] <= 1.0 && inside && (x + y) % 2 == 0 {
                        edge.push((x, y));
                    }
                }
            }
            groups.push(Group {
                centre: (
                    js_round((a + c) as f32 / 2.0),
                    js_round((b + d) as f32 / 2.0),
                ),
                edge,
            });
        }

        let mut route_px = vec![false; N];
        for (ax, ay, bx, by) in baked::ROUTES.iter().flatten().copied() {
            let len = (bx - ax).hypot(by - ay).ceil() as i32;
            for k in 0..=len {
                let t = k as f32 / len as f32;
                let (x, y) = (js_round(ax + (bx - ax) * t), js_round(ay + (by - ay) * t));
                for dy in -1..=2 {
                    for dx in -1..=2 {
                        let (px, py) = (x + dx, y + dy);
                        if (0..MAP_W).contains(&px) && (0..MAP_H).contains(&py) {
                            route_px[(py * MAP_W + px) as usize] = true;
                        }
                    }
                }
            }
        }
        // Book ch. 13 (iterators): each link's points, sampled along its
        // curve by a `map` over `0..=steps`.
        let link_pts = baked::LINKS
            .iter()
            .map(|l| {
                (0..=l.steps)
                    .map(|k| bezier(l.a, l.c, l.b, k as f32 / l.steps as f32))
                    .collect()
            })
            .collect();
        Geometry {
            own,
            islet,
            shallows,
            zone,
            islands,
            land_d,
            sea_d,
            edge_d,
            groups,
            route_px,
            link_pts,
        }
    }

    /// Where island `k`'s padlock (`pad`) and flag (`flag`) go: on its top
    /// shore, right and left of its middle.
    pub fn marks(&self, k: usize) -> ((i32, i32), (i32, i32)) {
        let g = &self.islands[k];
        let (px0, _) = baked::ISLANDS[k].pole;
        let (rx, _) = g.radii();
        let px = js_round(px0 as f32 + (rx * 0.5).min(4.0));
        let fx = js_round(px0 as f32 - (rx * 0.55).min(5.0));
        ((px - 2, g.top_at(px) - 7), (fx, g.top_at(fx) - 4))
    }

    /// Where the boat "You are here" is drawn (its top-left corner).
    pub fn boat_at(&self, here: Here) -> (i32, i32) {
        match here {
            Here::Plaza => baked::DOCK,
            Here::Island(k) if k < self.islands.len() => self.boat_by(k),
            Here::Island(_) => baked::DOCK,
        }
    }

    /// The boat's spot by island `k`: on the water, 2 to 3 pixels off its
    /// own shore, nearer to it than to any other island, and as close as
    /// possible to the reference's anchor (`pole + radii - (2, 4)`, its
    /// lower right).
    ///
    /// This deviates from the reference, which draws the boat right at that
    /// anchor: the formula assumes round islands, and on the real
    /// coastlines it can leave the boat far out at sea or by a neighbour.
    fn boat_by(&self, k: usize) -> (i32, i32) {
        let g = &self.islands[k];
        let (px, py) = baked::ISLANDS[k].pole;
        let (rx, ry) = g.radii();
        let anchor = (js_round(px as f32 + rx) - 2, js_round(py as f32 + ry) - 4);
        let boat = boat_pixels();
        let (bw, bh) = (BOAT[0].len() as i32, BOAT.len() as i32);
        let (a, b, c, d) = g.bounds;
        // Book ch. 13 (iterators): every top-left corner around the island
        // that keeps the boat on the map, nearest to the anchor first.
        let spots: Vec<(i32, i32)> = (b - bh - 4..=d + 4)
            .flat_map(|y| (a - bw - 4..=c + 4).map(move |x| (x, y)))
            .filter(|(x, y)| *x >= 0 && *y >= 0 && x + bw <= MAP_W && y + bh <= MAP_H)
            .collect();
        let spots = nearest_first(spots, anchor);
        // Where islands crowd, settle for just "nearer to its own".
        [2.0, 0.5]
            .into_iter()
            .find_map(|margin| {
                spots
                    .iter()
                    .copied()
                    .find(|at| self.boat_fits(k, *at, &boat, margin))
            })
            .unwrap_or(anchor)
    }

    /// Whether the boat at `at` sits on the water by island `k`: 2 to 3
    /// pixels from its land, and every other island at least `margin`
    /// pixels farther away than that.
    fn boat_fits(&self, k: usize, (x, y): (i32, i32), boat: &[(i32, i32)], margin: f32) -> bool {
        let g = &self.islands[k];
        // A quick first look with the island's own distance field.
        let rough = boat
            .iter()
            .map(|(bx, by)| g.gap(x + bx, y + by))
            .fold(f32::MAX, f32::min);
        if !(2.0..=3.5).contains(&rough) {
            return false;
        }
        // Then the exact distances to all land within reach.
        let reach = 6;
        let mut own = f32::MAX;
        let mut other = f32::MAX;
        for (bx, by) in boat {
            let (sx, sy) = (x + bx, y + by);
            for my in sy - reach..=sy + reach {
                for mx in sx - reach..=sx + reach {
                    if !(0..MAP_W).contains(&mx) || !(0..MAP_H).contains(&my) {
                        continue;
                    }
                    let i = (my * MAP_W + mx) as usize;
                    let island = self.own[i];
                    if island < 0 && self.islet[i] < 0 {
                        continue;
                    }
                    let dist = ((sx - mx) as f32).hypot((sy - my) as f32);
                    if island == k as i16 {
                        own = own.min(dist);
                    } else {
                        other = other.min(dist);
                    }
                }
            }
        }
        (2.0..=3.0).contains(&own) && other >= own + margin
    }

    /// The caldera's inner shore at angle `th` (radians, from -π).
    fn caldera(th: f32) -> f32 {
        let k = js_round((th + std::f32::consts::PI) / (2.0 * std::f32::consts::PI) * 360.0);
        f32::from(baked::CALDERA[k.rem_euclid(360) as usize]) / 2.0
    }
}

// --- Sprites ---

/// The padlock of the next locked island, 9 × 10.
pub const PADLOCK: [&str; 10] = [
    "..#####..",
    ".#ccccc#.",
    ".#c###c#.",
    ".#c#.#c#.",
    "#########",
    "#bbbbbbb#",
    "#bbb#bbb#",
    "#bbb#bbb#",
    "#bbbbbbb#",
    "#########",
];
/// The flag of a visited island, 5 × 7.
pub const FLAG: [&str; 7] = [
    "#yy..", "#yyy#", "#yy#.", "#....", "#....", "#....", "##...",
];
/// The small boat "You are here", 9 × 8.
pub const BOAT: [&str; 8] = [
    "....#....",
    "...#w#...",
    "..#ww#...",
    ".#www#...",
    "#########",
    "#rrrrrrr#",
    ".#rrrrr#.",
    "..#####..",
];

/// The boat's painted pixels, from its top-left corner.
fn boat_pixels() -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    for (y, row) in (0..).zip(BOAT) {
        for (x, ch) in (0..).zip(row.chars()) {
            if ch != '.' {
                out.push((x, y));
            }
        }
    }
    out
}

/// Draws a sprite: each letter is a colour, `.` is clear.
pub fn sprite(px: &mut Pixels, rows: &[&str], x: i32, y: i32) {
    for (ry, row) in (0..).zip(rows) {
        for (rx, ch) in (0..).zip(row.chars()) {
            let c = match ch {
                '#' => INK,
                'c' => Rgba::hex(0xcfc8dc),
                'b' | 'w' => Rgba::hex(0xf4efe4),
                'y' => Rgba::hex(0xffd23f),
                'r' => Rgba::hex(0xff6a5a),
                _ => continue,
            };
            px.rect(x + rx, y + ry, 1, 1, c);
        }
    }
}

// --- Drawing ---

/// A thing on an island, with its top-left at `(x, y)` (the reference's
/// `tiny`).
fn detail(px: &mut Pixels, kind: Detail, x: i32, y: i32, b: &Biome, night: bool) {
    let c = Rgba::hex;
    let win = c(0xffd76a);
    match kind {
        Detail::House => {
            px.rect(x - 1, y - 1, 7, 6, INK);
            px.rect(x, y, 5, 2, b.roof);
            px.rect(x, y, 5, 1, b.roof.shade(0.22));
            px.rect(x, y + 2, 5, 2, c(0xefe2c8));
            px.rect(x + 4, y + 2, 1, 2, c(0xcfc2a8));
            px.rect(x + 2, y + 3, 1, 1, if night { win } else { c(0x5a3a22) });
        }
        Detail::Tree => {
            px.rect(x - 1, y - 1, 5, 6, INK);
            px.rect(x, y, 3, 3, c(0x2d5a27));
            px.rect(x, y, 2, 2, c(0x3f7a34));
            px.rect(x, y, 1, 1, c(0x5f9f45));
            px.rect(x + 1, y + 3, 1, 1, c(0x5e3a20));
        }
        Detail::Palm => {
            px.rect(x + 2, y + 1, 1, 5, c(0x8a5a30));
            px.rect(x, y, 5, 1, c(0x3f8a3a));
            px.rect(x + 1, y - 1, 3, 1, c(0x5fae45));
            px.rect(x, y + 1, 1, 1, c(0x2f6a2a));
            px.rect(x + 4, y + 1, 1, 1, c(0x2f6a2a));
        }
        Detail::Lighthouse => {
            px.rect(x - 1, y - 2, 5, 11, INK);
            for k in 0..3 {
                let band = if k % 2 == 1 { c(0xf2f0ea) } else { c(0xc8463c) };
                px.rect(x, y + 1 + k * 2, 3, 2, band);
            }
            px.rect(x, y - 1, 3, 2, c(0xffe07a));
            px.rect(x, y + 7, 3, 1, c(0x8a8070));
        }
        Detail::Windmill => {
            px.rect(x - 1, y + 1, 5, 6, INK);
            px.rect(x, y + 2, 3, 4, c(0xf2ece0));
            px.rect(x + 2, y + 2, 1, 4, c(0xcfc6b4));
            px.rect(x + 1, y - 2, 1, 6, c(0x6a4a2c));
            px.rect(x - 2, y + 1, 7, 1, c(0x6a4a2c));
            px.rect(x + 1, y + 1, 1, 1, INK);
        }
        Detail::Forge => {
            px.rect(x - 1, y - 1, 8, 6, INK);
            px.rect(x, y, 6, 2, c(0x4a3a3a));
            px.rect(x, y + 2, 6, 2, c(0x6a5a58));
            px.rect(x + 2, y + 3, 2, 1, c(0xff8a2a));
            px.rect(x + 4, y - 2, 1, 1, c(0x3a2a2a));
            px.rect(x + 4, y - 4, 2, 2, c(0x9a9aa8));
            px.rect(x + 5, y - 6, 2, 1, c(0xc8c8d2));
        }
        Detail::Tower => {
            px.rect(x - 1, y - 2, 5, 11, INK);
            px.rect(x, y, 3, 8, c(0xb0b0b8));
            px.rect(x + 2, y, 1, 8, c(0x7e7e8a));
            px.rect(x, y - 1, 1, 1, c(0xb0b0b8));
            px.rect(x + 2, y - 1, 1, 1, c(0xb0b0b8));
            px.rect(x + 1, y + 3, 1, 1, if night { win } else { c(0x2a2630) });
        }
        Detail::Crystal => {
            for (dx, col) in [(0, c(0x5ad8e8)), (3, c(0xa07ae8))] {
                let (cx, cy) = (x + dx, y + i32::from(dx != 0));
                px.rect(cx + 1, cy - 1, 1, 1, INK);
                px.rect(cx, cy, 3, 4, INK);
                px.rect(cx + 1, cy, 1, 1, col);
                px.rect(cx, cy + 1, 3, 2, col);
                px.rect(cx + 1, cy + 3, 1, 1, col);
                px.rect(cx, cy + 1, 1, 1, Rgba::WHITE);
                px.rect(cx + 2, cy + 2, 1, 1, col.shade(-0.35));
            }
        }
        Detail::Coffee | Detail::Lilac => {
            let (soil, leaf) = if kind == Detail::Coffee {
                (c(0x8a5a38), c(0x3f7a34))
            } else {
                (c(0xb89ae0), c(0x8a6ac8))
            };
            for r in 0..3 {
                px.rect(x, y + r * 2, 7, 1, soil);
                for k in (0..7).step_by(2) {
                    px.rect(x + k + r % 2, y + r * 2, 1, 1, leaf);
                }
            }
            if kind == Detail::Coffee {
                px.rect(x + 2, y + 2, 1, 1, c(0xc8322a));
            }
        }
        Detail::Spring => {
            // A stone rim lit from the top left, milky water, and static
            // steam (the map does not animate).
            let (rim, rim_d) = (c(0xe2c8a8), c(0xb89a7a));
            px.rect(x, y, 5, 5, INK);
            px.rect(x - 1, y + 1, 7, 3, INK);
            px.rect(x, y + 1, 5, 3, rim);
            px.rect(x + 4, y + 2, 1, 2, rim_d);
            px.rect(x + 1, y + 3, 4, 1, rim_d);
            let (water, glint) = if night {
                (c(0x4aa8b0), c(0x8ad8dc))
            } else {
                (c(0x6cd4cc), c(0xc8f4ee))
            };
            px.rect(x + 1, y + 1, 3, 2, water);
            px.rect(x + 1, y + 1, 1, 1, glint);
            let steam = c(0xf4efe8);
            for (dx, dy) in [(1, -1), (2, -2), (3, -1), (4, -2)] {
                px.rect(x + dx, y + dy, 1, 1, steam.alpha(217));
            }
            px.rect(x + 1, y - 3, 1, 1, steam.alpha(140));
        }
    }
}

/// One island in its look, on its own small picture whose top-left is the
/// map pixel `(g.x0, g.y0)` (the reference's `drawIsland`).
fn draw_island(
    g: &IslandGeo,
    island: &BakedIsland,
    look: Look,
    spots: &[(i32, i32)],
    night: bool,
) -> Pixels {
    let (w, h) = (g.w, g.h);
    let mut px = Pixels::new(w, h, (0, 0));
    let b = biome(island.track);
    let l = |x: i32, y: i32| g.local(x, y);
    let depth = |x: i32, y: i32| g.depth[(y * w + x) as usize];
    let c = Rgba::hex;
    let cliffy = b.cliff || island.relief == Relief::Rim;
    if look == Look::Far {
        for y in 0..h {
            for x in 0..w {
                if !l(x, y) {
                    continue;
                }
                let edge = !l(x + 1, y) || !l(x, y + 1) || !l(x + 1, y + 1);
                let col = if edge {
                    c(0x2f5d82)
                } else if depth(x, y) <= 1.0 {
                    c(0x4f80a4)
                } else if !l(x, y + 2) || (cliffy && !l(x, y + 3)) {
                    c(0x8aaec4)
                } else if !l(x - 2, y - 2) {
                    c(0xc4dce6)
                } else {
                    c(0xa9c8d8)
                };
                px.rect(x, y, 1, 1, col);
            }
        }
        return px;
    }
    if look == Look::Planned {
        for y in 0..h {
            for x in 0..w {
                if !l(x, y) {
                    continue;
                }
                if depth(x, y) <= 1.0 {
                    if (x + y) % 2 == 0 {
                        px.rect(x, y, 1, 1, c(0xc8d8e0));
                    }
                } else {
                    px.rect(x, y, 1, 1, c(0xc8d8e0).alpha(46));
                }
            }
        }
        return px;
    }
    let sand = b.shore.unwrap_or(b.sand);
    let md = g.max_depth;
    let beach = match island.relief {
        Relief::Plaza => 2.0,
        _ if b.wide_beach => 2.4,
        _ if md < 2.5 => 1.0,
        Relief::Strip => 1.5,
        Relief::Flat => 2.2,
        _ => 1.6,
    };
    for y in 0..h {
        for x in 0..w {
            if !l(x, y) {
                let o = g.out[(y * w + x) as usize];
                if o <= 1.0 {
                    px.rect(x, y, 1, 1, FOAM);
                } else if o <= 2.2 && (x + y) % 2 == 0 {
                    px.rect(x, y, 1, 1, c(0x5aa8cc));
                }
                continue;
            }
            let v = depth(x, y);
            let (mx, my) = (g.x0 + x, g.y0 + y);
            let low = !l(x + 1, y + 1) || !l(x + 1, y) || !l(x, y + 1);
            let hr = if md > 0.0 { v / md } else { 0.0 };
            let mut col;
            if v <= beach {
                col = if low {
                    sand.shade(-0.12)
                } else if !l(x - 1, y - 1) {
                    sand.shade(0.1)
                } else {
                    sand
                };
            } else {
                col = if hash(mx, my, 7) < 0.18 {
                    b.dark
                } else {
                    b.ground
                };
                if !l(x - 2, y - 2) && v <= beach + 1.5 {
                    col = b.ground.shade(0.12);
                }
                if (!l(x + 2, y + 2) || !l(x + 1, y + 2)) && v <= beach + 1.5 {
                    col = b.dark;
                }
                match island.relief {
                    Relief::Shield => {
                        let up = b.upland.unwrap_or(UPLAND);
                        if hr > 0.5 && ((x + y) % 2 == 1 || hr > 0.62) {
                            col = up[0];
                        }
                        if hr > 0.78 {
                            col = if hash(mx, my, 8) < 0.5 { up[1] } else { up[2] };
                        }
                        if hr > 0.94 {
                            col = up[3];
                        }
                    }
                    Relief::Cone => {
                        if hr > 0.45 {
                            col = if l(x - 1, y - 1) && !l(x + 2, y + 2) {
                                c(0x4a3c36)
                            } else {
                                c(0x5c4c44)
                            };
                        }
                        if hr > 0.75 {
                            col = c(0x8a7a70);
                        }
                        if hr > 0.9 {
                            col = c(0x2a2020);
                        }
                    }
                    Relief::Flat if hash(mx, my, 10) < 0.12 => col = c(0x4f8a3a),
                    Relief::Rock if hash(mx, my, 11) < 0.1 => col = c(0x8e8c84),
                    Relief::Strip if v < 1.6 => col = sand,
                    _ => {}
                }
            }
            // Cliffs: Ruby's south faces (Swift's shapes), and the rim's side
            // facing the plaza.
            if b.cliff && v <= 3.0 && (!l(x, y + 1) || !l(x, y + 2)) {
                let [dark, light] = b.cliff_colors.unwrap_or(CLIFF);
                col = if !l(x, y + 1) { dark } else { light };
            }
            if island.relief == Relief::Rim && v <= 2.6 {
                let (dx, dy) = ((PLAZA.0 - mx) as f32, (PLAZA.1 - my) as f32);
                let dl = dx.hypot(dy).max(1.0);
                let (ix, iy) = (
                    js_round(x as f32 + dx / dl * 2.5),
                    js_round(y as f32 + dy / dl * 2.5),
                );
                if !l(ix, iy) {
                    col = if v <= 1.0 { CLIFF[0] } else { CLIFF[1] };
                }
            }
            px.rect(x, y, 1, 1, col);
        }
    }
    let (pole_x, pole_y) = (island.pole.0 - g.x0, island.pole.1 - g.y0);
    if island.relief == Relief::Cone && md >= 2.5 {
        px.rect(pole_x, pole_y, 1, 1, c(0xff8a2a));
    }
    if island.plaza {
        let r = (md.floor() as i32 - 2).clamp(2, 5);
        px.blob(pole_x, pole_y, r + 1, c(0xa39a8c), r);
        px.blob(pole_x, pole_y, r, c(0xc9bea9), r - 1);
        px.rect(pole_x - 1, pole_y - 1, 2, 2, c(0x4f9fc8));
        let (pier_x, pier_y, len) = baked::PIER;
        px.rect(pier_x - g.x0 - 1, pier_y - g.y0, 3, len, c(0x744a26));
        px.rect(pier_x - g.x0, pier_y - g.y0, 1, len, c(0xb98654));
    }
    let details = if island.plaza {
        PLAZA_DETAILS
    } else {
        b.details
    };
    // Book ch. 13 (iterators): `zip` pairs each spot with its detail and
    // stops at the shorter list.
    for (&(sx, sy), &kind) in spots.iter().zip(details) {
        detail(&mut px, kind, sx - g.x0, sy - g.y0, &b, night);
    }
    if look == Look::Locked {
        // No colour: the padlock's shape tells it too, not only the colour.
        for y in 0..h {
            for x in 0..w {
                let p = px.get_buf(x, y);
                if p.a == 0 {
                    continue;
                }
                let luma = 0.3 * f64::from(p.r) + 0.59 * f64::from(p.g) + 0.11 * f64::from(p.b);
                let grey =
                    |v: u8| ((f64::from(v) * 0.25 + luma * 0.75) * 0.72 + 20.0).round() as u8;
                px.set_buf(
                    x,
                    y,
                    Rgba {
                        r: grey(p.r),
                        g: grey(p.g),
                        b: grey(p.b),
                        a: p.a,
                    },
                );
            }
        }
    }
    px
}

/// A thick line along sampled points: a `w` × `w` square on each.
fn band(px: &mut Pixels, pts: &[(f32, f32)], w: i32, col: Rgba) {
    for &(x, y) in pts {
        let half = w as f32 / 2.0;
        px.rect(js_round(x - half), js_round(y - half), w, w, col);
    }
}

/// A link, by the look of the island it leads to (the reference's `link`).
fn draw_link(px: &mut Pixels, link: &BakedLink, pts: &[(f32, f32)], look: Look) {
    let c = Rgba::hex;
    let tombolo = link.kind == LinkKind::Tombolo;
    let len = (link.b.0 - link.a.0).hypot(link.b.1 - link.a.1);
    if len > 12.0 && link.kind != LinkKind::Bridge {
        // A long crossing: a dithered ribbon of shallow water with a thin
        // line in the state's colour.
        let mut seen = std::collections::HashSet::new();
        for &(x, y) in pts {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (x, y) = (js_round(x) + dx, js_round(y) + dy);
                    if (x + y) % 2 != 0 || !seen.insert((x, y)) {
                        continue;
                    }
                    px.rect(x, y, 1, 1, c(0x6aaed0));
                }
            }
        }
        let line = match look {
            Look::Planned => c(0xc8d8e0),
            Look::Far => c(0x3a6e98),
            Look::Locked => c(0xa4a2aa),
            _ => c(0xecd9a0),
        };
        let mut last = None;
        for (k, &(x, y)) in pts.iter().enumerate() {
            let at = (js_round(x), js_round(y));
            if last == Some(at) {
                continue;
            }
            last = Some(at);
            if look == Look::Planned && k % 8 > 2 {
                continue;
            }
            px.rect(at.0, at.1, 1, 1, line);
        }
        return;
    }
    match look {
        Look::Planned => {
            for &(x, y) in pts.iter().step_by(10) {
                px.rect(js_round(x), js_round(y), 1, 1, c(0xc8d8e0));
            }
        }
        Look::Far => {
            band(px, pts, if tombolo { 4 } else { 3 }, c(0x2f5d82));
            band(px, pts, if tombolo { 2 } else { 1 }, c(0xa9c8d8));
        }
        _ => {
            let grey = look == Look::Locked;
            if link.kind == LinkKind::Bridge {
                band(px, pts, 5, if grey { c(0x3a3a44) } else { c(0x3e2a1c) });
                band(px, pts, 3, if grey { c(0x8a8690) } else { c(0xa87444) });
                let plank = if grey { c(0x6a6670) } else { c(0x7a5230) };
                for &(x, y) in pts
                    .iter()
                    .take(pts.len().saturating_sub(2))
                    .skip(3)
                    .step_by(8)
                {
                    px.rect(js_round(x), js_round(y), 1, 1, plank);
                }
                return;
            }
            band(
                px,
                pts,
                if tombolo { 7 } else { 5 },
                if grey { c(0x9fb8c8) } else { FOAM },
            );
            band(
                px,
                pts,
                if tombolo { 5 } else { 3 },
                if grey { c(0xb8ae94) } else { c(0xecd9a0) },
            );
            if tombolo && !grey {
                let crest: Vec<(f32, f32)> = pts.iter().step_by(3).copied().collect();
                band(px, &crest, 1, c(0xf6e8b8));
            }
        }
    }
}

/// A boat route: bold dashes with a shadow, gold on your tracks.
fn draw_route(px: &mut Pixels, (ax, ay, bx, by): (f32, f32, f32, f32), gold: bool) {
    let len = js_round((bx - ax).hypot(by - ay)).max(1);
    let at = |i: i32| {
        let t = i as f32 / len as f32;
        (js_round(ax + (bx - ax) * t), js_round(ay + (by - ay) * t))
    };
    for i in (0..=len).filter(|i| i % 7 <= 3) {
        let (x, y) = at(i);
        px.rect(x, y + 1, 2, 2, Rgba::hex(0x1f5580));
    }
    let top = if gold { GOLD } else { Rgba::hex(0xf6eed2) };
    for i in (0..=len).filter(|i| i % 7 <= 3) {
        let (x, y) = at(i);
        px.rect(x, y, 2, 2, top);
    }
}

/// The colours of one track's shallows.
struct ShallowColours {
    fill: Rgba,
    fill2: Rgba,
    frame: Rgba,
    rim: Rgba,
    hi: Rgba,
    near: Rgba,
    sound: Rgba,
    sound2: Rgba,
    plume: Rgba,
    mine: bool,
}

impl ShallowColours {
    fn new(track: Track, mine: bool) -> ShallowColours {
        let fill = SEA.mix(Rgba::hex(0x7fd0e8), 0.3).mix(tint(track), 0.1);
        ShallowColours {
            fill,
            fill2: fill.shade(0.08),
            frame: if mine { GOLD } else { tint(track) },
            rim: fill.mix(tint(track), 0.55),
            hi: fill.mix(Rgba::WHITE, 0.18),
            near: fill.mix(Rgba::hex(0x9fe0ee), 0.3),
            sound: fill.mix(Rgba::hex(0xa89a70), 0.24),
            sound2: fill.mix(Rgba::hex(0xc8b888), 0.34),
            plume: fill.mix(Rgba::hex(0xc8b080), 0.25),
            mine,
        }
    }
}

/// The sea's texture: short lighter strokes and a few white caps.
fn sea_texture() -> Vec<u8> {
    let mut tex = vec![0u8; N];
    let (w, h) = (f64::from(MAP_W), f64::from(MAP_H));
    for i in 0..900 {
        let x = (hash(i, 1, 11) * w) as i32;
        let y = (hash(i, 2, 11) * h) as i32;
        for k in 0..2 + i % 2 {
            if x + k < MAP_W {
                tex[(y * MAP_W + x + k) as usize] = if i % 5 != 0 { 1 } else { 2 };
            }
        }
    }
    for i in 0..120 {
        let x = (hash(i, 3, 12) * w) as i32;
        let y = (hash(i, 4, 12) * h) as i32;
        for k in 0..3 {
            if x + k < MAP_W {
                tex[(y * MAP_W + x + k) as usize] = 3;
            }
        }
        if y + 1 < MAP_H && x + 1 < MAP_W {
            tex[((y + 1) * MAP_W + x + 1) as usize] = 4;
        }
    }
    tex
}

/// The whole map at 1×, 480 × 320 (the reference's `worldMap`): the sea,
/// each track's shallows, the islets, the routes, the links, the islands
/// and the markers, in that order.
pub fn paint(view: &MapView) -> Pixels {
    let geo = geometry();
    let mut px = Pixels::new(MAP_W, MAP_H, (0, 0));
    let c = Rgba::hex;
    let pal: Vec<ShallowColours> = Track::ALL
        .iter()
        .map(|t| ShallowColours::new(*t, view.is_mine(*t)))
        .collect();
    let tex = sea_texture();
    let tex_col = [SEA, c(0x3a7fb0), c(0x5a9ac4), c(0x8fc8e8), c(0x2a6492)];
    let (deep, deep2) = (c(0x265e8a), c(0x2b6894));
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let i = (y * MAP_W + x) as usize;
            let (dx, dy) = ((x - PLAZA.0) as f32, (y - PLAZA.1) as f32);
            let r = dx.hypot(dy);
            let caldera = Geometry::caldera(dy.atan2(dx));
            let g = geo.shallows[i];
            if g < 0 {
                let col = if r < caldera - 2.0 {
                    if hash(x, y, 22) < 0.07 { deep2 } else { deep }
                } else {
                    let sd = geo.sea_d[i];
                    if (sd <= 2.0 && (x + y) % 2 == 0) || (sd <= 4.0 && (x + 2 * y) % 5 == 0) {
                        c(0x357aa8)
                    } else {
                        tex_col[usize::from(tex[i])]
                    }
                };
                px.set_buf(x, y, col);
                continue;
            }
            let p = &pal[g as usize];
            let (e, dl) = (geo.edge_d[i], geo.land_d[i]);
            let mut col = if hash(x, y, 21) < 0.08 {
                p.fill2
            } else {
                p.fill
            };
            let zone = match geo.zone[i] {
                z if z > 0 && e > 2.0 => Some(Zone::ALL[usize::from(z - 1)]),
                _ => None,
            };
            if g == 0 && r < caldera - 3.0 && dl > 2.5 {
                col = if hash(x, y, 22) < 0.07 { deep2 } else { deep };
            }
            match zone {
                Some(Zone::Lagoon) => {
                    col = if (x * 3 + y) % 5 == 0 {
                        c(0x5cc0d2)
                    } else {
                        c(0x4fb2c6)
                    }
                }
                Some(Zone::Reef) => {
                    col = if (x + 2 * y) % 5 == 0 {
                        FOAM
                    } else {
                        c(0x7fc6cc)
                    }
                }
                Some(Zone::Sound) => {
                    col = if hash(x >> 1, y, 23) < 0.05 {
                        p.sound2
                    } else {
                        p.sound
                    }
                }
                Some(Zone::Channel) => col = c(0x3b84b0),
                Some(Zone::Plume) => col = if (x + y) % 2 == 1 { p.plume } else { p.fill },
                None => {}
            }
            if dl <= 2.0 && !matches!(zone, Some(Zone::Reef | Zone::Channel)) {
                col = p.near;
            }
            if e <= 1.0 {
                col = p.frame;
            } else if e <= 2.0 {
                col = if p.mine {
                    p.frame
                } else if (x + y) % 2 == 1 {
                    p.rim
                } else {
                    p.fill
                };
            } else if e <= 3.5 && (x + y) % 2 == 0 {
                col = p.hi;
            }
            px.set_buf(x, y, col);
        }
    }
    // The small real islets: muted ground on a thin shore.
    let islet_at = |x: i32, y: i32| {
        if (0..MAP_W).contains(&x) && (0..MAP_H).contains(&y) {
            geo.islet[(y * MAP_W + x) as usize]
        } else {
            -1
        }
    };
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            let g = islet_at(x, y);
            if g < 0 {
                continue;
            }
            let b = biome(Track::ALL[g as usize]);
            let shore = b.shore.unwrap_or(c(0xd8c890));
            let edge = islet_at(x - 1, y) < 0
                || islet_at(x + 1, y) < 0
                || islet_at(x, y - 1) < 0
                || islet_at(x, y + 1) < 0;
            let col = if !edge {
                b.ground.mix(c(0x6f9cba), 0.2)
            } else if islet_at(x, y + 1) < 0 || islet_at(x + 1, y) < 0 {
                shore.shade(-0.18)
            } else {
                shore
            };
            px.set_buf(x, y, col);
        }
    }
    // Dois Irmãos: two green cones off Java's main island.
    for &(cx, cy) in baked::CONES {
        let (x, y) = (js_round(cx), js_round(cy));
        if islet_at(x, y) < 0 {
            continue;
        }
        px.rect(x - 1, y - 1, 2, 2, c(0x7aa84c));
        px.rect(x - 1, y - 1, 1, 1, c(0x9cc46a));
        px.rect(x + 1, y - 1, 1, 2, c(0x4f7a34));
        px.rect(x - 1, y + 1, 3, 1, c(0x64923c));
        px.rect(x, y - 2, 1, 1, c(0x64923c));
    }
    for (track, route) in Track::ALL.iter().zip(baked::ROUTES) {
        if let Some(route) = route {
            draw_route(&mut px, *route, view.is_mine(*track));
        }
    }
    for (link, pts) in baked::LINKS.iter().zip(&geo.link_pts) {
        let look = if baked::ISLANDS[link.from].plaza {
            Look::Open
        } else {
            view.look(link.to)
        };
        draw_link(&mut px, link, pts, look);
    }
    for (k, (island, g)) in baked::ISLANDS.iter().zip(&geo.islands).enumerate() {
        let pic = draw_island(g, island, view.look(k), island_spots(k), view.night);
        px.draw(&pic, g.x0, g.y0);
    }
    for marker in markers(view) {
        match marker.kind {
            Marker::Padlock => sprite(&mut px, &PADLOCK, marker.x, marker.y),
            Marker::Flag => sprite(&mut px, &FLAG, marker.x, marker.y),
            Marker::Boat => sprite(&mut px, &BOAT, marker.x, marker.y),
        }
    }
    if let Some(track) = view.selected {
        // The chosen archipelago: a dashed gold outline just outside its
        // shallows, following their edge.
        let g = track_index(track) as i8;
        let ours: Vec<bool> = geo.shallows.iter().map(|s| *s == g).collect();
        let od = chamfer(&ours, MAP_W as usize, MAP_H as usize);
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let v = od[(y * MAP_W + x) as usize];
                if (1.6..=2.6).contains(&v) && ((x + y) / 3) % 2 == 0 {
                    px.set_buf(x, y, GOLD);
                }
            }
        }
    }
    if let Some(k) = view.pick.filter(|k| *k < geo.islands.len()) {
        let (x, y) = baked::ISLANDS[k].pole;
        let (rx, ry) = geo.islands[k].radii();
        for step in (0..48).filter(|s| s % 3 != 2) {
            let a = step as f32 / 48.0 * std::f32::consts::TAU;
            let px_x = js_round(x as f32 + a.cos() * (rx + 4.0));
            let px_y = js_round(y as f32 + a.sin() * (ry + 4.0));
            px.rect(px_x, px_y, 1, 1, c(0xff6a5a));
        }
    }
    px
}

/// A marker on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marker {
    Padlock,
    Flag,
    Boat,
}

/// A marker and its top-left corner, in map pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub kind: Marker,
    pub x: i32,
    pub y: i32,
    /// The island it belongs to (none for the boat).
    pub island: Option<usize>,
}

/// The padlocks, flags and the boat "You are here".
pub fn markers(view: &MapView) -> Vec<Placed> {
    let geo = geometry();
    let mut out = Vec::new();
    for k in 0..baked::ISLANDS.len() {
        let (pad, flag) = geo.marks(k);
        match view.look(k) {
            Look::Locked => out.push(Placed {
                kind: Marker::Padlock,
                x: pad.0,
                y: pad.1,
                island: Some(k),
            }),
            Look::Visited => out.push(Placed {
                kind: Marker::Flag,
                x: flag.0,
                y: flag.1,
                island: Some(k),
            }),
            _ => {}
        }
    }
    let (x, y) = geo.boat_at(view.here);
    out.push(Placed {
        kind: Marker::Boat,
        x,
        y,
        island: None,
    });
    out
}

/// The track of a baked island.
#[cfg(test)]
pub fn island_track(k: usize) -> Option<Track> {
    baked::ISLANDS.get(k).map(|i| i.track)
}

/// Whether baked island `k` is the plaza.
pub fn is_plaza(k: usize) -> bool {
    baked::ISLANDS.get(k).is_some_and(|i| i.plaza)
}

// --- The legend ---

/// What the legend shows, in order, each with its translation key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LegendItem {
    Open,
    Locked,
    Further,
    Visited,
    Here,
    Planned,
    Route,
    Link,
    Yours,
}

impl LegendItem {
    pub const ALL: [LegendItem; 9] = [
        LegendItem::Open,
        LegendItem::Locked,
        LegendItem::Further,
        LegendItem::Visited,
        LegendItem::Here,
        LegendItem::Planned,
        LegendItem::Route,
        LegendItem::Link,
        LegendItem::Yours,
    ];

    /// Its label's translation key.
    pub fn key(self) -> &'static str {
        match self {
            LegendItem::Open => "island-open",
            LegendItem::Locked => "island-locked",
            LegendItem::Further => "wm-further",
            LegendItem::Visited => "wm-visited",
            LegendItem::Here => "wm-here",
            LegendItem::Planned => "wm-planned",
            LegendItem::Route => "wm-route",
            LegendItem::Link => "wm-link",
            LegendItem::Yours => "catalog-your-track",
        }
    }

    /// Its small picture at 1× (none for "Your track", a swatch of the
    /// view's).
    pub fn picture(self) -> Option<Pixels> {
        let c = Rgba::hex;
        Some(match self {
            LegendItem::Open => legend_island(Look::Open),
            LegendItem::Locked => legend_island(Look::Locked),
            LegendItem::Further => legend_island(Look::Far),
            LegendItem::Planned => legend_island(Look::Planned),
            LegendItem::Visited => {
                let mut px = Pixels::new(5, 7, (0, 0));
                sprite(&mut px, &FLAG, 0, 0);
                px
            }
            LegendItem::Here => {
                let mut px = Pixels::new(9, 8, (0, 0));
                sprite(&mut px, &BOAT, 0, 0);
                px
            }
            LegendItem::Route => {
                let mut px = Pixels::new(15, 6, (0, 0));
                px.rect(0, 0, 15, 6, SEA);
                for x in (0..15).step_by(5) {
                    px.rect(x, 3, 3, 2, c(0x1f5580));
                    px.rect(x, 2, 3, 2, c(0xf6eed2));
                }
                px
            }
            LegendItem::Link => {
                let mut px = Pixels::new(15, 6, (0, 0));
                px.rect(0, 0, 15, 6, c(0x4d8fb6));
                px.rect(0, 1, 7, 4, FOAM);
                px.rect(0, 2, 7, 2, c(0xecd9a0));
                px.rect(8, 1, 7, 4, c(0x3e2a1c));
                px.rect(8, 2, 7, 2, c(0xa87444));
                for x in (9..15).step_by(2) {
                    px.rect(x, 2, 1, 2, c(0x7a5230));
                }
                px
            }
            LegendItem::Yours => return None,
        })
    }
}

/// A generic rounded island on plain sea, 24 × 18, in a look (the
/// legend's samples are their own island, not crops of the map).
pub fn legend_island(look: Look) -> Pixels {
    let (w, h) = (24, 18);
    let mask = fill_shape(baked::LEGEND, w, h);
    // The island's grid is the map's; put the sample's land at its corner.
    let mut big = vec![false; N];
    for y in 0..h {
        for x in 0..w {
            big[y * MAP_W as usize + x] = mask[y * w + x];
        }
    }
    let g = IslandGeo::new(&big);
    let island = BakedIsland {
        track: Track::Core,
        plaza: false,
        relief: Relief::Round,
        pole: (12, 11),
        spots: &[],
        shape: &[],
    };
    let mut px = Pixels::new(w as i32, h as i32, (0, 0));
    px.rect(0, 0, w as i32, h as i32, SEA);
    let pic = draw_island(&g, &island, look, &[(9, 9)], false);
    px.draw(&pic, g.x0, g.y0);
    if look == Look::Locked {
        sprite(&mut px, &PADLOCK, 13, 0);
    }
    px
}

// --- Banners ---

/// The names on the map, in the player's language.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Names {
    /// One per track, in `Track::ALL`'s order.
    pub tracks: Vec<String>,
    /// The plaza's name (shown at 2× only).
    pub plaza: String,
    /// "Your track", next to your tracks' names (none in the dock's pane).
    pub your: Option<String>,
}

/// The colours of the names on the map: the interface's, not the map's, so
/// they are read as well as any other text in Light and in Night. A canvas
/// cannot read `styles/tokens.css`, so they are written here again and a
/// test compares the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LabelColours {
    /// `--bg`: the plate behind a name.
    pub plate: Rgba,
    /// `--edge`: the plate's thin outline.
    pub edge: Rgba,
    /// `--text`: the name.
    pub text: Rgba,
    /// `--pri` and `--on-pri`: the "Your track" badge and its words.
    pub badge: Rgba,
    pub badge_text: Rgba,
}

impl LabelColours {
    pub const fn of(theme: Theme) -> LabelColours {
        // Book ch. 6 (`match`): a third theme would not compile until its
        // colours are written here.
        match theme {
            Theme::Light => LabelColours {
                plate: Rgba::hex(0xfffbf2),
                edge: Rgba::hex(0xbf7e1e),
                text: Rgba::hex(0x2b2620),
                badge: Rgba::hex(0xf0b85a),
                badge_text: Rgba::hex(0x2a1c05),
            },
            Theme::Night => LabelColours {
                plate: Rgba::hex(0x101524),
                edge: Rgba::hex(0xf0b85a),
                text: Rgba::hex(0xf1ead9),
                badge: Rgba::hex(0xf0b85a),
                badge_text: Rgba::hex(0x1a1710),
            },
        }
    }
}

/// A banner placed on the map, in screen pixels at zoom `z` (the
/// reference's `mapLabels`).
#[derive(Debug, Clone, PartialEq)]
pub struct Banner {
    pub text: String,
    /// "Your track", in a badge after the name.
    pub sub: Option<String>,
    /// The inner box (the plate); the frame is 2 px around it.
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// The font size, the name's width and the badge's width.
    pub font: f64,
    pub text_w: i32,
    pub sub_w: i32,
    /// The ribbon tails on each side (track banners only).
    pub tail: i32,
    /// The frame's colour: the track's, or gold for your track.
    pub frame: Rgba,
    /// The plaza's smaller label.
    pub small: bool,
}

/// A rectangle: x, y, width, height.
pub type Rect4 = (i32, i32, i32, i32);

fn overlaps(a: Rect4, b: Rect4) -> bool {
    a.0 < b.0 + b.2 && b.0 < a.0 + a.2 && a.1 < b.1 + b.3 && b.1 < a.1 + a.3
}

impl Banner {
    /// The whole banner, frame and tails included.
    pub fn outer(&self) -> Rect4 {
        (
            self.x - 2 - self.tail,
            self.y - 2,
            self.w + 4 + 2 * self.tail,
            self.h + 4,
        )
    }

    /// Paints the frame, tails, plate and badge (not the text). The frame
    /// and the tails keep the track's own colour, which is part of the map;
    /// the rest follows the theme.
    pub fn paint(&self, p: &mut impl Paint, colours: &LabelColours, x: i32, y: i32) {
        let fr = self.frame;
        let fd = fr.shade(-0.35);
        let (w, h, tail) = (self.w, self.h, self.tail);
        if tail > 0 {
            let th = h - 2;
            let mid = th / 2;
            for r in 0..th {
                let cut = if (r - mid).abs() <= 1 {
                    2 - (r - mid).abs()
                } else {
                    0
                };
                p.fill_rect(x - 2 - tail + cut, y + 3 + r, tail - cut, 1, fd);
                p.fill_rect(x + w + 2, y + 3 + r, tail - cut, 1, fd);
            }
        }
        p.fill_rect(x - 2, y - 2, w + 4, h + 4, fr);
        p.fill_rect(x - 2, y - 2, w + 4, 2, fr.shade(0.35));
        // The thin outline parts the plate from a frame of nearly its own
        // colour (gold on Light's cream, say).
        p.fill_rect(x, y, w, h, colours.edge);
        p.fill_rect(x + 1, y + 1, w - 2, h - 2, colours.plate);
        if self.sub.is_some() {
            p.fill_rect(self.sub_x(x), y + 3, self.sub_w - 4, h - 6, colours.badge);
        }
    }

    /// Where the badge starts, for a banner drawn at `x`.
    pub fn sub_x(&self, x: i32) -> i32 {
        x + 6 + self.text_w + 6
    }

    /// Where a banner placed at (`x`, `y`) in the whole map lands in a view
    /// of `cw` × `ch` screen pixels whose top-left is the map's (`ox`,
    /// `oy`): `None` if the view would cut it (a phone's crop of the map).
    pub fn in_view(&self, ox: i32, oy: i32, cw: i32, ch: i32) -> Option<(i32, i32)> {
        let (x, y) = (self.x - ox, self.y - oy);
        let centre = x + self.w / 2;
        if y < 2 || y + self.h > ch - 2 || centre < 0 || centre > cw {
            return None;
        }
        let x = x.clamp(
            4 + self.tail,
            (cw - self.w - 4 - self.tail).max(4 + self.tail),
        );
        Some((x, y))
    }
}

/// Sums over a rectangle of a grid in constant time.
struct Summed {
    s: Vec<i32>,
}

impl Summed {
    fn new(f: impl Fn(usize) -> bool) -> Summed {
        let w = MAP_W as usize + 1;
        let mut s = vec![0; w * (MAP_H as usize + 1)];
        for y in 0..MAP_H as usize {
            let mut row = 0;
            for x in 0..MAP_W as usize {
                row += i32::from(f(y * MAP_W as usize + x));
                s[(y + 1) * w + x + 1] = s[y * w + x + 1] + row;
            }
        }
        Summed { s }
    }

    fn sum(&self, x0: i32, y0: i32, x1: i32, y1: i32) -> f64 {
        let (x0, x1) = (x0.clamp(0, MAP_W) as usize, x1.clamp(0, MAP_W) as usize);
        let (y0, y1) = (y0.clamp(0, MAP_H) as usize, y1.clamp(0, MAP_H) as usize);
        if x1 <= x0 || y1 <= y0 {
            return 0.0;
        }
        let w = MAP_W as usize + 1;
        f64::from(
            self.s[y1 * w + x1] - self.s[y0 * w + x1] - self.s[y1 * w + x0] + self.s[y0 * w + x0],
        )
    }
}

/// The banners of every track (and the plaza's name at 2×) at zoom `z`,
/// in screen pixels of the whole map. `measure(text, font_px)` is the
/// text's width in that font (the canvas measures it; tests use a rule).
///
/// Each banner sits on its track's shallows' outer edge, at the spot that
/// covers the least land, islets, routes, markers and islands one can
/// reach, near the track's preferred side. A spot that would touch a
/// banner already placed is never taken, so no two banners overlap.
pub fn banners(
    view: &MapView,
    z: i32,
    names: &Names,
    measure: &dyn Fn(&str, f64) -> f64,
) -> Vec<Banner> {
    let geo = geometry();
    let zf = f64::from(z);
    let (wz, hz) = (MAP_W * z, MAP_H * z);
    let lay = |text: &str, small: bool, sub: Option<&String>, tail: bool| {
        let font = if small {
            if z >= 2 { 11.0 } else { 10.0 }
        } else if z >= 2 {
            13.0
        } else {
            10.5
        };
        let text_w = measure(text, font).ceil() as i32;
        let sub_w = sub.map_or(0, |s| measure(s, font - 2.5).ceil() as i32 + 10);
        let tail = if tail && !small { 5 } else { 0 };
        Banner {
            text: text.to_string(),
            sub: sub.cloned(),
            x: 0,
            y: 0,
            w: text_w + 12 + sub_w,
            h: (font + 9.0).round() as i32,
            font,
            text_w,
            sub_w,
            tail,
            frame: Rgba::hex(0x8a6a3a),
            small,
        }
    };
    let place = |b: &Banner, sx: f64, sy: f64| {
        let x = ((sx - f64::from(b.w) / 2.0).round() as i32)
            .min(wz - b.w - 4 - b.tail)
            .max(4 + b.tail);
        let y = (sy - f64::from(b.h) / 2.0).round() as i32;
        (x, y)
    };
    let cells = |o: Rect4| {
        (
            o.0.div_euclid(z),
            o.1.div_euclid(z),
            (o.0 + o.2 + z - 1).div_euclid(z),
            (o.1 + o.3 + z - 1).div_euclid(z),
        )
    };
    let land = Summed::new(|i| geo.own[i] >= 0);
    let islets = Summed::new(|i| geo.islet[i] >= 0);
    let routes = Summed::new(|i| geo.route_px[i]);
    let shallows = Summed::new(|i| geo.shallows[i] >= 0);

    // The markers, and the islands one can reach or see next: a banner
    // should not hide them.
    let mut marks: Vec<Rect4> = Vec::new();
    let mut key_islands: Vec<Rect4> = Vec::new();
    for (k, g) in geo.islands.iter().enumerate() {
        let look = view.look(k);
        let (a, b, c, d) = g.bounds;
        if !is_plaza(k) && !matches!(look, Look::Far | Look::Planned) {
            key_islands.push((a * z, b * z, (c - a + 1) * z, (d - b + 1) * z));
        }
    }
    for m in markers(view) {
        let (w, h) = match m.kind {
            Marker::Padlock => (9, 10),
            Marker::Flag => (5, 7),
            Marker::Boat => (9, 8),
        };
        marks.push((m.x * z, m.y * z, w * z, h * z));
    }

    let mut taken: Vec<Rect4> = Vec::new();
    let mut out = Vec::new();
    if z >= 2 {
        // The plaza's own name, in the caldera next to it.
        let mut b = lay(&names.plaza, true, None, false);
        let mut best: Option<((i32, i32), f64)> = None;
        for dy in (-40..=40).step_by(2) {
            for dx in (-30..=30).step_by(3) {
                let (x, y) = place(
                    &b,
                    f64::from((PLAZA.0 + dx) * z),
                    f64::from((PLAZA.1 + dy) * z),
                );
                b.x = x;
                b.y = y;
                let o = b.outer();
                let (nx0, ny0, nx1, ny1) = cells(o);
                let mut cost = 20.0 * land.sum(nx0, ny0, nx1, ny1)
                    + 6.0 * routes.sum(nx0, ny0, nx1, ny1)
                    + 4.0 * islets.sum(nx0, ny0, nx1, ny1)
                    + 0.5 * f64::from(dx).hypot(f64::from(dy));
                cost += 3000.0 * marks.iter().filter(|m| overlaps(o, **m)).count() as f64;
                if best.is_none_or(|(_, c)| cost < c) {
                    best = Some(((x, y), cost));
                }
            }
        }
        if let Some(((x, y), _)) = best {
            b.x = x;
            b.y = y;
            taken.push(b.outer());
            out.push(b);
        }
    }
    for (gi, track) in Track::ALL.iter().enumerate() {
        let group = &geo.groups[gi];
        let mine = view.is_mine(*track);
        let sub = if mine { names.your.as_ref() } else { None };
        let mut b = lay(&names.tracks[gi], false, sub, true);
        b.frame = if mine { GOLD } else { tint(*track) };
        let own_land =
            Summed::new(|i| geo.own[i] >= 0 && baked::ISLANDS[geo.own[i] as usize].track == *track);
        let own_shallows = Summed::new(|i| geo.shallows[i] == gi as i8);
        let (lab_x, lab_y) = baked::BANNER_AT[gi];
        let mut best: Option<((i32, i32), f64)> = None;
        for &(ex0, ey0) in &group.edge {
            for k in [-0.45, -0.25, 0.0, 0.25, 0.45] {
                // On the edge, pushed out until its inner side just touches
                // it, or hanging in.
                let (nx, ny) = (
                    f64::from(ex0 - group.centre.0),
                    f64::from(ey0 - group.centre.1),
                );
                let nl = nx.hypot(ny).max(1.0);
                let push = k
                    * ((nx / nl).abs() * f64::from(b.w + 14)
                        + (ny / nl).abs() * f64::from(b.h + 4))
                    / zf;
                let (ex, ey) = (
                    f64::from(ex0) + nx / nl * push,
                    f64::from(ey0) + ny / nl * push,
                );
                let (x, y) = place(&b, ex * zf, ey * zf);
                b.x = x;
                b.y = y;
                let o = b.outer();
                if o.1 < 2 || o.1 + o.3 > hz - 2 {
                    continue;
                }
                // Deterministic nudging: a spot touching a placed banner is
                // never taken.
                if taken.iter().any(|t| overlaps(o, *t)) {
                    continue;
                }
                let (nx0, ny0, nx1, ny1) = cells(o);
                let mine_l = own_land.sum(nx0, ny0, nx1, ny1);
                let all_l = land.sum(nx0, ny0, nx1, ny1);
                let mine_s = own_shallows.sum(nx0, ny0, nx1, ny1);
                let other_s = shallows.sum(nx0, ny0, nx1, ny1) - mine_s;
                let mut cost = 16.0 * (all_l - mine_l)
                    + (if z >= 2 { 8.0 } else { 4.0 }) * mine_l
                    + 3.0 * islets.sum(nx0, ny0, nx1, ny1)
                    + 0.6 * routes.sum(nx0, ny0, nx1, ny1)
                    + 2.5 * other_s
                    - 0.4 * mine_s
                    + (if z >= 2 { 0.35 } else { 1.0 })
                        * (ex - f64::from(lab_x)).hypot(ey - f64::from(lab_y))
                    + 8.0 * f64::abs(k);
                cost += 3000.0 * marks.iter().filter(|m| overlaps(o, **m)).count() as f64;
                cost += 400.0 * key_islands.iter().filter(|m| overlaps(o, **m)).count() as f64;
                if best.is_none_or(|(_, c)| cost < c) {
                    best = Some(((x, y), cost));
                }
            }
        }
        if let Some(((x, y), _)) = best {
            b.x = x;
            b.y = y;
            taken.push(b.outer());
            out.push(b);
        }
    }
    out
}

/// Where the dock's cropped pane (`w` × `h` at 1×, on a phone) starts so
/// that `track`'s archipelago is in its middle.
pub fn crop_for(track: Option<Track>, w: i32, h: i32) -> (i32, i32) {
    let g = &geometry().groups[track.map_or(0, track_index)];
    let (cx, cy) = g.centre;
    let sx = (f64::from(cx) - f64::from(w) / 2.0).round() as i32;
    let sy = (f64::from(cy) - f64::from(h) / 2.0 + 10.0).round() as i32;
    (
        sx.clamp(0, (MAP_W - w).max(0)),
        sy.clamp(0, (MAP_H - h).max(0)),
    )
}

#[cfg(test)]
mod tests;
