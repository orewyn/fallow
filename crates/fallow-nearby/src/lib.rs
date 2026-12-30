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
    hear_but(ctx, world, at, sound, None)
}

/// Plays `sound` as [`hear`] does, but not to `except`, whose client played it already.
///
/// # Errors
///
/// When the host refuses the sound.
pub fn hear_but(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: Vec3,
    sound: &Sound,
    except: Option<PlayerHandle>,
) -> Result<(), Error> {
    for player in near(ctx, world, at, 16.0) {
        if Some(player) == except {
            continue;
        }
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

/// Where the feet of each player are.
#[must_use]
pub fn positions(ctx: &Ctx) -> Vec<(PlayerHandle, [f64; 3])> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    let rows = query.column::<[u8; 40]>("host:player/position");
    query.players().zip(rows.iter().map(place)).collect()
}

/// Where the feet of `player` are.
#[must_use]
pub fn feet(ctx: &Ctx, player: PlayerHandle) -> Option<Vec3> {
    let query = ctx.query("players")?;
    let rows = query.column::<[u8; 40]>("host:player/position");
    let (_, row) = query
        .players()
        .zip(rows.iter())
        .find(|(p, _)| *p == player)?;
    let [x, y, z] = place(row);
    Some(Vec3::new(x, y, z))
}

/// How far from the eyes Orewyn lets a hand reach a block.
const REACH: f64 = 6.0;
// ponytail: those of a standing player. Upgrade path: the pose in the position row.
const EYES: f64 = 1.62;

/// Whether the block at `at` is in reach of the player's eyes.
#[must_use]
pub fn reaches(ctx: &Ctx, player: PlayerHandle, at: BlockPos) -> bool {
    let Some(feet) = feet(ctx, player) else {
        return false;
    };
    let off = |eye: f64, low: i32| {
        let low = f64::from(low);
        (low - eye).max(eye - low - 1.0).max(0.0)
    };
    let (dx, dy, dz) = (
        off(feet.x, at.x),
        off(feet.y + EYES, at.y),
        off(feet.z, at.z),
    );
    dx * dx + dy * dy + dz * dz <= REACH * REACH
}

/// x, y and z of a position row: the world, then the three from byte 8, then yaw and pitch.
fn place(row: [u8; 40]) -> [f64; 3] {
    [0, 1, 2].map(|i| f64::from_le_bytes(core::array::from_fn(|b| row[8 + 8 * i + b])))
}
