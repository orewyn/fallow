//! What the mobs that nest need of the instance: their saved home and egg, the sand that they
//! dig in and the block of eggs.

use fallow_mobs::{Clutch, Nests};
use orewyn::Uuid;
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::nbt_data::{Compound, DataTarget, Tag};
use orewyn::prelude::*;

use super::burrow;

/// The blocks that eggs are laid on.
const SAND: &str = "minecraft:sand";
/// The keys of vanilla in the saved data.
const HOME: &str = "home_pos";
const EGG: &str = "has_egg";

/// The nests and the mobs whose saved data is on its way.
#[derive(Default)]
pub(super) struct Broods {
    nests: Nests,
    asked: Vec<(Ticket, u128, BlockPos)>,
    calls: u64,
}

fn home_of(data: &Tag) -> Option<BlockPos> {
    let Some(Tag::IntArray(at)) = data.get(HOME) else {
        return None;
    };
    let &[x, y, z] = at.as_slice() else {
        return None;
    };
    Some(BlockPos::new(x, y, z))
}

fn keep(ctx: &mut Ctx, mob: u128, key: &str, value: Tag) -> Result<(), Error> {
    let data = Compound::from([(key.into(), value)]);
    ctx.merge_data_tag(DataTarget::Entity(Uuid(mob)), "", Tag::Compound(data))
}

impl Broods {
    /// Asks for the saved data of new mobs, and tells the minds where to go.
    pub(super) fn before(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &mut MobBatch,
    ) -> Result<(), Error> {
        self.calls = self.calls.wrapping_add(1);
        for (mob, at) in self.nests.unknown(batch) {
            let ticket = ctx.fetch_data(DataTarget::Entity(Uuid(mob)), "")?;
            self.asked.push((ticket, mob, at));
        }
        self.nests.before(batch, self.calls, |places| {
            burrow::diggable(ctx, world, places, SAND)
        });
        Ok(())
    }

    /// Takes the eggs of `answers`, lays those that are dug for and saves what changed.
    pub(super) fn after(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        answers: &mut [MobAnswer],
    ) -> Result<(), Error> {
        let (clutches, bred) = self.nests.after(batch, answers, self.calls);
        for mob in bred {
            keep(ctx, mob, EGG, Tag::Byte(1))?;
        }
        for clutch in clutches {
            self.lay(ctx, world, clutch)?;
        }
        Ok(())
    }

    fn lay(&mut self, ctx: &mut Ctx, world: WorldHandle, clutch: Clutch) -> Result<(), Error> {
        let under = BlockPos {
            y: clutch.at.y - 1,
            ..clutch.at
        };
        // The sand may be gone by now.
        if burrow::diggable(ctx, world, &[under], SAND).is_none() {
            self.nests.missed(clutch.mob);
            return Ok(());
        }
        let eggs = clutch.eggs;
        let state = ctx.block_state(&format!("minecraft:turtle_egg[eggs={eggs},hatch=0]"))?;
        ctx.set_blocks(world, &[(clutch.at, state)], true)?;
        let sound = Sound::new("entity.turtle.lay_egg").category(SoundCategory::Block);
        let at = fallow_mobs::block_centre(clutch.at);
        fallow_nearby::hear(ctx, world, at, &sound)?;
        self.nests.laid(clutch.mob);
        keep(ctx, clutch.mob, EGG, Tag::Byte(0))
    }

    /// Learns the saved data that was asked for. A mob without a home is at home where it was.
    pub(super) fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let Some(asked) = self.asked.iter().position(|(t, ..)| *t == reply.ticket) else {
            return;
        };
        let (_, mob, at) = self.asked.swap_remove(asked);
        // A mob that is gone by now has no data.
        let Some(data) = reply.result.as_ref().ok().and_then(|d| d.first()) else {
            return;
        };
        let home = home_of(data).unwrap_or_else(|| {
            let saved = Tag::IntArray([at.x, at.y, at.z].into());
            if let Err(e) = keep(ctx, mob, HOME, saved) {
                ctx.warn(format!("could not save a home: {e}"));
            }
            at
        });
        let egg = data.get(EGG).is_some_and(|egg| *egg == Tag::Byte(1));
        self.nests.learn(mob, home, egg);
    }
}
