//! The players of a tick, and the trial spawners of the chunks around them.

use fallow_trials::{Block, FullConfig, Phase, Spawner, block_of, tick};
use orewyn::blocks::BlockEntity;
use orewyn::nbt::{self, Tag};
use orewyn::prelude::*;

use super::Mobs;
use super::room::Around;

/// The ticks between two searches around a player.
const SEARCH_EVERY: u64 = 20;
/// The ticks a loaded mob has to show up.
const LOAD_GRACE: u64 = 100;
/// The type of the block entity.
const ID: &str = "minecraft:trial_spawner";
/// The keys that say how a spawner runs.
const SETTINGS: [&str; 4] = [
    "normal_config",
    "ominous_config",
    "target_cooldown_length",
    "required_player_range",
];

/// A player of this tick.
pub(super) struct Person {
    pub handle: PlayerHandle,
    pub uuid: u128,
    pub world: WorldHandle,
    pub position: [f64; 3],
}

/// Every player, from the query of the manifest.
pub(super) fn people(ctx: &Ctx) -> Vec<Person> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    query
        .players()
        .zip(query.column::<[u8; 32]>("host:player/profile").iter())
        .zip(query.column::<[u8; 40]>("host:player/position").iter())
        .filter_map(|((handle, profile), row)| {
            let uuid = u128::from_be_bytes(*profile.first_chunk()?);
            let number = |at: usize| row.get(at..)?.first_chunk().copied();
            let [x, y, z] = [8, 16, 24].map(|at| number(at).map(f64::from_le_bytes));
            Some(Person {
                handle,
                uuid,
                world: ctx.world_of(handle).ok()?,
                position: [x?, y?, z?],
            })
        })
        .collect()
}

/// A trial spawner of a loaded chunk.
pub(super) struct Known {
    pub world: WorldHandle,
    pub at: [i32; 3],
    spawner: Spawner,
    config: FullConfig,
    /// The block entity, whose other keys stay.
    entity: Vec<(String, Tag)>,
}

/// Adds the spawners of the chunks around some of the players. Each player's
/// turn comes once in [`SEARCH_EVERY`] ticks.
// ponytail: the 3 by 3 chunks reach 16 blocks; a spawner with a longer
// `required_player_range` wakes only that near.
pub(super) fn spawners(ctx: &mut Ctx, people: &[Person], known: &mut Vec<Known>) {
    let turn = ctx.tick() % SEARCH_EVERY;
    for (i, person) in (0u64..).zip(people) {
        if i % SEARCH_EVERY != turn {
            continue;
        }
        let [x, _, z] = block_of(person.position);
        let [cx, cz] = [x >> 4, z >> 4];
        let around: Vec<[i32; 2]> = (-1..=1)
            .flat_map(|x| (-1..=1).map(move |z| [cx + x, cz + z]))
            .collect();
        // Fails only for a stale world, which the next search does not have.
        let Ok(found) = ctx.block_entities(person.world, &around) else {
            continue;
        };
        for entity in found {
            let at = [entity.at.x, entity.at.y, entity.at.z];
            // Most block entities are none of ours, and need no parsing.
            if !entity.nbt.windows(ID.len()).any(|w| w == ID.as_bytes()) {
                continue;
            }
            let same = |k: &&mut Known| k.world == person.world && k.at == at;
            let now = ctx.game_time(person.world).unwrap_or(0);
            match known.iter_mut().find(same) {
                Some(old) => old.refresh(&entity, now),
                None => known.extend(Known::read(person.world, &entity, now)),
            }
        }
    }
}

impl Known {
    /// Reads the spawner again if something else gave it other settings.
    fn refresh(&mut self, found: &BlockEntity, now: u64) {
        let Ok(Tag::Compound(fresh)) = nbt::read_unnamed(&found.nbt) else {
            return;
        };
        let differs = SETTINGS.iter().any(|key| {
            let get = |of: &[(String, Tag)]| of.iter().find(|(n, _)| n == key).cloned();
            get(&self.entity) != get(&fresh)
        });
        if differs && let Some(new) = Self::read(self.world, found, now) {
            *self = new;
        }
    }

    fn read(world: WorldHandle, found: &BlockEntity, now: u64) -> Option<Self> {
        let Tag::Compound(entity) = nbt::read_unnamed(&found.nbt).ok()? else {
            return None;
        };
        let id = entity.iter().find(|(n, _)| n == "id")?;
        if !matches!(&id.1, Tag::String(id) if id == ID) {
            return None;
        }
        Some(Self {
            world,
            at: [found.at.x, found.at.y, found.at.z],
            spawner: {
                let mut spawner = Spawner::read(&entity);
                // The chunks of saved mobs may load after the spawner's.
                for mob in &mut spawner.mobs {
                    mob.spawned_at = now + LOAD_GRACE;
                }
                spawner
            },
            // ponytail: a named config is read again for each spawner that
            // loads; cache them if a chamber costs.
            config: FullConfig::of_entity(&entity, |path| orewyn::vanilla_data::read(path).ok()),
            entity,
        })
    }

    /// One tick; `false` when the block is no loaded trial spawner any more.
    pub(super) fn tick(&mut self, ctx: &mut Ctx, people: &[Person], mobs: &mut Mobs) -> bool {
        let Some(mut block) = shown(ctx, self.world, self.at) else {
            return false;
        };
        let (before, was) = (self.spawner.clone(), block);
        let mut room = Around::new(ctx, self.world, self.at, &self.config, people, mobs);
        tick(&mut self.spawner, &mut block, &self.config, &mut room);
        if (block != was || self.spawner != before)
            && let Err(e) = self.save(ctx, block, block != was)
        {
            ctx.warn(alloc::format!("a trial spawner was not saved: {e}"));
        }
        true
    }

    fn save(&mut self, ctx: &mut Ctx, block: Block, changed: bool) -> Result<(), Error> {
        if changed {
            let state = ctx.block_state(&alloc::format!(
                "minecraft:trial_spawner[ominous={},trial_spawner_state={}]",
                block.ominous,
                block.phase.name()
            ))?;
            ctx.set_blocks(self.world, &[(self.at, state)], false)?;
        }
        self.spawner.write(&mut self.entity);
        let mut nbt = Vec::from([10]);
        nbt::write_payload(&Tag::Compound(self.entity.clone()), &mut nbt);
        let at = self.at.into();
        ctx.set_block_entities(self.world, &[BlockEntity { at, nbt }])
    }
}

/// What the block at `at` shows, if it is a loaded trial spawner.
fn shown(ctx: &mut Ctx, world: WorldHandle, at: [i32; 3]) -> Option<Block> {
    let state = ctx.block(world, at).ok()??;
    let name = ctx.block_state_name(state).ok()?;
    let properties = name
        .strip_prefix("minecraft:trial_spawner[")?
        .strip_suffix(']')?;
    let get = |key: &str| {
        properties
            .split(',')
            .find_map(|p| p.strip_prefix(key)?.strip_prefix('='))
    };
    Some(Block {
        phase: Phase::named(get("trial_spawner_state")?)?,
        ominous: get("ominous")? == "true",
    })
}
