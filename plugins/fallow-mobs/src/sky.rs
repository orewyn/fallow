//! How dim the sky is, which the contract does not tell.

use orewyn::prelude::Weather;

#[cfg(any(not(feature = "library"), feature = "spawners"))]
/// Whether the sky is dim enough for phantoms: at least 5 below full.
pub(crate) fn dark(day_time: u64, weather: Weather) -> bool {
    level(day_time, weather) <= 10.0
}

/// The light from which a place counts as lit for a mob that the light calms: vanilla's
/// brightness of one half.
const BRIGHT: f32 = 12.0;

/// Whether a place with these stored light levels is lit now, as vanilla's raw brightness: the
/// sky light less what the time and the weather take of it, and the block light.
#[must_use]
pub fn lit(sky: u8, block: u8, day_time: u64, weather: Weather) -> bool {
    let darkened = f32::from(sky) - libm::floorf(15.0 - level(day_time, weather));
    darkened.max(f32::from(block)) >= BRIGHT
}

/// Vanilla's sky light of the time of day and the weather, from 4 to 15.
fn level(day_time: u64, weather: Weather) -> f32 {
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
    level + (NIGHT - level) * dims
}

#[cfg(test)]
mod tests {
    use super::{Weather, dark, lit};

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

    #[test]
    fn the_sky_lights_a_place_by_day_and_a_torch_by_night() {
        assert!(lit(15, 0, 6_000, Weather::Clear));
        assert!(!lit(15, 0, 18_000, Weather::Clear));
        assert!(lit(0, 12, 18_000, Weather::Clear));
        assert!(!lit(0, 11, 6_000, Weather::Clear));
    }
}
