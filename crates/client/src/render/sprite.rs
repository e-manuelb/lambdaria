//! The "A · Compact" character of spec 11, drawn by code: a round head, dot
//! eyes with a highlight, a blush, a dark outline and light from the top,
//! about 22 × 28 art pixels so it fits in one 32 px tile. This is the Rust
//! port of option A of the approved reference,
//! `docs/superpowers/specs/assets/proporcoes-personagens.html`.
//!
//! Nothing here touches the browser: `draw` writes to any `Paint`, so the
//! tests run on the host, and `cache.rs` draws each `SpriteKey` once into
//! an offscreen canvas.
//!
//! How a sprite is drawn:
//! 1. The body is painted into a small grid of pixels, facing down, up or
//!    left, or turned a quarter to the left from the front (down-left) or
//!    the back (up-left). Every view that looks right is its left one,
//!    mirrored.
//! 2. The outline pass lights every pixel with nothing above it, darkens the
//!    right edge and draws a 1-pixel dark outline around the whole shape.
//! 3. The grid goes out as one rectangle per run of same-coloured pixels,
//!    over a soft shadow on the ground.

use lambdaria_shared::protocol::Look;

use super::color::Rgba;
use super::paint::Paint;
use super::palette::CharacterPalette;
use super::tiles::{TILE_PX, hash01};

/// How many frames the walk has. Frames 1 and 3 swing the legs and arms;
/// the odd frames also bob the body up by one pixel.
pub const WALK_FRAMES: u8 = 4;

/// Which way a character looks: the four straight directions and the four
/// diagonals (spec 11).
// Book ch. 6 (enums): eight directions and nothing else; every `match` on
// `Facing` below must handle all eight.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Facing {
    #[default]
    Down,
    Up,
    Left,
    Right,
    UpLeft,
    UpRight,
    DownLeft,
    DownRight,
}

impl Facing {
    /// The facing for a move of `dx` tiles right and `dy` tiles down; only
    /// the signs count. No move gives `None`.
    pub fn toward(dx: i32, dy: i32) -> Option<Facing> {
        // Book ch. 6 (match): a tuple of the two signs covers all nine
        // cases, and the compiler checks that none is missing.
        match (dx.signum(), dy.signum()) {
            (0, 0) => None,
            (0, -1) => Some(Facing::Up),
            (0, _) => Some(Facing::Down),
            (-1, 0) => Some(Facing::Left),
            (_, 0) => Some(Facing::Right),
            (-1, -1) => Some(Facing::UpLeft),
            (_, -1) => Some(Facing::UpRight),
            (-1, _) => Some(Facing::DownLeft),
            (_, _) => Some(Facing::DownRight),
        }
    }

    /// Whether the sprite is the left-facing drawing mirrored: every view
    /// that looks right is.
    fn mirrored(self) -> bool {
        matches!(self, Facing::Right | Facing::UpRight | Facing::DownRight)
    }
}

/// The hair styles of `Look::hair`, in the order of its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HairStyle {
    Short,
    Long,
    Bun,
    Bald,
}

impl HairStyle {
    /// The style for a `Look::hair` number. A number the client does not
    /// know falls back to short hair instead of failing (ADR 011).
    pub fn from_index(i: u8) -> HairStyle {
        // Book ch. 6 (match): `_` catches every number not listed above it,
        // so an out-of-range index still gets a style.
        match i {
            1 => HairStyle::Long,
            2 => HairStyle::Bun,
            3 => HairStyle::Bald,
            _ => HairStyle::Short,
        }
    }
}

/// Everything one sprite picture depends on. Used as the cache key, so each
/// look × facing × frame is drawn only once.
///
/// The colour indexes are checked against the palette when the key is made,
/// so a key always holds valid indexes.
// Book ch. 5 (structs): the fields are private; `SpriteKey::new` is the only
// way to make one, which keeps the indexes in range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpriteKey {
    hair: HairStyle,
    hair_color: u8,
    skin: u8,
    shirt: u8,
    cap: bool,
    glasses: bool,
    beard: bool,
    facing: Facing,
    frame: u8,
}

