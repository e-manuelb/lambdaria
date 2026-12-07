//! The square-headed characters of spec 11 (ADR 024), drawn by code: a
//! square 18 × 15 head with dot eyes (each with a white highlight), blush
//! and a small mouth, a short body and a closed dark outline, about
//! 28 × 44 pixels with the outline, standing on one tile.
//!
//! This is the Rust port of `spr` in the approved reference
//! `docs/superpowers/specs/assets/top-down-village.html`, plus the dance of
//! the maps sheet (`briefs/m1-6-maps/maps.html`, `dance-sheet.png`), built
//! from the same pieces: head, torso, arm and leg.
//!
//! - **Eight facings** (`Heading`): front, back, side, front three-quarter
//!   and back three-quarter are drawn; the other three are those drawings
//!   mirrored.
//! - **Poses** (`Pose`): standing, the 4-frame walk, seated (front or back,
//!   by the seat), the wave, the wave while seated, and the dance.
//! - **Looks**: four hair styles, cap, glasses, beard, dress and the skin
//!   tones of `CharacterPalette`.
//!
//! Pure, no browser APIs: `draw` paints a `Pixels` buffer, so the tests
//! look at the very pixels the game shows, and `cache.rs` turns each
//! `SpriteKey` into a canvas once.

use lambdaria_shared::map::Facing as SeatFacing;
use lambdaria_shared::protocol::{Gesture, Look};

use super::art::{INK, Pixels, dark, hash};
use crate::render::color::Rgba;
use crate::render::paint::Paint;
use crate::render::palette::CharacterPalette;

/// The picture of one sprite, a 1-pixel margin for the outline included
/// (the reference's `SW` × `SH`).
pub const SPRITE_W: i32 = 30;
pub const SPRITE_H: i32 = 46;
/// The picture column on the middle of the tile, and the picture row on
/// the feet point: the bottom row of the shoes (the reference draws the
/// picture at `cx - 15, fy - 44`).
pub const CENTER_X: i32 = 15;
pub const FOOT_ROW: i32 = 44;

/// The reference's rows: the head's top, the torso's top and the legs' top,
/// in the drawing's own pixels (the picture adds the 1-pixel margin).
const HY: i32 = 10;
const TY: i32 = 25;
const LY: i32 = 35;
/// An arm is a 7-pixel sleeve and a 2-pixel hand in every frame (spec 11:
/// arms keep the same length).
pub const SLEEVE: i32 = 7;
pub const HAND: i32 = 2;
/// Seated facing away, the forearms rest out of sight in front of the body:
/// only 5 pixels of sleeve show (the reference's seated back pose).
const SLEEVE_SEATED_BACK: i32 = 5;

/// How many frames the walk has: step, passing, the other step, passing.
pub const WALK_FRAMES: u8 = 4;
/// How long a wave lasts, in milliseconds. A dance goes on until the
/// player walks (`world.rs`).
pub const WAVE_MS: f64 = 3000.0;
/// How long each frame of the wave and of the dance shows.
pub const WAVE_FRAME_MS: f64 = 160.0;
pub const DANCE_FRAME_MS: f64 = 250.0;

/// How long the eyes stay shut in a blink, in milliseconds.
pub const BLINK_MS: f64 = 140.0;
/// Each character blinks once in every slot of this length, at a random
/// moment in its first half, so two blinks are always between
/// `BLINK_MIN_MS` and `BLINK_MAX_MS` apart (the reference waits 2.2 to
/// 5.7 s).
const BLINK_SLOT_MS: f64 = 4000.0;
#[cfg(test)]
pub const BLINK_MIN_MS: f64 = BLINK_SLOT_MS / 2.0;
#[cfg(test)]
pub const BLINK_MAX_MS: f64 = BLINK_SLOT_MS * 1.5;

/// The shoes and the belt of the reference, the same for every look.
const SHOE: Rgba = Rgba::hex(0x3b2b22);
const BELT: Rgba = Rgba::hex(0x4a3324);
const BUCKLE: Rgba = Rgba::hex(0xe8c65a);
const BLUSH: Rgba = Rgba::hex(0xff6b6b);

/// Which way a character faces on the screen. Front is down the screen
/// (+y on the grid), back is up (−y), right is +x.
// Book ch. 6 (enums): eight facings and nothing else, so every `match` on
// a `Heading` has to say what each of the eight does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Heading {
    #[default]
    Front,
    FrontRight,
    Right,
    BackRight,
    Back,
    BackLeft,
    Left,
    FrontLeft,
}

/// The five drawings the eight facings come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Drawing {
    Front,
    Back,
    /// Seen from the side, facing left.
    Side,
    /// Three-quarter from the front, turning right.
    FrontQuarter,
    /// Three-quarter from the back, turning right.
    BackQuarter,
}

impl Heading {
    /// Every facing, in turning order. Only the debug sprite sheets
    /// (`debug.rs`) and the tests walk them, so the release build leaves
    /// it out (board row 389). Book ch. 11 (tests): `cfg(test)` code is
    /// compiled only for `cargo test`; `debug_assertions` is on in debug
    /// builds and off in `--release`.
    #[cfg(any(test, debug_assertions))]
    pub const ALL: [Heading; 8] = [
        Heading::Front,
        Heading::FrontRight,
        Heading::Right,
        Heading::BackRight,
        Heading::Back,
        Heading::BackLeft,
        Heading::Left,
        Heading::FrontLeft,
    ];

    /// The facing of a grid step `dx`, `dy` (only the signs count), or
    /// `None` for no step. On a top-down screen each of the eight steps
    /// has its own facing: diagonal steps use the three-quarter ones.
    pub fn from_step(dx: i32, dy: i32) -> Option<Heading> {
        // Book ch. 6 (match on facing): a tuple of the two signs has nine
        // cases, one per step and one for standing still.
        match (dx.signum(), dy.signum()) {
            (0, 1) => Some(Heading::Front),
            (1, 1) => Some(Heading::FrontRight),
            (1, 0) => Some(Heading::Right),
            (1, -1) => Some(Heading::BackRight),
            (0, -1) => Some(Heading::Back),
            (-1, -1) => Some(Heading::BackLeft),
            (-1, 0) => Some(Heading::Left),
            (-1, 1) => Some(Heading::FrontLeft),
            _ => None,
        }
    }

    /// The facing after a grid step from this one: the step's own, or this
    /// one when there is no step.
    pub fn after_step(self, dx: i32, dy: i32) -> Heading {
        Heading::from_step(dx, dy).unwrap_or(self)
    }

    /// The drawing this facing shows, and whether it is mirrored. The side
    /// is drawn facing left and the three-quarters turning right, as in the
    /// reference; their opposites are the mirrors.
    pub fn drawing(self) -> (Drawing, bool) {
        // Book ch. 6 (match on facing): five drawn, three mirrored.
        match self {
            Heading::Front => (Drawing::Front, false),
            Heading::Back => (Drawing::Back, false),
            Heading::Left => (Drawing::Side, false),
            Heading::Right => (Drawing::Side, true),
            Heading::FrontRight => (Drawing::FrontQuarter, false),
            Heading::FrontLeft => (Drawing::FrontQuarter, true),
            Heading::BackRight => (Drawing::BackQuarter, false),
            Heading::BackLeft => (Drawing::BackQuarter, true),
        }
    }

    /// The nearest of front and back: the facings the seated poses, the
    /// wave and the dance are drawn in (spec 11 and the maps sheet draw
    /// them from the front and from the back only).
    pub fn front_or_back(self) -> Heading {
        match self {
            Heading::Back | Heading::BackLeft | Heading::BackRight => Heading::Back,
            _ => Heading::Front,
        }
    }
}

// Book ch. 10 (the `From` trait): a seat's facing from the map, read top
// down (ADR 019's note): `se` right, `sw` down, `ne` up, `nw` left.
impl From<SeatFacing> for Heading {
    fn from(f: SeatFacing) -> Heading {
        match f {
            SeatFacing::Se => Heading::Right,
            SeatFacing::Sw => Heading::Front,
            SeatFacing::Ne => Heading::Back,
            SeatFacing::Nw => Heading::Left,
        }
    }
}

