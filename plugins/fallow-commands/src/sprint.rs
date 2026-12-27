//! `/tick sprint` and its report.

use core::time::Duration;

use orewyn::prelude::*;

use crate::tick::ticks_of;

/// What vanilla says when a sprint starts.
const SPRINTING: &str = "The game is sprinting";

/// Starts a sprint of `time`, also of a frozen game. Gives its ticks and
/// whether it takes the place of a sprint that runs.
///
/// # Errors
///
/// When the time is under a tick, or the host refuses the call.
pub fn sprint_game(ctx: &mut Ctx, time: Duration) -> Result<(u32, bool), Error> {
    let ticks = ticks_of(time)?;
    let replaced = ctx.ticking()?.sprint_left > 0;
    ctx.sprint_ticks(ticks)?;
    Ok((ticks, replaced))
}

/// What vanilla says after [`sprint_game`].
#[must_use]
pub fn sprint_said(replaced: bool) -> [Option<Text>; 2] {
    let stopped = replaced.then(|| text!("Interrupted the current tick sprint"));
    [stopped, Some(text!("{SPRINTING}"))]
}

/// `/tick sprint stop`.
///
/// # Errors
///
/// When no sprint runs, or the host refuses the call.
pub fn stop_sprint(ctx: &mut Ctx) -> Result<Text, Error> {
    if ctx.ticking()?.sprint_left == 0 {
        return Err(Error::new("No tick sprint in progress"));
    }
    ctx.sprint_ticks(0)?;
    Ok(text!("Interrupted the current tick sprint"))
}

/// What vanilla says when a sprint ends, from the average time of the last 100
/// ticks: a plugin has no clock to time the sprint itself.
#[must_use]
pub fn sprint_report(ctx: &Ctx) -> Text {
    let micros = ctx.tick_time().as_micros().max(1);
    let rate = 1_000_000 / micros;
    let millis = ctx.tick_time().as_secs_f64() * 1000.0;
    text!("Sprint completed with {rate} ticks per second, or {millis:.2} ms per tick")
}
