//! Day and night from the hour of the browser's local clock, and the
//! easing curves the fades use. No browser APIs: `scene.rs` reads the clock
//! and hands the hour in.

use crate::render::color::Rgba;

/// Night starts at 19:00 …
pub const DUSK_H: f64 = 19.0;
/// … and ends at 06:00.
pub const DAWN_H: f64 = 6.0;
/// How long each change takes, in hours, centred on the hour above: dusk
/// fades in from 18:30 to 19:30, dawn fades out from 05:30 to 06:30.
pub const FADE_H: f64 = 1.0;

/// The S-shaped ease from 0 to 1: slow at both ends, fastest in the middle.
/// Inputs outside `0..=1` are clamped.
pub fn smoothstep(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    // Book ch. 3 (floating-point arithmetic): `3t² - 2t³`, written as
    // `t * t * (3 - 2t)` to save a multiplication.
    t * t * (3.0 - 2.0 * t)
}

/// How strongly a particle shows at `age` (`0..=1` of its life): it fades
/// in over the first `rise` and out over the last `fall` fraction.
pub fn fade_in_out(age: f64, rise: f64, fall: f64) -> f64 {
    let inn = if rise > 0.0 { age / rise } else { 1.0 };
    let out = if fall > 0.0 { (1.0 - age) / fall } else { 1.0 };
    smoothstep(inn.min(out))
}

/// How much night it is at `hour` (fractional, `13.5` is 13:30): 0 in full
/// day, 1 in full night, and an eased value in between during the fades.
pub fn night_factor(hour: f64) -> f64 {
    // Book ch. 3 (floating-point arithmetic): `rem_euclid` keeps the hour in
    // `0..24` even for negative inputs, where `%` would keep the sign.
    let h = hour.rem_euclid(24.0);
    let half = FADE_H / 2.0;
    if h >= 12.0 {
        // The afternoon: rising towards night at dusk.
        smoothstep((h - (DUSK_H - half)) / FADE_H)
    } else {
        // The morning: falling away at dawn.
        1.0 - smoothstep((h - (DAWN_H - half)) / FADE_H)
    }
}

/// How strongly the night shade covers the scene at full night: the
/// reference's `rgba(14, 18, 48, 0.55)` (`iso-village.html`).
pub const SHADE_MAX: f64 = 0.55;
/// The night shade's colour, a deep blue-black.
pub const SHADE: Rgba = Rgba::hex(0x0e1230);
/// The cached panes light up (and the floor and pictures are drawn again)
/// once the night is this far in: on the hour, half way through the fade.
pub const LIT_FROM: f64 = 0.5;

/// The strength of each night effect.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
    /// How opaque the night shade laid over the scene is,
    /// `0.0..=SHADE_MAX`.
    pub shade: f64,
    /// The lamp halos, `0.0..=1.0`.
    pub lamps: f64,
    /// The halos of the lit windows, `0.0..=1.0`.
    pub windows: f64,
    /// Whether the window panes are drawn lit (in the cached pictures).
    pub lit: bool,
}

impl Lights {
    pub fn at(hour: f64) -> Lights {
        let n = night_factor(hour);
        Lights {
            shade: n * SHADE_MAX,
            lamps: n,
            windows: n,
            lit: n >= LIT_FROM,
        }
    }

    /// Whether any night effect shows at all; by day none is drawn.
    pub fn any(&self) -> bool {
        self.shade > 0.0 || self.lamps > 0.0 || self.windows > 0.0
    }
}

/// What the night shade makes of colour `c`: the shade laid over it, as
/// the canvas does with `source-over`. Laying a dark colour over (not
/// multiplying by a blue one) dims a cream wall to a warm grey instead of
/// turning it blue (board row 19). The canvas does this itself
/// (`scene.rs`); the tests use it to check the colours.
#[cfg(test)]
pub fn shaded(c: Rgba, lights: &Lights) -> Rgba {
    c.mix(SHADE, lights.shade)
}

/// The `hour=H` parameter of a URL query such as `?hour=22&x=1`, as long as
/// `H` is a whole hour `0..=23`.
pub fn parse_hour(query: &str) -> Option<f64> {
    // Book ch. 13 (iterators): `split` walks the `key=value` pairs and
    // `find_map` stops at the first one that is `hour=...`.
    let value = query
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("hour="))?;
    let hour: u8 = value.parse().ok()?;
    (hour < 24).then_some(f64::from(hour))
}

