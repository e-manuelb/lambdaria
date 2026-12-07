//! A master's portrait (reference `m3-lessons-ide`, choice 6): the M1.6
//! character, drawn by the scene, in the colours of the master's
//! `npc_look`.
//!
//! The character pictures come from a fixed palette (spec 11), and a
//! `npc_look` names free CSS colours, so each colour is matched to the
//! nearest one of the palette: the same master always gets the same
//! figure, in the catalog and in the dialogue. Plain Rust, tested on the
//! host.

use lambdaria_shared::lesson::NpcLookView;
use lambdaria_shared::protocol::Look;

use crate::render::color::Rgba;
use crate::render::palette::CHARACTERS;

/// The character look of a master: `npc_look`'s colours matched to the
/// palette, and its hat, glasses, beard and hair style. Without a look
/// (an outline from before it carried one), the palette's first entries.
pub fn portrait_look(view: Option<&NpcLookView>) -> Look {
    let Some(view) = view else {
        return Look {
            hair: 0,
            hair_color: 0,
            skin: 0,
            shirt: 0,
            cap: false,
            glasses: false,
            beard: false,
        };
    };
    // `Look::hair`: 0 short, 1 long, 2 bun, 3 bald.
    let hair = match view.hair_style.as_deref() {
        Some("bald") => 3,
        Some("long") => 1,
        _ if view.bun == Some(true) => 2,
        _ => 0,
    };
    Look {
        hair,
        hair_color: nearest(view.hair.as_deref(), &CHARACTERS.hairs),
        skin: nearest(view.skin.as_deref(), &CHARACTERS.skins),
        shirt: nearest(view.shirt.as_deref(), &CHARACTERS.shirts),
        cap: view.hat.is_some(),
        glasses: view.glasses == Some(true),
        beard: view.beard == Some(true),
    }
}

/// The index of the colour of `list` closest to the CSS colour `css`, or
/// 0 when `css` is missing or not `#rrggbb`/`#rgb`.
fn nearest(css: Option<&str>, list: &[Rgba]) -> u8 {
    let Some(color) = css.and_then(parse_css) else {
        return 0;
    };
    let distance = |c: &Rgba| {
        let d = |a: u8, b: u8| (i32::from(a) - i32::from(b)).pow(2);
        d(c.r, color.r) + d(c.g, color.g) + d(c.b, color.b)
    };
    // Book ch. 13 (iterators): `enumerate` pairs each colour with its
    // index, and `min_by_key` keeps the pair with the smallest distance.
    list.iter()
        .enumerate()
        .min_by_key(|(_, c)| distance(c))
        .and_then(|(i, _)| u8::try_from(i).ok())
        .unwrap_or(0)
}

/// `#rrggbb` or `#rgb` as a colour.
fn parse_css(css: &str) -> Option<Rgba> {
    let hex = css.strip_prefix('#')?;
    let full = match hex.len() {
        6 => hex.to_string(),
        // `#abc` is `#aabbcc`.
        3 => hex.chars().flat_map(|c| [c, c]).collect(),
        _ => return None,
    };
    u32::from_str_radix(&full, 16).ok().map(Rgba::hex)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> NpcLookView {
        NpcLookView {
            skin: Some("#b97a52".to_string()),
            hair: Some("#3a2a20".to_string()),
            shirt: Some("#4f90e0".to_string()),
            pants: Some("#2c3a55".to_string()),
            hat: None,
            beard: Some(true),
            beard_color: None,
            glasses: Some(true),
            glasses_color: None,
            hair_style: None,
            bun: Some(true),
            dress: None,
        }
    }

    #[test]
    fn portrait_look_picks_nearest_palette_colors() {
        let l = portrait_look(Some(&look()));
        // #4f90e0 is next to the palette's blue shirt (#4f8fe0).
        assert_eq!(l.shirt, 1);
        // #3a2a20 is closest to the dark brown hair (#3b2416).
        assert_eq!(l.hair_color, 1);
        // #b97a52 sits between #c58c63 and #a8724c: the darker is nearer.
        assert_eq!(l.skin, 5);
        assert_eq!(l.hair, 2);
        assert!(l.beard && l.glasses && !l.cap);

        let mut bald = look();
        bald.hair_style = Some("bald".to_string());
        bald.hat = Some("#c8553d".to_string());
        bald.skin = Some("#fff".to_string());
        let l = portrait_look(Some(&bald));
        assert_eq!((l.hair, l.cap, l.skin), (3, true, 0));

        // No look, or colours that do not parse: the first entries.
        assert_eq!(portrait_look(None).shirt, 0);
        bald.shirt = Some("blue".to_string());
        assert_eq!(portrait_look(Some(&bald)).shirt, 0);
    }
}
