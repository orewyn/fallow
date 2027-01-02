//! What the foxes of `fallow:mobs` need of the instance beyond their minds: who sneaks, the
//! berries of the bush that one stands at, and whom each trusts, kept in its saved data.

use alloc::collections::{BTreeMap, BTreeSet};

use fallow_mobs::{Kin, Kind};
use orewyn::Uuid;
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// The most mobs and bushes that wait for the next tick.
const MOST: usize = 1024;
/// The blocks to the sides within which a mob picks the berries of a bush.
const AT: f64 = 1.5;
/// The key of vanilla for whom a fox trusts.
const TRUSTED: &str = "Trusted";

/// The world of a batch, where a mob stands at a bush that it found, and the bush.
struct Bush {
    world: Handle,
    at: BlockPos,
    by: Vec3,
}

/// What the plugin does for the wild mobs.
#[derive(Default)]
pub(crate) struct Foxes {
    kin: Kin,
    /// The players who sneak, as of the last tick.
    quiet: Vec<u128>,
    /// The mobs whose saved data has been asked for, and those to ask for.
    known: BTreeSet<u128>,
    unknown: Vec<u128>,
    asked: Vec<(Ticket, u128)>,
    /// The babies whose trust to save.
    born: Vec<(u128, Vec<u128>)>,
    /// The bush that each mob last found. It looks only now and then.
    found: BTreeMap<u128, BlockPos>,
    bushes: Vec<Bush>,
}

fn target(uuid: u128) -> Uuid {
    Uuid(uuid)
}

/// Every player with their UUID, from the query `players` of the manifest.
pub(super) fn people(ctx: &Ctx) -> Vec<(PlayerHandle, u128)> {
    let Some(query) = ctx.query("players") else {
        return Vec::new();
    };
    query
        .players()
        .zip(query.column::<[u8; 32]>("host:player/profile").iter())
        .filter_map(|(handle, profile)| {
            Some((handle, u128::from_be_bytes(*profile.first_chunk()?)))
        })
        .collect()
}

/// The UUIDs of `Trusted`, each as four numbers.
fn uuids(saved: &[Tag]) -> Vec<u128> {
    let all = saved.iter().flat_map(|tag| match tag {
        Tag::List(all) => all.as_slice(),
        _ => &[],
    });
    all.filter_map(|tag| {
        let Tag::IntArray(words) = tag else {
            return None;
        };
        let words: [i32; 4] = words.as_slice().try_into().ok()?;
        Some(
            words
                .iter()
                .fold(0, |id, &w| id << 32 | u128::from(w.cast_unsigned())),
        )
    })
    .collect()
}

fn saved(players: &[u128]) -> Tag {
    let words = |id: u128| {
        #[expect(clippy::cast_possible_truncation, reason = "one of four words")]
        let word = |i: u32| ((id >> (96 - 32 * i)) as u32).cast_signed();
        Tag::IntArray((0..4).map(word).collect())
    };
    let list = Tag::List(players.iter().map(|&p| words(p)).collect());
    Tag::Compound([(TRUSTED.into(), list)].into())
}

fn is_wild(kind: &str) -> bool {
    matches!(Kind::of(kind), Some(Kind::Walks(a)) if a.wild.is_some())
}

impl Foxes {
    /// Before the minds choose: who sneaks frightens nobody.
    pub(crate) fn before(&mut self, world: Handle, batch: &mut MobBatch) {
        self.kin.alarm(batch, &self.quiet);
        for mob in batch.mobs.iter().filter(|m| is_wild(&m.kind)) {
            if self.unknown.len() < MOST && !self.known.contains(&mob.id) {
                self.unknown.push(mob.id);
            }
            if let Some(looked) = mob.forage.and_then(|f| f.found) {
                if self.found.len() >= MOST {
                    self.found.pop_first();
                }
                match looked.flower {
                    Some(at) => self.found.insert(mob.id, at),
                    None => self.found.remove(&mob.id),
                };
            }
            let found = self.found.get(&mob.id).copied();
            let Some(at) = found.filter(|_| self.bushes.len() < MOST) else {
                continue;
            };
            let off = |block: i32, feet: f64| (f64::from(block) + 0.5 - feet).abs();
            let queued = self.bushes.iter().any(|b| b.at == at);
            if off(at.x, mob.feet.x) <= AT && off(at.z, mob.feet.z) <= AT && !queued {
                let by = mob.feet;
                self.bushes.push(Bush { world, at, by });
            }
        }
    }

    /// After the minds chose.
    pub(crate) fn after(&mut self, batch: &MobBatch, chosen: &[MobAnswer]) {
        let born = self.kin.born(batch, chosen);
        self.known.extend(born.iter().map(|(baby, _)| *baby));
        self.born.extend(born);
    }

    pub(crate) fn read(&mut self, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.asked.iter().position(|(t, _)| *t == reply.ticket) else {
            return;
        };
        let (_, mob) = self.asked.remove(at);
        if let Ok(data) = &reply.result {
            self.kin.trust(mob, uuids(data));
        }
    }

    /// What waits for a tick: who sneaks, what to save and read, and the berries to pick.
    pub(crate) fn tick(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // Without a wild mob there is nothing to do.
        if self.known.is_empty() && self.unknown.is_empty() {
            return Ok(());
        }
        let people = people(ctx);
        self.quiet.clear();
        for &(handle, uuid) in &people {
            if ctx.stance(handle)?.sneaking {
                self.quiet.push(uuid);
            }
        }
        for (mob, players) in core::mem::take(&mut self.born) {
            ctx.merge_data_tag(DataTarget::Entity(target(mob)), "", saved(&players))?;
        }
        for mob in core::mem::take(&mut self.unknown) {
            if self.known.len() >= MOST {
                self.known.pop_first();
            }
            if self.known.insert(mob) {
                let ticket = ctx.fetch_data(DataTarget::Entity(target(mob)), TRUSTED)?;
                self.asked.push((ticket, mob));
            }
        }
        self.pick(ctx, &people)
    }

    /// Picks the ripe berries of each bush that a mob stands at. The berries drop by it, and
    /// it picks them up.
    ///
    /// `ponytail:` only in worlds with a player, as a batch's handle names its world to no
    /// call. Upgrade path: a world handle of the contract that the SDK takes.
    fn pick(&mut self, ctx: &mut Ctx, people: &[(PlayerHandle, u128)]) -> Result<(), Error> {
        let bushes = core::mem::take(&mut self.bushes);
        if bushes.is_empty() {
            return Ok(());
        }
        let mut worlds = Vec::new();
        for &(player, _) in people {
            worlds.push(ctx.world_of(player)?);
        }
        for bush in bushes {
            // Its next look says what is there then.
            self.found.retain(|_, at| *at != bush.at);
            let of_bush = |w: &&WorldHandle| {
                let w = w.to_wit();
                (w.slot, w.generation) == (bush.world.slot, bush.world.generation)
            };
            let Some(&world) = worlds.iter().find(of_bush) else {
                continue;
            };
            let Some(state) = ctx.block(world, bush.at)? else {
                continue;
            };
            let name = ctx.block_state_name(state)?;
            if !["[age=2]", "[age=3]"].iter().any(|age| name.ends_with(age)) {
                continue;
            }
            let picked = ctx.block_state("minecraft:sweet_berry_bush[age=1]")?;
            ctx.set_blocks(world, &[(bush.at, picked)], true)?;
            let berry = Item::new("sweet_berries");
            ctx.spawn_item(world, bush.by, [0.0; 3], &berry, 0)?;
        }
        Ok(())
    }
}
