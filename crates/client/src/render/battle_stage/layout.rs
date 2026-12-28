//! Where everything on the battle's stage goes: the two sides, the oval
//! platforms, and the places of the life plates, the name tags, the balloon
//! and the "-1". The sizes and distances are the approved reference's
//! (duel camera, owner, 2026-12-22).
//!
//! The screens draw the plates, tags and balloon as HTML, so they ask for
//! the places here instead of repeating these numbers.

use super::{Far, Near, View};
use crate::chat_log::WIDE_PX;
use crate::render::boss::{self, BossLook, Frame, Pose};
use crate::render::topdown::sprite;

/// A rectangle in CSS pixels, which may fall between two of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Area {
    /// `w` wide and centred on `cx`.
    fn centred(cx: f64, y: f64, w: f64, h: f64) -> Area {
        let w = w.max(0.0);
        Area {
            x: cx - w / 2.0,
            y,
            w,
            h,
        }
    }

    pub fn right(&self) -> f64 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }

    /// Whether the two share any room.
    pub fn meets(&self, other: &Area) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

/// The rows of a boss's head that can be as high as the close button.
const CROWN_ROWS: usize = 32;
/// And those that can be as high as its own plate.
const SHOULDER_ROWS: i32 = 28;

/// The part of a picture its figure fills, in art pixels. `width` is the
/// whole picture's; the figure stands on row `feet`, around the middle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Body {
    pub width: i32,
    pub height: i32,
    pub feet: i32,
    pub left: i32,
    pub right: i32,
    pub top: i32,
    /// The right edge of its first row, of its first two, and so on: a head
    /// is narrower than the arms, so more fits beside it.
    pub crown: [i32; CROWN_ROWS],
    /// The left edge of its upper rows ([`SHOULDER_ROWS`]), for the same
    /// reason.
    pub shoulder: i32,
    /// The left edge, the right one and the first row of all its poses
    /// together: an arm thrown out or up, a heap on the ground.
    pub reach: i32,
    pub stretch: i32,
    pub peak: i32,
}

/// Every pose a boss has on the stage. `Pose::ALL` exists only in debug
/// builds; a test keeps the two the same.
pub(super) const POSES: [Pose; 5] = [
    Pose::Idle,
    Pose::Hit,
    Pose::Attack,
    Pose::Defeated,
    Pose::Victorious,
];

impl Body {
    /// Any player: the widest and tallest look (a test tries them all).
    pub const PLAYER: Body = Body {
        width: sprite::SPRITE_W,
        height: sprite::SPRITE_H,
        feet: sprite::FOOT_ROW,
        left: 1,
        right: 27,
        top: 1,
        crown: [27; CROWN_ROWS],
        shoulder: 1,
        reach: 1,
        stretch: 27,
        peak: 1,
    };

    /// A boss, measured on its resting frame, so it stands on the same spot
    /// in every pose.
    pub fn of_boss(look: &BossLook) -> Body {
        let pic = boss::standing(look, Frame::still(Pose::Idle, 0));
        // Book ch. 13 (`flat_map`): every frame of every pose, as one list.
        let every: Vec<(i32, i32)> = POSES
            .into_iter()
            .flat_map(|pose| (0..pose.frames()).map(move |n| Frame::still(pose, n)))
            .flat_map(|frame| solid(&boss::standing(look, frame)))
            .collect();
        let (reach, stretch, peak) = edges(&every);
        let filled = solid(&pic);
        let (left, right, top) = edges(&filled);
        // Book ch. 3 (arrays): `from_fn` asks for each element by its index.
        let crown = std::array::from_fn(|rows| {
            filled
                .iter()
                .filter(|(_, y)| *y <= top + rows as i32)
                .fold(0, |edge, (x, _)| edge.max(x + 1))
        });
        let shoulder = filled
            .iter()
            .filter(|(_, y)| *y < top + SHOULDER_ROWS)
            .fold(pic.w, |edge, &(x, _)| edge.min(x));
        Body {
            crown,
            shoulder,
            reach,
            stretch,
            peak,
            width: pic.w,
            height: pic.h,
            feet: boss::STANDING_FEET,
            left,
            right,
            top,
        }
    }

    pub fn of(far: &Far) -> Body {
        match far {
            Far::Boss { look, .. } => Body::of_boss(look),
            Far::Player(_) => Body::PLAYER,
        }
    }

    fn half(&self) -> i32 {
        self.width / 2
    }
}

