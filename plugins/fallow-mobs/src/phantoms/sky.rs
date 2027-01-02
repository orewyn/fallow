//! How dim the sky is, which the contract does not tell.

use orewyn::prelude::Weather;

/// Whether the sky is dim enough: vanilla's sky light of the time of day and the weather, at
/// least 5 below full.
pub(super) fn dark(day_time: u64, weather: Weather) -> bool {
    /// The ticks of dusk and of dawn, between full light and that of the night.
    const DUSK: (u16, u16) = (11_867, 13_670);
    const DAWN: (u16, u16) = (22_330, 24_133);
    const NIGHT: f32 = 4.0;
    let mut at = u16::try_from(day_time % 24_000).unwrap_or(0);
    // Dawn ends 133 ticks into the next day.
    if at < 133 {
        at += 24_000;
    }
    let between = |(from, to): (u16, u16), a: f32, b: f32| {
        a + (b - a) * f32::from(at - from) / f32::from(to - from)
    };
    let level = match at {
        t if t < DUSK.0 => 15.0,
        t if t < DUSK.1 => between(DUSK, 15.0, NIGHT),
        t if t < DAWN.0 => NIGHT,
        _ => between(DAWN, NIGHT, 15.0),
    };
    let dims = match weather {
        Weather::Clear => 0.0,
        Weather::Rain => 0.312_5,
        _ => 0.527_343_75,
    };
    level + (NIGHT - level) * dims <= 10.0
}

#[cfg(test)]
mod tests {
    use super::{Weather, dark};

    #[test]
    fn the_sky_is_dark_at_night_and_in_a_thunderstorm() {
        assert!(!dark(6_000, Weather::Clear));
        assert!(!dark(12_600, Weather::Clear));
        assert!(dark(12_700, Weather::Clear));
        assert!(dark(23_300, Weather::Clear));
        assert!(!dark(23_400, Weather::Clear));
        assert!(!dark(6_000, Weather::Rain));
        assert!(dark(6_000, Weather::Thunder));
        assert!(!dark(24_000, Weather::Clear));
    }
}