/// What the body does. The frame numbers are taken modulo 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Pose {
    /// Standing with the feet together.
    #[default]
    Stand,
    /// Walk frame 0 to 3: step, passing, the other step, passing.
    Walk(u8),
    /// On a seat: facing front, lap and shins towards the viewer; facing
    /// away, the legs hidden by the body and the seat.
    Sit,
    /// Waving, frame 0 to 3: the raised forearm rocks, the shoulder stays.
    Wave(u8),
    /// Waving while seated.
    SitWave(u8),
    /// The dance of the maps sheet, frame 0 to 3.
    Dance(u8),
}

impl Pose {
    /// The pose with its frame number taken modulo 4, so equal pictures
    /// share one cache key.
    fn wrapped(self) -> Pose {
        let w = |f: u8| f % WALK_FRAMES;
        match self {
            Pose::Walk(f) => Pose::Walk(w(f)),
            Pose::Wave(f) => Pose::Wave(w(f)),
            Pose::SitWave(f) => Pose::SitWave(w(f)),
            Pose::Dance(f) => Pose::Dance(w(f)),
            other => other,
        }
    }

    fn seated(self) -> bool {
        matches!(self, Pose::Sit | Pose::SitWave(_))
    }

    /// The walk frame, if walking.
    fn walk_frame(self) -> Option<u8> {
        match self {
            Pose::Walk(f) => Some(f % WALK_FRAMES),
            _ => None,
        }
    }
}

/// The pose at a moment, from what the world knows: the walk frame while
/// walking, whether the player sits, and the gesture going on with how long
/// ago it began. A walk wins over everything; a dance only shows standing.
pub fn pose_of(walk_frame: Option<u8>, seated: bool, gesture: Option<(Gesture, f64)>) -> Pose {
    let frame = |elapsed: f64, ms: f64| ((elapsed.max(0.0) / ms) as u64 % 4) as u8;
    // Book ch. 6 (match on pose): a tuple of the three facts, each
    // combination that matters with its own pose.
    match (walk_frame, seated, gesture) {
        (Some(f), _, _) => Pose::Walk(f % WALK_FRAMES),
        (None, true, Some((Gesture::Wave, t))) => Pose::SitWave(frame(t, WAVE_FRAME_MS)),
        (None, true, _) => Pose::Sit,
        (None, false, Some((Gesture::Wave, t))) => Pose::Wave(frame(t, WAVE_FRAME_MS)),
        (None, false, Some((Gesture::Dance, t))) => Pose::Dance(frame(t, DANCE_FRAME_MS)),
        (None, false, None) => Pose::Stand,
    }
}

/// Everything the scene needs to pick a character's picture.
// Book ch. 5 (structs): three facts that travel together from `world.rs`
// to the scene.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Act {
    pub heading: Heading,
    pub pose: Pose,
    pub blink: bool,
}

/// How far the body (torso and head) is moved down in `pose`, in pixels;
/// negative is up. The legs stay on the ground.
/// - walk: one pixel higher on the passing frames (spec 11);
/// - seated: three lower, onto the seat;
/// - dance: one lower on frames 1 and 3, the knees bending.
pub fn body_lift(pose: Pose) -> i32 {
    match pose.wrapped() {
        Pose::Walk(1 | 3) => -1,
        Pose::Sit | Pose::SitWave(_) => 3,
        Pose::Dance(1 | 3) => 1,
        _ => 0,
    }
}

/// How much longer the near and the far leg are in `pose` (the reference's
/// `la`, `ra`): on a step one foot reaches down and the other lifts.
pub fn legs(pose: Pose) -> (i32, i32) {
    match pose.walk_frame() {
        Some(0) => (1, -1),
        Some(2) => (-1, 1),
        _ => (0, 0),
    }
}

/// How far the near and the far arm move down in `pose` (the reference's
/// `al`, `ar`): rigid, opposite to the legs.
pub fn arm_swing(pose: Pose) -> (i32, i32) {
    match pose.walk_frame() {
        Some(0) => (-1, 1),
        Some(2) => (1, -1),
        _ => (0, 0),
    }
}

/// One hanging arm as drawn: its left column, how far below the torso's
/// top it starts, its width, its sleeve, and whether it is the far arm of
/// a three-quarter view (2 pixels wide, in shadow).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArmPiece {
    pub x: i32,
    pub dy: i32,
    pub w: i32,
    pub sleeve: i32,
    pub far: bool,
}

impl ArmPiece {
    /// Sleeve and hand together. Only the tests ask.
    #[cfg(test)]
    pub fn len(&self) -> i32 {
        self.sleeve + HAND
    }
}

/// The hanging arms of `drawing` in `pose`. A raised arm (wave, dance) is
/// not in the list; it is drawn on its own.
pub fn hanging_arms(drawing: Drawing, pose: Pose) -> Vec<ArmPiece> {
    let (mut near, mut far) = arm_swing(pose);
    let arm = |x, dy, w, sleeve, far| ArmPiece {
        x,
        dy,
        w,
        sleeve,
        far,
    };
    // Book ch. 8 (vectors): zero, one or two arms, so a `Vec`.
    let mut out = Vec::with_capacity(2);
    match (drawing, pose.wrapped()) {
        (_, Pose::Dance(_)) => {}
        // Seen from the side only the near arm shows; it swings forward
        // and back with the walk, 2 pixels each way.
        (Drawing::Side, p) => {
            let s = match p.walk_frame() {
                Some(0) => -2,
                Some(2) => 2,
                _ => 0,
            };
            out.push(arm(12 + s, 1, 4, SLEEVE, false));
        }
        (Drawing::Back, Pose::Sit) => {
            out.push(arm(4, 0, 3, SLEEVE_SEATED_BACK, false));
            out.push(arm(21, 0, 3, SLEEVE_SEATED_BACK, false));
        }
        (Drawing::Back, Pose::SitWave(_)) => {
            out.push(arm(4, 0, 3, SLEEVE_SEATED_BACK, false));
        }
        (d, p) => {
            // From behind, the screen's left arm is the far one.
            if matches!(d, Drawing::Back | Drawing::BackQuarter) {
                std::mem::swap(&mut near, &mut far);
            }
            out.push(arm(4, near, 3, SLEEVE, false));
            let quarter = matches!(d, Drawing::FrontQuarter | Drawing::BackQuarter);
            let waving = matches!(p, Pose::Wave(_) | Pose::SitWave(_));
            if quarter {
                out.push(arm(21, far, 2, SLEEVE, true));
            } else if !waving {
                out.push(arm(21, far, 3, SLEEVE, false));
            }
        }
    }
    out
}

/// Whether a character with blink `seed` has its eyes shut at `now_ms`.
/// Every `BLINK_SLOT_MS` holds one blink, starting at a random moment
/// (from the seed and the slot) in the slot's first half.
pub fn blinking(now_ms: f64, seed: u32) -> bool {
    let slot = (now_ms / BLINK_SLOT_MS).floor();
    // The seed only picks a hash; wrapping it into an `i32` is fine.
    let random = hash(slot as i32, seed as i32, 11);
    let start = slot * BLINK_SLOT_MS + random * (BLINK_SLOT_MS / 2.0);
    (start..start + BLINK_MS).contains(&now_ms)
}

/// The hair styles of `Look::hair`, in the order of its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Hair {
    Short,
    Long,
    Bun,
    Bald,
}

impl Hair {
    /// The style for a `Look::hair` number; one the client does not know
    /// falls back to short hair instead of failing (ADR 011).
    pub fn from_index(i: u8) -> Hair {
        match i {
            1 => Hair::Long,
            2 => Hair::Bun,
            3 => Hair::Bald,
            _ => Hair::Short,
        }
    }
}

/// Whether `look` wears a dress. The protocol's `Look` has no dress field,
/// and M1.6 changes no protocol, so the dress is read from the fields it
/// has: long hair or a bun, no beard, and an odd shirt colour. The same
/// look always gets the same answer, on every client.
pub fn wears_dress(look: &Look) -> bool {
    matches!(Hair::from_index(look.hair), Hair::Long | Hair::Bun)
        && !look.beard
        && look.shirt % 2 == 1
}