/// `i` when it is a valid index into a list of `len` items, 0 otherwise.
fn in_range(i: u8, len: usize) -> u8 {
    if usize::from(i) < len { i } else { 0 }
}

impl SpriteKey {
    /// The key for `look` seen facing `facing` at walk frame `frame`. Any
    /// index out of range falls back to the first entry of its list.
    pub fn new(look: &Look, facing: Facing, frame: u8, pal: &CharacterPalette) -> SpriteKey {
        SpriteKey {
            hair: HairStyle::from_index(look.hair),
            hair_color: in_range(look.hair_color, pal.hairs.len()),
            skin: in_range(look.skin, pal.skins.len()),
            shirt: in_range(look.shirt, pal.shirts.len()),
            cap: look.cap,
            glasses: look.glasses,
            beard: look.beard,
            facing,
            frame: frame % WALK_FRAMES,
        }
    }
}

/// The proportions of option A, in art pixels.
const W: i32 = 22; // body width
const HEAD_W: i32 = 16;
const HEAD_H: i32 = 13;
const TORSO_W: i32 = 12;
const TORSO_H: i32 = 7;
const LEG_H: i32 = 5;
const ARM_W: i32 = 3;
const EYE_W: i32 = 2;
const EYE_H: i32 = 3;

/// The pixel grid the body is painted into: the body plus one pixel of
/// outline on each side, and room above the head for a bun or a cap.
const GRID_W: usize = (W + 2) as usize;
const GRID_H: usize = (HEAD_H + TORSO_H + LEG_H + 2 + 4) as usize;
/// Where the body's (0, 0) sits in the grid.
const ORIGIN: (i32, i32) = (1, 3);

/// Where the grid's top-left corner goes in the 32 × 32 cell, before the
/// walk bob. The feet end two pixels above the bottom of the tile.
const CELL_X: i32 = TILE_PX / 2 - W / 2 - 1;
const CELL_Y: i32 = 1;

/// The art pixels of one sprite before it goes to a `Paint`.
struct Grid {
    px: [[Option<Rgba>; GRID_W]; GRID_H],
}

impl Grid {
    fn new() -> Grid {
        Grid {
            px: [[None; GRID_W]; GRID_H],
        }
    }

    fn get(&self, x: i32, y: i32) -> Option<Rgba> {
        let (x, y) = (usize::try_from(x).ok()?, usize::try_from(y).ok()?);
        *self.px.get(y)?.get(x)?
    }

    /// A rectangle in body coordinates, clipped to the grid.
    // The body calls this some sixty times. Copying its loops into every
    // call (inlining) made the release `.wasm` about 5 KB bigger (gzip),
    // and the sprites are drawn only once each, so speed does not matter.
    #[inline(never)]
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for gy in y + ORIGIN.1..y + h + ORIGIN.1 {
            for gx in x + ORIGIN.0..x + w + ORIGIN.0 {
                // Book ch. 6 (`if let` chains): the pattern binds both
                // indexes only if neither is negative, and the `&&` parts
                // then check them, all in one `if`. The Book's ch. 6 shows
                // `if let` alone; chaining it with `&&` is new in edition
                // 2024.
                if let (Ok(ux), Ok(uy)) = (usize::try_from(gx), usize::try_from(gy))
                    && ux < GRID_W
                    && uy < GRID_H
                {
                    self.px[uy][ux] = Some(c);
                }
            }
        }
    }

    /// A rounded blob, like the reference's `cabeca`: the first and last
    /// rows are 3 pixels narrower on each side, the second and second-last
    /// 1 pixel.
    fn blob(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for j in 0..h {
            let inset = if j == 0 || j == h - 1 {
                3
            } else if j == 1 || j == h - 2 {
                1
            } else {
                0
            };
            self.r(x + inset, y + j, w - 2 * inset, 1, c);
        }
    }

    /// Flips the grid left to right, turning a left-facing body to the right.
    fn mirror(&mut self) {
        for row in &mut self.px {
            row.reverse();
        }
    }

    /// Light from the top, a darker right edge (unless the grid was
    /// `mirrored`), and the dark outline.
    fn outline(&mut self, mirrored: bool, ink: Rgba) {
        let old = Grid { px: self.px };
        // Book ch. 13 (closures): `solid` borrows `old` and answers for any
        // position, also the ones off the grid.
        let solid = |x: i32, y: i32| old.get(x, y).is_some();
        for y in 0..GRID_H as i32 {
            for x in 0..GRID_W as i32 {
                let new = match old.get(x, y) {
                    Some(c) => {
                        let mut k = if solid(x, y - 1) { 1.0 } else { 1.15 };
                        if !solid(x + 1, y) && !mirrored {
                            k *= 0.85;
                        }
                        Some(scale(c, k))
                    }
                    None if solid(x - 1, y)
                        || solid(x + 1, y)
                        || solid(x, y - 1)
                        || solid(x, y + 1) =>
                    {
                        Some(ink)
                    }
                    None => None,
                };
                self.px[y as usize][x as usize] = new;
            }
        }
    }
}

