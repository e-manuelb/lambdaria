//! The isometric characters of spec 11, drawn by code: a tall, slim body of
//! about 40 × 66 pixels with Lambdaria's own face (a round head, dot eyes
//! with a white and a highlight, a blush, a small smile and a dark outline).
//! This is the Rust port of `corpoHD` and `spriteHD` in the approved
//! reference `docs/superpowers/specs/assets/iso-village.html`.
//!
//! Nothing here touches the browser: `draw` writes to any `Paint`, so the
//! tests run on the host, and `cache.rs` draws each `SpriteKey` once into an
//! offscreen canvas.
//!
//! How a sprite is drawn:
//! 1. The body is painted into a 40 × 66 grid of pixels, facing right: from
//!    the front (towards the viewer, down the screen) or from the back. The
//!    two left facings are the same drawings, mirrored.
//! 2. The outline pass lights every pixel with nothing above it, darkens the
//!    right edge (not on a mirrored sprite) and draws a 1-pixel dark outline
//!    around the whole shape.
//! 3. The grid goes out as one rectangle per run of same-coloured pixels.
//!
//! The parts that pick what to draw (the facing after a grid step, the walk
//! cycle, the bob, the blinks, a look's fallbacks) are small pure functions
//! with their own tests.

use lambdaria_shared::map::Facing as SeatFacing;
use lambdaria_shared::protocol::Look;

use super::color::Rgba;
use super::paint::Paint;
use super::palette::CharacterPalette;
use super::tiles::hash01;

/// The size of a sprite's picture, outline included.
pub const SPRITE_W: i32 = 40;
pub const SPRITE_H: i32 = 66;
/// The picture row that stands on the ground point (the middle of the
/// tile): the outline under the soles, as in the reference (`HD.foot`).
pub const FOOT_Y: i32 = 63;
/// The picture row that rests on the seat when seated (`HD.ly + 1`).
pub const HIP_Y: i32 = 44;
/// The top of the visible hair, and of a bun, which sticks out 3 pixels
/// higher. The names are laid out from here (see `names.rs`).
pub const HEAD_TOP_Y: i32 = 5;
pub const BUN_TOP_Y: i32 = 2;

/// The top of the visible hair for `look`, in picture rows: `BUN_TOP_Y`
/// with a bun, `HEAD_TOP_Y` otherwise.
pub fn hair_top(look: &Look) -> i32 {
    if HairStyle::from_index(look.hair) == HairStyle::Bun {
        BUN_TOP_Y
    } else {
        HEAD_TOP_Y
    }
}

/// How many frames the walk has: step, passing, the other step, passing.
pub const WALK_FRAMES: u8 = 4;

/// How long the eyes stay shut in a blink, in milliseconds.
pub const BLINK_MS: f64 = 130.0;
/// Each player blinks once in every slot of this length, at a random
/// moment in its first half, so two blinks are always between
/// `BLINK_MIN_MS` and `BLINK_MAX_MS` apart.
const BLINK_SLOT_MS: f64 = 4000.0;
#[cfg(test)]
const BLINK_MIN_MS: f64 = BLINK_SLOT_MS / 2.0;
#[cfg(test)]
const BLINK_MAX_MS: f64 = BLINK_SLOT_MS * 1.5;

/// How long a wave lasts, in milliseconds. A dance goes on until the
/// player walks (`world.rs`).
pub const WAVE_MS: f64 = 3000.0;

/// Which way a character looks on screen: one of the four tile diagonals
/// (spec 11). "Front" faces the viewer (down the screen), "back" faces away;
/// right and left are screen sides.
///
/// On the grid (spec 12.4), a step of +x goes down-right on screen, +y
/// down-left, −y up-right and −x up-left.
// Book ch. 6 (enums): four facings and nothing else; every `match` on
// `Facing` must handle all four.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Facing {
    #[default]
    FrontRight,
    FrontLeft,
    BackRight,
    BackLeft,
}

impl Facing {
    /// The facing with these two sides.
    fn from_sides(front: bool, right: bool) -> Facing {
        // Book ch. 19 (destructuring tuples): a tuple of two booleans has
        // exactly four cases, one per facing.
        match (front, right) {
            (true, true) => Facing::FrontRight,
            (true, false) => Facing::FrontLeft,
            (false, true) => Facing::BackRight,
            (false, false) => Facing::BackLeft,
        }
    }

    /// Whether it faces the viewer.
    pub fn front(self) -> bool {
        matches!(self, Facing::FrontRight | Facing::FrontLeft)
    }

    /// Whether it faces the right of the screen.
    pub fn right(self) -> bool {
        matches!(self, Facing::FrontRight | Facing::BackRight)
    }

    /// The facing after a grid step of `dx`, `dy` (only the signs count),
    /// from this one (spec 6.4). A straight grid step goes along a tile
    /// diagonal and decides both sides. A diagonal grid step goes straight
    /// up, down, left or right on screen and decides only one: down is
    /// front, up is back, right is right, left is left; the other side stays
    /// as it was. No step keeps the facing.
    pub fn after_step(self, dx: i32, dy: i32) -> Facing {
        let (dx, dy) = (dx.signum(), dy.signum());
        // On screen, a grid step goes down by `dx + dy` and right by
        // `dx - dy` (spec 12.4). Zero means the step does not decide that
        // side, and the old one stays.
        // Book ch. 6 (match): `Ordering` has three cases, and each one is
        // handled.
        let front = match (dx + dy).cmp(&0) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => self.front(),
        };
        let right = match (dx - dy).cmp(&0) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => self.right(),
        };
        Facing::from_sides(front, right)
    }

    /// Whether the sprite is the right-facing drawing mirrored: the two
    /// left facings are.
    pub fn mirrored(self) -> bool {
        !self.right()
    }
}

// Book ch. 10 (the `From` trait): a seat's facing from the map (`se`,
// `sw`, `ne`, `nw`) turns into the screen facing with `.into()`.
impl From<SeatFacing> for Facing {
    fn from(f: SeatFacing) -> Facing {
        match f {
            SeatFacing::Se => Facing::FrontRight,
            SeatFacing::Sw => Facing::FrontLeft,
            SeatFacing::Ne => Facing::BackRight,
            SeatFacing::Nw => Facing::BackLeft,
        }
    }
}

