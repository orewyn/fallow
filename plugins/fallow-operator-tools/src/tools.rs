//! The clicks: decided at once, done in the next tick, as a decide handler changes nothing.

use alloc::collections::BTreeMap;

use fallow_nearby::reaches;
use orewyn::blocks::ItemCost;
use orewyn::chunks::BlockRegistry;
use orewyn::chunks::tag::{Compound, Tag};
use orewyn::prelude::*;

use crate::{Chosen, next_property};

const STICK: &str = "minecraft:debug_stick";
/// The named permissions, which the manifest declares.
const STICK_PERMISSION: &str = "fallow:operator-tools.debug-stick";
const LIGHT_PERMISSION: &str = "fallow:operator-tools.light-block";
const LIGHT: &str = "minecraft:light";
/// The component in which the stick remembers a property for each block.
const STATE: &str = "minecraft:debug_stick_state";
/// The slot of the player's inventory in which the hotbar starts.
const HOTBAR: u8 = 36;

/// A click that the plugin took.
#[derive(Debug, Clone, Copy)]
enum Click {
    /// A left click with the stick.
    Select,
    /// A right click with the stick.
    Cycle,
    /// A click on a light block.
    Light,
}

/// The debug stick and the light block.
#[derive(Default)]
pub struct OperatorTools {
    waiting: Vec<(PlayerHandle, BlockPos, Click)>,
    /// The block states, read at the first click that needs them.
    blocks: Option<BlockRegistry>,
}

impl OperatorTools {
    /// Takes a dig with the stick, which breaks no block. Returns whether to cancel it.
    pub fn dig(&mut self, event: &PlayerDig) -> bool {
        if event.item.as_deref() != Some(STICK) {
            return false;
        }
        // The client of a creative player only starts.
        if event.stage == DigStage::Start {
            self.waiting
                .push((event.player, event.block, Click::Select));
        }
        true
    }

    /// Takes a right click on a light block. Returns whether to cancel it.
    ///
    /// A click that sneaks with an item in hand uses the item and not the block, so it places
    /// against a light as against any block.
    pub fn use_on_block(&mut self, ctx: &mut Ctx, event: &PlayerUseOnBlock) -> bool {
        if event.hand != Hand::Main || event.block_id.as_deref() != Some(LIGHT) {
            return false;
        }
        if event.item.is_some() && ctx.stance(event.player).is_ok_and(|s| s.sneaking) {
            return false;
        }
        self.waiting.push((event.player, event.block, Click::Light));
        true
    }

    /// Hears a right click with the stick that the block's own use left. Returns what the use
    /// costs, or `None` for another item or a player who may change nothing.
    pub fn use_item_on_block(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Option<ItemCost> {
        if event.item != STICK || !may(ctx, event.player, STICK_PERMISSION).unwrap_or(false) {
            return None;
        }
        self.waiting.push((event.player, event.block, Click::Cycle));
        Some(ItemCost::Keep)
    }

    /// Does the clicks that wait. Run it in each tick.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        // A block is read as it was when the tick started, so what this call set is kept.
        let mut set = BTreeMap::new();
        for (player, at, click) in core::mem::take(&mut self.waiting) {
            if let Err(e) = self.click(ctx, &mut set, player, at, click) {
                ctx.warn(alloc::format!("could not use an operator tool: {e}"));
            }
        }
    }

    fn click(
        &mut self,
        ctx: &mut Ctx,
        set: &mut BTreeMap<(WorldHandle, [i32; 3]), BlockState>,
        player: PlayerHandle,
        at: BlockPos,
        click: Click,
    ) -> Result<(), Error> {
        let permission = match click {
            Click::Light => LIGHT_PERMISSION,
            Click::Select | Click::Cycle => STICK_PERMISSION,
        };
        if !may(ctx, player, permission)? || !reaches(ctx, player, at) {
            return Ok(());
        }
        let world = ctx.world_of(player)?;
        let key = (world, [at.x, at.y, at.z]);
        let state = match set.get(&key) {
            Some(&state) => state,
            None => match ctx.block(world, at)? {
                Some(state) => state,
                None => return Ok(()),
            },
        };
        let new = match click {
            Click::Light => Some(self.raise(ctx, state)?),
            Click::Select | Click::Cycle => {
                self.stick(ctx, player, state, matches!(click, Click::Cycle))?
            }
        };
        if let Some(new) = new {
            // Without updates, so that no neighbour reacts.
            ctx.set_blocks(world, &[(at, new)], false)?;
            set.insert(key, new);
        }
        Ok(())
    }

