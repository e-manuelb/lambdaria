//! Colours and the two operations the Atlas tiles are built from: `shade`
//! (towards white or black) and `mix` (between two colours).

/// One colour with opacity, 0 to 255 per channel.
// Book ch. 5 (structs): `Copy` is fine here: four bytes are cheaper to copy
// than to borrow.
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

    /// The colour as a CSS value for the canvas: `#rrggbb` when opaque,
    /// `rgba(...)` otherwise.
    pub fn css(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            let a = f64::from(self.a) / 255.0;
            format!("rgba({},{},{},{a:.3})", self.r, self.g, self.b)
        }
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
}
