//! What silverfish do with infested blocks: one comes out of a block that a player breaks, a
//! hurt one wakes those in the blocks around it, and an idle one goes into stone.
//!
//! `ponytail:` only a player's break lets one out, not an explosion, as no hook says why a
//! block is gone. Upgrade path: a block hook of Orewyn for the drops of a destroyed block.

use alloc::collections::BTreeMap;

use orewyn::chunks::ticks::TickRandom;
use orewyn::mobs::block_of;
use orewyn::prelude::*;

/// What they do with the blocks around them.
#[path = "silverfish/blocks.rs"]
mod blocks;
pub(super) use blocks::hide;
use blocks::{come_out, host_of, rule, wake};

/// The ticks from a hurt to the call, and how far it reaches to the side and up or down.
const CALL_AFTER: u32 = 20;
/// The ticks from a break to the silverfish, as the block goes after the event.
const BROKEN_AFTER: u32 = 2;
/// How far a hurt one can get before it calls.
const FLED: f64 = 16.0;

/// A silverfish that was hurt and calls soon.
struct Caller {
    world: String,
    at: Vec3,
    left: u32,
}

/// The silverfish that are about to come out or to call.
#[derive(Default)]
pub(super) struct Infested {
    /// The infested blocks that a player is about to break, with the ticks to wait.
    broken: Vec<(String, BlockPos, u32)>,
    calling: BTreeMap<u128, Caller>,
}

impl Infested {
    /// Notes a break that lets a silverfish out: not in creative, and not with silk touch,
    /// which drops the block.
    pub(super) fn breaking(
        &mut self,
        ctx: &mut Ctx,
        event: &PlayerBreakBlock,
    ) -> Result<(), Error> {
        if !event.drops.is_empty() || ctx.game_mode(event.player)? == GameMode::Creative {
            return Ok(());
        }
        let name = ctx.event_world().to_string();
        let world = ctx.world(&name)?;
        if infested_at(ctx, world, event.block)? && rule(ctx, world, "block_drops")? {
            self.broken.push((name, event.block, BROKEN_AFTER));
        }
        Ok(())
    }

    /// Starts the wait of one that something alive hurt.
    pub(super) fn hurt(&mut self, world: &str, event: &EntityDamage) {
        if event.entity.kind != "silverfish" || event.attacker.is_none() {
            return;
        }
        let world = world.to_string();
        let at = event.entity.position;
        self.calling.entry(event.entity.uuid.0).or_insert(Caller {
            world,
            at,
            left: CALL_AFTER,
        });
    }

    /// Lets out those of broken blocks, and wakes those that a hurt one calls.
    pub(super) fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        let mut gone = Vec::new();
        self.broken.retain_mut(|(world, at, left)| {
            *left -= 1;
            if *left == 0 {
                gone.push((world.clone(), *at));
            }
            *left > 0
        });
        for (world, at) in gone {
            let world = ctx.world(&world)?;
            // Another plugin can still have cancelled the break.
            if !infested_at(ctx, world, at)? {
                come_out(ctx, world, at)?;
            }
        }
        let mut due = Vec::new();
        self.calling.retain(|&id, caller| {
            caller.left -= 1;
            if caller.left == 0 {
                due.push((id, caller.world.clone(), caller.at));
            }
            caller.left > 0
        });
        for (id, world, at) in due {
            let world = ctx.world(&world)?;
            // A dead one calls nobody.
            let near = ctx.mobs_near(world, at, FLED)?;
            if let Some(mob) = near.iter().find(|m| m.uuid.0 == id) {
                wake(
                    ctx,
                    world,
                    block_of(mob.position),
                    TickRandom::new(&[u64_of(id)]),
                )?;
            }
        }
        Ok(())
    }
}

fn infested_at(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    Ok(host_of(&ctx.block_state_name(state)?).is_some())
}

#[allow(
    clippy::cast_possible_truncation,
    reason = "a seed takes any bits of the ID"
)]
fn u64_of(id: u128) -> u64 {
    id as u64
}
