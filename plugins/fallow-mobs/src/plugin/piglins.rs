//! What piglins, brutes and hoglins need of the instance: who wears gold, who took or opened
//! it, the blocks that they run from, their barter and the change outside the Nether.
//!
//! `ponytail:` an admiring piglin holds the ingot in its off hand with no pose, and none
//! wears gear of its own. Upgrade paths: the `admiring` look of Orewyn and spawn gear.

use alloc::collections::BTreeMap;
use alloc::format;

use fallow_mobs::{Kind, unsee_players};
use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobPlayer, MobSense};
use orewyn::mobs::block_of;
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

#[path = "piglins/barter.rs"]
mod barter;
#[path = "piglins/repellents.rs"]
mod repellents;
#[path = "piglins/temper.rs"]
mod temper;

use barter::{barter, calm};
use repellents::Repellents;
use temper::{anger, golden, hunt};

const PIGLIN: &str = "piglin";
const BRUTE: &str = "piglin_brute";
const HOGLIN: &str = "hoglin";
/// The blocks whose opening or mining angers piglins.
const GUARDED: &str = "guarded_by_piglins";
/// The ticks outside the Nether after which one turns.
const TURNS: u32 = 300;
/// The ticks before a piglin hunts again.
const RESTS: u32 = 600;
/// How far a piglin hears of gold that a player takes, and how far it sees a hoglin.
const NEAR: f64 = 16.0;
/// The most mobs and offences that are remembered.
const MOST: usize = 1024;

/// What a piglin or hoglin remembers.
#[derive(Debug, Default)]
struct State {
    /// The ticks for which it still admires its ingot.
    admiring: u32,
    /// The ticks that it has been outside the Nether.
    away: u32,
    /// The ticks before it hunts again.
    rests: u32,
}

/// The piglins and hoglins of the plugin.
#[derive(Debug, Default)]
pub(super) struct Piglins {
    mobs: BTreeMap<u128, State>,
    /// The players who took or opened gold since the last batch, and where they stood.
    offences: Vec<(u128, Vec3)>,
    repellents: Repellents,
    /// Counts the calls, which spreads the looks around for blocks.
    calls: u64,
}

/// The world of a batch that holds piglins or hoglins.
#[derive(Clone, Copy)]
pub(super) struct Nether {
    world: WorldHandle,
    /// The world is no Nether, so they turn.
    away: bool,
}

fn ours(kind: &str) -> bool {
    matches!(kind, PIGLIN | BRUTE | HOGLIN)
}

fn near(a: Vec3, b: Vec3, range: f64) -> bool {
    let off = a - b;
    off.x * off.x + off.y * off.y + off.z * off.z <= range * range
}

impl Piglins {
    /// A player opened the block at `at`.
    pub(super) fn opened(&mut self, ctx: &mut Ctx, player: PlayerHandle, at: BlockPos) {
        let done = ctx.world_of(player).and_then(|world| {
            let Some(state) = ctx.block(world, at)? else {
                return Ok(());
            };
            let name = ctx.block_state_name(state)?;
            self.offended(ctx, player, &name)
        });
        if let Err(e) = done {
            ctx.warn(format!("could not anger the piglins: {e}"));
        }
    }

    /// A player mined a block of the ID `block`.
    pub(super) fn mined(&mut self, ctx: &mut Ctx, player: PlayerHandle, block: &str) {
        if let Err(e) = self.offended(ctx, player, block) {
            ctx.warn(format!("could not anger the piglins: {e}"));
        }
    }

    fn offended(&mut self, ctx: &mut Ctx, by: PlayerHandle, block: &str) -> Result<(), Error> {
        if self.offences.len() >= MOST || !ctx.block_tagged(block, GUARDED)? {
            return Ok(());
        }
        let found = ctx.players()?.into_iter().find(|p| p.handle == by);
        self.offences.extend(found.map(|p| (p.uuid.0, p.position)));
        Ok(())
    }

