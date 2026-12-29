//! Filling the containers of a world before anyone uses them.

use orewyn::nbt;
use orewyn::prelude::*;

/// Fills the container at `at`, and the other half of a double chest, from the
/// loot table that its block entity still names, as vanilla does when a player
/// opens it. Returns whether the block at `at` named one: `false` for a block
/// without a table, such as a chest that was filled before, and for a chunk
/// that is not loaded.
///
/// The block changes at the end of the tick, so a read in the same tick still
/// sees the table.
///
/// # Errors
///
/// When the world handle is stale or a permission is missing.
pub fn fill_chest(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: impl Into<BlockPos>,
) -> Result<bool, Error> {
    let at = at.into();
    let entities = ctx.block_entities(world, &[[at.x >> 4, at.z >> 4]])?;
    let unfilled = entities
        .iter()
        .find(|e| e.at == at)
        .is_some_and(|e| nbt::read_unnamed(&e.nbt).is_ok_and(|tag| tag.contains_key("LootTable")));
    // Also with no table here, since the other half of a double chest may name one.
    ctx.fill_loot(world, at, None, None)?;
    Ok(unfilled)
}