/// The left edge, the right one and the first row of these pixels.
fn edges(filled: &[(i32, i32)]) -> (i32, i32, i32) {
    // Book ch. 13 (`fold`): one pass keeps the three edges seen so far.
    filled
        .iter()
        .fold((boss::SIZE, 0, boss::SIZE), |(l, r, t), &(x, y)| {
            (l.min(x), r.max(x + 1), t.min(y))
        })
}

/// Every pixel of `pic` its figure fills, as `(x, y)`.
fn solid(pic: &boss::Picture) -> Vec<(i32, i32)> {
    // Book ch. 4 (slices): one `[u8; 4]` per pixel; the fourth byte is the
    // opacity. The see-through shadow does not count as the figure.
    let (pixels, _) = pic.data().as_chunks::<4>();
    (0..)
        .zip(pixels)
        .filter(|(_, p)| p[3] > 128)
        .map(|(i, _): (i32, _)| (i % pic.w, i / pic.w))
        .collect()
}

/// One figure on the stage.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Figure {
    /// The picture's top-left corner and size in device pixels.
    pub left: i32,
    pub top: i32,
    pub w: i32,
    pub h: i32,
    /// Device pixels per art pixel, always whole.
    pub zoom: i32,
    /// Where the feet are, in CSS pixels.
    pub foot: (f64, f64),
    /// What the figure itself fills, in CSS pixels.
    pub body: Area,
    /// How far left any of its poses reaches, in CSS pixels.
    pub reach: f64,
}

/// An oval platform, in CSS pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oval {
    pub x: f64,
    pub y: f64,
    pub rx: f64,
    pub ry: f64,
}

/// Where the screens hang their HTML. Each is the most room the piece may
/// take: a tag shorter than its area is centred in it, a balloon starts at
/// its top right corner, beside whoever speaks.
///
/// The plates and the button are always there. Every other place is `None`
/// when the stage has no room for it that is free and wide enough to read
/// ([`Room`]). The screen then hangs nothing on the stage for that piece, and
/// says it in its panel if it is not said there yet: never a place of its own
/// making. The field says what the piece is.
#[derive(Debug, Clone, PartialEq)]
pub struct Places {
    /// The far side's life, top left; the near side's, bottom right; and
    /// the close button, top right.
    pub far_plate: Area,
    pub near_plate: Area,
    pub close: Area,
    /// One name tag per near player, in their order, always as many as they
    /// are. `None`: that player's name goes in the panel's list of who plays.
    pub tags: Vec<Option<Area>>,
    /// The other player's name. `None` for a boss, whose name is on its
    /// plate, and where it does not fit: a player's is on the plate too.
    pub far_tag: Option<Area>,
    /// `None` on phones ([`is_phone`]) and where fewer than
    /// [`BALLOON_LEAST`] pixels are left for it: the line is said in the
    /// panel.
    pub balloon: Option<Area>,
    /// The "-1" of the far side. `None`: its plate's bar alone tells it.
    pub far_damage: Option<Area>,
    /// The near side's lost health. On a phone it may be before the far
    /// side's lower part, the only room there is. `None`: the near
    /// plate's bar alone tells it.
    pub near_damage: Option<Area>,
}

/// The whole stage, laid out.
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    pub far: Figure,
    pub far_platform: Oval,
    /// Left to right, as in [`Near`].
    pub near: Vec<Figure>,
    pub near_platform: Oval,
    /// Where a blow at the target starts and ends, with the two points that
    /// bend it; `None` when nobody stands at the target.
    pub blow: Option<[(f64, f64); 4]>,
    pub places: Places,
}

/// The narrowest a balloon is still worth showing.
pub const BALLOON_LEAST: f64 = 180.0;

const TAG_H: f64 = 21.0;
/// How far over a near player's picture its tag starts.
const TAG_RISE: f64 = 25.0;
/// The narrowest a tag may get: three or four letters.
pub const LEAST_TAG: f64 = 36.0;
/// The room of the "your turn" arrow over a tag (the group battle's).
const ARROW_H: f64 = 13.0;
/// What stays free between a place and what is beside it.
const GAP: f64 = 2.0;

/// Under this height a wide stage is a phone held sideways. The computer's
/// plates and figures need more.
const SHORT_PX: f64 = 300.0;