/// The top row of the hair (or the cap, or a bald head) in the picture,
/// standing: where the names are laid out from (`anchor.rs`).
pub fn hair_top(look: &Look) -> i32 {
    // The reference paints the hair from `HY - 4`, a bun from `HY - 8`,
    // a bald head from `HY`; the picture adds its 1-pixel margin.
    let row = match Hair::from_index(look.hair) {
        _ if look.cap => HY - 4,
        Hair::Bun => HY - 8,
        Hair::Bald => HY,
        Hair::Short | Hair::Long => HY - 4,
    };
    row + 1
}

/// The top row of the hair in `pose`, leaving out the walk's bob and the
/// dance's dip, so the names do not bounce; a seated body sits lower.
pub fn name_row(look: &Look, pose: Pose) -> i32 {
    hair_top(look)
        + if pose.seated() {
            body_lift(Pose::Sit)
        } else {
            0
        }
}

/// Seated facing away, the seat that faces up is drawn whole in front of
/// the sitter, so the body goes up until the top of the shirt clears its
/// top edge, even below long hair, which covers the shoulders from behind
/// (spec 11: only the legs are hidden, by the body and the seat; PR #103
/// review). The hips then rest on the back of the seat's top face.
const SEAT_LIFT_BACK: i32 = 20;

/// How far above its standing feet point a seated character's feet point
/// is drawn: on the seat. Facing front 6, as in the reference; facing away
/// `SEAT_LIFT_BACK`.
pub fn seat_lift(heading: Heading) -> i32 {
    if heading.front_or_back() == Heading::Front {
        6
    } else {
        SEAT_LIFT_BACK
    }
}

/// Where a sprite's picture goes (its top-left corner) for a feet point
/// `(x, y)` in world pixels: the middle of the tile, 29 pixels below its
/// top edge. A seated one sits higher, on the seat.
pub fn top_left((x, y): (i32, i32), seated: Option<Heading>) -> (i32, i32) {
    let lift = seated.map_or(0, seat_lift);
    (x - CENTER_X, y - lift - FOOT_ROW)
}

/// The soft shadow under a standing character, on its feet point.
pub fn draw_shadow<P: Paint>(out: &mut P, (cx, fy): (i32, i32)) {
    out.fill_rect(cx - 9, fy - 1, 18, 3, dark(0.2));
    out.fill_rect(cx - 7, fy - 2, 14, 5, dark(0.12));
}

/// Everything one sprite picture depends on, used as the cache key, so each
/// look × facing × frame is drawn once.
// Book ch. 5 (structs): the fields are private and `SpriteKey::new` is the
// only way to make one, so the indexes are always in range and pictures
// that come out the same share one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SpriteKey {
    hair: Hair,
    hair_color: u8,
    skin: u8,
    shirt: u8,
    cap: bool,
    glasses: bool,
    beard: bool,
    dress: bool,
    heading: Heading,
    pose: Pose,
    blink: bool,
}

/// `i` when it is a valid index into a list of `len` items, 0 otherwise.
fn in_range(i: u8, len: usize) -> u8 {
    if usize::from(i) < len { i } else { 0 }
}

impl SpriteKey {
    /// The key for `look` doing `act`. Any index out of range falls back to
    /// the first entry of its list. Seated, waving and dancing characters
    /// turn to the nearest of front and back, the only views those poses
    /// have; a face not seen has no eyes to shut.
    pub fn new(look: &Look, act: Act, pal: &CharacterPalette) -> SpriteKey {
        let pose = act.pose.wrapped();
        let heading = match pose {
            Pose::Stand | Pose::Walk(_) => act.heading,
            _ => act.heading.front_or_back(),
        };
        let face = !matches!(heading.drawing().0, Drawing::Back | Drawing::BackQuarter);
        SpriteKey {
            hair: Hair::from_index(look.hair),
            hair_color: in_range(look.hair_color, pal.hairs.len()),
            skin: in_range(look.skin, pal.skins.len()),
            shirt: in_range(look.shirt, pal.shirts.len()),
            cap: look.cap,
            glasses: look.glasses,
            beard: look.beard,
            dress: wears_dress(look),
            heading,
            pose,
            blink: act.blink && face,
        }
    }

    /// The facing the picture is drawn in. Only the tests ask.
    #[cfg(test)]
    pub fn heading(&self) -> Heading {
        self.heading
    }
}

/// The colours of one character, with the reference's shades.
struct Colors {
    skin: Rgba,
    skin_d: Rgba,
    hair: Rgba,
    hair_l: Rgba,
    hair_d: Rgba,
    shirt: Rgba,
    shirt_l: Rgba,
    shirt_d: Rgba,
    pants: Rgba,
    pants_l: Rgba,
    pants_d: Rgba,
    blush: Rgba,
    mouth: Rgba,
    glasses: Rgba,
    beard: Rgba,
    beard_side: Rgba,
    bald_side: Rgba,
    cap: Rgba,
}

impl Colors {
    fn new(key: &SpriteKey, pal: &CharacterPalette) -> Colors {
        // `get` is `None` past the end and the first entry is the
        // fallback, so even a key made by hand never panics.
        let pick = |list: &[Rgba], i: u8| {
            list.get(usize::from(i))
                .or(list.first())
                .copied()
                .unwrap_or(INK)
        };
        let (skin, hair, shirt) = (
            pick(&pal.skins, key.skin),
            pick(&pal.hairs, key.hair_color),
            pick(&pal.shirts, key.shirt),
        );
        let pants = pal.pants;
        Colors {
            skin,
            skin_d: skin.shade(-0.15),
            hair,
            hair_l: hair.shade(0.25),
            hair_d: hair.shade(-0.22),
            shirt,
            shirt_l: shirt.shade(0.2),
            shirt_d: shirt.shade(-0.2),
            pants,
            pants_l: pants.shade(0.15),
            pants_d: pants.shade(-0.28),
            blush: skin.mix(BLUSH, 0.35),
            mouth: skin.shade(-0.38),
            glasses: pal.glasses,
            // The beard is the hair's colour, a little darker.
            beard: hair.shade(-0.1),
            // One tone darker on the ear side in three-quarter, so a light
            // beard joins the hair instead of reading as a cheek patch.
            beard_side: hair.shade(-0.3),
            // A bald head's side hair, blended towards the skin so it reads
            // as a thin ring of hair, not as ear cups.
            bald_side: hair.mix(skin, 0.4),
            // The cap matches the shirt, a shade darker.
            cap: shirt.shade(-0.1),
        }
    }
}

/// The picture being drawn, in the reference's coordinates (`p(x, y, ..)`
/// lands one pixel right and down, leaving room for the outline).
struct Body {
    px: Pixels,
}

impl Body {
    fn p(&mut self, x: i32, y: i32, w: i32, h: i32, c: Rgba) {
        self.px.rect(x, y, w, h, c);
    }
}