/// What the legs and the body do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Pose {
    /// Standing with the feet together.
    #[default]
    Stand,
    /// Walk frame 0 to 3: step, passing, the other step, passing.
    Walk(u8),
    /// On a seat: from the front the thighs lie along the floor diagonal and
    /// the shins drop to the floor; from the back the legs are hidden.
    Sit,
}

impl Pose {
    /// Walk frame `n`, counted on forever: the cycle repeats every
    /// `WALK_FRAMES`.
    pub fn walk(n: u64) -> Pose {
        Pose::Walk((n % u64::from(WALK_FRAMES)) as u8)
    }
}

/// What the arms do: hang and swing with the walk, or one arm up for a wave
/// or a dance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Arm {
    #[default]
    Down,
    /// One arm raised above the head. `near` is the arm on the viewer's
    /// side; `hand` (0 or 1) leans the hand one way or the other.
    Raised { near: bool, hand: u8 },
}

/// One leg in a walk frame: how far its foot moves forward (`dx`, in
/// pixels towards the facing) and how much longer it is (`dl`; a negative
/// one is a lifted foot).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Leg {
    pub dx: i32,
    pub dl: i32,
}

/// The near leg and the far leg in `pose` (the reference's `G4`).
pub fn legs(pose: Pose) -> [Leg; 2] {
    let leg = |dx, dl| Leg { dx, dl };
    match pose {
        // Step: the near foot forward and down, the far one back and lifted.
        Pose::Walk(0) => [leg(1, 1), leg(-1, -2)],
        // Passing: both under the body, the far foot lifted.
        Pose::Walk(1) => [leg(0, 0), leg(0, -2)],
        // The other step: the far foot forward, the near one back.
        Pose::Walk(2) => [leg(-2, -1), leg(2, 1)],
        // Passing: the near foot lifted.
        Pose::Walk(_) => [leg(0, -2), leg(0, 0)],
        Pose::Stand | Pose::Sit => [leg(0, 0), leg(0, 0)],
    }
}

/// How far the near and the far forearm swing forward in `pose` (the
/// reference's `AN` and `AF`). The arms swing opposite to the legs.
pub fn arm_swing(pose: Pose) -> (i32, i32) {
    match pose {
        Pose::Walk(0) => (-2, 2),
        Pose::Walk(2) => (2, -2),
        _ => (0, 0),
    }
}

/// How far the body moves down in `pose`, in pixels (negative is up): on
/// the passing frames of the walk it is one pixel higher than on the steps.
pub fn bob(pose: Pose) -> i32 {
    match pose {
        Pose::Walk(f) if f % 2 == 1 => -1,
        _ => 0,
    }
}

/// Whether a character with blink `seed` has its eyes shut at `now_ms`.
/// Every `BLINK_SLOT_MS` holds one blink, starting at a random moment
/// (from the seed and the slot) in the slot's first half.
pub fn blinking(now_ms: f64, seed: u32) -> bool {
    let slot = (now_ms / BLINK_SLOT_MS).floor();
    // The seed only picks a hash; wrapping it into an `i32` is fine.
    let random = hash01(slot as i32, seed as i32, 7);
    let start = slot * BLINK_SLOT_MS + random * (BLINK_SLOT_MS / 2.0);
    (start..start + BLINK_MS).contains(&now_ms)
}

/// A wave `elapsed_ms` after it began: the near arm up, the hand rocking
/// six times a second.
pub fn wave_arm(elapsed_ms: f64) -> Arm {
    let hand = ((elapsed_ms.max(0.0) / 1000.0 * 6.0) as u64 % 2) as u8;
    Arm::Raised { near: true, hand }
}

/// A dance `elapsed_ms` after it began, four beats a second: it turns from
/// front-right to front-left each beat, steps from one leg to the other,
/// raises the near arm for two beats and the far arm for two, and hops up
/// to 3 pixels. Returns the pose, the arm, the facing and the bob.
pub fn dance_frame(elapsed_ms: f64) -> (Pose, Arm, Facing, i32) {
    let t = elapsed_ms.max(0.0) / 1000.0;
    let beat = (t * 4.0) as u64 % 4;
    // Book ch. 6 (match): the four beats as one table.
    let (facing, legs, arm) = match beat {
        0 => (
            Facing::FrontRight,
            2,
            Arm::Raised {
                near: true,
                hand: 1,
            },
        ),
        1 => (
            Facing::FrontLeft,
            0,
            Arm::Raised {
                near: true,
                hand: 1,
            },
        ),
        2 => (
            Facing::FrontRight,
            2,
            Arm::Raised {
                near: false,
                hand: 0,
            },
        ),
        _ => (
            Facing::FrontLeft,
            0,
            Arm::Raised {
                near: false,
                hand: 0,
            },
        ),
    };
    let hop = -((t * 8.0).sin().abs() * 3.0).round() as i32;
    (Pose::Walk(legs), arm, facing, hop)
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
// way to make one, which keeps the indexes in range and the key tidy.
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
    pose: Pose,
    arm: Arm,
    blink: bool,
}

/// `i` when it is a valid index into a list of `len` items, 0 otherwise.
fn in_range(i: u8, len: usize) -> u8 {
    if usize::from(i) < len { i } else { 0 }
}

impl SpriteKey {
    /// The key for `look` facing `facing` in `pose`, with `arm` and the eyes
    /// open or shut (`blink`). Any index out of range falls back to the
    /// first entry of its list. Pictures that would come out the same share
    /// one key: walk frames wrap around, and a character seen from the back
    /// has no eyes to shut.
    pub fn new(
        look: &Look,
        facing: Facing,
        pose: Pose,
        arm: Arm,
        blink: bool,
        pal: &CharacterPalette,
    ) -> SpriteKey {
        let pose = match pose {
            Pose::Walk(f) => Pose::Walk(f % WALK_FRAMES),
            other => other,
        };
        let arm = match arm {
            Arm::Raised { near, hand } => Arm::Raised {
                near,
                hand: hand % 2,
            },
            Arm::Down => Arm::Down,
        };
        SpriteKey {
            hair: HairStyle::from_index(look.hair),
            hair_color: in_range(look.hair_color, pal.hairs.len()),
            skin: in_range(look.skin, pal.skins.len()),
            shirt: in_range(look.shirt, pal.shirts.len()),
            cap: look.cap,
            glasses: look.glasses,
            beard: look.beard,
            facing,
            pose,
            arm,
            blink: blink && facing.front(),
        }
    }
}