/// Whether the stage has the phone's arrangement: small plates, no balloon.
/// It is so on a narrow stage and on a short one, so a screen asks here which
/// plates to show instead of looking at the window's width.
pub fn is_phone(view: View) -> bool {
    view.w < WIDE_PX || view.h < SHORT_PX
}

/// Whether the stage is so short that its plates must be too: a boss is
/// almost as tall as the stage, and its face has to be seen over the near
/// plate in every pose. The far plate then has room for two lines and the
/// near one for two short ones.
pub fn is_low(view: View) -> bool {
    view.h < SHORT_PX
}

/// What is taken on the stage. The places that can be left out are asked for
/// one by one, the most important first.
struct Room {
    view: View,
    taken: Vec<Area>,
}

impl Room {
    /// Takes `place` and gives it back, or `None` if it is narrower than
    /// `least`, leaves the stage or covers something.
    fn take(&mut self, place: Area, least: f64) -> Option<Area> {
        let inside = place.x >= 0.0
            && place.y >= 0.0
            && place.right() <= self.view.w
            && place.bottom() <= self.view.h;
        let free = inside && place.w >= least && !self.taken.iter().any(|t| t.meets(&place));
        // Book ch. 6 (`Option`): "no room" is a value the caller must look
        // at, not an odd rectangle it could draw by mistake.
        free.then(|| {
            self.taken.push(place);
            place
        })
    }
}

/// Device pixels per art pixel: the whole number nearest to `css` CSS
/// pixels, and at least 1. Half way between two, the smaller one, which
/// always fits.
pub fn whole_zoom(css: f64, dpr: f64) -> i32 {
    ((css * dpr - 0.5).ceil() as i32).max(1)
}

/// How many CSS pixels an art pixel should measure: the far figure's and
/// each near player's.
fn zooms(view: View, far: &Far, group: bool) -> (f64, f64) {
    let phone = is_phone(view);
    // Book ch. 6 (match): the other player is smaller than the near ones,
    // being further; a boss is drawn as big as the stage allows.
    let far = match far {
        Far::Player(_) => 2.0,
        Far::Boss { .. } if phone || view.h < 430.0 => 2.0,
        Far::Boss { .. } => 3.0,
    };
    let near = if phone && (group || view.h < 360.0) {
        2.0
    } else {
        3.0
    };
    (far, near)
}

/// Lays out the stage: `body` is the far side's ([`Body::of`]), `target`
/// the near player whose turn it is, from the left.
pub fn layout(view: View, far: &Far, body: Body, near: &Near, target: usize) -> Layout {
    let view = view.sane();
    let phone = is_phone(view);
    let count = near.looks().len();
    let (far_css, near_css) = zooms(view, far, count > 1);
    let far_zoom = whole_zoom(far_css, view.dpr);
    let near_zoom = whole_zoom(near_css, view.dpr);

    let (far_plate, near_plate, close) = plates(view, count > 1);
    let foot = far_foot(view, far, body, far_zoom, count > 1);
    let far_figure = stand(view, body, far_zoom, foot);
    let k = f64::from(far_zoom) / view.dpr;
    let half = f64::from((body.half() - body.left).max(body.right - body.half())) * k;
    let far_platform = Oval {
        x: foot.0,
        y: foot.1,
        rx: half + 12.0 * k,
        ry: 10.0 * k,
    };

    let plates = (far_plate, near_plate);
    let (feet, near_platform) = near_feet(view, count, target, near_zoom, far_figure.body, plates);
    // Book ch. 13 (iterators): one figure per pair of feet, in their order.
    let near_figures: Vec<Figure> = feet
        .iter()
        .map(|&foot| stand(view, Body::PLAYER, near_zoom, foot))
        .collect();

    let blow = near_figures
        .get(target)
        .map(|figure| blow_path(view, &far_figure, figure, &near_figures));

    let mut room = Room {
        view,
        taken: vec![far_plate, near_plate, close],
    };
    room.taken.extend(near_figures.iter().map(|f| f.body));
    // On a phone, lost health may be before the far side's lower part: a
    // group's rises from its plate, which is there, and beside somebody alone
    // there is no other room. It only keeps off the upper part.
    let whole = far_figure.body;
    let upper = Area {
        h: whole.h * 0.4,
        ..whole
    };
    let boss = matches!(far, Far::Boss { .. });
    let rises = phone && (boss || count > 1);
    room.taken.push(if rises { upper } else { whole });
    let lost = near_damage(view, &near_figures, near_plate);
    let near_damage = room.take(lost, 0.0);
    room.taken.push(whole);
    let mut far_damage = room.take(far_damage(view, far, &far_figure), 0.0);
    let far_tag = match far {
        Far::Boss { .. } => None,
        Far::Player(_) => {
            let tag = far_tag(view, &far_figure, far_plate, close);
            room.take(tag, LEAST_TAG)
        }
    };
    let tags: Vec<Option<Area>> = tags(view, &near_figures, &far_figure)
        .into_iter()
        .map(|tag| room.take(tag, LEAST_TAG))
        .collect();
    if boss && far_damage.is_none() {
        // A boss that fills a short stage: to its left, under its plate.
        let (w, h) = FAR_DAMAGE_PHONE;
        let left = Area {
            x: whole.x - GAP - w,
            y: far_plate.bottom() + GAP,
            w,
            h,
        };
        far_damage = room.take(left, 0.0);
    }
    let balloon = (!phone)
        .then(|| {
            // Book ch. 13 (iterators): the lost health and the tags as one list.
            let near = tags.iter().flatten().copied().chain([lost]);
            balloon(view, &far_figure, far_tag, near, count > 1)
        })
        .and_then(|area| room.take(area, BALLOON_LEAST));
    Layout {
        far: far_figure,
        far_platform,
        near: near_figures,
        near_platform,
        blow,
        places: Places {
            far_plate,
            near_plate,
            close,
            tags,
            far_tag,
            balloon,
            far_damage,
            near_damage,
        },
    }
}