/// Every channel times `k`, capped at 255, as the reference's outline pass.
fn scale(c: Rgba, k: f64) -> Rgba {
    let ch = |v: u8| (f64::from(v) * k).round().min(255.0) as u8;
    Rgba {
        r: ch(c.r),
        g: ch(c.g),
        b: ch(c.b),
        a: c.a,
    }
}

/// `round(v * f)`, for the proportions the reference writes as fractions.
fn part(v: i32, f: f64) -> i32 {
    (f64::from(v) * f).round() as i32
}

/// The colours of one character, resolved from the key and the palette.
struct Colors {
    skin: Rgba,
    skin_dark: Rgba,
    hair: Rgba,
    hair_dark: Rgba,
    hair_lit: Rgba,
    shirt: Rgba,
    shirt_dark: Rgba,
    shirt_lit: Rgba,
    pants: Rgba,
    pants_dark: Rgba,
    shoes: Rgba,
    eye: Rgba,
    glint: Rgba,
    blush: Rgba,
    /// The cap matches the shirt.
    cap: Rgba,
}

impl Colors {
    fn new(key: &SpriteKey, pal: &CharacterPalette) -> Colors {
        // `get` returns `None` for an index out of range, and the first
        // entry is the fallback, so this never panics even for a key made
        // by hand.
        let pick = |list: &[Rgba], i: u8| {
            list.get(usize::from(i))
                .or(list.first())
                .copied()
                .unwrap_or(pal.outline)
        };
        let skin = pick(&pal.skins, key.skin);
        let hair = pick(&pal.hairs, key.hair_color);
        let shirt = pick(&pal.shirts, key.shirt);
        Colors {
            skin,
            skin_dark: skin.shade(-0.14),
            hair,
            hair_dark: hair.shade(-0.3),
            hair_lit: hair.shade(0.28),
            shirt,
            shirt_dark: shirt.shade(-0.22),
            shirt_lit: shirt.shade(0.15),
            pants: pal.pants,
            pants_dark: pal.pants.shade(-0.28),
            shoes: pal.shoes,
            eye: pal.eye,
            glint: pal.eye_glint,
            blush: skin.mix(pal.blush, 0.35),
            cap: shirt,
        }
    }
}

/// The vertical bob of a walk frame: the odd frames lift the body a pixel.
pub fn bob(frame: u8) -> i32 {
    if frame % 2 == 1 { -1 } else { 0 }
}

