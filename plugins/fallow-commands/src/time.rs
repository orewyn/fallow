//! `/seed` and `/time`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// The ticks of one day.
const DAY: u64 = 24_000;

/// The answer of `/seed` in the world `world`.
///
/// # Errors
///
/// When there is no such world.
pub fn ask_seed(ctx: &mut Ctx, world: &str) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    let seed = ctx.seed(handle)?;
    Ok(text!("Seed: [{seed}]"))
}

/// The time of day that a marker or a number of ticks stands for.
///
/// # Errors
///
/// When it is neither.
pub fn time_of(value: &str) -> Result<u64, Error> {
    Ok(match value {
        "day" => 1000,
        "noon" => 6000,
        "night" => 13_000,
        "midnight" => 18_000,
        ticks => ticks
            .parse::<u32>()
            .map(u64::from)
            .map_err(|_| Error::from(format!("Unknown time: {ticks}")))?,
    })
}

/// Refuses a world with no clock of its own, as vanilla does for the Nether.
fn clock(ctx: &mut Ctx, world: &str) -> Result<WorldHandle, Error> {
    let handle = ctx.world(world)?;
    let dimension = ctx.dimension(handle)?;
    if dimension == "minecraft:the_nether" {
        let why = format!("There is no default clock in dimension {dimension}");
        return Err(Error::from(why));
    }
    Ok(handle)
}

/// `/time set`.
///
/// # Errors
///
/// When the world has no clock.
pub fn set_time(ctx: &mut Ctx, world: &str, day: u64) -> Result<Text, Error> {
    let handle = clock(ctx, world)?;
    ctx.set_world_time(handle, day)?;
    Ok(text!("Set the time to {day}"))
}

/// `/time add`.
///
/// # Errors
///
/// When the world has no clock.
pub fn add_time(ctx: &mut Ctx, world: &str, ticks: u64) -> Result<Text, Error> {
    let handle = clock(ctx, world)?;
    let now = ctx.world_time(handle)?;
    set_time(ctx, world, now.saturating_add(ticks))
}

/// `/time query` of `daytime`, `gametime` or `day`, and its number.
///
/// # Errors
///
/// When there is no such world, or it has no clock and the time of day is asked.
pub fn ask_time(ctx: &mut Ctx, world: &str, what: &str) -> Result<(u64, Text), Error> {
    let value = if what == "gametime" {
        let handle = ctx.world(world)?;
        ctx.game_time(handle)?
    } else {
        let handle = clock(ctx, world)?;
        let day = ctx.world_time(handle)?;
        if what == "day" { day / DAY } else { day % DAY }
    };
    Ok((value, text!("The time is {value}")))
}
