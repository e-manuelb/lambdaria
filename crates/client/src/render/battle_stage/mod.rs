//! The battle's stage (M4.6 Task 16A, ADR 053): the arena's back wall, a
//! brick floor in perspective, whoever is fought up on the right and one to
//! four players from behind down on the left. The boss battle, the group
//! battle and the code review duel share it, so it knows no rule, no text
//! and no message of the server: it is given a [`Scene`] and draws it.
//!
//! - `layout`: where everything stands, and the places the screens hang
//!   their plates, tags and balloon on. Pure.
//! - `moments`: what each moment of the fight shows at a given time. Pure.
//! - `room`: the wall and the floor, drawn into a pixel buffer. Pure.
//! - `painter`: the only part that touches the browser: puts the three
//!   together on a canvas.
//!
//! All sizes given and returned are CSS pixels; only the painter and
//! [`layout::Figure`] speak device pixels, so every figure keeps a whole
//! number of them per art pixel on any screen.

pub mod layout;
pub mod moments;
pub mod painter;
pub mod room;

use lambdaria_shared::content::BossId;
use lambdaria_shared::protocol::Look;

use super::boss::BossLook;
use moments::Moment;

/// Who stands on the far side, up on the right.
// Book ch. 6 (enums): it is a boss or a player, never both and never
// neither, and each variant carries just what drawing it needs. Every
// `match` below must handle the two.
#[derive(Debug, Clone, Copy)]
pub enum Far<'a> {
    Boss {
        id: &'a BossId,
        look: &'a BossLook,
    },
    /// The code review duel's rival. Only the tests and the debug sheet
    /// make one until that screen moves here; `expect` complains then, and
    /// this line leaves.
    #[cfg_attr(not(any(test, debug_assertions)), expect(dead_code))]
    Player(Look),
}

/// The players on the near side, left to right: always one to four.
// Book ch. 9 (types that validate): the field is private and `new` is the
// only way in, so no function here has to ask again how many there are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Near(Vec<Look>);

impl Near {
    /// The most players the near side holds (a group is two to four).
    pub const MOST: usize = 4;

    /// `None` for nobody or for more than four: the caller must decide what
    /// to show, instead of a stage that silently drops a player.
    pub fn new(looks: &[Look]) -> Option<Near> {
        (1..=Near::MOST)
            .contains(&looks.len())
            .then(|| Near(looks.to_vec()))
    }

    /// One player alone, which is always a right number of them.
    pub fn one(look: Look) -> Near {
        Near(vec![look])
    }

    pub fn looks(&self) -> &[Look] {
        &self.0
    }
}

/// The size of the stage and of the screen's pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// CSS pixels.
    pub w: f64,
    pub h: f64,
    /// Device pixels per CSS pixel.
    pub dpr: f64,
}

impl View {
    /// The longest side drawn, in CSS pixels, so a wrong size can never ask
    /// for gigabytes.
    const LONGEST: f64 = 8192.0;

    /// The same view with every number usable: a size that is not a number
    /// is 0, a pixel ratio that is not above 0 is 1.
    pub fn sane(self) -> View {
        // `clamp` alone would keep a NaN.
        let side = |v: f64| {
            if v.is_nan() {
                0.0
            } else {
                v.clamp(0.0, View::LONGEST)
            }
        };
        let usable = self.dpr.is_finite() && self.dpr > 0.0;
        View {
            w: side(self.w),
            h: side(self.h),
            dpr: if usable {
                self.dpr.clamp(0.25, 8.0)
            } else {
                1.0
            },
        }
    }

    /// The canvas's size in device pixels.
    pub fn device(self) -> (i32, i32) {
        let v = self.sane();
        let px = |css: f64| (css * v.dpr).round() as i32;
        (px(v.w), px(v.h))
    }
}

/// Everything the stage is told.
#[derive(Debug, Clone, Copy)]
pub struct Scene<'a> {
    pub view: View,
    pub night: bool,
    pub far: Far<'a>,
    pub near: &'a Near,
    /// Whose turn it is, from the left: who the blow flies at and who is
    /// hurt by a wrong answer. A number nobody stands at means nobody.
    pub target: usize,
    pub moment: Moment,
    /// When the moment began and what time it is, in milliseconds.
    pub since: f64,
    pub now: f64,
    /// Reduced motion: only the final state of the moment.
    pub still: bool,
}

#[cfg(test)]
mod tests;
