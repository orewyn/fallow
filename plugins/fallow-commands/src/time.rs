//! `/seed` and `/time`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

mod argument;
mod data;

use argument::{identifier, rate_text, ticks_of};

const OVERWORLD: &str = "minecraft:overworld";
const END: &str = "minecraft:the_end";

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

/// What `/time` does with a clock.
#[derive(Debug, Clone, Copy)]
pub enum TimeAction<'a> {
    /// `set`, with ticks such as `1000` or `1d`, or the ID of a time marker.
    Set(&'a str),
    /// `add`, with ticks that can be negative.
    Add(&'a str),
    /// `pause`.
    Pause,
    /// `resume`.
    Resume,
    /// `rate`.
    Rate(f32),
    /// `query time`.
    Query,
    /// `query <timeline>`.
    Timeline(&'a str),
    /// `query <timeline> repetition`.
    Repetitions(&'a str),
}

/// What `/time` answers.
#[derive(Debug)]
pub struct TimeAnswer {
    /// The result of the command.
    pub result: i32,
    /// The words of vanilla.
    pub said: Text,
}

impl TimeAnswer {
    /// Vanilla gives a number of ticks as its remainder of the largest `int`.
    fn new(ticks: u64, said: Text) -> Self {
        let result = i32::try_from(ticks % u64::from(i32::MAX.unsigned_abs())).unwrap_or(0);
        Self { result, said }
    }
}

/// `/time query gametime`.
///
/// # Errors
///
/// When there is no such world.
pub fn ask_game_time(ctx: &mut Ctx, world: &str) -> Result<TimeAnswer, Error> {
    let handle = ctx.world(world)?;
    let time = ctx.game_time(handle)?;
    let said = text!("The game time is {time} tick(s)");
    Ok(TimeAnswer::new(time, said))
}

/// The clock that the dimension of `world` runs on, if it has one.
fn default_clock(ctx: &mut Ctx, world: WorldHandle) -> Result<Option<String>, Error> {
    let dimension = ctx.dimension(world)?;
    data::default_clock(&dimension)
}

/// The clock that a command means, and a world that runs on it.
///
/// `ponytail:` the SDK lists no worlds, so a clock that the sender's world does not run on
/// is looked for in the default world and the world named as its dimension. Upgrade path:
/// a call that finds the worlds of a clock.
fn find_clock(
    ctx: &mut Ctx,
    world: &str,
    named: Option<&str>,
) -> Result<(String, WorldHandle), Error> {
    let here = ctx.world(world)?;
    let Some(clock) = named.map(identifier) else {
        let Some(clock) = default_clock(ctx, here)? else {
            let dimension = ctx.dimension(here)?;
            let why = format!("There is no default clock in dimension {dimension}");
            return Err(Error::from(why));
        };
        return Ok((clock, here));
    };
    let path = match clock.as_str() {
        OVERWORLD => "overworld",
        END => "the_end",
        _ => {
            let why = format!("Can't find element '{clock}' of type 'minecraft:world_clock'");
            return Err(Error::from(why));
        }
    };
    if default_clock(ctx, here)?.as_ref() == Some(&clock) {
        return Ok((clock, here));
    }
    let first = ctx.default_world()?;
    for name in [first.as_str(), path] {
        let Ok(handle) = ctx.world(name) else {
            continue;
        };
        if default_clock(ctx, handle)?.as_ref() == Some(&clock) {
            return Ok((clock, handle));
        }
    }
    Err(Error::from(format!("No world runs on clock {clock}")))
}

/// `/time`, on the clock `named` or else the one of the dimension of `world`.
///
/// # Errors
///
/// With vanilla's words, when there is no such clock, marker or timeline, or nothing would
/// change.
pub fn change_time(
    ctx: &mut Ctx,
    world: &str,
    named: Option<&str>,
    action: TimeAction<'_>,
) -> Result<TimeAnswer, Error> {
    let (clock, handle) = find_clock(ctx, world, named)?;
    let now = ctx.world_time(handle)?;
    match action {
        TimeAction::Set(value) => set(ctx, &clock, handle, value),
        TimeAction::Add(value) => {
            let ticks =
                ticks_of(value)?.ok_or_else(|| Error::from(String::from("Invalid unit")))?;
            let then = now.saturating_add_signed(ticks.into());
            ctx.set_world_time(handle, then)?;
            let said = text!("Set {clock} to {then} tick(s)");
            Ok(TimeAnswer::new(then, said))
        }
        TimeAction::Pause => pause(ctx, &clock, handle, true),
        TimeAction::Resume => pause(ctx, &clock, handle, false),
        TimeAction::Rate(rate) => set_rate(ctx, &clock, handle, rate),
        TimeAction::Query => {
            let said = text!("Clock {clock} is at {now} tick(s)");
            Ok(TimeAnswer::new(now, said))
        }
        TimeAction::Timeline(id) => {
            let (id, period) = data::period(id, &clock)?;
            let ticks = period.map_or(now, |p| now % p);
            let said = text!("Timeline {id} is at {ticks} tick(s)");
            Ok(TimeAnswer::new(ticks, said))
        }
        TimeAction::Repetitions(id) => {
            let (id, period) = data::period(id, &clock)?;
            let count = period.map_or(0, |p| now / p);
            let said = text!("Timeline {id} has passed {count} repetition(s)");
            Ok(TimeAnswer::new(count, said))
        }
    }
}

fn set(ctx: &mut Ctx, clock: &str, world: WorldHandle, value: &str) -> Result<TimeAnswer, Error> {
    let now = ctx.world_time(world)?;
    if let Some(ticks) = ticks_of(value)? {
        let Ok(then) = u64::try_from(ticks) else {
            let why = format!("The tick count must not be less than 0: found {ticks}");
            return Err(Error::from(why));
        };
        if then == now {
            let why = format!("Clock {clock} is already set to {then} tick(s)");
            return Err(Error::from(why));
        }
        ctx.set_world_time(world, then)?;
        let said = text!("Set {clock} to {then} tick(s)");
        return Ok(TimeAnswer::new(then, said));
    }
    let id = identifier(value);
    let Some(marker) = data::marker(&id, clock)? else {
        let why = format!("Time marker {id} does not exist for clock {clock}");
        return Err(Error::from(why));
    };
    let Some(then) = marker.next(now) else {
        let why = format!("Clock {clock} is already at time marker {id}");
        return Err(Error::from(why));
    };
    ctx.set_world_time(world, then)?;
    let said = text!("Set {clock} to time marker {id}");
    Ok(TimeAnswer::new(then, said))
}

fn pause(
    ctx: &mut Ctx,
    clock: &str,
    world: WorldHandle,
    paused: bool,
) -> Result<TimeAnswer, Error> {
    if ctx.world_clock(world)?.paused == paused {
        let state = if paused { "paused" } else { "running" };
        return Err(Error::from(format!("Clock {clock} is already {state}")));
    }
    ctx.set_world_clock_paused(world, paused)?;
    let verb = if paused { "Paused" } else { "Resumed" };
    Ok(TimeAnswer::new(1, text!("{verb} clock {clock}")))
}

fn set_rate(
    ctx: &mut Ctx,
    clock: &str,
    world: WorldHandle,
    rate: f32,
) -> Result<TimeAnswer, Error> {
    let shown = rate_text(rate);
    if ctx.world_clock(world)?.rate.to_bits() == rate.to_bits() {
        let why = format!("Clock {clock} is already advancing at {shown}x normal rate");
        return Err(Error::from(why));
    }
    ctx.set_world_clock_rate(world, rate)?;
    let said = text!("Clock {clock} will now advance at {shown}x normal rate");
    Ok(TimeAnswer::new(1, said))
}