/// The far side's life, the near side's life and the close button. The far
/// plate holds the same four lines for one player and for a group: 91 px on a
/// computer and 82 px on a phone, where alone it has some air.
fn plates(view: View, group: bool) -> (Area, Area, Area) {
    let (w, h) = (view.w, view.h);
    let area = |x: f64, y: f64, w: f64, h: f64| Area { x, y, w, h };
    if is_phone(view) {
        // Closer to the corners on a low stage, and lower themselves.
        let (edge, far_h, near_h, under) = match (is_low(view), group) {
            (true, _) => (2.0, 66.0, 50.0, 4.0),
            (false, true) => (6.0, 82.0, 58.0, 12.0),
            (false, false) => (6.0, 92.0, 66.0, 12.0),
        };
        let near_w = if group { 112.0 } else { 146.0 };
        (
            area(6.0, edge, far_plate_w(view), far_h),
            area(w - 6.0 - near_w, h - under - near_h, near_w, near_h),
            area(w - 44.0 - edge, edge, 44.0, 44.0),
        )
    } else {
        let near_h = if group { 50.0 } else { 72.0 };
        (
            area(10.0, 10.0, 320.0, 91.0),
            area(w - 280.0, h - 16.0 - near_h, 270.0, near_h),
            area(w - 52.0, 8.0, 44.0, 44.0),
        )
    }
}

/// How wide a phone's far plate is: a little less where the boss's head
/// stands between it and the close button.
fn far_plate_w(view: View) -> f64 {
    let part = if is_low(view) { 0.5 } else { 0.52 };
    (view.w * part).min(176.0)
}

