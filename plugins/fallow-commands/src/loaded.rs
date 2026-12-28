//! Vanilla's answer to a position that is not loaded.

use orewyn::prelude::*;

pub(crate) fn not_loaded() -> Error {
    Error::new("That position is not loaded")
}

/// Whether the chunks of all the positions are loaded.
pub(crate) fn check_loaded(
    ctx: &mut Ctx,
    world: WorldHandle,
    positions: &[[i32; 3]],
) -> Result<(), Error> {
    if ctx.blocks(world, positions)?.contains(&None) {
        return Err(not_loaded());
    }
    Ok(())
}
