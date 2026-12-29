//! The villagers of the worlds whose mobs a plugin runs: each takes a bed and a bell of its
//! own, and lives by the time of day with the mind of [`Townsfolk`].

use alloc::collections::BTreeMap;

use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobMind};
use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;
use orewyn::world::host::worlds::read;

use crate::behaviour::{Activity, Townsfolk};

mod blocks;
mod claims;
mod ground;

use claims::Claims;
use ground::Ground;

/// The mobs that a villager runs from, as vanilla's `VillagerHostilesSensor` lists them.
pub(crate) const DANGERS: &[(&str, f64)] = &[
    ("drowned", 8.0),
    ("evoker", 12.0),
    ("husk", 8.0),
    ("illusioner", 12.0),
    ("pillager", 15.0),
    ("ravager", 12.0),
    ("vex", 8.0),
    ("vindicator", 10.0),
    ("zoglin", 10.0),
    ("zombie", 8.0),
    ("zombie_villager", 8.0),
];

/// The blocks within which a bell is heard, and the ticks that it hides for.
const HEARD: f64 = 32.0;
const HIDES: u32 = 300;
/// The ticks between two looks at its bed.
const CHECK: u64 = 20;
/// The ticks after which a villager that is in no batch is forgotten.
const FORGOTTEN: u64 = 1_200;
/// The most villagers that are kept. Those beyond stand still.
const MOST: usize = 4_096;

#[derive(Debug)]
struct Villager {
    mind: Townsfolk,
    world: String,
    uuid: u128,
    feet: [f64; 3],
    /// The game time of its last batch.
    seen: u64,
    /// It searched for a bed last, so a bell comes next.
    sought_bed: bool,
    /// Its bed is marked as taken for the night.
    lies: bool,
    /// The game time of its next look at its bed, and of its next search for a point.
    checks: u64,
    searches: u64,
}

/// The villagers of a plugin's worlds. A plugin passes each batch of mobs to
/// [`Village::think`], and what it hears of points to [`Village::found`] and
/// [`Village::claimed`].
///
/// They are in the plugin's memory: after a restart each takes a bed and a bell again.
#[derive(Debug, Default)]
pub struct Village {
    villagers: BTreeMap<u64, Villager>,
    claims: Claims,
    /// The game time at which it next forgets those it has not seen.
    forgets: u64,
}

impl Village {
    /// What each villager of the batch does.
    ///
    /// # Errors
    ///
    /// When the host refuses a read or a change.
    pub fn think(
        &mut self,
        ctx: &mut Ctx,
        handle: Handle,
        batch: &MobBatch,
    ) -> Result<Vec<MobAnswer>, Error> {
        let mut mobs = batch
            .mobs
            .iter()
            .filter(|m| m.kind == "villager")
            .peekable();
        if mobs.peek().is_none() {
            return Ok(Vec::new());
        }
        let id = read::id(handle).map_err(Error::from)?;
        let world = ctx.world(&id)?;
        let (time, now) = (ctx.world_time(world)?, ctx.game_time(world)?);
        let mut answers = Vec::new();
        for mob in mobs {
            if self.villagers.len() >= MOST && !self.villagers.contains_key(&mob.number) {
                continue;
            }
            let villager = self
                .villagers
                .entry(mob.number)
                .or_insert_with(|| Villager {
                    mind: Townsfolk::new(DANGERS, mob.seed),
                    world: id.clone(),
                    uuid: mob.id,
                    feet: mob.feet,
                    lies: false,
                    seen: now,
                    sought_bed: false,
                    checks: now,
                    searches: now,
                });
            (villager.feet, villager.seen) = (mob.feet, now);
            villager.mind.activity = Activity::at(time, mob.baby);
            villager.look_at_bed(ctx, world, batch, now)?;
            let action = villager.mind.tick(batch.senses(mob), &mut Ground(handle));
            villager.change_blocks(ctx, world)?;
            self.claims.seek(ctx, world, mob, villager, now)?;
            answers.push(MobAnswer {
                number: mob.number,
                action,
            });
        }
        // One that is unloaded or far from every player is forgotten.
        if now >= self.forgets {
            self.forgets = now + FORGOTTEN;
            self.villagers.retain(|_, v| now < v.seen + FORGOTTEN);
        }
        Ok(answers)
    }

    /// Takes the points that a search found.
    ///
    /// # Errors
    ///
    /// When the host refuses the claim.
    pub fn found(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<BlockPos>>) -> Result<(), Error> {
        self.claims.found(ctx, reply)
    }

    /// Takes whether a villager got the point that it claimed.
    ///
    /// # Errors
    ///
    /// When the host refuses the next claim.
    pub fn claimed(&mut self, ctx: &mut Ctx, reply: &Answer<bool>) -> Result<(), Error> {
        self.claims.claimed(ctx, reply, &mut self.villagers)
    }

    /// A bell rang at `at`: the villagers who hear it hide.
    pub fn ring(&mut self, world: &str, at: BlockPos) {
        let at = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
        for villager in self.villagers.values_mut() {
            let feet = villager.feet;
            let far: f64 = (0..3).map(|i| (feet[i] - at[i]) * (feet[i] - at[i])).sum();
            if villager.world == world && far <= HEARD * HEARD {
                villager.mind.alarm = HIDES;
            }
        }
    }

    /// The mob with `uuid` died: orewyn frees its points, and its bed is no longer taken.
    ///
    /// # Errors
    ///
    /// When the host refuses the change of its bed.
    pub fn died(&mut self, ctx: &mut Ctx, uuid: u128) -> Result<(), Error> {
        let Some(number) = self
            .villagers
            .iter()
            .find_map(|(&n, v)| (v.uuid == uuid).then_some(n))
        else {
            return Ok(());
        };
        let Some(mut villager) = self.villagers.remove(&number) else {
            return Ok(());
        };
        let world = ctx.world(&villager.world)?;
        villager.occupy(ctx, world, false)
    }
}
