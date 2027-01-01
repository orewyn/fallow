//! Honeycomb and an axe in a hand, and honeycomb from a dispenser.
//!
//! A click is decided at once and done in the next tick: a decide handler changes nothing, and
//! the advancements of wax ask for the block as it was.

use alloc::format;

use orewyn::blocks::{Dispense, ItemCost, Level};
use orewyn::items::slot::OFF_HAND;
use orewyn::prelude::*;

use crate::Copper;
use crate::turn::{self, Change};

const HONEYCOMB: &str = "minecraft:honeycomb";

/// A change that waits for the tick.
pub(crate) struct Turn {
    world: WorldHandle,
    blocks: Vec<(BlockPos, BlockState)>,
    change: Change,
}

/// Whether a shield in the off hand waits for the use, so that the hand does nothing.
fn shielded(ctx: &mut Ctx, player: PlayerHandle) -> Result<bool, Error> {
    if ctx.stance(player)?.sneaking {
        return Ok(false);
    }
    let held = ctx.inventory(player)?;
    Ok(held
        .iter()
        .any(|(at, item)| *at == OFF_HAND && item.id() == "minecraft:shield"))
}

impl Copper {
    /// A use of honeycomb or an axe on a block that its own use left, as
    /// `orewyn:player/use-item-on-block` raises it. Returns what it costs, or `None` when it
    /// is not a change of copper that the player may make. [`Self::tick`] makes the change.
    pub fn use_item_on_block(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Option<ItemCost> {
        match self.take(ctx, event) {
            Ok(cost) => cost,
            Err(e) => {
                ctx.warn(format!("could not use an item on copper: {e}"));
                None
            }
        }
    }

    fn take(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerUseItemOnBlock,
    ) -> Result<Option<ItemCost>, Error> {
        let (changes, cost): (&[Change], _) = if event.item == HONEYCOMB {
            (&[Change::Wax], ItemCost::UseOne)
        } else if event.item.ends_with("_axe") {
            (&[Change::Scrape, Change::Unwax], ItemCost::Damage(1))
        } else {
            return Ok(None);
        };
        let player = event.player;
        if !event.block_id.contains("copper") && !event.block_id.contains("lightning_rod") {
            return Ok(None);
        }
        if !ctx.can_build(player, event.block)? || shielded(ctx, player)? {
            return Ok(None);
        }
        let world = ctx.world_of(player)?;
        for &change in changes {
            let waiting = &self.waiting;
            // A click before this one in the same tick has its change still to come.
            let blocks = turn::turned(ctx, event.block, change, |ctx, at| {
                let mut set = waiting.iter().rev().filter(|t| t.world == world);
                set.find_map(|t| t.blocks.iter().find(|b| b.0 == at).map(|b| b.1))
                    .or_else(|| ctx.block(world, at).ok().flatten())
            });
            if !blocks.is_empty() {
                self.waiting.push(Turn {
                    world,
                    blocks,
                    change,
                });
                return Ok(Some(cost));
            }
        }
        Ok(None)
    }

    /// Makes the changes of the clicks that wait. Run it in each tick.
    pub fn tick(&mut self, ctx: &mut Ctx) {
        for turn in core::mem::take(&mut self.waiting) {
            if let Err(e) = apply(ctx, &turn) {
                ctx.warn(format!("could not change copper: {e}"));
            }
        }
    }

    /// What a dispenser that faces the claimed copper at `at` does with `item`: honeycomb
    /// waxes it. `None` lets the dispenser go on as for any block.
    pub fn dispensed(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        item: &str,
    ) -> Option<Dispense> {
        if item != HONEYCOMB {
            return None;
        }
        let blocks = turn::turned(ctx, at, Change::Wax, |_, at| level.get(at));
        if blocks.is_empty() {
            return None;
        }
        let (particles, _) = Change::Wax.effects();
        let done = blocks
            .iter()
            .try_for_each(|&(at, state)| {
                level.set(at, state)?;
                level.effect(at, particles, 0)
            })
            .and_then(|()| turn::sound(ctx, level.world(), at, Change::Wax));
        if let Err(e) = done {
            ctx.warn(format!("could not wax copper from a dispenser: {e}"));
        }
        Some(Dispense::Used(ItemCost::UseOne))
    }
}

fn apply(ctx: &mut Ctx, turn: &Turn) -> Result<(), Error> {
    ctx.set_blocks(turn.world, &turn.blocks, true)?;
    let (particles, _) = turn.change.effects();
    for &(at, _) in &turn.blocks {
        ctx.play_level_event(turn.world, at, particles, 0)?;
    }
    match turn.blocks.first() {
        Some(&(at, _)) => turn::sound(ctx, turn.world, at, turn.change),
        None => Ok(()),
    }
}
