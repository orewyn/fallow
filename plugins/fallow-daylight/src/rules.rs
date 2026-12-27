//! The day and the weather of worlds, as orewyn runs them, with its timers of the weather.

use alloc::collections::BTreeMap;

use orewyn::chunks::ticks::TickRandom;
use orewyn::chunks::weather::Weather as Timers;
use orewyn::prelude::*;

/// Keeps the draws of the weather apart from other draws.
const SALT: u64 = 0x5EA7;

/// The weather of one world.
struct World {
    timers: Timers,
    /// The weather that was last asked for, to see one that somebody else set.
    told: Option<Weather>,
    /// The part of a tick of day time that a slow or fast clock has collected.
    partial: f32,
}

/// The day and the weather of the worlds that were added.
#[derive(Default)]
pub struct Daylight {
    worlds: BTreeMap<String, World>,
}

impl Daylight {
    /// Runs the day and the weather of a world from the next tick. A world of the Nether or
    /// the End has neither, so nothing runs for it.
    pub fn add(&mut self, world: &str) {
        let new = World {
            timers: Timers::default(),
            told: None,
            partial: 0.0,
        };
        self.worlds.insert(world.to_string(), new);
    }

    /// Stops running a world.
    pub fn remove(&mut self, world: &str) {
        self.worlds.remove(world);
    }

    /// One tick of the day and the weather, while the game rules `advance_time` and
    /// `advance_weather` hold. The day runs at the rate of the world's clock, and stands
    /// while the clock is paused.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for (index, (name, world)) in (0_u64..).zip(&mut self.worlds) {
            let Ok(handle) = ctx.world(name) else {
                continue;
            };
            let mut random = TickRandom::new(&[SALT, index, ctx.tick()]);
            let done = run(ctx, handle, world, &mut random);
            if let Err(e) = done {
                ctx.warn(format!("could not run the day of {name}: {e}"));
            }
        }
    }
}

fn run(
    ctx: &mut Ctx,
    handle: WorldHandle,
    world: &mut World,
    random: &mut TickRandom,
) -> Result<(), Error> {
    let dimension = ctx.dimension(handle)?;
    if dimension == "minecraft:the_nether" || dimension == "minecraft:the_end" {
        return Ok(());
    }
    day(ctx, handle, &mut world.partial)?;
    weather(ctx, handle, world, random)
}

fn day(ctx: &mut Ctx, world: WorldHandle, partial: &mut f32) -> Result<(), Error> {
    if ctx.game_rule(world, "advance_time")? != "true" {
        return Ok(());
    }
    let full = advance(partial, ctx.world_clock(world)?);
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

fn weather(
    ctx: &mut Ctx,
    handle: WorldHandle,
    world: &mut World,
    random: &mut TickRandom,
) -> Result<(), Error> {
    if ctx.game_rule(handle, "advance_weather")? != "true" {
        return Ok(());
    }
    let now = ctx.weather(handle)?;
    if world.told != Some(now) {
        // ponytail: the timers are not saved and `/weather` gives no duration, so a new one is
        // drawn.
        world.timers = Timers {
            raining: now != Weather::Clear,
            thundering: now == Weather::Thunder,
            ..Timers::default()
        };
        world.told = Some(now);
    }
    world.timers.advance(random);
    let next = match (world.timers.raining, world.timers.thundering) {
        (true, true) => Weather::Thunder,
        (true, false) => Weather::Rain,
        (false, _) => Weather::Clear,
    };
    if next != now {
        ctx.set_world_weather(handle, next, 0)?;
        world.told = Some(next);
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
