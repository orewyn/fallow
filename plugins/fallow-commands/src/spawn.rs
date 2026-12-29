//! `/setworldspawn` and `/spawnpoint`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// `/setworldspawn <position>` in the world `world`.
///
/// # Errors
///
/// When there is no such world.
pub fn set_world_spawn(ctx: &mut Ctx, world: &str, at: [i32; 3]) -> Result<Text, Error> {
    let [x, y, z] = at;
    let handle = ctx.world(world)?;
    let look = Rotation::new(0.0, 0.0);
    ctx.set_world_spawn(handle, &format!("{x} {y} {z}"), look)?;
    Ok(text!("Set the world spawn point to {x}, {y}, {z}"))
}

/// `/spawnpoint`: makes `players` respawn at `at` in the world `world`, with or without a bed,
/// looking along `look`.
///
/// The yaw is turned into the range -180 to 180, and the pitch is held to -90 to 90.
///
/// # Errors
///
/// When there is no such world, a player is gone, the rotation is not finite, the block is outside
/// every world or a permission is missing.
pub fn set_spawn_point(
    ctx: &mut Ctx,
    players: &[PlayerHandle],
    world: &str,
    at: [i32; 3],
    look: Rotation,
) -> Result<Text, Error> {
    let [x, y, z] = at;
    let look = Rotation::new(wrapped(look.yaw), look.pitch.clamp(-90.0, 90.0));
    let Rotation { yaw, pitch } = look;
    let handle = ctx.world(world)?;
    for &player in players {
        ctx.set_respawn_point(player, handle, BlockPos { x, y, z }, look, true)?;
    }
    let who = match *players {
        [player] => ctx.player_name(player)?,
        _ => format!("{} players", players.len()),
    };
    Ok(text!(
        "Set spawn point to {x}, {y}, {z} [{yaw:?}, {pitch:?}] in {world} for {who}"
    ))
}

/// The same direction, from -180 up to 180 degrees.
fn wrapped(degrees: f32) -> f32 {
    let turned = degrees % 360.0;
    if turned >= 180.0 {
        turned - 360.0
    } else if turned < -180.0 {
        turned + 360.0
    } else {
        turned
    }
}