/// Draws the picture of `key`: `SPRITE_W` × `SPRITE_H`, transparent around
/// the character, with row `FOOT_ROW` on the feet point.
pub fn draw(key: &SpriteKey, pal: &CharacterPalette) -> Pixels {
    let c = Colors::new(key, pal);
    let (d, flip) = key.heading.drawing();
    let mut b = Body {
        px: Pixels::new(SPRITE_W, SPRITE_H, (1, 1)),
    };
    let pose = key.pose;
    let u = body_lift(pose);
    let (ty, hy) = (TY + u, HY + u);
    let side = d == Drawing::Side;
    let quarter = matches!(d, Drawing::FrontQuarter | Drawing::BackQuarter);

    if !pose.seated() {
        legs_of(&mut b, d, pose, &c);
    }
    torso(&mut b, key, d, ty, &c);
    if !side {
        for a in hanging_arms(d, pose) {
            arm(&mut b, a, ty, &c);
        }
    }
    if pose.seated() && d == Drawing::Front {
        // The lap and the shins, towards the viewer.
        let (pants, pants_l, pants_d) = (c.pants, c.pants_l, c.pants_d);
        b.p(8, ty + 8, 12, 3, pants);
        b.p(8, ty + 8, 12, 1, pants_l);
        b.p(13, ty + 9, 2, 2, pants_d);
        b.p(8, ty + 11, 5, 3, pants);
        b.p(15, ty + 11, 5, 3, pants);
        b.p(12, ty + 11, 1, 3, pants_d);
        b.p(19, ty + 11, 1, 3, pants_d);
        b.p(7, ty + 14, 6, 2, SHOE);
        b.p(15, ty + 14, 6, 2, SHOE);
    }
    head(&mut b, key, d, hy, &c);
    if side {
        for a in hanging_arms(d, pose) {
            arm(&mut b, a, ty, &c);
        }
    }
    match pose {
        Pose::Wave(f) | Pose::SitWave(f) if !quarter && !side => {
            // The raised arm: the upper sleeve stays on the shoulder, the
            // forearm and hand rock one pixel.
            let w = i32::from(f % 2);
            b.p(21, ty - 3, 3, 5, c.shirt);
            b.p(23, ty - 3, 1, 5, c.shirt_d);
            b.p(21 + w, ty - 6, 3, 3, c.shirt);
            b.p(21 + w, ty - 6, 3, 1, c.shirt_l);
            b.p(21 + w, ty - 8, 3, 2, c.skin);
        }
        Pose::Dance(f) => dance_arms(&mut b, f, ty, &c),
        _ => {}
    }

    outline(&mut b.px);
    if flip {
        mirror(&mut b.px);
    }
    b.px
}

/// The legs, standing or walking.
fn legs_of(b: &mut Body, d: Drawing, pose: Pose, c: &Colors) {
    let f = pose.walk_frame();
    if d == Drawing::Side {
        b.p(10, LY, 8, 2, c.pants);
        if matches!(f, Some(0 | 2)) {
            // One foot forward, one back; the far one in shadow.
            b.p(15, LY + 1, 5, 6, c.pants_d);
            b.p(15, LY + 7, 6, 2, SHOE.shade(-0.25));
            b.p(7, LY + 1, 5, 6, c.pants);
            b.p(7, LY + 1, 1, 6, c.pants_l);
            b.p(6, LY + 7, 6, 2, SHOE);
        } else {
            b.p(11, LY, 6, 7, c.pants);
            b.p(11, LY, 1, 7, c.pants_l);
            b.p(16, LY, 1, 7, c.pants_d);
            b.p(10, LY + 7, 7, 2, SHOE);
        }
        return;
    }
    let (mut near, mut far) = legs(pose);
    if d == Drawing::BackQuarter {
        std::mem::swap(&mut near, &mut far);
    }
    let quarter = matches!(d, Drawing::FrontQuarter | Drawing::BackQuarter);
    // Turned right, the shoes point a pixel that way.
    let so = i32::from(d == Drawing::FrontQuarter);
    // In a three-quarter view the far leg is one shade darker.
    let far_c = if quarter {
        c.pants.shade(-0.12)
    } else {
        c.pants
    };
    b.p(8, LY, 5, 7 + near, c.pants);
    b.p(8, LY, 1, 7 + near, c.pants_l);
    b.p(12, LY, 1, 7 + near, c.pants_d);
    b.p(7 + so, LY + 7 + near, 6, 2, SHOE);
    let fx = if quarter { 14 } else { 15 };
    b.p(fx, LY, 5, 7 + far, far_c);
    b.p(fx, LY, 1, 7 + far, if quarter { far_c } else { c.pants_l });
    b.p(fx + 4, LY, 1, 7 + far, c.pants_d);
    b.p(fx + so, LY + 7 + far, 6, 2, SHOE);
}

/// The torso, its belt, and a dress below it.
fn torso(b: &mut Body, key: &SpriteKey, d: Drawing, ty: i32, c: &Colors) {
    let (tx, tw) = if d == Drawing::Side { (9, 11) } else { (7, 14) };
    b.p(tx, ty, tw, 10, c.shirt);
    b.p(tx, ty, tw, 1, c.shirt_l);
    b.p(tx + tw - 1, ty, 1, 10, c.shirt_d);
    // Book ch. 6 (match on facing): each drawing has its own collar,
    // buttons or folds.
    match d {
        Drawing::Front => {
            b.p(12, ty, 4, 1, c.skin);
            b.p(13, ty + 1, 2, 1, c.skin);
            b.p(14, ty + 3, 1, 1, c.shirt_d);
            b.p(14, ty + 6, 1, 1, c.shirt_d);
        }
        Drawing::FrontQuarter => {
            b.p(18, ty + 1, 3, 9, c.shirt_d);
            let button = c.shirt.shade(-0.3);
            b.p(14, ty, 4, 1, c.skin);
            b.p(15, ty + 1, 2, 1, c.skin);
            b.p(16, ty + 3, 1, 1, button);
            b.p(16, ty + 6, 1, 1, button);
        }
        Drawing::BackQuarter => {
            b.p(18, ty + 1, 3, 9, c.shirt_d);
            b.p(10, ty + 2, 1, 6, c.shirt_d);
        }
        Drawing::Back => {
            b.p(9, ty + 2, 1, 6, c.shirt_d);
            b.p(18, ty + 2, 1, 6, c.shirt_d);
        }
        Drawing::Side => {}
    }
    b.p(tx, ty + 9, tw, 1, BELT);
    match d {
        Drawing::Front => b.p(13, ty + 9, 2, 1, BUCKLE),
        Drawing::FrontQuarter => b.p(15, ty + 9, 2, 1, BUCKLE),
        _ => {}
    }
    if key.dress && !key.pose.seated() {
        b.p(tx - 1, ty + 9, tw + 2, 4, c.shirt);
        b.p(tx - 1, ty + 12, tw + 2, 1, c.shirt_d);
    }
}

/// One hanging arm: sleeve, then hand, rigid.
fn arm(b: &mut Body, a: ArmPiece, ty: i32, c: &Colors) {
    let y = ty + a.dy;
    if a.far {
        // The far arm of a three-quarter view: 2 pixels wide, in shadow.
        b.p(a.x, y, a.w, a.sleeve, c.shirt_d);
        b.p(a.x, y, a.w, 1, c.shirt);
        b.p(a.x, y + a.sleeve, a.w, HAND, c.skin_d);
        return;
    }
    b.p(a.x, y, a.w, a.sleeve, c.shirt);
    b.p(a.x, y, a.w, 1, c.shirt_l);
    b.p(a.x + a.w - 1, y, 1, a.sleeve, c.shirt_d);
    b.p(a.x, y + a.sleeve, a.w, HAND, c.skin);
    b.p(a.x + a.w - 1, y + a.sleeve, 1, HAND, c.skin_d);
}

/// The dance's raised arms (maps sheet): the same rigid pieces on both
/// sides, a 4-pixel upper sleeve, a 3-pixel forearm and a 2-pixel hand,
/// 3 pixels wide. Frame 0 opens the left forearm 2 pixels, frame 2 the
/// right one, frames 1 and 3 both; the shoulder pixel follows the arm.
fn dance_arms(b: &mut Body, frame: u8, ty: i32, c: &Colors) {
    let (wide_left, wide_right) = match frame % 4 {
        0 => (true, false),
        2 => (false, true),
        _ => (true, true),
    };
    let left = if wide_left { -2 } else { 0 };
    b.p(6, ty, 1, 2, c.shirt);
    b.p(3, ty - 3, 3, 4, c.shirt);
    b.p(3, ty - 3, 1, 4, c.shirt_l);
    b.p(3 + left, ty - 6, 3, 3, c.shirt);
    b.p(3 + left, ty - 6, 3, 1, c.shirt_l);
    b.p(5 + left, ty - 6, 1, 3, c.shirt_d);
    b.p(3 + left, ty - 8, 3, 2, c.skin);
    b.p(5 + left, ty - 8, 1, 2, c.skin_d);
    let right = if wide_right { 2 } else { 0 };
    b.p(21, ty, 1, 2, c.shirt);
    b.p(22, ty - 3, 3, 4, c.shirt);
    b.p(24, ty - 3, 1, 4, c.shirt_d);
    b.p(22 + right, ty - 6, 3, 3, c.shirt);
    b.p(22 + right, ty - 6, 3, 1, c.shirt_l);
    b.p(24 + right, ty - 6, 1, 3, c.shirt_d);
    b.p(22 + right, ty - 8, 3, 2, c.skin);
    b.p(24 + right, ty - 8, 1, 2, c.skin_d);
}

