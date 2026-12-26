//! `/setworldspawn`, with vanilla's messages.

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