/// Where the far side stands: about three quarters across, as far back as
/// its height allows.
fn far_foot(view: View, far: &Far, body: Body, zoom: i32, group: bool) -> (f64, f64) {
    let phone = is_phone(view);
    let k = f64::from(zoom) / view.dpr;
    let left = f64::from(body.half() - body.left) * k;
    let right = f64::from(body.right - body.half()) * k;
    let half = left.max(right);
    let tall = f64::from(body.feet - body.top) * k;
    let (_, near_plate, close) = plates(view, group);
    let boss = matches!(far, Far::Boss { .. });
    // How far right and up any pose goes, so none is cut by an edge.
    let stretch = f64::from(body.stretch - body.half()) * k;
    let whole = f64::from(body.feet - body.peak) * k;
    let y = if boss && is_low(view) {
        // Its feet just touch the near plate, so its face is clear of it even
        // when it lies on the ground.
        near_plate.y.min(54.0 + tall).max(whole)
    } else if phone {
        // The "-1" fits over its head, but it stays behind the near side,
        // even on the shortest stage.
        (view.h * 0.62)
            .max(54.0 + tall)
            .min(view.h - if group { 13.0 } else { 15.0 })
            .max(tall)
    } else {
        (view.h * 0.6).max(16.0 + tall).max(whole)
    };
    let x = match far {
        Far::Boss { .. } if phone => {
            // Four people and a boss share a phone's width: the boss goes as
            // far right as the "-1" over it can, beside the close button.
            let wanted = if group {
                (view.w - GAP - stretch).min(view.w - 50.0 - GAP - FAR_DAMAGE_PHONE.0 / 2.0)
            } else {
                (view.w * 0.73).min(view.w - 8.0 - half)
            };
            // Never behind its own plate, unless that pushes it out.
            let shoulder = f64::from(body.half() - body.shoulder) * k;
            let clear = 6.0 + far_plate_w(view) + GAP + shoulder;
            // Nor behind the close button, if its head is that high.
            let rows = ((close.bottom() - (y - tall)) / k).ceil() as usize;
            let high = rows > 0;
            let crown = body.crown[rows.clamp(1, CROWN_ROWS) - 1];
            let free = close.x - GAP - f64::from(crown - body.half()) * k;
            let wanted = if high { wanted.min(free) } else { wanted };
            // Held sideways, there is room to stand clear of the near plate.
            let wanted = if view.w >= WIDE_PX {
                wanted.min(near_plate.x - GAP - stretch)
            } else {
                wanted
            };
            let last = view.w - GAP - stretch;
            wanted.max(clear).min(last)
        }
        Far::Player(_) if phone => (view.w * 0.73).min(view.w - 8.0 - half),
        _ => (view.w * 0.72).min(view.w - 70.0 - half),
    };
    (x.round(), y.round())
}

/// A figure with its feet at `foot`, on whole device pixels.
fn stand(view: View, body: Body, zoom: i32, foot: (f64, f64)) -> Figure {
    let left = (foot.0 * view.dpr).round() as i32 - body.half() * zoom;
    let top = (foot.1 * view.dpr).round() as i32 - body.feet * zoom;
    // What the screens are told is measured on the pixels drawn.
    let css = |device: i32| f64::from(device) / view.dpr;
    Figure {
        left,
        top,
        w: body.width * zoom,
        h: body.height * zoom,
        zoom,
        foot,
        body: Area {
            x: css(left + body.left * zoom),
            y: css(top + body.top * zoom),
            w: css((body.right - body.left) * zoom),
            h: css((body.feet + 1 - body.top) * zoom),
        },
        reach: css(left + body.reach * zoom),
    }
}

/// Where the near players' feet go, and the platform under them.
fn near_feet(
    view: View,
    count: usize,
    target: usize,
    zoom: i32,
    far: Area,
    (far_plate, plate): (Area, Area),
) -> (Vec<(f64, f64)>, Oval) {
    let phone = is_phone(view);
    let (w, h) = (view.w, view.h);
    // An art pixel's size, and a player's picture's width, in CSS pixels.
    let art = f64::from(zoom) / view.dpr;
    let picture = f64::from(sprite::SPRITE_W * zoom) / view.dpr;
    let (platform_y, ry) = if phone {
        (h - 24.0, 22.0)
    } else {
        (h - 30.0, 34.0)
    };
    let platform = |x: f64, rx: f64| Oval {
        x,
        y: platform_y,
        rx,
        ry,
    };
    if count == 1 {
        let x = (w * if phone { 0.25 } else { 0.27 }).round();
        let y = h - if phone { 14.0 } else { 20.0 };
        return (vec![(x, y)], platform(x, picture * 1.6));
    }
    let gaps = (count - 1) as f64;
    let (space, centre) = if phone {
        // Apart enough not to stand on each other, where there is the room.
        let body = f64::from((Body::PLAYER.right - Body::PLAYER.left) * zoom) / view.dpr;
        let apart = ((w - 130.0) / 4.0).min(58.0).max(body + GAP);
        (apart, (w - 126.0) / 2.0)
    } else {
        (((w - 370.0) / 3.0).min(112.0), (w * 0.31).min(300.0))
    };
    // The first keeps inside the stage. The last keeps far enough from the
    // far side for a tag over its head, and off the plate: the group shifts
    // left first, and only then stands closer together. The limit of a narrow
    // phone: beside a boss, four people have no room for their whole width
    // under about 400 px (nor have three under 350 px). At 320 px they stand
    // about half a body apart, one before the other, every other one a step
    // back.
    let least_tag = if phone { LEAST_TAG / 2.0 } else { 40.0 };
    let from = f64::from(Body::PLAYER.width / 2) * picture / f64::from(sprite::SPRITE_W);
    let half = from / f64::from(Body::PLAYER.width / 2)
        * f64::from(Body::PLAYER.right - Body::PLAYER.width / 2);
    let off_plate = plate.x - GAP - half;
    let to = (far.x - GAP - least_tag).min(off_plate);
    // On a low stage the boss stands further left, so its whole figure shows.
    // There the last may stand before its feet, without a tag, so that the
    // others keep room for theirs between the heads.
    let to = if is_low(view) {
        let head = f64::from(Body::PLAYER.width / 2 - Body::PLAYER.left) * art;
        let named = (head + GAP + LEAST_TAG / 2.0).ceil();
        to.max((from + named * gaps).min(off_plate))
    } else {
        to
    };
    let space = space.min((to - from) / gaps).max(0.0);
    let first = (centre - space * gaps / 2.0)
        .min(to - space * gaps)
        .max(from);
    // How far back the tag over a head is still under the far plate.
    let deepest = h - f64::from(sprite::FOOT_ROW) * art - TAG_RISE - far_plate.bottom() - GAP;
    let feet = (0..count)
        .map(|i| {
            // Every other one stands a step back, counted from the one in
            // turn, who is always in front.
            let back = i.abs_diff(if target < count { target } else { 0 }) % 2 == 1;
            let up = match (phone, back) {
                (true, true) => 38.0,
                (true, false) => 12.0,
                // Less on a short stage, to keep under the far plate.
                (false, true) => (h * 0.12).min(44.0).min(deepest).max(16.0),
                (false, false) => 16.0,
            };
            ((first + space * i as f64).floor(), h - up)
        })
        .collect();
    let middle = first + space * gaps / 2.0;
    (feet, platform(middle, space * gaps / 2.0 + picture))
}

