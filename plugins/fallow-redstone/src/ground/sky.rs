//! The sky as a daylight detector reads it: how much the hour and the weather dim the sky
//! light, and the angle of the sun.

use orewyn::prelude::*;

/// The `sun_angle` track of vanilla's `day` timeline: a turn from noon to noon, eased by this
/// cubic Bézier curve.
const SUN_EASE: [f32; 4] = [0.362, 0.241, 0.638, 0.759];
const NOON: u64 = 6_000;

/// The sky light level that rain and thunder pull towards, and how hard.
const WEATHER_LEVEL: f32 = 4.0;
const RAIN_ALPHA: f32 = 0.312_5;
const THUNDER_ALPHA: f32 = 0.527_343_75;

/// The sky light at `pos`, none where no chunk is loaded.
pub(super) fn light(ctx: &Ctx, world: WorldHandle, pos: BlockPos) -> Option<(u8, u8)> {
    let found = ctx.light(world, &[pos]).ok()?;
    found.first().copied().flatten().map(|l| (l.sky, l.block))
}

/// How much the sky light is dimmed: the `sky_light_level` track of the `day` timeline under
/// the weather.
// ponytail: rain and thunder dim at once and do not fade in. Upgrade path: Orewyn says how
// dark its sky is.
pub(super) fn darken(ctx: &Ctx, world: WorldHandle) -> u8 {
    const DUSK: (u64, u64) = (11_867, 13_670);
    const DAWN: (u64, u64) = (22_330, 24_133);
    const NIGHT: f32 = 4.0;
    let mut at = ctx.world_time(world).unwrap_or(0) % 24_000;
    if at < 133 {
        at += 24_000;
    }
    let between = |(from, to): (u64, u64), a: f32, b: f32| {
        let part = u16::try_from(at - from).map_or(0.0, f32::from);
        let whole = u16::try_from(to - from).map_or(1.0, f32::from);
        a + (b - a) * part / whole
    };
    let level = match at {
        t if t < DUSK.0 => 15.0,
        t if t < DUSK.1 => between(DUSK, 15.0, NIGHT),
        t if t < DAWN.0 => NIGHT,
        _ => between(DAWN, NIGHT, 15.0),
    };
    let weather = ctx.weather(world).unwrap_or(Weather::Clear);
    let alpha = match weather {
        Weather::Rain => RAIN_ALPHA,
        Weather::Thunder => THUNDER_ALPHA,
        _ => 0.0,
    };
    let level = level + (WEATHER_LEVEL - level) * alpha;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "vanilla's cast of a float from 0 to 11"
    )]
    let darken = (15.0 - level) as u8;
    darken
}

/// The angle of the sun in degrees, 0 at noon.
pub(super) fn sun_angle(ctx: &Ctx, world: WorldHandle) -> f32 {
    let day_time = ctx.world_time(world).unwrap_or(0);
    let since = (day_time % 24_000 + 24_000 - NOON) % 24_000;
    let along = u16::try_from(since).map_or(0.0, f32::from) / 24_000.0;
    let [x1, y1, x2, y2] = SUN_EASE;
    let at = |a: f32, b: f32, t: f32| {
        let rest = 1.0 - t;
        3.0 * rest * rest * t * a + 3.0 * rest * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = f32::midpoint(low, high);
        if at(x1, x2, mid) < along {
            low = mid;
        } else {
            high = mid;
        }
    }
    360.0 * at(y1, y2, low)
}
