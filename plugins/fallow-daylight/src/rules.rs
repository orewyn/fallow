//! The day and the weather of worlds, as Orewyn runs them, with its timers of the weather.

use alloc::collections::BTreeMap;

use orewyn::chunks::ticks::TickRandom;
use orewyn::prelude::*;

/// Keeps the draws of the weather apart from other draws.
const SALT: u64 = 0x5EA7;

/// The day and the weather of the worlds that were added.
#[derive(Default)]
pub struct Daylight {
    /// Each with the part of a tick of day time that a slow or fast clock has collected.
    worlds: BTreeMap<String, f32>,
}

impl Daylight {
    /// Runs the day and the weather of a world from the next tick. A world of the Nether or
    /// the End has neither, so nothing runs for it.
    pub fn add(&mut self, world: &str) {
        self.worlds.insert(world.to_string(), 0.0);
    }

    /// Stops running a world.
    pub fn remove(&mut self, world: &str) {
        self.worlds.remove(world);
    }

    /// [`tick`](Self::tick) for `ticks` ticks of the world at once, for a plugin that slept.
    pub fn catch_up(&mut self, ctx: &mut Ctx, ticks: u64) {
        self.run(ctx, ticks);
    }

    /// One tick of the day and the weather, while the game rules `advance_time` and
    /// `advance_weather` hold. The day runs at the rate of the world's clock, and stands
    /// while the clock is paused.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        self.run(ctx, 1);
    }

    fn run(&mut self, ctx: &mut Ctx, ticks: u64) {
        for (index, (name, partial)) in (0_u64..).zip(&mut self.worlds) {
            let Ok(handle) = ctx.world(name) else {
                continue;
            };
            let mut random = TickRandom::new(&[SALT, index, ctx.tick()]);
            let done = run(ctx, handle, partial, &mut random, ticks);
            if let Err(e) = done {
                ctx.warn(format!("could not run the day of {name}: {e}"));
            }
        }
    }
}

fn run(
    ctx: &mut Ctx,
    handle: WorldHandle,
    partial: &mut f32,
    random: &mut TickRandom,
    ticks: u64,
) -> Result<(), Error> {
    let dimension = ctx.dimension(handle)?;
    if dimension == "minecraft:the_nether" || dimension == "minecraft:the_end" {
        return Ok(());
    }
    day(ctx, handle, partial, ticks)?;
    weather(ctx, handle, random, ticks)
}

fn day(ctx: &mut Ctx, world: WorldHandle, partial: &mut f32, ticks: u64) -> Result<(), Error> {
    if ctx.game_rule(world, "advance_time")? != "true" {
        return Ok(());
    }
    let clock = ctx.world_clock(world)?;
    let full: u64 = (0..ticks).map(|_| advance(partial, clock)).sum();
    if full > 0 {
        let now = ctx.world_time(world)?;
        ctx.set_world_time(world, now.saturating_add(full))?;
    }
    Ok(())
}

/// The whole ticks of day time that one tick of the world adds, and keeps the rest.
fn advance(partial: &mut f32, clock: WorldClock) -> u64 {
    if clock.paused {
        return 0;
    }
    *partial += clock.rate;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a rate is not negative, and the cast saturates"
    )]
    let full = *partial as u64;
    #[allow(
        clippy::cast_precision_loss,
        reason = "the whole ticks of one rate are small"
    )]
    let taken = full as f32;
    *partial -= taken;
    full
}

/// One tick of the weather timers, which are saved with the world, so a restart and
/// `/weather` keep their lengths.
fn weather(
    ctx: &mut Ctx,
    handle: WorldHandle,
    random: &mut TickRandom,
    ticks: u64,
) -> Result<(), Error> {
    if ctx.game_rule(handle, "advance_weather")? != "true" {
        return Ok(());
    }
    let before = ctx.weather_timers(handle)?;
    let mut timers = before;
    for _ in 0..ticks {
        timers.advance(random);
    }
    if timers != before {
        ctx.set_world_weather_timers(handle, timers)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The day time that `ticks` ticks of the world add.
    fn after(ticks: u64, rate: f32, paused: bool) -> u64 {
        let mut partial = 0.0;
        (0..ticks)
            .map(|_| advance(&mut partial, WorldClock { rate, paused }))
            .sum()
    }

    #[test]
    fn a_clock_sets_the_pace_of_the_day() {
        assert_eq!(after(60, 1.0, false), 60);
        assert_eq!(after(60, 4.0, false), 240);
        assert_eq!(after(60, 0.25, false), 15);
        assert_eq!(after(60, 1.0, true), 0);
    }
}