/// The top of the tag over a near player: over the picture's first row, so
/// over any hair, less the tag's gap.
fn tag_top(view: View, near: &Figure) -> f64 {
    f64::from(near.top) / view.dpr - TAG_RISE
}

/// The other player's name, over the head and as wide as the plate and the
/// close button beside it allow.
fn far_tag(view: View, far: &Figure, plate: Area, close: Area) -> Area {
    let widest: f64 = if is_phone(view) { 86.0 } else { 120.0 };
    let y = (far.body.y - TAG_H - 2.0).max(0.0);
    let x = far.foot.0;
    let mut half = (widest / 2.0).min(view.w - x);
    if y < plate.bottom() {
        half = half.min(x - GAP - plate.right());
    }
    if y < close.bottom() {
        half = half.min(close.x - GAP - x);
    }
    Area::centred(x, y, half * 2.0, TAG_H)
}

/// One name tag over each head: as wide as fits between the heads beside
/// it, the far side and the stage's edges.
fn tags(view: View, near: &[Figure], far: &Figure) -> Vec<Area> {
    let widest = if is_phone(view) { 112.0 } else { 214.0 };
    near.iter()
        .enumerate()
        .map(|(i, f)| {
            let top = tag_top(view, f);
            let tag = Area::centred(f.foot.0, top, widest, TAG_H);
            // The tag stays centred over the head, so half of it is the
            // distance to the nearest thing on either side.
            let edges = [f.foot.0 - GAP, view.w - GAP - f.foot.0];
            let mut half = edges.into_iter().fold(widest / 2.0, f64::min);
            for (j, other) in near.iter().enumerate() {
                if j == i {
                    continue;
                }
                // Two tags at about the same height share the way between
                // the two heads.
                if f64::from((other.top - f.top).abs()) / view.dpr < TAG_H {
                    let apart = (other.foot.0 - f.foot.0).abs();
                    half = half.min(apart / 2.0 - GAP);
                }
                if tag.y < other.body.bottom() && other.body.y < tag.bottom() {
                    let edge = if other.foot.0 < f.foot.0 {
                        f.foot.0 - other.body.right()
                    } else {
                        other.body.x - f.foot.0
                    };
                    half = half.min(edge - GAP);
                }
            }
            if tag.y < far.body.bottom() && far.body.y < tag.bottom() {
                // Clear of every pose. On a phone, where nothing would be left
                // of the tag, clear of the resting one: an arm thrown out
                // passes behind it.
                let least = if is_phone(view) { LEAST_TAG / 2.0 } else { 0.0 };
                let clear = (far.reach - GAP - f.foot.0).max(least);
                half = half.min(clear).min(far.body.x - GAP - f.foot.0);
            }
            Area::centred(f.foot.0, top, half * 2.0, TAG_H)
        })
        .collect()
}