/// Two dot eyes at columns `xs`, row `y`, each with a white highlight; in a
/// blink, one dark line each.
fn eyes(b: &mut Body, xs: &[i32], y: i32, blink: bool) {
    for &x in xs {
        if blink {
            b.p(x, y + 1, 2, 1, INK);
        } else {
            b.p(x, y, 2, 2, INK);
            b.p(x, y, 1, 1, Rgba::WHITE);
        }
    }
}

/// A pair of glasses: one 4 × 4 frame per eye, at columns `xs`.
fn lenses(b: &mut Body, xs: &[i32], y: i32, g: Rgba) {
    for &x in xs {
        b.p(x, y, 4, 1, g);
        b.p(x, y + 3, 4, 1, g);
        b.p(x, y, 1, 4, g);
        b.p(x + 3, y, 1, 4, g);
    }
}

/// The square head and everything on it, for each drawing.
fn head(b: &mut Body, key: &SpriteKey, d: Drawing, hy: i32, c: &Colors) {
    let hair = key.hair;
    let bald = hair == Hair::Bald;
    let long = hair == Hair::Long;
    let bun = hair == Hair::Bun;
    let (h, hl, hd) = (c.hair, c.hair_l, c.hair_d);
    let cap = key.cap.then_some(c.cap);
    let skin_lit = c.skin.shade(0.12);
    // Book ch. 6 (match on facing): five heads, one per drawing.
    match d {
        Drawing::FrontQuarter => {
            // Turning right: the face shifts right, the left side becomes
            // hair and an ear.
            b.p(5, hy, 18, 15, c.skin);
            b.p(21, hy, 2, 15, c.skin_d);
            b.p(6, hy + 14, 16, 1, c.skin_d);
            if bald {
                b.p(7, hy, 14, 1, skin_lit);
                b.p(4, hy + 5, 4, 3, c.bald_side);
            } else if cap.is_none() {
                b.p(4, hy - 3, 20, 6, h);
                b.p(6, hy - 4, 16, 1, h);
                b.p(7, hy - 3, 5, 1, hl);
                b.p(6, hy - 2, 2, 1, hl);
                const FRINGE: [i32; 12] = [3, 2, 2, 1, 2, 3, 2, 1, 1, 2, 3, 3];
                for (i, len) in (0..).zip(FRINGE) {
                    b.p(12 + i, hy + 3, 1, len, h);
                }
                let (sx, sw, sl) = if long { (3, 7, 17) } else { (4, 6, 7) };
                b.p(sx, hy + 3, sw, sl, h);
                b.p(sx, hy + 3, 1, sl, hd);
                b.p(22, hy + 3, 2, if long { 17 } else { 3 }, h);
                if bun {
                    b.p(6, hy - 7, 8, 5, h);
                    b.p(7, hy - 7, 3, 1, hl);
                }
            }
            if let Some(k) = cap {
                b.p(4, hy - 4, 20, 6, k);
                b.p(7, hy - 3, 6, 1, k.shade(0.25));
                b.p(8, hy + 2, 18, 2, k.shade(-0.28));
                b.p(4, hy + 2, 5, 6, h);
            }
            // The ear.
            b.p(9, hy + 6, 2, 3, c.skin_d);
            b.p(9, hy + 7, 1, 1, c.skin.shade(-0.3));
            b.p(12, hy + 9, 2, 1, c.blush);
            b.p(21, hy + 9, 1, 1, c.blush);
            eyes(b, &[13, 19], hy + 6, key.blink);
            b.p(18, hy + 8, 1, 1, c.skin.shade(-0.22));
            if key.beard {
                b.p(10, hy + 9, 13, 6, c.beard);
                b.p(10, hy + 9, 2, 6, c.beard_side);
                b.p(16, hy + 11, 4, 1, c.mouth);
            } else {
                b.p(17, hy + 10, 2, 1, c.mouth);
            }
            if key.glasses {
                lenses(b, &[12, 18], hy + 5, c.glasses);
                b.p(16, hy + 6, 2, 1, c.glasses);
                b.p(9, hy + 6, 3, 1, c.glasses);
            }
        }
        Drawing::BackQuarter => {
            // Turning right, seen from behind: only the ear and the cheek
            // show on the right.
            b.p(5, hy, 18, 15, c.skin);
            b.p(22, hy, 1, 15, c.skin_d);
            if bald {
                b.p(7, hy, 14, 2, skin_lit);
                b.p(4, hy + 5, 15, 3, c.bald_side);
            } else if cap.is_none() {
                let hlen = if long { 23 } else { 15 };
                let (sx, sw) = if long { (3, 19) } else { (4, 17) };
                b.p(sx, hy - 3, sw, hlen, h);
                b.p(4, hy - 3, 20, 6, h);
                b.p(6, hy - 4, 16, 1, h);
                b.p(21, hy + 3, 3, 3, h);
                b.p(21, hy + 12, 1, 2, c.skin.shade(-0.08));
                b.p(8, hy - 3, 6, 1, hl);
                b.p(7, hy - 2, 2, 1, hl);
                b.p(9, hy + 1, 1, hlen - 6, hd);
                b.p(14, hy, 1, hlen - 5, hd);
                if bun {
                    b.p(8, hy - 8, 8, 5, h);
                    b.p(9, hy - 8, 3, 1, hl);
                }
            }
            if let Some(k) = cap {
                b.p(4, hy - 4, 20, 7, k);
                b.p(7, hy - 3, 6, 1, k.shade(0.25));
                b.p(18, hy + 1, 8, 2, k.shade(-0.28));
                b.p(4, hy + 3, 15, 7, h);
            }
            b.p(21, hy + 6, 1, 3, c.skin_d);
            b.p(22, hy + 9, 1, 1, c.blush);
        }
        Drawing::Front => {
            b.p(5, hy, 18, 15, c.skin);
            b.p(22, hy, 1, 15, c.skin_d);
            b.p(6, hy + 14, 16, 1, c.skin_d);
            if bald {
                b.p(7, hy, 14, 1, skin_lit);
                b.p(4, hy + 5, 2, 3, c.bald_side);
                b.p(22, hy + 5, 2, 3, c.bald_side);
            } else if cap.is_none() {
                b.p(4, hy - 3, 20, 6, h);
                b.p(6, hy - 4, 16, 1, h);
                b.p(8, hy - 3, 5, 1, hl);
                b.p(7, hy - 2, 2, 1, hl);
                const FRINGE: [i32; 20] =
                    [3, 3, 2, 2, 3, 2, 1, 2, 2, 1, 1, 2, 2, 1, 2, 3, 2, 2, 3, 3];
                for (i, len) in (0..).zip(FRINGE) {
                    b.p(4 + i, hy + 3, 1, len, h);
                }
                let sl = if long { 17 } else { 6 };
                let sw = if long { 3 } else { 2 };
                b.p(if long { 3 } else { 4 }, hy + 3, sw, sl, h);
                b.p(22, hy + 3, sw, sl, h);
                b.p(if long { 24 } else { 23 }, hy + 3, 1, sl, hd);
                if bun {
                    b.p(10, hy - 8, 8, 5, h);
                    b.p(11, hy - 8, 3, 1, hl);
                    b.p(10, hy - 4, 8, 1, hd);
                }
            }
            if let Some(k) = cap {
                b.p(4, hy - 4, 20, 6, k);
                b.p(7, hy - 3, 6, 1, k.shade(0.25));
                b.p(3, hy + 2, 22, 2, k.shade(-0.28));
                b.p(4, hy + 4, 2, 4, h);
                b.p(22, hy + 4, 2, 4, h);
            }
            b.p(7, hy + 9, 2, 1, c.blush);
            b.p(19, hy + 9, 2, 1, c.blush);
            eyes(b, &[9, 17], hy + 6, key.blink);
            if key.beard {
                b.p(6, hy + 9, 16, 6, c.beard);
                b.p(5, hy + 7, 1, 5, c.beard);
                b.p(22, hy + 7, 1, 5, c.beard);
                b.p(12, hy + 11, 4, 1, c.mouth);
            } else {
                b.p(13, hy + 10, 2, 1, c.mouth);
            }
            if key.glasses {
                lenses(b, &[8, 16], hy + 5, c.glasses);
                b.p(12, hy + 6, 4, 1, c.glasses);
            }
        }
        Drawing::Back => {
            b.p(5, hy, 18, 15, c.skin);
            b.p(22, hy, 1, 15, c.skin_d);
            if bald {
                b.p(7, hy, 14, 2, skin_lit);
                b.p(4, hy + 5, 20, 3, c.bald_side);
            } else if cap.is_none() {
                let hlen = if long { 23 } else { 15 };
                b.p(
                    if long { 3 } else { 4 },
                    hy - 3,
                    if long { 22 } else { 20 },
                    hlen,
                    h,
                );
                b.p(6, hy - 4, 16, 1, h);
                b.p(8, hy - 3, 6, 1, hl);
                b.p(7, hy - 2, 2, 1, hl);
                b.p(10, hy + 1, 1, hlen - 6, hd);
                b.p(15, hy, 1, hlen - 5, hd);
                b.p(19, hy + 2, 1, hlen - 7, hd);
                if bun {
                    b.p(10, hy - 8, 8, 5, h);
                    b.p(11, hy - 8, 3, 1, hl);
                }
            }
            if let Some(k) = cap {
                b.p(4, hy - 4, 20, 8, k);
                b.p(7, hy - 3, 6, 1, k.shade(0.25));
                b.p(4, hy + 3, 20, 1, k.shade(-0.28));
                b.p(4, hy + 4, 20, 6, h);
            }
        }
        Drawing::Side => {
            // In profile, facing left.
            b.p(6, hy, 16, 15, c.skin);
            b.p(5, hy + 7, 1, 2, c.skin);
            b.p(21, hy, 1, 15, c.skin_d);
            b.p(7, hy + 14, 14, 1, c.skin_d);
            if bald {
                b.p(8, hy, 12, 1, skin_lit);
                b.p(15, hy + 5, 6, 3, c.bald_side);
            } else if cap.is_none() {
                b.p(5, hy - 3, 18, 6, h);
                b.p(7, hy - 4, 14, 1, h);
                b.p(8, hy - 3, 5, 1, hl);
                b.p(5, hy + 3, 4, 2, h);
                b.p(5, hy + 5, 2, 1, h);
                let bl = if long { 18 } else { 8 };
                b.p(14, hy + 3, 9, bl, h);
                b.p(22, hy + 3, 1, bl, hd);
                b.p(18, hy + 4, 1, bl - 2, hd);
                if bun {
                    b.p(16, hy - 6, 6, 5, h);
                    b.p(17, hy - 6, 2, 1, hl);
                }
            }
            if let Some(k) = cap {
                b.p(5, hy - 4, 18, 7, k);
                b.p(8, hy - 3, 5, 1, k.shade(0.25));
                b.p(1, hy + 2, 9, 2, k.shade(-0.28));
                b.p(14, hy + 3, 8, 5, h);
            }
            b.p(13, hy + 6, 2, 3, c.skin_d);
            if key.blink {
                b.p(8, hy + 7, 2, 1, INK);
            } else {
                b.p(8, hy + 6, 2, 2, INK);
                b.p(8, hy + 6, 1, 1, Rgba::WHITE);
            }
            b.p(10, hy + 9, 2, 1, c.blush);
            if key.beard {
                b.p(5, hy + 9, 10, 6, c.beard);
                b.p(6, hy + 11, 2, 1, c.mouth);
            } else {
                b.p(6, hy + 10, 2, 1, c.mouth);
            }
            if key.glasses {
                let g = c.glasses;
                b.p(7, hy + 5, 4, 1, g);
                b.p(7, hy + 8, 4, 1, g);
                b.p(7, hy + 5, 1, 4, g);
                b.p(10, hy + 5, 1, 4, g);
                b.p(11, hy + 6, 3, 1, g);
            }
        }
    }
}