/// Draws the sprite for `key` into a 32 × 32 cell at the origin of `out`,
/// standing on the bottom of the cell like a character on that tile.
// Book ch. 10 (generics with trait bounds): the same code draws to the
// browser canvas and to the test `Recorder`.
pub fn draw<P: Paint>(out: &mut P, key: &SpriteKey, pal: &CharacterPalette) {
    let colors = Colors::new(key, pal);
    let mut grid = Grid::new();
    // Book ch. 6 (match): the side views share one drawing, mirrored for
    // the right; front, back and the four diagonals share another, the
    // diagonals turned a quarter.
    match key.facing {
        Facing::Left | Facing::Right => side(&mut grid, key, &colors),
        Facing::Down | Facing::Up => front_or_back(&mut grid, key, &colors, false),
        Facing::UpLeft | Facing::UpRight | Facing::DownLeft | Facing::DownRight => {
            front_or_back(&mut grid, key, &colors, true)
        }
    }
    let mirrored = key.facing.mirrored();
    if mirrored {
        grid.mirror();
    }
    grid.outline(mirrored, pal.outline);

    // The shadow on the ground stays put while the body bobs.
    let sx = TILE_PX / 2 - W / 2;
    out.fill_rect(sx + 3, 27, W - 6, 3, pal.ground_shadow);
    out.fill_rect(sx + 5, 30, W - 10, 1, pal.ground_shadow);

    let (ox, oy) = (CELL_X, CELL_Y + bob(key.frame));
    for (y, row) in grid.px.iter().enumerate() {
        // Book ch. 13 (iterators): walk the row, and each time the colour
        // changes, send the run of equal pixels before it as one rectangle.
        let mut x = 0;
        while x < row.len() {
            let start = x;
            let color = row[x];
            while x < row.len() && row[x] == color {
                x += 1;
            }
            if let Some(c) = color {
                out.fill_rect(ox + start as i32, oy + y as i32, (x - start) as i32, 1, c);
            }
        }
    }
}

/// The step of a frame: 1 and -1 swing the legs one way and the other.
fn step(frame: u8) -> i32 {
    match frame {
        1 => 1,
        3 => -1,
        _ => 0,
    }
}

