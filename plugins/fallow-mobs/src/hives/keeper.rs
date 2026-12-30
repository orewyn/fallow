//! The hives that have bees: their time inside, the bees that come out and those that go in.

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;

use orewyn::Uuid;
use orewyn::blocks::BlockEntity;
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::nbt;
use orewyn::prelude::*;

use super::ground::{blocked, players, state_name, write};
use super::rules::{
    Bee, Hive, ROOM, WITH_NECTAR, WITHOUT_NECTAR, advance, bees, door, honey_after, stays_in,
};

/// The ticks between two counts of the bees inside.
const EVERY: u64 = 20;
/// The chunks around a player in which hives work.
// ponytail: vanilla's default simulation distance, which the SDK does not tell a plugin.
// Upgrade path: ask the instance, and count the chunks that a ticket keeps active.
const NEAR: i32 = 10;

/// A bee that goes in.
#[derive(Debug, Clone, Copy)]
struct Arrival {
    hive: BlockPos,
    bee: u128,
    min_ticks: u32,
}

/// The hives of a plugin that runs them.
///
/// It keeps only where the hives are, and finds them again after a reload: the bees are in the
/// block entities. A plugin calls [`Hives::tick`] in each tick.
#[derive(Debug, Default)]
pub struct Hives {
    known: BTreeSet<(WorldHandle, BlockPos)>,
    arrivals: Vec<Arrival>,
    ticks: u64,
}

impl Hives {
    /// Takes note of the hive at `at`, such as one that was just placed. A block that is no
    /// hive is forgotten at the next count.
    pub fn found(&mut self, world: WorldHandle, at: BlockPos) {
        self.known.insert((world, [at.x, at.y, at.z].into()));
    }

    /// Takes note of the hives with bees in the chunk `chunk`, which just loaded.
    ///
    /// # Errors
    ///
    /// When the host refuses the read.
    pub fn loaded(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        chunk: ChunkPos,
    ) -> Result<(), Error> {
        for entity in ctx.block_entities(world, &[chunk])? {
            if entity.nbt.windows(4).any(|w| w == b"bees") {
                self.found(world, entity.at);
            }
        }
        Ok(())
    }

    /// Takes note of the bees whose minds go into their hive in `answers`, the answers of
    /// `think` for `batch`. They go in at the next [`Hives::tick`].
    pub fn arrive(&mut self, batch: &MobBatch, answers: &[MobAnswer]) {
        for answer in answers {
            let Some(hive) = answer.action.enter else {
                continue;
            };
            let Some(mob) = batch.mobs.iter().find(|m| m.number == answer.number) else {
                continue;
            };
            let nectar = answer.action.gathered || mob.forage.as_ref().is_some_and(|f| f.nectar);
            let min_ticks = if nectar { WITH_NECTAR } else { WITHOUT_NECTAR };
            self.arrivals.push(Arrival {
                hive,
                bee: mob.id,
                min_ticks,
            });
        }
    }