const FAR_DAMAGE: (f64, f64) = (56.0, 43.0);
const FAR_DAMAGE_PHONE: (f64, f64) = (48.0, 35.0);
const NEAR_DAMAGE: (f64, f64) = (72.0, 43.0);
const NEAR_DAMAGE_PHONE: (f64, f64) = (58.0, 35.0);

/// The "-1": over the far side's head if there is room, else beside it. A
/// player has a name tag over the head, so it is always beside.
fn far_damage(view: View, far: &Far, figure: &Figure) -> Area {
    let (w, h) = if is_phone(view) {
        FAR_DAMAGE_PHONE
    } else {
        FAR_DAMAGE
    };
    let body = figure.body;
    let over = body.y - 4.0 - h;
    match far {
        Far::Boss { .. } if over >= 4.0 => Area::centred(figure.foot.0, over, w, h),
        _ => Area {
            x: body.right() + 6.0,
            // Under the close button.
            y: body.y.max(56.0),
            w,
            h,
        },
    }
}

/// The lost health: beside a lone player's head, or over a group's plate,
/// since they share one health.
fn near_damage(view: View, near: &[Figure], plate: Area) -> Area {
    let (w, h) = if is_phone(view) {
        NEAR_DAMAGE_PHONE
    } else {
        NEAR_DAMAGE
    };
    match near {
        // Book ch. 19 (slice patterns): exactly one player.
        [alone] => Area {
            x: alone.body.right() + GAP,
            y: alone.body.y + 4.0,
            w,
            h,
        },
        _ => Area::centred(plate.x + plate.w / 2.0, plate.y - h - 2.0, w, h),
    }
}

/// The far side's line, to its left, and to the right of all in `near` that
/// is as high as it. Computers only.
fn balloon(
    view: View,
    far: &Figure,
    far_tag: Option<Area>,
    near: impl Iterator<Item = Area>,
    group: bool,
) -> Area {
    const WIDEST: f64 = 280.0;
    // A name and two lines.
    const H: f64 = 80.0;
    // Not over the far player's tag, which is wider than the player.
    let beside = far_tag.map_or(f64::INFINITY, |tag| tag.x - 8.0);
    let right = (far.body.x - 24.0).min(beside);
    // In a group it starts beside the boss's plate, over every tag; alone,
    // under the plate, at the height of the far side's head.
    let (least_x, y) = if group {
        (344.0, 8.0)
    } else {
        let head = far.foot.1 - 70.0 * f64::from(far.zoom) / view.dpr;
        (10.0, head.min(view.h - H - 200.0).max(108.0))
    };
    let mut x = (right - WIDEST).max(least_x);
    for thing in near {
        if thing.y < y + H && y < thing.bottom() {
            x = x.max(thing.right() + 8.0);
        }
    }
    Area {
        x,
        y,
        w: (right - x).max(0.0),
        h: H,
    }
}

/// The way of the blow, as the four points of a curve: from the far side's
/// near edge to the target. Alone, a low arc to the player's side. In a
/// group, over every head and tag and then straight down on the one in
/// turn, so nobody else seems to be hit.
fn blow_path(view: View, far: &Figure, target: &Figure, near: &[Figure]) -> [(f64, f64); 4] {
    let phone = is_phone(view);
    let start = (far.body.x, far.body.y + far.body.h * 0.45);
    if near.len() == 1 {
        let body = target.body;
        let end = (body.right() + 8.0, body.y + body.h * 0.5);
        let over = ((start.0 + end.0) / 2.0, start.1.min(end.1) - 20.0);
        // The same curve bent by one point (`over`), written with two.
        let toward = |p: (f64, f64)| {
            let two_thirds = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
            (two_thirds(p.0, over.0), two_thirds(p.1, over.1))
        };
        return [start, toward(start), toward(end), end];
    }
    let end = (
        target.foot.0,
        tag_top(view, target) - ARROW_H - if phone { 5.0 } else { 8.0 },
    );
    let highest = near.iter().map(|f| tag_top(view, f)).fold(end.1, f64::min);
    let (lift, least) = if phone { (22.0, 8.0) } else { (56.0, 50.0) };
    let top = (highest - lift).max(least);
    let early = start.0 - (start.0 - end.0) * 0.3;
    [start, (early, top), (end.0, top), end]
}
