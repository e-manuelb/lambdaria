//! Characters drawn off the map: the portraits of the cards, and the pictures
//! of the appearance editor. The game draws them (`scene.rs`), and so does the
//! profile, a program with no scene (`profile.rs`).

use lambdaria_shared::protocol::Look;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use super::cache::Sprites;
use super::sprite::{self, Act, Pose, SpriteKey};
use crate::render::cache::{FramePaint, context};
use crate::render::palette::CharacterPalette;
use crate::ui::look_editor::Shot;

/// Draws a picture of the appearance editor into `canvas`, one canvas pixel
/// per character pixel: `styles/look.css` enlarges it by a whole number,
/// without smoothing.
// Book ch. 4 (references): the pictures made so far belong to the caller,
// who lends them; `&mut` because a new one is kept there.
pub fn draw_shot(
    canvas: &HtmlCanvasElement,
    shot: &Shot,
    sprites: &mut Sprites,
    palette: &CharacterPalette,
) {
    // A new size also clears what was drawn before.
    canvas.set_width(sprite::SPRITE_W.unsigned_abs());
    canvas.set_height(shot.height.unsigned_abs());
    let Some(ctx) = context(canvas) else {
        return;
    };
    let feet = sprite::FOOT_ROW - shot.top;
    if feet < shot.height {
        sprite::draw_shadow(&mut FramePaint::new(&ctx), (sprite::CENTER_X, feet));
    }
    let act = Act {
        heading: shot.heading,
        pose: shot.step.map_or(Pose::Stand, Pose::Walk),
        blink: false,
    };
    let key = SpriteKey::new(&shot.look, act, palette);
    draw_character(&ctx, key, sprites, (0.0, -f64::from(shot.top)));
}

/// Draws the character's picture at `x`, `y`.
pub fn draw_character(
    ctx: &CanvasRenderingContext2d,
    key: SpriteKey,
    sprites: &mut Sprites,
    (x, y): (f64, f64),
) {
    if let Some(sprite) = sprites.get(key) {
        let _ = ctx.draw_image_with_html_canvas_element(sprite, x, y);
    }
}