    /// Before the minds choose: whom each spares and goes for, and what it runs from.
    pub(super) fn before(
        &mut self,
        ctx: &mut Ctx,
        world: Handle,
        batch: &mut MobBatch,
    ) -> Option<Nether> {
        let offences = core::mem::take(&mut self.offences);
        if !batch.mobs.iter().any(|m| ours(&m.kind)) {
            return None;
        }
        self.calls = self.calls.wrapping_add(1);
        let found =
            super::burrow::world(ctx, world).and_then(|world| Ok((world, ctx.dimension(world)?)));
        let (world, dimension) = match found {
            Ok(found) => found,
            Err(e) => {
                ctx.warn(format!("could not run the piglins: {e}"));
                return None;
            }
        };
        let golden = if batch.mobs.iter().any(|m| m.kind == PIGLIN) {
            golden(ctx).unwrap_or_else(|e| {
                ctx.warn(format!("could not see who wears gold: {e}"));
                Vec::new()
            })
        } else {
            Vec::new()
        };
        for mob in batch.mobs.iter_mut().filter(|m| ours(&m.kind)) {
            self.mood(mob, &golden, &offences, &batch.players);
            self.look_around(ctx, world, mob);
        }
        Some(Nether {
            world,
            away: dimension != "minecraft:the_nether",
        })
    }

    /// Whom `mob` spares and goes for.
    fn mood(
        &mut self,
        mob: &mut MobSense,
        golden: &[u128],
        offences: &[(u128, Vec3)],
        players: &[MobPlayer],
    ) {
        if self.mobs.len() >= MOST && !self.mobs.contains_key(&mob.id) {
            self.mobs.pop_first();
        }
        let state = self.mobs.entry(mob.id).or_default();
        state.rests = state.rests.saturating_sub(1);
        if mob.kind == PIGLIN {
            let admires = state.admiring > 0;
            unsee_players(mob, |id| admires || golden.contains(&id));
        }
        if mob.kind != HOGLIN && state.admiring == 0 && !mob.baby {
            anger(mob, offences, players);
            if mob.kind == PIGLIN {
                hunt(mob, state);
            }
        }
    }

    /// Tells `mob` of the nearest block that it runs from.
    fn look_around(&mut self, ctx: &mut Ctx, world: WorldHandle, mob: &mut MobSense) {
        if !self
            .calls
            .wrapping_add(mob.number)
            .is_multiple_of(repellents::EVERY)
        {
            return;
        }
        let shuns = match Kind::of(&mob.kind) {
            Some(Kind::Walks(animal)) => animal.hostile.and_then(|h| h.shuns),
            _ => None,
        };
        let Some(tag) = shuns else {
            return;
        };
        match self.repellents.nearest(ctx, world, tag, block_of(mob.feet)) {
            Ok(found) => mob.near.extend(found.map(repellents::shunned)),
            Err(e) => ctx.warn(format!("could not look for repellents: {e}")),
        }
    }

    /// After the minds chose: the barter, and the change outside the Nether.
    pub(super) fn after(
        &mut self,
        ctx: &mut Ctx,
        nether: Option<Nether>,
        batch: &MobBatch,
        answers: &mut [MobAnswer],
    ) {
        let Some(nether) = nether else {
            return;
        };
        for mob in batch.mobs.iter().filter(|m| ours(&m.kind)) {
            let Some(answer) = answers.iter_mut().find(|a| a.number == mob.number) else {
                continue;
            };
            let Some(state) = self.mobs.get_mut(&mob.id) else {
                continue;
            };
            state.away = if nether.away { state.away + 1 } else { 0 };
            let turns = state.away > TURNS;
            if turns {
                let into = if mob.kind == HOGLIN {
                    "zoglin"
                } else {
                    "zombified_piglin"
                };
                answer.action.becomes = Some(into.into());
            }
            if mob.baby && mob.kind != HOGLIN {
                calm(answer);
            }
            if mob.kind != PIGLIN {
                continue;
            }
            let done = barter(ctx, nether.world, batch, mob, state, answer, turns);
            if let Err(e) = done {
                ctx.warn(format!("could not barter: {e}"));
            }
        }
    }
}