/// The body seen from the front (facing down) or from the back (up). When
/// `turned`, it is turned a quarter to the left: the face (or the back of
/// the head) slides left, a cheek sticks out on that side and the ear
/// shows on the other, for the down-left and up-left views.
fn front_or_back(g: &mut Grid, key: &SpriteKey, c: &Colors, turned: bool) {
    let down = matches!(
        key.facing,
        Facing::Down | Facing::DownLeft | Facing::DownRight
    );
    // Book ch. 3 (data types): `i32::from(bool)` is 1 for `true` and 0 for
    // `false`, so `turn` shifts the features only in the turned views.
    let turn = i32::from(turned);
    let (cx, hx, hy) = (W / 2, W / 2 - HEAD_W / 2, 1);
    let ty = hy + HEAD_H - 1;
    let ly = ty + TORSO_H;
    let tx = cx - TORSO_W / 2;
    let lw = TORSO_W / 2 - 1;
    let pe = step(key.frame);
    let bald = key.hair == HairStyle::Bald;

    if key.hair == HairStyle::Long {
        let (extra, color) = if down { (2, c.hair_dark) } else { (4, c.hair) };
        g.r(hx - 1, hy + 4, HEAD_W + 2, HEAD_H + extra, color);
    }
    // Legs and shoes; the leg that steps forward is a pixel shorter.
    let short = |side: i32| if pe == side { -1 } else { 0 };
    g.r(cx - lw - 1, ly, lw, LEG_H + short(1), c.pants);
    g.r(cx + 1, ly, lw, LEG_H + short(-1), c.pants);
    g.r(cx - 1, ly, 2, 1, c.pants);
    g.r(cx + lw, ly + 1, 1, LEG_H - 2, c.pants_dark);
    g.r(
        cx - lw - 1 - turn,
        ly + LEG_H + short(1),
        lw + 1,
        2,
        c.shoes,
    );
    g.r(cx + 1 - turn, ly + LEG_H + short(-1), lw + 1, 2, c.shoes);
    // Arms swing opposite to each other.
    g.r(tx - ARM_W, ty + 1 - pe, ARM_W, TORSO_H - 2, c.shirt);
    g.r(tx - ARM_W, ty + TORSO_H - 1 - pe, ARM_W, 2, c.skin);
    g.r(tx + TORSO_W, ty + 1 + pe, ARM_W, TORSO_H - 2, c.shirt_dark);
    g.r(tx + TORSO_W, ty + TORSO_H - 1 + pe, ARM_W, 2, c.skin_dark);
    // Torso; turned, more of its shaded side shows.
    g.r(tx, ty, TORSO_W, TORSO_H, c.shirt);
    g.r(tx, ty, TORSO_W, 1, c.shirt_lit);
    g.r(
        tx + TORSO_W - 2 - turn,
        ty + 1,
        2 + turn,
        TORSO_H - 1,
        c.shirt_dark,
    );
    if down {
        g.r(cx - 1 - turn * 2, ty, 2, 1, c.skin_dark);
    }
    // Head.
    g.blob(hx, hy, HEAD_W, HEAD_H, c.skin);
    g.r(hx + HEAD_W - 2, hy + 3, 1, HEAD_H - 5, c.skin_dark);
    let fringe = part(HEAD_H, 0.45);
    let ey = hy + part(HEAD_H, 0.55);
    if turned {
        // The cheek on the near side, as the side view's nose, and the ear
        // on the far side.
        g.r(hx - 1, hy + part(HEAD_H, 0.6), 1, 2, c.skin);
        g.r(hx + HEAD_W - 4, ey, 2, 3, c.skin_dark);
    }
    if down {
        // The face: two dot eyes with a highlight, and a blush under each.
        // Turned, the eyes slide left and the far one comes closer.
        let ex = part(HEAD_W, 0.2).max(2);
        let le = cx - ex - EYE_W - turn;
        let re = cx + ex - turn * 3;
        g.r(le, ey, EYE_W, EYE_H, c.eye);
        g.r(re, ey, EYE_W, EYE_H, c.eye);
        g.r(le, ey, 1, 1, c.glint);
        g.r(re, ey, 1, 1, c.glint);
        g.r(le - 2 + turn, ey + EYE_H, 2 - turn, 1, c.blush);
        g.r(re + EYE_W, ey + EYE_H, 2, 1, c.blush);
        if key.glasses {
            g.r(le - 1, ey - 1, EYE_W + 2, 1, c.eye);
            g.r(re - 1, ey - 1, EYE_W + 2, 1, c.eye);
            g.r(le + EYE_W, ey - 1, re - le - EYE_W, 1, c.eye);
        }
        if key.beard {
            g.r(
                hx + 1 - turn,
                ey + EYE_H,
                HEAD_W - 2 - turn * 2,
                hy + HEAD_H - ey - EYE_H - 1,
                c.hair,
            );
            g.r(hx + 3 - turn, hy + HEAD_H - 1, HEAD_W - 6, 1, c.hair);
        }
        if !bald {
            g.blob(hx - 1, hy - 1, HEAD_W + 2, fringe, c.hair);
            g.r(hx - 1, hy + 2, 2, fringe, c.hair);
            g.r(hx + HEAD_W - 1, hy + 2, 2, fringe, c.hair_dark);
            if turned {
                // More of the hair at the back of the head shows.
                g.r(hx + HEAD_W - 4, hy + 2, 3, fringe - 2, c.hair);
            }
            // A ragged fringe: the same pixels on every character.
            for x in hx + 1..hx + HEAD_W - 1 {
                if hash01(x, 7, 0) > 0.45 {
                    g.r(x, hy - 1 + fringe, 1, 1, c.hair);
                }
            }
            g.r(hx + 2, hy, part(HEAD_W, 0.4), 1, c.hair_lit);
        }
    } else if !bald {
        // The back of the head is all hair, the parting a little to the
        // right when turned.
        g.blob(hx - 1, hy - 1, HEAD_W + 2, HEAD_H, c.hair);
        g.r(hx + 2, hy, part(HEAD_W, 0.4), 1, c.hair_lit);
        g.r(cx + turn * 2, hy + 2, 1, HEAD_H - 5, c.hair_dark);
    }
    if turned && !down {
        // Seen from behind and turned, the near cheek and ear show.
        g.r(hx, hy + 5, 3, HEAD_H - 7, c.skin);
        g.r(hx + 2, hy + 6, 2, 3, c.skin_dark);
    }
    if key.hair == HairStyle::Bun {
        g.blob(cx - 3 + turn * 2, hy - 3, 6, 4, c.hair);
    }
    if key.cap {
        g.blob(hx - 1, hy - 2, HEAD_W + 2, fringe, c.cap);
        g.r(hx + 1, hy - 1, 4, 1, c.cap.shade(0.25));
        if down {
            // The peak; turned, it points a little to the left.
            g.r(
                hx - turn * 2,
                hy - 2 + fringe,
                HEAD_W - turn * 3,
                1,
                c.cap.shade(-0.3),
            );
        }
    }
}