    /// One tick: once a second the bees inside are counted and let out, then the bees that
    /// arrived go in.
    ///
    /// # Errors
    ///
    /// When the host refuses a read or a change.
    pub fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        self.ticks += 1;
        let counts = self.ticks.is_multiple_of(EVERY);
        if !counts && self.arrivals.is_empty() {
            return Ok(());
        }
        let players = players(ctx)?;
        // The count writes the block entity first, so that a bee that goes in after it stays.
        if counts {
            self.count(ctx, &players)?;
        }
        self.take_in(ctx, &players)
    }

    fn count(&mut self, ctx: &mut Ctx, players: &[(WorldHandle, [i32; 2])]) -> Result<(), Error> {
        let mut chunks: BTreeMap<(WorldHandle, [i32; 2]), Vec<BlockPos>> = BTreeMap::new();
        for &(world, at) in &self.known {
            let chunk = [at.x >> 4, at.z >> 4];
            let near = players.iter().any(|&(w, [x, z])| {
                w == world && (x - chunk[0]).abs() <= NEAR && (z - chunk[1]).abs() <= NEAR
            });
            if near {
                chunks.entry((world, chunk)).or_default().push(at);
            }
        }
        for ((world, chunk), hives) in chunks {
            let entities = ctx.block_entities(world, &[chunk])?;
            let stays = stays_in(
                ctx.world_time(world)?,
                ctx.weather(world)? != Weather::Clear,
            );
            for at in hives {
                let entity = entities
                    .iter()
                    .find(|e| at == [e.at.x, e.at.y, e.at.z].into());
                if !self.count_one(ctx, world, at, entity, stays)? {
                    self.known.remove(&(world, at));
                }
            }
        }
        Ok(())
    }

    /// Counts the bees of one hive. `false` when there is no hive with bees there.
    fn count_one(
        &self,
        ctx: &mut Ctx,
        world: WorldHandle,
        at: BlockPos,
        entity: Option<&BlockEntity>,
        stays: bool,
    ) -> Result<bool, Error> {
        let Some(mut entity) = entity.and_then(|e| nbt::read_unnamed(&e.nbt).ok()) else {
            return Ok(false);
        };
        let Some(state) = state_name(ctx, world, at)? else {
            return Ok(false);
        };
        let Some(hive) = Hive::parse(&state) else {
            return Ok(false);
        };
        advance(&mut entity, u32::try_from(EVERY).unwrap_or(1));
        let inside = bees(&entity);
        if inside.is_empty() {
            return Ok(false);
        }
        write(ctx, world, at, &entity)?;
        let out = door(at, hive.facing);
        if stays || !inside.iter().any(Bee::is_due) || blocked(ctx, world, out)? {
            return Ok(true);
        }
        let to = Vec3::new(
            f64::from(out.x) + 0.5,
            f64::from(out.y) + 0.2,
            f64::from(out.z) + 0.5,
        );
        let (mut left, mut honey) = (0, hive.honey);
        for (index, bee) in inside.iter().enumerate().filter(|(_, b)| b.is_due()) {
            let index = u32::try_from(index - left).unwrap_or(u32::MAX);
            ctx.release_from_hive(world, at, index, to, true)?;
            left += 1;
            if bee.nectar {
                honey = honey_after(honey, self.ticks);
            }
        }
        if honey != hive.honey {
            let state = ctx.block_state(&hive.with_honey(honey))?;
            ctx.set_blocks(world, &[(at, state)], true)?;
        }
        Ok(true)
    }

    /// Takes the bees that arrived into their hives, up to three in each.
    fn take_in(&mut self, ctx: &mut Ctx, players: &[(WorldHandle, [i32; 2])]) -> Result<(), Error> {
        // A bee thinks only near a player, so its world is one of theirs. A take in a world
        // without the bee does nothing.
        let worlds: BTreeSet<WorldHandle> = players.iter().map(|p| p.0).collect();
        let mut going: BTreeMap<(WorldHandle, BlockPos), usize> = BTreeMap::new();
        for arrival in core::mem::take(&mut self.arrivals) {
            for &world in &worlds {
                let at = arrival.hive;
                let state = state_name(ctx, world, at)?;
                if state.as_deref().and_then(Hive::parse).is_none() {
                    continue;
                }
                let chunk = [at.x >> 4, at.z >> 4];
                let entities = ctx.block_entities(world, &[chunk])?;
                let inside = entities
                    .iter()
                    .find(|e| at == [e.at.x, e.at.y, e.at.z].into())
                    .and_then(|e| nbt::read_unnamed(&e.nbt).ok())
                    .map_or(0, |e| bees(&e).len());
                let going = going.entry((world, at)).or_default();
                if inside + *going < ROOM {
                    ctx.take_into_hive(world, at, Uuid(arrival.bee), arrival.min_ticks)?;
                    *going += 1;
                    self.known.insert((world, at));
                }
            }
        }
        Ok(())
    }
}
