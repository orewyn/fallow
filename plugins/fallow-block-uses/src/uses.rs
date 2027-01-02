//! Which block a click or a punch is for.

use alloc::collections::{BTreeMap, BTreeSet};

use fallow_nearby::reaches;
use orewyn::blocks::{BlockUse, ItemCost, Level};
use orewyn::prelude::*;

use crate::mud;
use crate::tools::{lit_campfire, put_out};
use crate::{
    ToolChange, carve, douse, jump, tool_change, use_cake, use_cauldron, use_composter, use_pot,
};

const EGG: &str = "minecraft:dragon_egg";

/// The clicks on blocks of the part.
#[derive(Default)]
pub struct BlockUses {
    /// The punched eggs, which jump in the next tick, as a decide handler changes nothing.
    punched: BTreeSet<(WorldHandle, [i32; 3])>,
    /// The blocks that a tool changes in the next tick, for the same reason.
    tooled: BTreeMap<(WorldHandle, [i32; 3]), (PlayerHandle, Work)>,
}

/// What a tool does to a block in the next tick.
#[derive(Clone, Copy)]
enum Work {
    Change(ToolChange),
    Douse,
    Mud,
}

impl BlockUses {
    /// What a right click on the block at `at` does: a cauldron fills, empties or washes, a
    /// flower pot takes or gives a plant, a cake is eaten or gets a candle, shears carve a
    /// pumpkin, a composter takes an item or gives its bone meal, a shovel puts out a campfire and a
    /// dragon egg jumps. Returns what it costs the hand, or `None` when it did not take the click. Give it the clicks on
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
        if mud::muddies(ctx, used.player, used.hand, at, used.face == 0, item)? {
            mud::pour(ctx, world, at)?;
            return Ok(Some(mud::cost()));
        }
        if let Some(cost) = douse(ctx, world, at, used, item)? {
            return Ok(Some(cost));
        }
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

    /// Hears a use of an item on a block that the block's own use left, as the use of a
    /// sneaking player. An axe strips wood, a hoe tills and uproots, and a shovel makes paths
    /// and puts out campfires. Returns what the use costs, or `None` when the item changes
    /// nothing there. Run [`Self::tick`] too.
    pub fn use_item_on_block(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Option<ItemCost> {
        match self.tool(ctx, event) {
            Ok(cost) => cost,
            Err(e) => {
                ctx.warn(alloc::format!("could not use a tool: {e}"));
                None
            }
        }
    }

    fn tool(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Result<Option<ItemCost>, Error> {
        let item = event.item.as_str();
        let tool = ["_axe", "_hoe", "_shovel"];
        let tool = tool.iter().any(|t| item.ends_with(t));
        if !(tool || item == "minecraft:potion") || shielded(ctx, event.player)? {
            return Ok(None);
        }
        let world = ctx.world_of(event.player)?;
        let at = event.block;
        let key = (world, [at.x, at.y, at.z]);
        // The block changes already, and a second change would drop its roots twice.
        if self.tooled.contains_key(&key) {
            return Ok(Some(ItemCost::Keep));
        }
        let down = event.face == BlockFace::Down;
        if mud::muddies(ctx, event.player, Hand::Main, at, down, item)? {
            self.tooled.insert(key, (event.player, Work::Mud));
            return Ok(Some(mud::cost()));
        }
        let work = match tool_change(ctx, world, at, event.face, item)? {
            Some(change) => Work::Change(change),
            None if item.ends_with("_shovel") && lit_campfire(ctx, world, at)?.is_some() => {
                Work::Douse
            }
            None => return Ok(None),
        };
        self.tooled.insert(key, (event.player, work));
        Ok(Some(ItemCost::Damage(1)))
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

    /// Lets the punched eggs jump and makes the changes of the tools. Run it in each tick.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for ((world, [x, y, z]), (player, work)) in core::mem::take(&mut self.tooled) {
            let done = match work {
                Work::Change(change) => change.apply(ctx, world, Some(player)),
                Work::Douse => put_out(ctx, world, BlockPos::new(x, y, z)),
                Work::Mud => mud::pour(ctx, world, BlockPos::new(x, y, z)),
            };
            if let Err(e) = done {
                ctx.warn(alloc::format!("could not use a tool: {e}"));
            }
        }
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

/// Whether a shield in the other hand waits for the use, as it does for a player who does
/// not sneak.
fn shielded(ctx: &Ctx, player: PlayerHandle) -> Result<bool, Error> {
    if ctx.stance(player)?.sneaking {
        return Ok(false);
    }
    let held = ctx.inventory(player)?;
    Ok(held
        .iter()
        .any(|(slot, item)| *slot == slot::OFF_HAND && item.is("minecraft:shield")))
}