/// The closed dark outline: every empty pixel next to a drawn one (left,
/// right, above or below) turns `INK`.
fn outline(px: &mut Pixels) {
    let before = px.clone();
    let on = |x: i32, y: i32| before.get_buf(x, y).a > 0;
    for y in 0..px.h {
        for x in 0..px.w {
            if !on(x, y) && (on(x - 1, y) || on(x + 1, y) || on(x, y - 1) || on(x, y + 1)) {
                px.set_buf(x, y, INK);
            }
        }
    }
}

/// Flips the picture left to right: a drawn facing becomes its mirror.
fn mirror(px: &mut Pixels) {
    let before = px.clone();
    for y in 0..px.h {
        for x in 0..px.w {
            px.set_buf(x, y, before.get_buf(px.w - 1 - x, y));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::render::palette::CHARACTERS;

    fn look(hair: u8) -> Look {
        Look {
            hair,
            hair_color: 1,
            skin: 2,
            shirt: 2,
            cap: false,
            glasses: false,
            beard: false,
        }
    }

    fn act(heading: Heading, pose: Pose) -> Act {
        Act {
            heading,
            pose,
            blink: false,
        }
    }

    fn picture(l: &Look, heading: Heading, pose: Pose) -> Pixels {
        draw(
            &SpriteKey::new(l, act(heading, pose), &CHARACTERS),
            &CHARACTERS,
        )
    }

    /// Each of the eight grid steps faces its own way; no step keeps the
    /// facing; only the signs count.
    #[test]
    fn facing_from_each_of_eight_steps() {
        use Heading::*;
        let steps = [
            ((0, 1), Front),
            ((1, 1), FrontRight),
            ((1, 0), Right),
            ((1, -1), BackRight),
            ((0, -1), Back),
            ((-1, -1), BackLeft),
            ((-1, 0), Left),
            ((-1, 1), FrontLeft),
        ];
        for from in Heading::ALL {
            for ((dx, dy), to) in steps {
                assert_eq!(from.after_step(dx, dy), to, "({dx}, {dy}) from {from:?}");
            }
            assert_eq!(from.after_step(0, 0), from, "no step keeps {from:?}");
        }
        assert_eq!(Front.after_step(5, -3), BackRight);
        // Each step's facing is different: all eight are used.
        let all: HashSet<Heading> = steps.iter().map(|&(_, h)| h).collect();
        assert_eq!(all.len(), 8);
        // Diagonal steps use the three-quarter drawings.
        for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
            let (d, _) = Heading::from_step(dx, dy).unwrap().drawing();
            assert!(matches!(d, Drawing::FrontQuarter | Drawing::BackQuarter));
        }
        // Seats read top-down.
        assert_eq!(Heading::from(SeatFacing::Sw), Front);
        assert_eq!(Heading::from(SeatFacing::Ne), Back);
    }

    /// Five drawings, three mirrors, and each mirror is its drawing flipped
    /// pixel for pixel.
    #[test]
    fn mirrored_facings_flip_drawn_ones() {
        let drawn: HashSet<_> = Heading::ALL
            .iter()
            .filter(|h| !h.drawing().1)
            .map(|h| format!("{:?}", h.drawing().0))
            .collect();
        assert_eq!(drawn.len(), 5, "five drawn facings");
        let pairs = [
            (Heading::Left, Heading::Right),
            (Heading::FrontRight, Heading::FrontLeft),
            (Heading::BackRight, Heading::BackLeft),
        ];
        let l = Look {
            glasses: true,
            beard: true,
            ..look(1)
        };
        for (a, b) in pairs {
            assert_eq!(a.drawing().0, b.drawing().0);
            assert!(!a.drawing().1 && b.drawing().1);
            for pose in [Pose::Stand, Pose::Walk(0), Pose::Walk(1), Pose::Walk(2)] {
                let (pa, pb) = (picture(&l, a, pose), picture(&l, b, pose));
                for y in 0..SPRITE_H {
                    for x in 0..SPRITE_W {
                        assert_eq!(
                            pa.get_buf(x, y),
                            pb.get_buf(SPRITE_W - 1 - x, y),
                            "{a:?}/{b:?} {pose:?} ({x}, {y})"
                        );
                    }
                }
            }
        }
    }

    /// Step, passing, the other step, passing, wrapping around; the legs
    /// swap on the steps and the arms swing opposite to them; every frame
    /// is its own picture, with no standing frame in the cycle.
    #[test]
    fn walk_frame_cycle() {
        let frames: Vec<Pose> = (0..8u8)
            .map(|n| pose_of(Some(n % WALK_FRAMES), false, None))
            .collect();
        assert_eq!(
            &frames[..4],
            &[Pose::Walk(0), Pose::Walk(1), Pose::Walk(2), Pose::Walk(3)]
        );
        assert_eq!(&frames[4..], &frames[..4]);
        assert!(!frames.contains(&Pose::Stand), "no standing frame");
        assert_eq!(legs(Pose::Walk(0)), (1, -1));
        assert_eq!(legs(Pose::Walk(2)), (-1, 1));
        assert_eq!(legs(Pose::Walk(1)), (0, 0));
        for f in 0..WALK_FRAMES {
            let (ln, lf) = legs(Pose::Walk(f));
            let (an, af) = arm_swing(Pose::Walk(f));
            assert_eq!((an, af), (-ln, -lf), "frame {f}: arms opposite to legs");
        }
        assert_eq!(legs(Pose::Stand), (0, 0), "feet together");
        // A walk wins over sitting and gestures.
        assert_eq!(
            pose_of(Some(6), true, Some((Gesture::Dance, 10.0))),
            Pose::Walk(2)
        );
        // The two steps differ from each other and from the passing
        // frames; the two passing frames are the same picture, as in the
        // reference (feet under the body, arms down, body up).
        for heading in Heading::ALL {
            let pic = |f| picture(&look(0), heading, Pose::Walk(f));
            assert_ne!(pic(0), pic(2), "{heading:?}: the steps swap legs");
            assert_ne!(pic(0), pic(1), "{heading:?}");
            assert_eq!(pic(1), pic(3), "{heading:?}: both passing frames");
            assert_ne!(pic(1), picture(&look(0), heading, Pose::Stand));
        }
    }

    /// The torso and head are one pixel higher on the passing frames than
    /// on the steps, and the feet stay on the ground row.
    #[test]
    fn body_higher_on_passing_frames() {
        assert_eq!(body_lift(Pose::Walk(1)), body_lift(Pose::Walk(0)) - 1);
        assert_eq!(body_lift(Pose::Walk(3)), body_lift(Pose::Walk(2)) - 1);
        assert_eq!(body_lift(Pose::Walk(0)), 0);
        assert_eq!(body_lift(Pose::Stand), 0);
        // Measured on the pictures: the top of the hair moves up one row,
        // the bottom row (the outline under the shoes) does not move.
        let rows = |p: &Pixels| {
            let filled: Vec<i32> = (0..SPRITE_H)
                .filter(|&y| (0..SPRITE_W).any(|x| p.get_buf(x, y).a > 0))
                .collect();
            (filled[0], *filled.last().unwrap())
        };
        for heading in Heading::ALL {
            let step = rows(&picture(&look(0), heading, Pose::Walk(0)));
            let pass = rows(&picture(&look(0), heading, Pose::Walk(1)));
            assert_eq!(pass.0, step.0 - 1, "{heading:?}: head one pixel higher");
            assert_eq!(pass.1, FOOT_ROW + 1, "{heading:?}: feet on the ground");
        }
    }

    /// Every hanging arm is a 7-pixel sleeve and a 2-pixel hand, in every
    /// walk frame and facing; the far arm of a three-quarter view is 2
    /// pixels wide.
    #[test]
    fn arms_same_length_every_frame() {
        let drawings = [
            Drawing::Front,
            Drawing::Back,
            Drawing::Side,
            Drawing::FrontQuarter,
            Drawing::BackQuarter,
        ];
        for d in drawings {
            for pose in [
                Pose::Stand,
                Pose::Walk(0),
                Pose::Walk(1),
                Pose::Walk(2),
                Pose::Walk(3),
                Pose::Wave(1),
            ] {
                let arms = hanging_arms(d, pose);
                assert!(!arms.is_empty(), "{d:?} {pose:?}");
                for a in &arms {
                    assert_eq!(a.len(), SLEEVE + HAND, "{d:?} {pose:?}");
                    assert!(a.dy.abs() <= 1, "rigid: the whole arm moves");
                }
                if matches!(d, Drawing::FrontQuarter | Drawing::BackQuarter) {
                    assert_eq!(arms.iter().filter(|a| a.far && a.w == 2).count(), 1);
                }
            }
        }
        assert!(hanging_arms(Drawing::Front, Pose::Dance(0)).is_empty());
    }

    /// Blinks come at random but never closer than `BLINK_MIN_MS` nor
    /// farther than `BLINK_MAX_MS` apart, last `BLINK_MS`, and differ from
    /// one character to the next.
    #[test]
    fn blink_interval_bounded() {
        let step = 5.0;
        let mut firsts = HashSet::new();
        for seed in [0, 1, 7, 42, 1234, u32::MAX] {
            let mut starts = Vec::new();
            let mut was = false;
            let mut t = 0.0;
            while t < 300_000.0 {
                let now = blinking(t, seed);
                if now && !was {
                    starts.push(t);
                }
                was = now;
                t += step;
            }
            assert!(starts.len() > 50, "seed {seed}");
            for w in starts.windows(2) {
                let gap = w[1] - w[0];
                assert!(
                    (BLINK_MIN_MS - step..=BLINK_MAX_MS + step).contains(&gap),
                    "seed {seed}: {gap} ms"
                );
            }
            let gaps: HashSet<i64> = starts.windows(2).map(|w| (w[1] - w[0]) as i64).collect();
            assert!(gaps.len() > 10, "random gaps");
            firsts.insert(starts[0] as i64);
        }
        assert!(firsts.len() > 3, "characters blink at different moments");
        // Shut eyes are another picture from the front, the same from the
        // back.
        let l = look(0);
        let key = |h, blink| {
            SpriteKey::new(
                &l,
                Act {
                    heading: h,
                    pose: Pose::Stand,
                    blink,
                },
                &CHARACTERS,
            )
        };
        assert_ne!(key(Heading::Front, true), key(Heading::Front, false));
        assert_ne!(key(Heading::Left, true), key(Heading::Left, false));
        assert_eq!(key(Heading::Back, true), key(Heading::Back, false));
    }

    /// A look from a bad server, every index out of range, draws as the
    /// defaults, with no panic; the last valid index of each list is kept.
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
        for heading in Heading::ALL {
            for pose in [Pose::Stand, Pose::Walk(250), Pose::Sit, Pose::Dance(9)] {
                let a = SpriteKey::new(&bad, act(heading, pose), &CHARACTERS);
                let b = SpriteKey::new(&default, act(heading, pose), &CHARACTERS);
                assert_eq!(a, b, "{heading:?} {pose:?}");
                assert_eq!(draw(&a, &CHARACTERS), draw(&b, &CHARACTERS));
            }
        }
        let last = Look {
            hair: Look::HAIR_STYLES - 1,
            hair_color: Look::HAIR_COLORS - 1,
            skin: Look::SKIN_TONES - 1,
            shirt: Look::SHIRT_COLORS - 1,
            ..bad
        };
        assert_ne!(
            SpriteKey::new(&last, Act::default(), &CHARACTERS),
            SpriteKey::new(&default, Act::default(), &CHARACTERS)
        );
    }

    /// The character is about 28 × 44 with its outline, inside its
    /// picture, the hair's top where `hair_top` says.
    #[test]
    fn sprite_size_and_hair_top() {
        for hair in 0..Look::HAIR_STYLES {
            for cap in [false, true] {
                let l = Look { cap, ..look(hair) };
                let p = picture(&l, Heading::Front, Pose::Stand);
                let painted = |x: i32, y: i32| {
                    let c = p.get_buf(x, y);
                    c.a > 0 && c != INK
                };
                let top = (0..SPRITE_H)
                    .find(|&y| (0..SPRITE_W).any(|x| painted(x, y)))
                    .unwrap();
                assert_eq!(top, hair_top(&l), "hair {hair} cap {cap}");
                let cols: Vec<i32> = (0..SPRITE_W)
                    .filter(|&x| (0..SPRITE_H).any(|y| p.get_buf(x, y).a > 0))
                    .collect();
                let w = cols.last().unwrap() - cols[0] + 1;
                assert!((20..=28).contains(&w), "width {w}");
            }
        }
    }

    /// Every pose and look draws, and the poses that only exist from the
    /// front and the back turn to the nearest of them.
    #[test]
    fn poses_and_looks_draw() {
        let l = look(2);
        let mut pics = HashSet::new();
        for pose in [
            Pose::Sit,
            Pose::SitWave(0),
            Pose::Wave(0),
            Pose::Wave(1),
            Pose::Dance(0),
            Pose::Dance(1),
            Pose::Dance(2),
        ] {
            for h in [Heading::Front, Heading::Back] {
                pics.insert(picture(&l, h, pose).data().to_vec());
            }
            let k = SpriteKey::new(&l, act(Heading::FrontRight, pose), &CHARACTERS);
            assert_eq!(k.heading(), Heading::Front);
            let k = SpriteKey::new(&l, act(Heading::BackLeft, pose), &CHARACTERS);
            assert_eq!(k.heading(), Heading::Back);
        }
        assert_eq!(pics.len(), 14);
        assert_eq!(
            pose_of(None, false, Some((Gesture::Wave, 170.0))),
            Pose::Wave(1)
        );
        assert_eq!(
            pose_of(None, true, Some((Gesture::Dance, 0.0))),
            Pose::Sit,
            "no dance seated"
        );
        assert!(wears_dress(&Look {
            shirt: 1,
            ..look(1)
        }));
        assert!(!wears_dress(&Look {
            shirt: 1,
            ..look(0)
        }));
    }

    /// Seated facing away, on each seat facing up in the maps (the plaza's
    /// benches, the study room's chairs), the top of the shirt shows above
    /// the seat, drawn in front of the sitter, for every hair (long hair
    /// covers the shoulders from behind), and the legs stay hidden.
    #[test]
    fn seated_back_shows_shoulders_above_backrest() {
        use super::super::objects;
        use lambdaria_shared::map::{Facing as F, STUDY_ROOM, maps, plaza};
        let room = maps().get(STUDY_ROOM).expect("the study room");
        // The sitter on the seat's tile, whose top-left is at (0, 0).
        let at = top_left((16, 29), Some(Heading::Back));
        let mut seats = 0;
        for map in [plaza(), room] {
            for o in map.objects() {
                if !o.seats.iter().any(|s| s.facing == F::Ne) {
                    continue;
                }
                seats += 1;
                let look = objects::Look::of(map, o);
                let seat = objects::render(&look, false).upper.expect("a seat");
                let (_, top, _, h) = seat.drawn_bounds().expect("drawn");
                assert!(
                    at.1 + FOOT_ROW < top + h,
                    "{}: the feet show below the seat",
                    o.kind
                );
                for l in [look_with(0), look_with(1), look_with(2), look_with(3)] {
                    let key = SpriteKey::new(&l, act(Heading::Back, Pose::Sit), &CHARACTERS);
                    let c = Colors::new(&key, &CHARACTERS);
                    let pic = draw(&key, &CHARACTERS);
                    // Book ch. 13 (iterators): the picture rows above the
                    // seat's top with a pixel of shirt in them.
                    let shirt_rows = (0..SPRITE_H)
                        .filter(|&row| at.1 + row < top)
                        .filter(|&row| {
                            (0..SPRITE_W).any(|x| {
                                let px = pic.get_buf(x, row);
                                px == c.shirt || px == c.shirt_l || px == c.shirt_d
                            })
                        })
                        .count();
                    assert!(
                        shirt_rows >= 3,
                        "{}, hair {}: {shirt_rows} rows of shirt above the seat",
                        o.kind,
                        l.hair
                    );
                }
            }
        }
        assert!(seats >= 4, "seats facing up: {seats}");
    }

    fn look_with(hair: u8) -> Look {
        Look {
            shirt: 3,
            ..look(hair)
        }
    }

    fn luma(c: Rgba) -> u32 {
        299 * u32::from(c.r) + 587 * u32::from(c.g) + 114 * u32::from(c.b)
    }

    fn distance(a: Rgba, b: Rgba) -> u32 {
        let d = |x: u8, y: u8| u32::from(x.abs_diff(y)).pow(2);
        d(a.r, b.r) + d(a.g, b.g) + d(a.b, b.b)
    }

    /// The columns of `pic` where `color` shows.
    fn columns_of(pic: &Pixels, color: Rgba) -> Vec<i32> {
        (0..SPRITE_W)
            .filter(|&x| (0..SPRITE_H).any(|y| pic.get_buf(x, y) == color))
            .collect()
    }

    /// In the three-quarter view the beard is one tone darker on the ear
    /// side, so a light beard joins the hair instead of reading as a patch
    /// on the cheek; for every hair colour, and mirrored on the other side.
    #[test]
    fn quarter_beard_darker_on_ear_side() {
        for hair_color in 0..Look::HAIR_COLORS {
            let l = Look {
                hair_color,
                skin: Look::SKIN_TONES - 1,
                beard: true,
                ..look(3)
            };
            let key = SpriteKey::new(&l, act(Heading::FrontRight, Pose::Stand), &CHARACTERS);
            let c = Colors::new(&key, &CHARACTERS);
            assert!(luma(c.beard_side) < luma(c.beard), "hair {hair_color}");
            let pic = draw(&key, &CHARACTERS);
            let side = columns_of(&pic, c.beard_side);
            let body = columns_of(&pic, c.beard);
            assert!(!side.is_empty() && !body.is_empty(), "hair {hair_color}");
            // The face turns right, so the ear is on the left.
            assert!(side.iter().max() < body.iter().min(), "hair {hair_color}");
            // Only the three-quarter view has it.
            let front = picture(&l, Heading::Front, Pose::Stand);
            assert!(columns_of(&front, c.beard_side).is_empty());
        }
    }

    /// A bald head's ring of side hair is shorter (three rows, not four)
    /// and blended towards the skin, so it reads as hair, not ear cups; no
    /// pixel of the full hair colour is left.
    #[test]
    fn bald_side_hair_short_and_near_skin() {
        // The side hair's rectangles before this change had 4 rows.
        let old = [
            (Heading::Front, 2 * 2 * 4),
            (Heading::FrontRight, 4 * 4),
            (Heading::Right, 6 * 4),
            (Heading::BackRight, 15 * 4),
            (Heading::Back, 20 * 4),
        ];
        for hair_color in 0..Look::HAIR_COLORS {
            let l = Look {
                hair_color,
                ..look(3)
            };
            for (heading, before) in old {
                let key = SpriteKey::new(&l, act(heading, Pose::Stand), &CHARACTERS);
                let c = Colors::new(&key, &CHARACTERS);
                assert!(distance(c.bald_side, c.skin) < distance(c.hair, c.skin));
                let pic = draw(&key, &CHARACTERS);
                let count = |color: Rgba| {
                    (0..SPRITE_H)
                        .flat_map(|y| (0..SPRITE_W).map(move |x| (x, y)))
                        .filter(|&(x, y)| pic.get_buf(x, y) == color)
                        .count()
                };
                assert_eq!(count(c.hair), 0, "{heading:?} hair {hair_color}");
                assert_eq!(
                    count(c.bald_side),
                    before * 3 / 4,
                    "{heading:?} hair {hair_color}"
                );
            }
        }
    }
}
