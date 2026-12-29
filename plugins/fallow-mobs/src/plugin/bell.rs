//! Hearing the bell that a player rings.

use orewyn::prelude::*;
use orewyn::world::host::worlds::read;

use super::Mobs;

impl Mobs {
    /// Whether the block at `at` is a bell, which then rings for the villagers.
    ///
    /// `ponytail:` only a player's use of it: not an arrow or redstone. Upgrade path: an event
    /// of a rung bell.
    pub(super) fn hear_bell(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        at: BlockPos,
    ) -> Result<bool, Error> {
        let Some(state) = ctx.block(world, at)? else {
            return Ok(false);
        };
        if !ctx.block_state_name(state)?.starts_with("minecraft:bell") {
            return Ok(false);
        }
        let id = read::id(world.to_wit()).map_err(Error::from)?;
        self.village.ring(&id, at);
        Ok(true)
    }
}