/// The forced hour for testing the night, from the page's query. Only debug
/// builds honour it; a release build always follows the clock.
pub fn hour_override(query: &str) -> Option<f64> {
    if cfg!(debug_assertions) {
        parse_hour(query)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_factor_curve() {
        assert_eq!(night_factor(12.0), 0.0, "noon is full day");
        assert_eq!(night_factor(0.0), 1.0, "midnight is full night");
        assert_eq!(night_factor(15.0), 0.0);
        assert_eq!(night_factor(22.0), 1.0);
        assert_eq!(night_factor(3.0), 1.0);
        assert_eq!(night_factor(9.0), 0.0);
        // Centred on the hour: the fade runs 18:30-19:30 and 05:30-06:30,
        // and is half way on the hour itself.
        assert_eq!(night_factor(18.5), 0.0);
        assert_eq!(night_factor(19.0), 0.5);
        assert_eq!(night_factor(19.5), 1.0);
        assert_eq!(night_factor(5.5), 1.0);
        assert_eq!(night_factor(6.0), 0.5);
        assert_eq!(night_factor(6.5), 0.0);
        assert!(night_factor(18.75) < night_factor(19.25), "dusk darkens");
        assert!(night_factor(5.75) > night_factor(6.25), "dawn brightens");
        // Continuous: one minute never jumps by more than a few percent,
        // all round the clock, including midnight and noon.
        let minute = 1.0 / 60.0;
        let mut h = 0.0;
        while h < 24.0 {
            let step = (night_factor(h + minute) - night_factor(h)).abs();
            assert!(step < 0.03, "jump of {step} at {h}");
            h += minute;
        }
        assert_eq!(night_factor(24.0), night_factor(0.0));
        // The night shade follows the same curve, up to its strongest.
        assert_eq!(Lights::at(12.0).shade, 0.0);
        assert_eq!(Lights::at(19.0).shade, SHADE_MAX / 2.0);
        assert_eq!(Lights::at(23.0).shade, SHADE_MAX);
    }

    #[test]
    fn lights_on_only_at_night() {
        for hour in [7.0, 12.0, 15.0, 18.0, 18.5, 6.5] {
            let day = Lights::at(hour);
            assert!(!day.any(), "{hour}");
            assert_eq!((day.lamps, day.windows, day.lit), (0.0, 0.0, false));
        }
        for hour in [20.0, 22.0, 0.0, 3.0, 5.0] {
            let night = Lights::at(hour);
            assert!(night.any(), "{hour}");
            assert_eq!((night.lamps, night.windows), (1.0, 1.0), "{hour}");
            assert!(night.lit, "{hour}");
        }
        // During dusk they come on softly; the cached panes light up half
        // way, when the windows' glow is at half strength.
        let dusk = Lights::at(18.9);
        assert!(dusk.lamps > 0.0 && dusk.lamps < 1.0);
        assert!(!dusk.lit);
        assert!(Lights::at(19.1).lit);
    }

    #[test]
    fn cream_walls_stay_warm_at_night() {
        // Board row 19: the old blue multiply turned the cream walls blue.
        // The shade is laid over the colours, so a light wall goes a dim
        // grey and never bluer than red by more than a hair.
        let cream = Rgba::hex(0xeadbc4);
        let dark = shaded(cream, &Lights::at(0.0));
        assert!(dark.luma() < cream.luma() * 0.6, "{dark:?}");
        assert!(i32::from(dark.b) - i32::from(dark.r) <= 6, "{dark:?}");
        assert_eq!(shaded(cream, &Lights::at(12.0)), cream, "untouched by day");
    }

    #[test]
    fn easing_ends_and_middle() {
        assert_eq!(smoothstep(0.0), 0.0);
        assert_eq!(smoothstep(1.0), 1.0);
        assert_eq!(smoothstep(0.5), 0.5);
        assert_eq!(smoothstep(-3.0), 0.0);
        assert_eq!(smoothstep(7.0), 1.0);
        assert!(smoothstep(0.25) < 0.25, "slow start");
        assert_eq!(fade_in_out(0.0, 0.2, 0.3), 0.0);
        assert_eq!(fade_in_out(0.5, 0.2, 0.3), 1.0);
        assert_eq!(fade_in_out(1.0, 0.2, 0.3), 0.0);
    }

    #[test]
    fn hour_parameter_parses() {
        assert_eq!(parse_hour("?hour=22"), Some(22.0));
        assert_eq!(parse_hour("?x=1&hour=0"), Some(0.0));
        assert_eq!(parse_hour("hour=7"), Some(7.0));
        assert_eq!(parse_hour("?hour=24"), None);
        assert_eq!(parse_hour("?hour=-1"), None);
        assert_eq!(parse_hour("?hour=night"), None);
        assert_eq!(parse_hour("?shour=3"), None);
        assert_eq!(parse_hour(""), None);
    }

    #[test]
    fn hour_override_only_in_debug() {
        let expected = if cfg!(debug_assertions) {
            Some(22.0)
        } else {
            None
        };
        assert_eq!(hour_override("?hour=22"), expected);
        assert_eq!(hour_override(""), None);
    }
}
