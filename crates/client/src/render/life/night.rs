//! Day and night from the hour of the browser's local clock, and the
//! easing curves the fades use. No browser APIs: `scene.rs` reads the clock
//! and hands the hour in.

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

/// The strength of each night effect, `0.0..=1.0`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lights {
    /// The dark blue tint over the scene.
    pub tint: f64,
    /// The lamp halos.
    pub lamps: f64,
    /// The lit house windows.
    pub windows: f64,
}

impl Lights {
    pub fn at(hour: f64) -> Lights {
        let n = night_factor(hour);
        Lights {
            tint: n,
            lamps: n,
            windows: n,
        }
    }

    /// Whether any night effect shows at all; by day none is drawn.
    pub fn any(&self) -> bool {
        self.tint > 0.0 || self.lamps > 0.0 || self.windows > 0.0
    }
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
    fn night_factor_by_hour() {
        assert_eq!(night_factor(12.0), 0.0, "noon is full day");
        assert_eq!(night_factor(0.0), 1.0, "midnight is full night");
        assert_eq!(night_factor(15.0), 0.0);
        assert_eq!(night_factor(22.0), 1.0);
        assert_eq!(night_factor(3.0), 1.0);
        assert_eq!(night_factor(9.0), 0.0);
        // Both edges fade: strictly between day and night.
        for h in [18.75, 19.0, 19.25, 5.75, 6.0, 6.25] {
            let n = night_factor(h);
            assert!(n > 0.0 && n < 1.0, "{h}: {n}");
        }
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
    }

    #[test]
    fn lights_off_by_day_on_at_night() {
        let noon = Lights::at(12.0);
        assert!(!noon.any());
        assert_eq!((noon.lamps, noon.windows, noon.tint), (0.0, 0.0, 0.0));
        let night = Lights::at(22.0);
        assert!(night.any());
        assert_eq!((night.lamps, night.windows), (1.0, 1.0));
        assert!(night.tint > 0.0);
        // During dusk they come on softly.
        let dusk = Lights::at(19.0);
        assert!(dusk.lamps > 0.0 && dusk.lamps < 1.0);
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