/// The body seen from the side, facing left.
fn side(g: &mut Grid, key: &SpriteKey, c: &Colors) {
    let (cx, hx, hy) = (W / 2, W / 2 - HEAD_W / 2, 1);
    let ty = hy + HEAD_H - 1;
    let ly = ty + TORSO_H;
    let lw = TORSO_W / 2 - 1;
    let fx = step(key.frame) * 2;
    let tw = TORSO_W - 2;
    let tx = cx - tw / 2;
    let bald = key.hair == HairStyle::Bald;

    if key.hair == HairStyle::Long {
        g.r(cx, hy + 4, HEAD_W / 2 + 1, HEAD_H + 2, c.hair_dark);
    }
    // The far leg and arm, in shadow.
    g.r(cx - 2 - fx, ly, lw + 1, LEG_H, c.pants_dark);
    g.r(cx - 3 - fx, ly + LEG_H, lw + 2, 2, c.shoes.shade(-0.2));
    g.r(tx + tw - 1 - fx, ty + 1, ARM_W, TORSO_H - 2, c.shirt_dark);
    // Torso.
    g.r(tx, ty, tw, TORSO_H, c.shirt);
    g.r(tx, ty, tw, 1, c.shirt_lit);
    g.r(tx + tw - 2, ty + 1, 2, TORSO_H - 1, c.shirt_dark);
    // The near leg and arm.
    g.r(cx - 2 + fx, ly, lw + 1, LEG_H, c.pants);
    g.r(cx - 3 + fx, ly + LEG_H, lw + 2, 2, c.shoes);
    g.r(cx - 1 + fx, ty + 1, ARM_W, TORSO_H - 2, c.shirt);
    g.r(cx - 1 + fx, ty + TORSO_H - 1, ARM_W, 2, c.skin);
    // Head, with the nose sticking out a pixel.
    g.blob(hx, hy, HEAD_W, HEAD_H, c.skin);
    g.r(hx - 1, hy + part(HEAD_H, 0.6), 1, 2, c.skin);
    let ey = hy + part(HEAD_H, 0.55);
    g.r(hx + 2, ey, EYE_W, EYE_H, c.eye);
    g.r(hx + 2, ey, 1, 1, c.glint);
    g.r(hx + 2, ey + EYE_H, 2, 1, c.blush);
    if key.glasses {
        g.r(hx + 1, ey - 1, EYE_W + 2, 1, c.eye);
        g.r(hx + EYE_W + 3, ey - 1, HEAD_W / 2, 1, c.eye);
    }
    if key.beard {
        g.r(hx, ey + EYE_H, HEAD_W - 4, hy + HEAD_H - ey - EYE_H, c.hair);
    }
    // The ear.
    g.r(cx + 1, ey - 1, 2, 3, c.skin_dark);
    let fringe = part(HEAD_H, 0.45);
    if !bald {
        g.blob(hx - 1, hy - 1, HEAD_W + 2, fringe, c.hair);
        g.r(cx + 3, hy + 1, HEAD_W / 2 - 2, HEAD_H - 3, c.hair);
        g.r(hx + HEAD_W - 2, hy + 3, 1, HEAD_H - 6, c.hair_dark);
        g.r(hx + 2, hy, part(HEAD_W, 0.4), 1, c.hair_lit);
    }
    if key.hair == HairStyle::Bun {
        g.blob(cx + 2, hy - 2, 6, 5, c.hair);
    }
    if key.cap {
        g.blob(hx - 1, hy - 2, HEAD_W + 2, fringe, c.cap);
        // The peak of the cap points forward.
        g.r(hx - 4, hy - 3 + fringe, 7, 1, c.cap.shade(-0.3));
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::render::paint::{Recorder, Rect};
    use crate::render::palette::CHARACTERS;

    const FACINGS: [Facing; 8] = [
        Facing::Down,
        Facing::Up,
        Facing::Left,
        Facing::Right,
        Facing::UpLeft,
        Facing::UpRight,
        Facing::DownLeft,
        Facing::DownRight,
    ];

    fn look(hair: u8) -> Look {
        Look {
            hair,
            hair_color: 1,
            skin: 2,
            shirt: 3,
            cap: false,
            glasses: false,
            beard: false,
        }
    }

    fn rects(look: &Look, facing: Facing, frame: u8) -> Vec<Rect> {
        let key = SpriteKey::new(look, facing, frame, &CHARACTERS);
        let mut rec = Recorder::default();
        draw(&mut rec, &key, &CHARACTERS);
        rec.rects
    }

    /// The palette lists are as long as the counts the server picks below.
    #[test]
    fn palette_matches_the_look_counts() {
        assert_eq!(CHARACTERS.skins.len(), usize::from(Look::SKIN_TONES));
        assert_eq!(CHARACTERS.hairs.len(), usize::from(Look::HAIR_COLORS));
        assert_eq!(CHARACTERS.shirts.len(), usize::from(Look::SHIRT_COLORS));
        // One `HairStyle` per hair number, and every number below the count
        // is a different style.
        let styles: HashSet<HairStyle> =
            (0..Look::HAIR_STYLES).map(HairStyle::from_index).collect();
        assert_eq!(styles.len(), usize::from(Look::HAIR_STYLES));
    }

    /// ADR 011: any index out of range falls back to the default, and
    /// drawing it never panics.
    #[test]
    fn out_of_range_look_falls_back() {
        let bad = Look {
            hair: 200,
            hair_color: Look::HAIR_COLORS,
            skin: 255,
            shirt: Look::SHIRT_COLORS,
            cap: false,
            glasses: false,
            beard: false,
        };
        let default = Look {
            hair: 0,
            hair_color: 0,
            skin: 0,
            shirt: 0,
            ..bad
        };
        for facing in FACINGS {
            for frame in [0, 1, 7, u8::MAX] {
                let key = SpriteKey::new(&bad, facing, frame, &CHARACTERS);
                assert_eq!(
                    key,
                    SpriteKey::new(&default, facing, frame, &CHARACTERS),
                    "{facing:?} {frame}"
                );
                assert_eq!(rects(&bad, facing, frame), rects(&default, facing, frame));
            }
        }
    }

    /// Every rectangle stays inside the 32 × 32 tile, and the character
    /// itself (without the ground shadow) is about 22 × 28 art pixels, plus
    /// the 1-pixel outline.
    #[test]
    fn sprite_fits_in_a_tile() {
        let all_on = Look {
            cap: true,
            glasses: true,
            beard: true,
            ..look(0)
        };
        for hair in 0..Look::HAIR_STYLES {
            for l in [look(hair), Look { hair, ..all_on }] {
                for facing in FACINGS {
                    for frame in 0..WALK_FRAMES {
                        let rs = rects(&l, facing, frame);
                        for r in &rs {
                            assert!(
                                r.x >= 0 && r.y >= 0 && r.x + r.w <= 32 && r.y + r.h <= 32,
                                "{r:?} {l:?} {facing:?} {frame}"
                            );
                        }
                        let body: Vec<&Rect> = rs.iter().filter(|r| r.color.a == 255).collect();
                        let left = body.iter().map(|r| r.x).min().unwrap();
                        let right = body.iter().map(|r| r.x + r.w).max().unwrap();
                        let top = body.iter().map(|r| r.y).min().unwrap();
                        let bottom = body.iter().map(|r| r.y + r.h).max().unwrap();
                        assert!(right - left <= 22 + 2, "width {} {l:?}", right - left);
                        assert!(bottom - top <= 28 + 2, "height {} {l:?}", bottom - top);
                    }
                }
            }
        }
    }

    /// The cache draws one picture per key, so every look, facing and frame
    /// needs a key of its own.
    #[test]
    fn each_look_frame_is_its_own_key() {
        let mut keys = HashSet::new();
        let mut count = 0;
        for hair in 0..Look::HAIR_STYLES {
            for cap in [false, true] {
                for skin in [0, 7] {
                    let l = Look {
                        cap,
                        skin,
                        ..look(hair)
                    };
                    for facing in FACINGS {
                        for frame in 0..WALK_FRAMES {
                            keys.insert(SpriteKey::new(&l, facing, frame, &CHARACTERS));
                            count += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(keys.len(), count);
        // And the frames really differ: the step frames swing the legs.
        let l = look(0);
        assert_ne!(rects(&l, Facing::Down, 0), rects(&l, Facing::Down, 1));
        assert_ne!(rects(&l, Facing::Down, 1), rects(&l, Facing::Down, 3));
        assert_ne!(rects(&l, Facing::Left, 0), rects(&l, Facing::Right, 0));
        // Each of the eight facings is a picture of its own.
        let pictures: Vec<Vec<Rect>> = FACINGS.iter().map(|&f| rects(&l, f, 0)).collect();
        for (i, a) in pictures.iter().enumerate() {
            for (j, b) in pictures.iter().enumerate().skip(i + 1) {
                assert_ne!(a, b, "{:?} and {:?}", FACINGS[i], FACINGS[j]);
            }
        }
    }

    #[test]
    fn facing_toward_each_direction() {
        let table = [
            ((0, -1), Facing::Up),
            ((0, 1), Facing::Down),
            ((-1, 0), Facing::Left),
            ((1, 0), Facing::Right),
            ((-1, -1), Facing::UpLeft),
            ((1, -1), Facing::UpRight),
            ((-1, 1), Facing::DownLeft),
            ((1, 1), Facing::DownRight),
            ((5, -3), Facing::UpRight),
        ];
        for ((dx, dy), facing) in table {
            assert_eq!(Facing::toward(dx, dy), Some(facing), "{dx} {dy}");
        }
        assert_eq!(Facing::toward(0, 0), None);
    }

    #[test]
    fn same_key_same_picture() {
        let l = Look {
            beard: true,
            glasses: true,
            ..look(2)
        };
        assert_eq!(rects(&l, Facing::Left, 1), rects(&l, Facing::Left, 1));
    }

    /// Writes a sheet of characters (every hair style with and without the
    /// extras, each facing, each frame) to `target/characters.ppm`, for
    /// comparing with option A of the reference in a review.
    ///   cargo test -p lambdaria-client write_character_sheet -- --ignored
    #[test]
    #[ignore = "writes target/characters.ppm; run it only for a visual review"]
    fn write_character_sheet() {
        let looks: Vec<Look> = (0..Look::HAIR_STYLES)
            .flat_map(|hair| {
                let plain = Look {
                    hair_color: hair,
                    skin: hair * 2,
                    shirt: hair,
                    ..look(hair)
                };
                let extras = Look {
                    cap: hair % 2 == 0,
                    glasses: true,
                    beard: hair != 1,
                    skin: 7 - hair,
                    shirt: hair + 4,
                    ..plain
                };
                [plain, extras]
            })
            .collect();
        let cols = FACINGS.len() * usize::from(WALK_FRAMES);
        let (w, h) = (cols * 32, looks.len() * 32);
        let grass = Rgba::hex(0x5f9a4f);
        let mut pixels = vec![[grass.r, grass.g, grass.b]; w * h];
        for (row, l) in looks.iter().enumerate() {
            for (col, (facing, frame)) in FACINGS
                .iter()
                .flat_map(|f| (0..WALK_FRAMES).map(move |fr| (*f, fr)))
                .enumerate()
            {
                for r in rects(l, facing, frame) {
                    let alpha = f64::from(r.color.a) / 255.0;
                    let src = [r.color.r, r.color.g, r.color.b];
                    for py in r.y..r.y + r.h {
                        for px in r.x..r.x + r.w {
                            let i = (row * 32 + py as usize) * w + col * 32 + px as usize;
                            for c in 0..3 {
                                let old = f64::from(pixels[i][c]);
                                let new = f64::from(src[c]);
                                pixels[i][c] = (old + (new - old) * alpha).round() as u8;
                            }
                        }
                    }
                }
            }
        }
        let mut out = format!("P6\n{w} {h}\n255\n").into_bytes();
        out.extend(pixels.iter().flatten());
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/characters.ppm");
        std::fs::write(path, out).expect("write characters.ppm");
    }
}
