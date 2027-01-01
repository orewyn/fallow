//! Which block a click or a punch is for.

use alloc::collections::BTreeSet;

use fallow_nearby::reaches;
use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

use crate::{carve, jump, use_cake, use_cauldron, use_composter, use_pot};

const EGG: &str = "minecraft:dragon_egg";

/// The clicks on blocks of the part.
#[derive(Default)]
pub struct BlockUses {
    /// The punched eggs, which jump in the next tick, as a decide handler changes nothing.
    punched: BTreeSet<(WorldHandle, [i32; 3])>,
}

impl BlockUses {
    /// What a right click on the block at `at` does: a cauldron fills, empties or washes, a
    /// flower pot takes or gives a plant, a cake is eaten or gets a candle, shears carve a
    /// pumpkin, a composter takes an item or gives its bone meal and a dragon egg jumps. Returns what
    /// it costs the hand, or `None` when it did not take the click. Give it the clicks on
    /// the blocks that your manifest claims for `use`.
    ///
    /// # Errors
    ///
    /// When the host refuses a read or a change.
    pub fn use_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: &BlockUse,
        item: &str,
    ) -> Result<Option<ItemCost>, Error> {
        let world = level.world();
        if let Some(cost) = use_cauldron(ctx, world, at, used, item)? {
            return Ok(Some(cost));
        }
        if let Some(cost) = use_cake(ctx, level, at, used, item)? {
            return Ok(Some(cost));
        }
        if let Some(cost) = carve(ctx, world, at, used, item)? {
            return Ok(Some(cost));
        }
        if let Some(cost) = use_composter(ctx, level, at, item)? {
            return Ok(Some(cost));
        }
        // The off hand is asked only after a click that the main hand did not take.
        if used.hand != Hand::Main {
            return Ok(None);
        }
        let Some(state) = ctx.block(world, at)? else {
            return Ok(None);
        };
        if ctx.block_state_name(state)? == EGG {
            jump(ctx, world, at)?;
            return Ok(Some(ItemCost::Keep));
        }
        use_pot(ctx, world, at, used.player, item)
    }

    /// Takes a punch at a dragon egg outside creative mode, which then jumps and is not dug.
    /// Returns whether to cancel the dig. Run [`Self::tick`] too.
    // ponytail: a punch asks neither spawn protection nor other plugins that watch the dig.
    // Upgrade path: a host question whether a player may change a block.
    pub fn dig(&mut self, ctx: &mut Ctx, event: &PlayerDig) -> bool {
        if event.stage != DigStage::Start || event.block_id.as_deref() != Some(EGG) {
            return false;
        }
        // A creative player breaks it, and an adventurer cannot attack it, as in vanilla.
        if ctx.game_mode(event.player) != Ok(GameMode::Survival)
            || !reaches(ctx, event.player, event.block)
        {
            return false;
        }
        let Ok(world) = ctx.world_of(event.player) else {
            return false;
        };
        let at = event.block;
        self.punched.insert((world, [at.x, at.y, at.z]));
        true
    }

    /// Lets the punched eggs jump. Run it in each tick.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for (world, [x, y, z]) in core::mem::take(&mut self.punched) {
            let at = BlockPos::new(x, y, z);
            let egg = ctx.block(world, at).and_then(|state| {
                let name = state.map(|s| ctx.block_state_name(s)).transpose()?;
                Ok(name.as_deref() == Some(EGG))
            });
            let done = egg.and_then(|egg| {
                if egg {
                    jump(ctx, world, at)?;
                }
                Ok(())
            });
            if let Err(e) = done {
                ctx.warn(alloc::format!("could not move a dragon egg: {e}"));
            }
        }
    }
}