/// The proportions of the reference (`HD`), in pixels of the picture.
const CX: i32 = 20; // the body's centre line
const HX: i32 = 10; // head
const HY: i32 = 6;
const HW: i32 = 20;
const HH: i32 = 19;
const TW: i32 = 14; // torso
const TH: i32 = 19;
const AW: i32 = 4; // arm width
const LH: i32 = 16; // leg length
const TY: i32 = HY + HH - 1;
const TX: i32 = CX - TW / 2;
const LY: i32 = TY + TH;

const GRID_W: usize = SPRITE_W as usize;
const GRID_H: usize = SPRITE_H as usize;

/// The pixels of one sprite before it goes to a `Paint`.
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

    /// A rectangle, clipped to the grid (the reference's `R`).
    // The body calls this a few hundred times. Copying its loops into every
    // call (inlining) makes the release `.wasm` bigger, and each sprite is
    // drawn only once, so speed does not matter.
    #[inline(never)]
    fn r(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        for gy in y.max(0)..(y + h).min(SPRITE_H) {
            for gx in x.max(0)..(x + w).min(SPRITE_W) {
                self.px[gy as usize][gx as usize] = Some(c);
            }
        }
    }

    /// Rows `r0..r1` of a rounded shape `w` × `h` (the reference's
    /// `ovalRows`): a superellipse with exponent `p`, 2 for an ellipse,
    /// higher for a squarer one.
    // Clippy warns past seven arguments; these are the reference's own,
    // and grouping them in a struct would only hide that.
    #[allow(clippy::too_many_arguments)]
    fn oval_rows(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba, p: f64, rows: (i32, i32)) {
        let (half_w, half_h) = (f64::from(w) / 2.0, f64::from(h) / 2.0);
        for j in rows.0..rows.1 {
            let v = ((f64::from(j) + 0.5 - half_h) / half_h).abs();
            let inside = (1.0 - v.powf(p)).max(0.0).powf(1.0 / p);
            let inset = (half_w * (1.0 - inside)).round() as i32;
            if w - 2 * inset > 0 {
                self.r(x + inset, y + j, w - 2 * inset, 1, c);
            }
        }
    }

    /// A whole rounded shape, with the reference's default exponent.
    fn oval(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        self.oval_rows(x, y, w, h, c, 2.6, (0, h));
    }

    /// Flips the grid left to right, turning a right-facing body to the left.
    fn mirror(&mut self) {
        for row in &mut self.px {
            row.reverse();
        }
    }

    /// Light from the top, a darker right edge (unless the grid was
    /// `mirrored`), and the dark outline (the reference's `contorno`).
    fn outline(&mut self, mirrored: bool, ink: Rgba) {
        let old = Grid { px: self.px };
        // Book ch. 13 (closures): `solid` borrows `old` and answers for any
        // position, also the ones off the grid.
        let solid = |x: i32, y: i32| old.get(x, y).is_some();
        for y in 0..SPRITE_H {
            for x in 0..SPRITE_W {
                let new = match old.get(x, y) {
                    Some(c) => {
                        let mut k = if solid(x, y - 1) { 1.0 } else { 1.15 };
                        if !solid(x + 1, y) && !mirrored {
                            k *= 0.85;
                        }
                        Some(c.scale(k))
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

/// The colours of one character, resolved from the key and the palette,
/// with the reference's shades of each.
struct Colors {
    skin: Rgba,
    skin_dark: Rgba,
    skin_lit: Rgba,
    hair: Rgba,
    hair_dark: Rgba,
    hair_lit: Rgba,
    shirt: Rgba,
    shirt_dark: Rgba,
    shirt_lit: Rgba,
    cuff_dark: Rgba,
    hem: Rgba,
    pants: Rgba,
    pants_dark: Rgba,
    pants_lit: Rgba,
    pants_deep: Rgba,
    shoe: Rgba,
    shoe_dark: Rgba,
    shoe_lit: Rgba,
    sole: Rgba,
    sole_dark: Rgba,
    eye: Rgba,
    eye_white: Rgba,
    glint: Rgba,
    lid: Rgba,
    blush: Rgba,
    mouth: Rgba,
    mouth_corner: Rgba,
    glasses: Rgba,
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
        let (pants, shoe) = (pal.pants, pal.shoes);
        let mouth = skin.mix(pal.mouth, 0.6);
        Colors {
            skin,
            skin_dark: skin.shade(-0.15),
            skin_lit: skin.shade(0.12),
            hair,
            hair_dark: hair.shade(-0.3),
            hair_lit: hair.shade(0.3),
            shirt,
            shirt_dark: shirt.shade(-0.24),
            shirt_lit: shirt.shade(0.16),
            cuff_dark: shirt.shade(-0.34),
            hem: shirt.shade(-0.12),
            pants,
            pants_dark: pants.shade(-0.3),
            pants_lit: pants.shade(0.14),
            pants_deep: pants.shade(-0.42),
            shoe,
            shoe_dark: shoe.shade(-0.18),
            shoe_lit: shoe.shade(0.25),
            sole: pal.sole,
            sole_dark: pal.sole.shade(-0.12),
            eye: pal.eye,
            eye_white: pal.eye_white,
            glint: pal.eye_glint,
            lid: skin.mix(Rgba::WHITE, 0.5),
            blush: skin.mix(pal.blush, 0.42),
            mouth,
            mouth_corner: skin.mix(mouth, 0.5),
            glasses: pal.glasses,
            cap: shirt,
        }
    }
}

/// Draws the sprite for `key` into a `SPRITE_W` × `SPRITE_H` picture at
/// the origin of `out`. Standing, row `FOOT_Y` goes on the ground point;
/// seated, row `HIP_Y` goes on the seat.
// Book ch. 10 (generics with trait bounds): the same code draws to the
// browser canvas and to the test `Recorder`.
pub fn draw<P: Paint>(out: &mut P, key: &SpriteKey, pal: &CharacterPalette) {
    let colors = Colors::new(key, pal);
    let mut grid = Grid::new();
    body(&mut grid, key, &colors);
    let mirrored = key.facing.mirrored();
    if mirrored {
        grid.mirror();
    }
    grid.outline(mirrored, pal.outline);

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
                out.fill_rect(start as i32, y as i32, (x - start) as i32, 1, c);
            }
        }
    }
}

/// The soft shadow on the ground under a standing character, centred on
/// the ground point `(x, y)`. It stays put while the body bobs.
pub fn draw_shadow<P: Paint>(out: &mut P, (x, y): (i32, i32), pal: &CharacterPalette) {
    out.fill_rect(x - 12, y - 2, 24, 4, pal.ground_shadow);
    out.fill_rect(x - 8, y + 2, 16, 1, pal.ground_shadow);
}

/// The colours of one arm.
struct ArmColors {
    sleeve: Rgba,
    top: Rgba,
    cuff: Rgba,
    skin: Rgba,
    /// A darker last column on the hand, for the near arm.
    tip: Option<Rgba>,
}

/// An arm hanging from the shoulder at `(x0, y0)`, 15 pixels long in every
/// frame. The sleeve moves at most 1 pixel, the forearm and hand `dx`: the
/// forearm goes 1 pixel further than the sleeve (spec 11).
fn arm(g: &mut Grid, (x0, y0): (i32, i32), dx: i32, c: &ArmColors) {
    let sleeve = dx.signum() * dx.abs().min(1);
    g.r(x0, y0, AW, 3, c.sleeve);
    g.r(x0 + sleeve, y0 + 2, AW, 5, c.sleeve);
    g.r(x0, y0, AW, 1, c.top);
    g.r(x0 + sleeve, y0 + 7, AW, 1, c.cuff);
    g.r(x0 + dx, y0 + 8, AW, 6, c.skin);
    g.r(x0 + dx + 1, y0 + 14, AW - 2, 1, c.skin);
    if let Some(tip) = c.tip {
        g.r(x0 + dx + AW - 1, y0 + 8, 1, 6, tip);
    }
}

/// A standing or walking leg from the hip at `x0`: a thigh, the knee, the
/// shin and the shoe. The far leg (`far`) is in shadow.
fn leg(g: &mut Grid, x0: i32, leg: Leg, far: bool, front: bool, c: &Colors) {
    let Leg { dx, mut dl } = leg;
    // Seen from the back, a foot that goes forward goes away from the
    // viewer: it is lifted, never longer.
    if !front && dx > 0 {
        dl = -dl.abs();
    }
    let len = LH + dl;
    let (pc, ps, sc) = if far {
        (c.pants_dark, c.pants_deep, c.shoe_dark)
    } else {
        (c.pants, c.pants_dark, c.shoe)
    };
    let kx = x0 + (f64::from(dx) / 3.0).round() as i32;
    let knee = 7;
    g.r(kx, LY, 6, knee, pc);
    if !far {
        g.r(kx + 4, LY + 2, 2, knee - 2, ps);
    }
    let sx = x0 + dx;
    g.r(kx.min(sx), LY + knee - 1, 6 + (sx - kx).abs(), 2, pc);
    g.r(sx, LY + knee, 6, len - knee, pc);
    g.r(sx + 4, LY + knee, 2, len - knee, ps);
    let lifted = dl < 0;
    g.r(sx, LY + len, 7, if lifted { 3 } else { 4 }, sc);
    let sole = if far { c.sole_dark } else { c.sole };
    g.r(sx, LY + len + if lifted { 2 } else { 3 }, 7, 1, sole);
    if front && !far {
        g.r(sx + 3, LY + len, 3, 1, c.shoe_lit);
    }
}

/// A seated leg seen from the front, from the hip at `(x0, y0)`: the thigh
/// goes along the floor diagonal (2 pixels sideways for each pixel down),
/// the shin drops straight to the foot.
fn seated_leg(g: &mut Grid, (x0, y0): (i32, i32), far: bool, c: &Colors) {
    let (pc, top, sc) = if far {
        (c.pants_dark, c.pants, c.shoe_dark)
    } else {
        (c.pants, c.pants_lit, c.shoe)
    };
    let thigh = 9;
    for i in 0..=thigh {
        let y = y0 + (i >> 1);
        g.r(x0 + i, y, 1, 5, pc);
        g.r(x0 + i, y, 1, 1, top);
    }
    let (kx, ky) = (x0 + thigh - 4, y0 + (thigh >> 1) + 4);
    g.r(kx, ky, 5, 5, pc);
    let shin_shadow = if far {
        c.pants.shade(-0.4)
    } else {
        c.pants_dark
    };
    g.r(kx + 4, ky, 1, 5, shin_shadow);
    g.r(kx, ky + 5, 7, 3, sc);
    g.r(kx, ky + 7, 7, 1, if far { c.sole_dark } else { c.sole });
    if !far {
        g.r(kx + 3, ky + 5, 3, 1, c.shoe_lit);
    }
}

/// One eye seen from the front: a white, a dark pupil on its right side
/// (looking towards the facing) with a highlight, a lash line above and a
/// light lid below; or, in a blink, one dark line.
fn eye(g: &mut Grid, x: i32, ey: i32, w: i32, blink: bool, c: &Colors) {
    if blink {
        g.r(x, ey + 2, w + 1, 1, c.eye);
        return;
    }
    g.r(x, ey, w, 4, c.eye_white);
    g.r(x + w - 2, ey + 1, 2, 3, c.eye);
    g.r(x + w - 2, ey + 1, 1, 1, c.glint);
    g.r(x - 1, ey - 1, w + 2, 1, c.eye);
    g.r(x, ey + 3, w - 2, 1, c.lid);
}

/// An arm raised above the head, for a wave or a dance.
fn raised_arm(g: &mut Grid, near: bool, hand: u8, c: &Colors) {
    let x = if near { HX - AW + 1 } else { HX + HW - 1 };
    let hx = x + if hand == 1 { 1 } else { -1 };
    let (sleeve, skin) = if near {
        (c.shirt, c.skin)
    } else {
        (c.shirt_dark, c.skin_dark)
    };
    g.r(x, TY - 7, AW, 10, sleeve);
    g.r(x, TY - 7, AW, 1, c.shirt_lit);
    g.r(hx, TY - 13, AW + 1, 6, skin);
    g.r(hx + 1, TY - 14, AW - 1, 1, skin);
}

/// The whole body facing right, from the front or the back, back to front:
/// long hair behind, the far arm, the legs, the torso, the near arm, the
/// head and face, a raised arm and the cap.
fn body(g: &mut Grid, key: &SpriteKey, c: &Colors) {
    let front = key.facing.front();
    let sit = key.pose == Pose::Sit;
    let hair = key.hair;
    // Book ch. 6 (`if let`): pull the raised arm's side out of the enum, or
    // `None` when both arms hang.
    let raised = if let Arm::Raised { near, .. } = key.arm {
        Some(near)
    } else {
        None
    };

    if hair == HairStyle::Long {
        let (h, col) = if front {
            (HH + 6, c.hair_dark)
        } else {
            (HH + 12, c.hair)
        };
        g.oval_rows(HX - 1, HY + 4, HW + 1, h, col, 4.0, (0, h));
    }

    let (near_swing, far_swing) = arm_swing(key.pose);
    if raised != Some(false) {
        let far_arm = ArmColors {
            sleeve: c.shirt_dark,
            top: c.shirt_dark,
            cuff: c.cuff_dark,
            skin: c.skin_dark,
            tip: None,
        };
        arm(g, (TX + TW - 2, TY + 1), far_swing, &far_arm);
    }

    if sit {
        if front {
            seated_leg(g, (CX - 1, LY - 1), true, c);
        }
        g.r(TX + 1, LY, TW - 2, 3, c.pants);
    } else {
        let [near_leg, far_leg] = legs(key.pose);
        leg(g, CX + 1, far_leg, true, front, c);
        g.r(TX + 1, LY, TW - 2, 3, c.pants);
        leg(g, CX - 6, near_leg, false, front, c);
        g.r(TX + 1, LY, TW - 2, 1, c.pants_dark);
    }

    // The torso.
    g.oval_rows(TX, TY, TW, 4, c.shirt, 2.0, (0, 2));
    g.r(TX, TY + 2, TW, TH - 2, c.shirt);
    g.r(TX + 1, TY, TW - 3, 1, c.shirt_lit);
    g.r(TX, TY + 2, 1, TH - 4, c.shirt_lit);
    g.r(TX + TW - 4, TY + 2, 4, TH - 2, c.shirt_dark);
    g.r(TX, TY + TH - 2, TW, 2, c.shirt_dark);
    if front {
        g.r(CX - 1, TY, 4, 1, c.skin_dark);
        g.r(CX, TY + 1, 2, 1, c.skin_dark);
        g.r(CX - 2, TY, 1, 2, c.shirt_lit);
        g.r(CX + 3, TY, 1, 2, c.shirt_lit);
        g.r(TX + 3, TY + 7, 1, 6, c.shirt_dark);
        g.r(TX + 2, TY + TH - 3, TW - 4, 1, c.hem);
    } else {
        g.r(CX - 3, TY, 6, 1, c.skin_dark);
        g.r(CX - 1, TY + 3, 1, TH - 7, c.shirt_dark);
    }
    if sit && front {
        seated_leg(g, (CX - 7, LY + 1), false, c);
    }

    if raised != Some(true) {
        let near_arm = ArmColors {
            sleeve: c.shirt,
            top: c.shirt_lit,
            cuff: c.shirt_dark,
            skin: c.skin,
            tip: Some(c.skin_dark),
        };
        let swing = if sit { 1 } else { near_swing };
        arm(g, (TX - AW + 1, TY + 1), swing, &near_arm);
    }

    head(g, key, c);

    if let Arm::Raised { near, hand } = key.arm {
        raised_arm(g, near, hand, c);
    }

    if key.cap {
        let hc = c.cap;
        g.oval_rows(HX - 1, HY - 2, HW + 2, HH + 2, hc, 2.6, (0, 9));
        g.r(HX + 4, HY - 1, 7, 1, hc.shade(0.25));
        g.r(HX, HY + 7, HW, 1, hc.shade(-0.3));
        if front {
            // The visor, pointing the way the character faces.
            g.r(HX + HW - 6, HY + 7, 9, 2, hc.shade(-0.3));
            g.r(HX + HW - 5, HY + 7, 7, 1, hc.shade(-0.1));
        } else {
            g.r(HX + HW - 3, HY + 5, 6, 2, hc.shade(-0.3));
        }
    }
}

/// The head: the round skin shape, then the face from the front (eyes,
/// blush, smile, glasses, beard, hair) or the back of the head.
fn head(g: &mut Grid, key: &SpriteKey, c: &Colors) {
    let bald = key.hair == HairStyle::Bald;
    let bun = key.hair == HairStyle::Bun;
    let ey = HY + 10;
    g.oval(HX, HY, HW, HH, c.skin);
    g.r(HX + 3, HY + 2, 5, 1, c.skin_lit);

    if key.facing.front() {
        let fx = CX + 2;
        // The cheek and the ear on the far side.
        g.r(HX + HW - 2, HY + 5, 1, HH - 9, c.skin_dark);
        let ear = |g: &mut Grid| {
            g.r(HX + 1, ey - 1, 3, 5, c.skin);
            g.r(HX + 2, ey, 1, 3, c.skin_dark);
        };
        ear(g);
        eye(g, fx - 6, ey, 3, key.blink, c);
        eye(g, fx + 3, ey, 2, key.blink, c);
        g.r(fx - 7, ey + 5, 3, 1, c.blush);
        g.r(fx + 5, ey + 5, 2, 1, c.blush);
        g.r(fx - 1, ey + 6, 3, 1, c.mouth);
        g.r(fx - 2, ey + 5, 1, 1, c.mouth_corner);
        g.r(fx + 2, ey + 5, 1, 1, c.mouth_corner);
        g.r(fx + HW / 2 - 3, ey + 2, 1, 2, c.skin_dark);
        if bald || key.cap {
            // Eyebrows show when no fringe covers them.
            g.r(fx - 6, ey - 3, 3, 1, c.hair_dark);
            g.r(fx + 3, ey - 3, 3, 1, c.hair_dark);
        }
        if key.glasses {
            let gl = c.glasses;
            g.r(fx - 7, ey - 1, 6, 1, gl);
            g.r(fx - 7, ey + 4, 6, 1, gl);
            g.r(fx - 7, ey - 1, 1, 6, gl);
            g.r(fx - 2, ey - 1, 1, 6, gl);
            g.r(fx + 1, ey - 1, 5, 1, gl);
            g.r(fx + 1, ey + 4, 5, 1, gl);
            g.r(fx + 1, ey - 1, 1, 6, gl);
            g.r(fx + 6, ey - 1, 1, 6, gl);
            g.r(fx - 1, ey + 1, 2, 1, gl);
            g.r(HX + 3, ey, fx - 7 - HX - 3, 1, gl);
        }
        if key.beard {
            let b = c.hair;
            g.oval_rows(HX, HY, HW, HH, b, 2.6, (ey + 3 - HY, HH));
            g.r(fx - 2, ey + 6, 5, 1, c.mouth);
            g.r(fx - 2, ey + 5, 5, 1, b);
            ear(g);
        }
        if !bald {
            let fringe = HY + 7;
            g.oval_rows(
                HX - 1,
                HY - 1,
                HW + 2,
                HH + 2,
                c.hair,
                2.6,
                (0, fringe - HY + 1),
            );
            for x in HX + 5..HX + HW - 1 {
                let len =
                    (hash01(x, 3, 0) * 3.0).floor() as i32 + if (x - HX) % 5 == 1 { 1 } else { 0 };
                g.r(x, fringe, 1, len, c.hair);
            }
            g.r(HX - 1, HY + 3, 4, 9, c.hair);
            g.r(HX + 3, HY + 5, 2, 3, c.hair);
            g.r(HX + HW - 2, HY + 3, 2, 6, c.hair_dark);
            g.r(HX, HY + 3, 1, 8, c.hair_dark);
            g.r(HX + 5, HY, 8, 1, c.hair_lit);
            g.r(HX + 3, HY + 1, 4, 1, c.hair_lit);
            ear(g);
            if bun {
                g.oval_rows(HX + 1, HY - 4, 9, 8, c.hair, 2.2, (0, 8));
                g.r(HX + 3, HY - 3, 3, 1, c.hair_lit);
            }
        }
    } else {
        if !bald {
            g.oval_rows(HX - 1, HY - 1, HW + 2, HH - 1, c.hair, 2.6, (0, HH - 1));
            g.r(HX + 4, HY, 8, 1, c.hair_lit);
            g.r(HX + 2, HY + 1, 4, 1, c.hair_lit);
            // Book ch. 13 (iterators): `step_by` walks every fourth column.
            for x in (HX + 3..HX + HW - 4).step_by(4) {
                g.r(x, HY + 5, 1, HH - 11, c.hair_dark);
            }
            g.r(HX, HY + HH - 5, HW - 3, 1, c.hair_dark);
        }
        // The neck side and the ear, turned away.
        g.r(HX + HW - 3, ey - 1, 3, 7, c.skin);
        g.r(HX + HW - 1, ey, 1, 5, c.skin_dark);
        g.r(HX + HW - 7, ey - 1, 3, 5, c.skin);
        g.r(HX + HW - 6, ey, 1, 3, c.skin_dark);
        if key.glasses {
            g.r(HX + HW - 8, ey - 1, 8, 1, c.glasses);
        }
        if key.beard {
            g.r(HX + HW - 3, ey + 3, 3, 4, c.hair);
        }
        if bun && !bald {
            g.oval_rows(HX + 5, HY - 4, 9, 8, c.hair, 2.2, (0, 8));
            g.r(HX + 7, HY - 3, 3, 1, c.hair_lit);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::render::paint::Recorder;
    use crate::render::palette::CHARACTERS;

    const FACINGS: [Facing; 4] = [
        Facing::FrontRight,
        Facing::FrontLeft,
        Facing::BackRight,
        Facing::BackLeft,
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

    /// The sprite as a grid of pixels, `None` where it is transparent.
    fn pixels(key: &SpriteKey) -> Vec<Vec<Option<Rgba>>> {
        let mut rec = Recorder::default();
        draw(&mut rec, key, &CHARACTERS);
        let mut px = vec![vec![None; GRID_W]; GRID_H];
        for r in rec.rects {
            for y in r.y..r.y + r.h {
                for x in r.x..r.x + r.w {
                    px[y as usize][x as usize] = Some(r.color);
                }
            }
        }
        px
    }

    fn key(look: &Look, facing: Facing, pose: Pose) -> SpriteKey {
        SpriteKey::new(look, facing, pose, Arm::Down, false, &CHARACTERS)
    }

    /// The palette lists are as long as the counts the server picks below.
    #[test]
    fn palette_matches_the_look_counts() {
        assert_eq!(CHARACTERS.skins.len(), usize::from(Look::SKIN_TONES));
        assert_eq!(CHARACTERS.hairs.len(), usize::from(Look::HAIR_COLORS));
        assert_eq!(CHARACTERS.shirts.len(), usize::from(Look::SHIRT_COLORS));
    }

    /// Each straight grid step faces its tile diagonal; each diagonal grid
    /// step decides one side and keeps the other (spec 6.4).
    #[test]
    fn facing_from_each_of_eight_steps() {
        use Facing::*;
        // Straight grid steps decide both sides, whatever the facing was.
        for from in FACINGS {
            assert_eq!(from.after_step(1, 0), FrontRight, "+x from {from:?}");
            assert_eq!(from.after_step(0, 1), FrontLeft, "+y from {from:?}");
            assert_eq!(from.after_step(0, -1), BackRight, "-y from {from:?}");
            assert_eq!(from.after_step(-1, 0), BackLeft, "-x from {from:?}");
        }
        // Diagonal grid steps, from front-right: down keeps it, up turns
        // to the back, right keeps it, left turns to the left.
        assert_eq!(FrontRight.after_step(1, 1), FrontRight);
        assert_eq!(FrontRight.after_step(-1, -1), BackRight);
        assert_eq!(FrontRight.after_step(1, -1), FrontRight);
        assert_eq!(FrontRight.after_step(-1, 1), FrontLeft);
        // Only the signs count, and no step keeps the facing.
        assert_eq!(BackLeft.after_step(5, 0), FrontRight);
        assert_eq!(BackLeft.after_step(0, 0), BackLeft);
    }

    #[test]
    fn diagonal_step_keeps_undecided_axis() {
        use Facing::*;
        for from in FACINGS {
            // Straight down the screen: front, left/right kept.
            let down = from.after_step(1, 1);
            assert!(down.front());
            assert_eq!(down.right(), from.right(), "down from {from:?}");
            // Straight up: back, left/right kept.
            let up = from.after_step(-1, -1);
            assert!(!up.front());
            assert_eq!(up.right(), from.right(), "up from {from:?}");
            // Straight right: right, front/back kept.
            let right = from.after_step(1, -1);
            assert!(right.right());
            assert_eq!(right.front(), from.front(), "right from {from:?}");
            // Straight left: left, front/back kept.
            let left = from.after_step(-1, 1);
            assert!(!left.right());
            assert_eq!(left.front(), from.front(), "left from {from:?}");
        }
        assert_eq!(BackLeft.after_step(1, 1), FrontLeft);
        assert_eq!(BackLeft.after_step(1, -1), BackRight);
    }

    /// The left facings are the right ones mirrored: the same silhouette
    /// flipped, and the same colours except on the edge the outline pass
    /// darkens only on the drawn (unmirrored) side.
    #[test]
    fn mirrored_facings_flip_drawn_ones() {
        assert!(!Facing::FrontRight.mirrored());
        assert!(!Facing::BackRight.mirrored());
        assert!(Facing::FrontLeft.mirrored());
        assert!(Facing::BackLeft.mirrored());
        let l = Look {
            glasses: true,
            ..look(2)
        };
        let pairs = [
            (Facing::FrontRight, Facing::FrontLeft),
            (Facing::BackRight, Facing::BackLeft),
        ];
        for (drawn, mirror) in pairs {
            for pose in [Pose::Stand, Pose::Walk(0), Pose::Walk(1), Pose::Sit] {
                let a = pixels(&key(&l, drawn, pose));
                let b = pixels(&key(&l, mirror, pose));
                let mut same = 0;
                let mut total = 0;
                for y in 0..GRID_H {
                    for x in 0..GRID_W {
                        let (pa, pb) = (a[y][x], b[y][GRID_W - 1 - x]);
                        assert_eq!(pa.is_some(), pb.is_some(), "{drawn:?} {pose:?} ({x}, {y})");
                        if pa.is_some() {
                            total += 1;
                            same += usize::from(pa == pb);
                        }
                    }
                }
                // Only the darkened edge differs: under a fifth of pixels.
                assert!(same * 5 > total * 4, "{drawn:?} {pose:?}: {same}/{total}");
            }
        }
    }

    /// Step, passing, the other step, passing; the arms swing opposite to
    /// the legs, and frames past 3 wrap around.
    #[test]
    fn walk_frame_cycle() {
        let frames: Vec<Pose> = (0..8).map(Pose::walk).collect();
        assert_eq!(
            &frames[..4],
            &[Pose::Walk(0), Pose::Walk(1), Pose::Walk(2), Pose::Walk(3)]
        );
        assert_eq!(&frames[4..], &frames[..4], "the cycle repeats");
        // Frames 0 and 2 are steps: the legs apart, one forward and one
        // back, swapped between the two.
        let [n0, f0] = legs(Pose::Walk(0));
        let [n2, f2] = legs(Pose::Walk(2));
        assert!(n0.dx > 0 && f0.dx < 0, "frame 0: near leg forward");
        assert!(n2.dx < 0 && f2.dx > 0, "frame 2: far leg forward");
        // Frames 1 and 3 are passing: the feet under the body, one lifted.
        for f in [1, 3] {
            let [n, far] = legs(Pose::Walk(f));
            assert_eq!((n.dx, far.dx), (0, 0), "frame {f}");
            assert!(n.dl < 0 || far.dl < 0, "frame {f}: one foot lifted");
        }
        // The arms swing opposite to the legs on the same side.
        for f in 0..WALK_FRAMES {
            let [n, far] = legs(Pose::Walk(f));
            let (an, af) = arm_swing(Pose::Walk(f));
            assert!(an * n.dx <= 0 && af * far.dx <= 0, "frame {f}");
            assert_eq!(an, -af, "frame {f}: the arms swing opposite");
        }
        assert_eq!(arm_swing(Pose::Walk(0)), (-2, 2));
        // Standing: feet together, arms down.
        assert_eq!(legs(Pose::Stand), [Leg { dx: 0, dl: 0 }; 2]);
        assert_eq!(arm_swing(Pose::Stand), (0, 0));
        // Each frame is its own picture.
        let l = look(0);
        let keys: HashSet<SpriteKey> = (0..WALK_FRAMES)
            .map(|f| key(&l, Facing::FrontRight, Pose::Walk(f)))
            .collect();
        assert_eq!(keys.len(), 4);
        let pictures: HashSet<Vec<Vec<Option<Rgba>>>> = keys.iter().map(pixels).collect();
        assert_eq!(pictures.len(), 4, "four different pictures");
    }

    /// The body is one pixel lower on the steps than on the passing frames,
    /// and still when not walking.
    #[test]
    fn bob_lower_on_steps() {
        assert_eq!(bob(Pose::Walk(0)), bob(Pose::Walk(1)) + 1);
        assert_eq!(bob(Pose::Walk(2)), bob(Pose::Walk(3)) + 1);
        assert_eq!(bob(Pose::Walk(0)), bob(Pose::Walk(2)));
        assert_eq!(bob(Pose::Walk(0)), 0, "the steps stand on the ground");
        assert_eq!(bob(Pose::Stand), 0);
        assert_eq!(bob(Pose::Sit), 0);
    }

    /// Blinks come at random but never closer than `BLINK_MIN_MS` nor
    /// farther than `BLINK_MAX_MS` apart, last `BLINK_MS`, and differ from
    /// one player to the next.
    #[test]
    fn blink_interval_bounded() {
        let mut first_starts = Vec::new();
        for seed in [0, 1, 7, 42, 1234, u32::MAX] {
            let mut starts = Vec::new();
            let mut shut_ms = 0.0;
            let mut was = false;
            let step = 5.0;
            let mut t = 0.0;
            while t < 600_000.0 {
                let now = blinking(t, seed);
                if now && !was {
                    starts.push(t);
                }
                if now {
                    shut_ms += step;
                }
                was = now;
                t += step;
            }
            assert!(starts.len() > 100, "seed {seed}: {} blinks", starts.len());
            for w in starts.windows(2) {
                let gap = w[1] - w[0];
                assert!(
                    (BLINK_MIN_MS - step..=BLINK_MAX_MS + step).contains(&gap),
                    "seed {seed}: blinks {gap} ms apart"
                );
            }
            let avg = shut_ms / starts.len() as f64;
            assert!((avg - BLINK_MS).abs() <= step, "seed {seed}: {avg} ms shut");
            // Random: not the same gap every time.
            let gaps: HashSet<i64> = starts.windows(2).map(|w| (w[1] - w[0]) as i64).collect();
            assert!(
                gaps.len() > 10,
                "seed {seed}: {} different gaps",
                gaps.len()
            );
            first_starts.push(starts[0] as i64);
        }
        let distinct: HashSet<i64> = first_starts.iter().copied().collect();
        assert!(distinct.len() > 3, "players blink at different moments");
        // Shut eyes are a different picture from the front, the same from
        // the back.
        let l = look(0);
        let shut = |f| SpriteKey::new(&l, f, Pose::Stand, Arm::Down, true, &CHARACTERS);
        assert_ne!(
            shut(Facing::FrontRight),
            key(&l, Facing::FrontRight, Pose::Stand)
        );
        assert_eq!(
            shut(Facing::BackLeft),
            key(&l, Facing::BackLeft, Pose::Stand)
        );
    }

    /// A look from a bad server, every index out of range, draws the same
    /// as the defaults, with no panic.
    #[test]
    fn out_of_range_look_falls_back() {
        let bad = Look {
            hair: 200,
            hair_color: 99,
            skin: 255,
            shirt: 8,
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
            for pose in [Pose::Stand, Pose::Walk(3), Pose::Walk(250), Pose::Sit] {
                let a = key(&bad, facing, pose);
                assert_eq!(a, key(&default, facing, pose), "{facing:?} {pose:?}");
                assert_eq!(pixels(&a), pixels(&key(&default, facing, pose)));
            }
        }
        // The last valid index of each list is kept, not replaced.
        let last = Look {
            hair: Look::HAIR_STYLES - 1,
            hair_color: Look::HAIR_COLORS - 1,
            skin: Look::SKIN_TONES - 1,
            shirt: Look::SHIRT_COLORS - 1,
            ..bad
        };
        assert_ne!(
            key(&last, Facing::FrontRight, Pose::Stand),
            key(&default, Facing::FrontRight, Pose::Stand)
        );
    }

    /// Everything stays inside the picture, the soles end on the row above
    /// `FOOT_Y` and the hair starts at `HEAD_TOP_Y` (a bun at `BUN_TOP_Y`).
    #[test]
    fn sprite_fits_its_picture() {
        for hair in 0..Look::HAIR_STYLES {
            for facing in FACINGS {
                let l = Look {
                    cap: hair == 0,
                    glasses: true,
                    beard: true,
                    ..look(hair)
                };
                let px = pixels(&key(&l, facing, Pose::Stand));
                let rows: Vec<usize> = (0..GRID_H)
                    .filter(|&y| px[y].iter().any(Option::is_some))
                    .collect();
                let (top, bottom) = (rows[0] as i32, *rows.last().unwrap() as i32);
                assert_eq!(
                    bottom, FOOT_Y,
                    "hair {hair} {facing:?}: outline under the soles"
                );
                // The top painted row; the outline adds one above it.
                let painted = match HairStyle::from_index(hair) {
                    HairStyle::Bun => BUN_TOP_Y,
                    // The cap's crown sits one pixel above the hair.
                    _ if l.cap => HEAD_TOP_Y - 1,
                    // No hair: the head itself, one pixel lower.
                    HairStyle::Bald => HEAD_TOP_Y + 1,
                    _ => HEAD_TOP_Y,
                };
                assert_eq!(top, painted - 1, "hair {hair} {facing:?}");
            }
        }
    }

    /// The four poses and the raised arms give different pictures, and every
    /// arm option draws without a panic.
    #[test]
    fn poses_and_gestures_draw() {
        let l = look(1);
        let mut pictures = HashSet::new();
        for facing in FACINGS {
            for (pose, arm) in [
                (Pose::Stand, Arm::Down),
                (Pose::Sit, Arm::Down),
                (Pose::Stand, wave_arm(0.0)),
                (Pose::Stand, wave_arm(200.0)),
                (
                    Pose::Walk(2),
                    Arm::Raised {
                        near: false,
                        hand: 0,
                    },
                ),
            ] {
                let k = SpriteKey::new(&l, facing, pose, arm, false, &CHARACTERS);
                pictures.insert(pixels(&k));
            }
        }
        assert_eq!(pictures.len(), 20);
        // The dance turns, steps and hops within 3 pixels.
        let frames: Vec<_> = (0..16).map(|i| dance_frame(f64::from(i) * 62.5)).collect();
        assert!(frames.iter().all(|f| (-3..=0).contains(&f.3)));
        assert!(frames.iter().any(|f| f.2 == Facing::FrontLeft));
        assert!(frames.iter().any(|f| f.2 == Facing::FrontRight));
    }
}