    fn blocks(&mut self) -> Result<&BlockRegistry, Error> {
        let blocks = match self.blocks.take() {
            Some(blocks) => blocks,
            None => orewyn::vanilla_data::block_registry()?,
        };
        Ok(self.blocks.insert(blocks))
    }

    /// The light block with the next level, where 15 turns to 0.
    fn raise(&mut self, ctx: &mut Ctx, state: BlockState) -> Result<BlockState, Error> {
        let next = self.blocks()?.cycled(state.0, "level", false);
        match next {
            Some(next) => Ok(BlockState(next)),
            None => ctx.with_property(state, "level", "0"),
        }
    }

    /// Selects the next property of a block, or with `cycle` changes the value of the selected
    /// one. Returns the state to set.
    fn stick(
        &mut self,
        ctx: &mut Ctx,
        player: PlayerHandle,
        state: BlockState,
        cycle: bool,
    ) -> Result<Option<BlockState>, Error> {
        let backwards = ctx.stance(player)?.sneaking;
        let slot = HOTBAR + ctx.held_slot(player)?;
        let mut held = ctx
            .inventory(player)?
            .into_iter()
            .find_map(|(s, item)| (s == slot && item.is(STICK)).then_some(item));
        let blocks = self.blocks()?;
        let (Some(block), Some(info)) = (blocks.block_name(state.0), blocks.state(state.0)) else {
            return Ok(None);
        };
        let pairs: Vec<(&str, &str)> = info.pairs().collect();
        let selected = held.as_ref().and_then(|item| chosen(item, block));
        let at = selected.and_then(|name| pairs.iter().find(|p| p.0 == name));
        if cycle {
            let Some(&(property, _)) = at.or_else(|| pairs.first()) else {
                return say(ctx, player, "empty", [block]).map(|()| None);
            };
            let next = blocks.cycled(state.0, property, backwards);
            let value = next.and_then(|n| blocks.state(n)?.pairs().find(|p| p.0 == property));
            let (Some(next), Some((_, value))) = (next, value) else {
                return Ok(None);
            };
            say(ctx, player, "update", [property, value])?;
            return Ok(Some(BlockState(next)));
        }
        let Some(Chosen { property, value }) = next_property(&pairs, selected, backwards) else {
            return say(ctx, player, "empty", [block]).map(|()| None);
        };
        if let Some(item) = held.take() {
            let item = remember(item, block, property.clone());
            ctx.set_slot(player, slot, Some(&item))?;
        }
        say(ctx, player, "select", [&property, &value])?;
        Ok(None)
    }
}

/// Whether the player is in creative and has `permission`: as vanilla's game masters, only they
/// change a block. Without a permission plugin, the permission is that of operators.
fn may(ctx: &mut Ctx, player: PlayerHandle, permission: &str) -> Result<bool, Error> {
    Ok(ctx.game_mode(player)? == GameMode::Creative && ctx.has_permission(player, permission)?)
}

/// The property of `block` that the stick remembers.
fn chosen<'a>(item: &'a Item, block: &str) -> Option<&'a str> {
    match item.get(STATE)? {
        Tag::Compound(state) => match state.get(block)? {
            Tag::String(property) => Some(property),
            _ => None,
        },
        _ => None,
    }
}

/// The stick, which now remembers `property` for `block`.
fn remember(item: Item, block: &str, property: String) -> Item {
    let mut state = match item.get(STATE) {
        Some(Tag::Compound(state)) => state.clone(),
        _ => Compound::new(),
    };
    state.insert(block.to_string(), Tag::String(property));
    item.component(STATE, Tag::Compound(state))
}

/// Writes a message of the stick above the hotbar.
fn say<const N: usize>(
    ctx: &mut Ctx,
    player: PlayerHandle,
    what: &str,
    with: [&str; N],
) -> Result<(), Error> {
    let key = alloc::format!("item.minecraft.debug_stick.{what}");
    ctx.action_bar(player, Text::translate(key, with.map(Text::plain)))
}
