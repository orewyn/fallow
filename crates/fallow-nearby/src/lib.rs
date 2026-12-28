//! Where players are, from the query `players`.
//!
//! A plugin that uses it declares `[plugin.queries.players]` with
//! `read = ["host:player/position"]`, and takes `host:players/read`, `host:worlds/read`
//! and `host:display/write`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use orewyn::prelude::*;

/// Plays `sound` to the players who are near enough to hear it.
///
/// # Errors
///
/// When the host refuses the sound.
pub fn hear(ctx: &mut Ctx, world: WorldHandle, at: Vec3, sound: &Sound) -> Result<(), Error> {
    for player in near(ctx, world, at, 16.0) {
        ctx.play_sound(player, sound, at)?;
    }
    Ok(())
}

/// The players of `world` within `range` blocks of `at`.
fn near(ctx: &mut Ctx, world: WorldHandle, at: Vec3, range: f64) -> Vec<PlayerHandle> {
    let players: Vec<_> = ctx
        .query("players")
        .map(|q| q.players().collect())
        .unwrap_or_default();
    players
        .into_iter()
        .filter(|&player| {
            ctx.world_of(player) == Ok(world)
                && feet(ctx, player).is_some_and(|p| {
                    let off = p - at;
                    off.x * off.x + off.y * off.y + off.z * off.z <= range * range
                })
        })
        .collect()
}

/// Where the feet of `player` are.
#[must_use]
pub fn feet(ctx: &Ctx, player: PlayerHandle) -> Option<Vec3> {
    let query = ctx.query("players")?;
    // A position row is the world, then x, y and z from byte 8, then yaw and pitch.
    let rows = query.column::<[u8; 40]>("host:player/position");
    let (_, row) = query
        .players()
        .zip(rows.iter())
        .find(|(p, _)| *p == player)?;
    let axis = |i: usize| f64::from_le_bytes(core::array::from_fn(|b| row[8 + 8 * i + b]));
    Some(Vec3::new(axis(0), axis(1), axis(2)))
}
