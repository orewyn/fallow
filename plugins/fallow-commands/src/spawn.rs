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
    ctx.set_world_spawn(handle, &format!("{x} {y} {z}"))?;
    Ok(text!("Set the world spawn point to {x}, {y}, {z}"))
}

/// `/spawnpoint`: makes `players` respawn at `at` in the world `world`, with or without a bed,
/// looking along `yaw`.
///
/// The yaw is turned into the range -180 to 180. A player keeps no pitch, so the answer says 0
/// ([orewyn#2125](https://github.com/orewyn/orewyn/issues/2125)).
///
/// # Errors
///
/// When there is no such world, a player is gone, the yaw is not finite, the block is outside
/// every world or a permission is missing.
pub fn set_spawn_point(
    ctx: &mut Ctx,
    players: &[PlayerHandle],
    world: &str,
    at: [i32; 3],
    yaw: f32,
) -> Result<Text, Error> {
    let [x, y, z] = at;
    let yaw = wrapped(yaw);
    let handle = ctx.world(world)?;
    for &player in players {
        let facing = Rotation { yaw, pitch: 0.0 };
        ctx.set_respawn_point(player, handle, BlockPos { x, y, z }, facing, true)?;
    }
    let who = match *players {
        [player] => ctx.player_name(player)?,
        _ => format!("{} players", players.len()),
    };
    Ok(text!(
        "Set spawn point to {x}, {y}, {z} [{yaw:?}, 0.0] in {world} for {who}"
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
