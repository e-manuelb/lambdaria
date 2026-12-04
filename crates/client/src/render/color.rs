//! Colours and the two operations the Atlas tiles are built from: `shade`
//! (towards white or black) and `mix` (between two colours).

/// One colour with opacity, 0 to 255 per channel.
// Book ch. 4 (the `Copy` trait): `Copy` is fine here: four bytes are
// cheaper to copy than to borrow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const WHITE: Rgba = Rgba::hex(0xffffff);
    pub const BLACK: Rgba = Rgba::hex(0x000000);

    /// An opaque colour from `0xRRGGBB`, as written in the Atlas sources.
    pub const fn hex(rgb: u32) -> Rgba {
        Rgba {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
            a: 255,
        }
    }

    /// The same colour with opacity `a` (0 = invisible, 255 = opaque).
    pub const fn alpha(self, a: u8) -> Rgba {
        Rgba { a, ..self }
    }

    /// Moves each channel a fraction `t` of the way towards `other`. The
    /// opacity stays the one of `self`.
    pub fn mix(self, other: Rgba, t: f64) -> Rgba {
        // Book ch. 13 (closures): `step` captures `t` from the surrounding
        // function, so each call only passes the two channels.
        let step = |from: u8, to: u8| {
            let v = f64::from(from) + (f64::from(to) - f64::from(from)) * t;
            v.round().clamp(0.0, 255.0) as u8
        };
        Rgba {
            r: step(self.r, other.r),
            g: step(self.g, other.g),
            b: step(self.b, other.b),
            a: self.a,
        }
    }

    /// Lighter for `k > 0` (towards white), darker for `k < 0` (towards
    /// black). `k` is between -1 and 1.
    pub fn shade(self, k: f64) -> Rgba {
        if k >= 0.0 {
            self.mix(Rgba::WHITE, k)
        } else {
            self.mix(Rgba::BLACK, -k)
        }
    }

    /// Every channel multiplied by `f` (`0.78` is 78 % as bright), the
    /// opacity kept. The references call it `sh`: a face turned away from
    /// the light, or an outline, in the same hue.
    pub fn scale(self, f: f64) -> Rgba {
        let step = |v: u8| (f64::from(v) * f).round().clamp(0.0, 255.0) as u8;
        Rgba {
            r: step(self.r),
            g: step(self.g),
            b: step(self.b),
            a: self.a,
        }
    }

    /// How bright the colour looks, `0.0..=255.0` (the Rec. 601 weights).
    /// Only the tests compare it.
    #[cfg(test)]
    pub fn luma(self) -> f64 {
        0.299 * f64::from(self.r) + 0.587 * f64::from(self.g) + 0.114 * f64::from(self.b)
    }

    /// The colour as a CSS value for the canvas, without allocating:
    /// `#rrggbb` when opaque, `#rrggbbaa` otherwise. Cheap enough for every
    /// frame (see `cache::FramePaint`).
    pub fn css_hex(self) -> CssHex {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut bytes = [b'#'; 9];
        let digits = if self.a == 255 { 3 } else { 4 };
        let channels = [self.r, self.g, self.b, self.a];
        for (i, c) in channels.into_iter().take(digits).enumerate() {
            bytes[1 + 2 * i] = DIGITS[usize::from(c >> 4)];
            bytes[2 + 2 * i] = DIGITS[usize::from(c & 0x0f)];
        }
        CssHex {
            bytes,
            len: 1 + 2 * digits,
        }
    }

    /// The colour as a CSS value in a `String`: `#rrggbb` when opaque,
    /// `rgba(...)` otherwise. Only the favicon test writes colours this way;
    /// the game uses [`Rgba::css_hex`].
    #[cfg(test)]
    pub fn css(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            let a = f64::from(self.a) / 255.0;
            format!("rgba({},{},{},{a:.3})", self.r, self.g, self.b)
        }
    }
}

/// A CSS hex colour, `#rrggbb` or `#rrggbbaa`, kept in a small fixed array
/// instead of a `String`.
// Book ch. 8 (strings): a `String` lives on the heap and costs an
// allocation each time one is made. Nine bytes fit in an array on the stack,
// and `as_str` lends them out as a `&str`, which is all the canvas needs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CssHex {
    bytes: [u8; 9],
    len: usize,
}

impl CssHex {
    pub fn as_str(&self) -> &str {
        // A `&str` must be valid UTF-8. `#` and hex digits are ASCII, so
        // this never fails; the fallback only satisfies the type.
        std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("#000")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_splits_the_channels() {
        assert_eq!(
            Rgba::hex(0x5f9a4f),
            Rgba {
                r: 0x5f,
                g: 0x9a,
                b: 0x4f,
                a: 255
            }
        );
    }

    #[test]
    fn shade_matches_the_atlas() {
        // The M0 grass: Atlas's shade(#5f9a4f, -0.1) and shade(#5f9a4f, 0.12).
        let grass = Rgba::hex(0x5f9a4f);
        assert_eq!(grass.shade(-0.1), Rgba::hex(0x568b47));
        assert_eq!(grass.shade(0.12), Rgba::hex(0x72a664));
        assert_eq!(grass.shade(0.0), grass);
    }

    #[test]
    fn mix_ends_at_both_colours() {
        let a = Rgba::hex(0x102030);
        let b = Rgba::hex(0xf0e0d0);
        assert_eq!(a.mix(b, 0.0), a);
        assert_eq!(a.mix(b, 1.0), b);
    }

    #[test]
    fn css_is_hex_when_opaque_and_rgba_otherwise() {
        assert_eq!(Rgba::hex(0x1d1a24).css(), "#1d1a24");
        assert_eq!(Rgba::BLACK.alpha(51).css(), "rgba(0,0,0,0.200)");
    }

    #[test]
    fn css_hex_needs_no_string() {
        assert_eq!(Rgba::hex(0x1d1a24).css_hex().as_str(), "#1d1a24");
        assert_eq!(Rgba::hex(0x0a0b0c).css_hex().as_str(), "#0a0b0c");
        // 51 / 255 is the 0.2 of `css`, written as the byte 0x33.
        assert_eq!(Rgba::BLACK.alpha(51).css_hex().as_str(), "#00000033");
        assert_eq!(Rgba::WHITE.alpha(0).css_hex().as_str(), "#ffffff00");
    }
}
