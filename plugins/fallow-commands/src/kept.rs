//! The world that keeps what belongs to the instance and not to one world, such as the
//! boss bars. A plugin cannot ask which world is the default one.

use alloc::format;

use orewyn::prelude::*;

/// The world that the setting `world` names, else `orewyn:world`, and its handle.
/// `what` is what it keeps, for the error. The plugin needs `host:settings/read` and
/// `host:worlds/read`.
///
/// # Errors
///
/// When there is no such world.
pub fn kept_world(ctx: &mut Ctx, what: &str) -> Result<(String, WorldHandle), Error> {
    let name = ctx.setting("world");
    let name = name.unwrap_or_else(|| String::from("orewyn:world"));
    let world = ctx.world(&name).map_err(|_| {
        Error::from(format!(
            "{what} are kept on the world {name}, which is not there; set `world` in the \
             config.toml of the plugin"
        ))
    })?;
    Ok((name, world))
}
