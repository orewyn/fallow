//! The day and the weather of worlds, as orewyn's `kernel/clock.rs` and `kernel/weather.rs` run
//! them. The timers of the weather are orewyn's own.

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
}

/// The day and the weather of the worlds that were added.
#[derive(Default)]
pub struct Daylight {
    worlds: BTreeMap<String, World>,
}

impl Daylight {
    /// Runs the day and the weather of a world from the next tick. The Nether and the End have
    /// neither.
    pub fn add(&mut self, world: &str) {
        // ponytail: known by their names. Upgrade path: the dimension of a world over the SDK.
        if !world.ends_with("_nether") && !world.ends_with("_the_end") {
            let new = World {
                timers: Timers::default(),
                told: None,
            };
            self.worlds.insert(world.to_string(), new);
        }
    }

    /// Stops running a world.
    pub fn remove(&mut self, world: &str) {
        self.worlds.remove(world);
    }

    /// One tick of the day and the weather, while the game rules `advance_time` and
    /// `advance_weather` hold.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for (index, (name, world)) in (0_u64..).zip(&mut self.worlds) {
            let Ok(handle) = ctx.world(name) else {
                continue;
            };
            let done = day(ctx, handle).and_then(|()| {
                let mut random = TickRandom::new(&[SALT, index, ctx.tick()]);
                weather(ctx, handle, world, &mut random)
            });
            if let Err(e) = done {
                ctx.warn(format!("could not run the day of {name}: {e}"));
            }
        }
    }
}

fn day(ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
    if ctx.game_rule(world, "advance_time")? != "true" {
        return Ok(());
    }
    // ponytail: a tick a tick, without the rate and the pause of `/time`. Upgrade path: the
    // clock over the SDK.
    let now = ctx.world_time(world)?;
    ctx.set_world_time(world, now.saturating_add(1))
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
