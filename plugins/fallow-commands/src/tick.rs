//! `/tick`, with vanilla's messages.

use core::time::Duration;

use orewyn::instance::Ticking;
use orewyn::prelude::*;

/// The time of one tick at `rate` ticks a second, in milliseconds.
fn millis_per_tick(rate: f32) -> f32 {
    1000.0 / rate
}

/// The average time of a tick, in milliseconds.
fn average_millis(ctx: &Ctx) -> f32 {
    ctx.tick_time().as_secs_f32() * 1000.0
}

/// How vanilla names the way the game runs.
fn status(ticking: &Ticking, average: f32) -> &'static str {
    if ticking.sprint_left > 0 {
        "The game is sprinting"
    } else if ticking.frozen {
        "The game is frozen"
    } else if average > millis_per_tick(ticking.rate) {
        "The game is running, but can't keep up with the target tick rate"
    } else {
        "The game is running normally"
    }
}

/// `/tick query`: the number that `execute store` reads, which is the rate, and
/// the lines of the answer.
///
/// # Errors
///
/// When the host refuses the call.
pub fn ask_tick(ctx: &mut Ctx) -> Result<(i32, Vec<Text>), Error> {
    let ticking = ctx.ticking()?;
    let average = average_millis(ctx);
    let rate = ticking.rate;
    let timing = if ticking.sprint_left > 0 {
        text!(
            "Target tick rate: {rate:.1} per second (ignored, reference only).\n\
             Average time per tick: {average:.1}ms"
        )
    } else {
        let target = millis_per_tick(rate);
        text!(
            "Target tick rate: {rate:.1} per second.\n\
             Average time per tick: {average:.1}ms (Target: {target:.1}ms)"
        )
    };
    let status = status(&ticking, average);
    Ok((whole(rate), [text!("{status}"), timing].into()))
}

/// The rate as a command result.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a rate is between 1 and 10000"
)]
fn whole(rate: f32) -> i32 {
    rate as i32
}

/// `/tick rate <rate>`: the command result and the answer.
///
/// # Errors
///
/// When the rate is out of range, or the host refuses the call.
pub fn set_tick_rate(ctx: &mut Ctx, rate: f32) -> Result<(i32, Text), Error> {
    ctx.set_tick_rate(rate)?;
    let said = text!("Set the target tick rate to {rate:.1} per second");
    Ok((whole(rate), said))
}

/// `/tick freeze` and `/tick unfreeze`. A freeze ends a step and a sprint.
///
/// # Errors
///
/// When the host refuses the call.
pub fn freeze_ticks(ctx: &mut Ctx, frozen: bool) -> Result<Text, Error> {
    // A sprint already runs the game, and leaves it afterwards as it was before,
    // as vanilla does. The SDK's unfreeze would end the sprint or that state.
    if frozen || ctx.ticking()?.sprint_left == 0 {
        ctx.set_frozen(frozen)?;
    }
    let status = if frozen {
        "The game is frozen"
    } else {
        "The game is running normally"
    };
    Ok(text!("{status}"))
}

/// The ticks of a time that a player typed; a tick is 50 ms.
pub(crate) fn ticks_of(time: Duration) -> Result<u32, Error> {
    match u32::try_from(time.as_millis() / 50) {
        Ok(0) => Err(Error::new("The tick count must not be less than 1")),
        ticks => Ok(ticks.unwrap_or(u32::MAX)),
    }
}

/// `/tick step [time]` of a frozen game; without a time it is one tick.
///
/// # Errors
///
/// When the game is not frozen, the time is under a tick, or the host refuses
/// the call.
pub fn step_game(ctx: &mut Ctx, time: Option<Duration>) -> Result<Text, Error> {
    let ticks = time.map_or(Ok(1), ticks_of)?;
    // A sprint runs a frozen game, so vanilla refuses a step during it.
    let ticking = ctx.ticking()?;
    if !ticking.frozen || ticking.sprint_left > 0 {
        let why = "Unable to step the game - the game must be frozen first";
        return Err(Error::new(why));
    }
    ctx.step_ticks(ticks)?;
    Ok(text!("Stepping {ticks} tick(s)"))
}

/// `/tick step stop`.
///
/// # Errors
///
/// When no step runs, or the host refuses the call.
pub fn stop_step(ctx: &mut Ctx) -> Result<Text, Error> {
    if ctx.ticking()?.step_left == 0 {
        return Err(Error::new("No tick step in progress"));
    }
    ctx.step_ticks(0)?;
    Ok(text!("Interrupted the current tick step"))
}
