//! `/worldborder`, with vanilla's messages.

use alloc::format;
use core::time::Duration;

use orewyn::chunks::border::{MAX_CENTER, MAX_SIZE};
use orewyn::prelude::*;

/// One change of the border of a world.
#[derive(Debug, Clone, Copy)]
pub enum BorderChange {
    /// `add <distance> [time]`.
    Add(f64, Duration),
    /// `set <distance> [time]`.
    Set(f64, Duration),
    /// `center <x> <z>`.
    Center([f64; 2]),
    /// `damage amount <damage>`.
    Damage(f64),
    /// `damage buffer <distance>`.
    Buffer(f64),
    /// `warning distance <blocks>`.
    WarningBlocks(u32),
    /// `warning time <time>`.
    WarningTime(Duration),
}

/// A duration in ticks of 50 ms.
fn ticks(time: Duration) -> u64 {
    u64::try_from(time.as_millis() / 50).unwrap_or(u64::MAX)
}

fn refused<T>(why: &str) -> Result<T, Error> {
    Err(Error::from(format!("Nothing changed. {why}")))
}

/// The answer of `/worldborder get` in the world `world`.
///
/// # Errors
///
/// When there is no such world.
pub fn ask_world_border(ctx: &mut Ctx, world: &str) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    let size = ctx.world_border(handle)?.size;
    Ok(text!(
        "The world border is currently {size:.0} block(s) wide"
    ))
}

#[allow(clippy::float_cmp, reason = "vanilla compares the sizes exactly")]
fn resize(ctx: &mut Ctx, world: WorldHandle, size: f64, ticks: u64) -> Result<Text, Error> {
    let now = ctx.world_border(world)?.size;
    if size == now {
        return refused("The world border is already that size");
    }
    if size < 1.0 {
        let why = String::from("World border cannot be smaller than 1 block wide");
        return Err(Error::from(why));
    }
    if size > MAX_SIZE {
        return Err(Error::from(format!(
            "World border cannot be bigger than {MAX_SIZE} blocks wide"
        )));
    }
    ctx.set_border_size(world, size, ticks)?;
    if ticks == 0 {
        return Ok(text!("Set the world border to {size:.1} block(s) wide"));
    }
    let verb = if size > now { "Growing" } else { "Shrinking" };
    let seconds = ticks / 20;
    Ok(text!(
        "{verb} the world border to {size:.1} block(s) wide over {seconds} second(s)"
    ))
}

#[allow(clippy::float_cmp, reason = "vanilla compares the centres exactly")]
fn center(ctx: &mut Ctx, world: WorldHandle, [x, z]: [f64; 2]) -> Result<Text, Error> {
    let at = Vec3::new(x, 0.0, z);
    if ctx.world_border(world)?.center == at {
        return refused("The world border is already centered there");
    }
    if x.abs() > MAX_CENTER || z.abs() > MAX_CENTER {
        return Err(Error::from(format!(
            "World border cannot be further out than {MAX_CENTER} blocks"
        )));
    }
    ctx.set_border_center(world, at)?;
    Ok(text!(
        "Set the center of the world border to {x:.2}, {z:.2}"
    ))
}

/// A setting of `damage`, which cannot be negative.
#[allow(clippy::float_cmp, reason = "vanilla compares the values exactly")]
fn harm(field: &mut f64, value: f64, same: &str) -> Result<(), Error> {
    if value < 0.0 {
        return Err(Error::from(format!(
            "Float must not be less than 0.0, found {value}"
        )));
    }
    if *field == value {
        return refused(same);
    }
    *field = value;
    Ok(())
}

fn warning(field: &mut u32, value: u32, same: &str) -> Result<(), Error> {
    if *field == value {
        return refused(same);
    }
    *field = value;
    Ok(())
}

/// The changes of `damage` and `warning`.
fn settings(ctx: &mut Ctx, world: WorldHandle, change: BorderChange) -> Result<Text, Error> {
    let mut border = ctx.world_border(world)?.harm;
    let said = match change {
        BorderChange::Damage(v) => {
            let same = "The world border damage is already that amount";
            harm(&mut border.damage_per_block, v, same)?;
            text!("Set the world border damage to {v:.2} per block each second")
        }
        BorderChange::Buffer(v) => {
            let same = "The world border damage buffer is already that distance";
            harm(&mut border.safe_zone, v, same)?;
            text!("Set the world border damage buffer to {v:.2} block(s)")
        }
        BorderChange::WarningBlocks(v) => {
            let same = "The world border warning is already that distance";
            warning(&mut border.warning_blocks, v, same)?;
            text!("Set the world border warning distance to {v} block(s)")
        }
        BorderChange::WarningTime(time) => {
            let same = "The world border warning is already that amount of time";
            let v = u32::try_from(ticks(time)).unwrap_or(u32::MAX);
            warning(&mut border.warning_ticks, v, same)?;
            let seconds = v / 20;
            text!("Set the world border warning time to {seconds} second(s)")
        }
        BorderChange::Add(..) | BorderChange::Set(..) | BorderChange::Center(_) => {
            return Err(Error::from(String::from("not a setting")));
        }
    };
    ctx.set_border_harm(world, border)?;
    Ok(said)
}

/// `/worldborder` that changes the border of the world `world`.
///
/// # Errors
///
/// When there is no such world, or the change does nothing or is out of bounds, with vanilla's
/// message.
pub fn change_world_border(
    ctx: &mut Ctx,
    world: &str,
    change: BorderChange,
) -> Result<Text, Error> {
    let handle = ctx.world(world)?;
    match change {
        BorderChange::Add(distance, time) => {
            // `add` goes on from a change under way.
            let now = ctx.world_border(handle)?;
            let length = now.ticks_left.saturating_add(ticks(time));
            resize(ctx, handle, now.size + distance, length)
        }
        BorderChange::Set(distance, time) => resize(ctx, handle, distance, ticks(time)),
        BorderChange::Center(at) => center(ctx, handle, at),
        other => settings(ctx, handle, other),
    }
}
