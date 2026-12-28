//! `/weather`, with vanilla's messages and its lengths.

use core::time::Duration;

use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

use crate::tick::ticks_of;

/// Keeps the draws of the length apart from other draws.
const SALT: u64 = 0x57EA;

/// Ticks without rain.
const CLEAR: (i32, i32) = (12_000, 180_000);
/// Ticks of rain: how long it lasts.
const RAIN: (i32, i32) = (12_000, 24_000);
/// Ticks of thunder: how long it lasts.
const THUNDER: (i32, i32) = (3_600, 15_600);

/// The length that vanilla draws when a player names none.
fn drawn(ctx: &Ctx, weather: Weather) -> u32 {
    let (low, high) = match weather {
        Weather::Clear => CLEAR,
        Weather::Rain => RAIN,
        Weather::Thunder => THUNDER,
    };
    let mut random = TickRandom::new(&[SALT, ctx.tick()]);
    u32::try_from(random.next_between(low, high)).unwrap_or(0)
}

/// `/weather clear|rain|thunder [duration]` in the world `world`.
///
/// # Errors
///
/// When there is no such world, or the duration is under a tick.
pub fn set_weather(
    ctx: &mut Ctx,
    world: &str,
    to: Weather,
    duration: Option<Duration>,
) -> Result<Text, Error> {
    let length = match duration {
        Some(time) => ticks_of(time)?,
        None => drawn(ctx, to),
    };
    let handle = ctx.world(world)?;
    ctx.set_world_weather(handle, to, length)?;
    let message = match to {
        Weather::Clear => "Set the weather to clear",
        Weather::Rain => "Set the weather to rain",
        Weather::Thunder => "Set the weather to rain & thunder",
    };
    Ok(text!("{message}"))
}
