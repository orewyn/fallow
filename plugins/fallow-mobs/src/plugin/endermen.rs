//! What the endermen of `fallow:mobs` need of the instance: who looks at their eyes, where they
//! teleport, the water that hurts them and the blocks that they carry.
//!
//! `ponytail:` one that carries a block may despawn, as the instance keeps only one with an
//! item. Upgrade path: a persistence call.

use alloc::collections::BTreeMap;
use alloc::format;

use fallow_mobs::{Move, Temper};
use orewyn::Uuid;
use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobSense, MobTarget};
use orewyn::chunks::ticks::TickRandom;
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

#[path = "endermen/blocks.rs"]
mod blocks;
#[path = "endermen/events.rs"]
mod events;
#[path = "endermen/eyes.rs"]
mod eyes;
#[path = "endermen/warp.rs"]
mod warp;

const KIND: &str = "enderman";
/// The most endermen that are remembered.
const MOST: usize = 1024;
/// How much faster an angry one is: 0.15 on a speed of 0.3.
const ANGRY_SPEED: f32 = 1.5;
/// The ticks between two stare sounds.
const STARE_SOUND: u64 = 400;
/// The ticks that it keeps its target before daylight can make it leave.
const DAY_WAIT: u64 = 600;

/// What an enderman carries.
#[derive(Default, Clone, Copy, PartialEq)]
enum Carried {
    /// Its saved data has not said yet.
    #[default]
    Unknown,
    Nothing,
    Block(BlockState),
}

/// One enderman.
#[derive(Default)]
struct Enderman {
    temper: Temper,
    carried: Carried,
    asked: Option<Ticket>,
    /// How many spots it is to try, to get away from a projectile or a hurt.
    flee: u32,
    target: Option<u128>,
    since: u64,
    screamed: Option<u64>,
    angry: bool,
}

/// The endermen of the plugin.
#[derive(Default)]
pub(crate) struct Endermen {
    all: BTreeMap<u128, Enderman>,
    ticks: u64,
    random: Option<TickRandom>,
}

fn warn(ctx: &mut Ctx, what: &str, done: Result<(), Error>) {
    if let Err(e) = done {
        ctx.warn(format!("could not {what} for an enderman: {e}"));
    }
}

fn is_day(ctx: &mut Ctx, world: WorldHandle) -> Result<bool, Error> {
    Ok(ctx.dimension(world)? == "minecraft:overworld" && ctx.world_time(world)? % 24000 < 12000)
}

/// Whether the sky is open over the block `at`.
fn under_sky(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<bool, Error> {
    let top = ctx.height(world, HeightKind::MotionBlocking, at)?;
    Ok(top.is_some_and(|top| top <= at.y))
}

/// Water and rain hurt it.
fn douse(ctx: &mut Ctx, world: WorldHandle, mob: &MobSense) -> Result<(), Error> {
    let at = orewyn::mobs::block_of(mob.feet);
    let Some(state) = ctx.block(world, at)? else {
        return Ok(());
    };
    let mut wet = ctx.block_state_name(state)?.starts_with("minecraft:water");
    if !wet && ctx.weather(world)? != Weather::Clear {
        let rains = match ctx.biomes(world, &[at])?.into_iter().next().flatten() {
            Some(biome) => {
                let climate = ctx.biome_climate(biome)?;
                climate.precipitation && climate.temperature >= 0.15
            }
            None => false,
        };
        wet = rains && under_sky(ctx, world, at)?;
    }
    if wet {
        ctx.damage_any(Uuid(mob.id), "minecraft:drown", 1.0)?;
    }
    Ok(())
}

impl Endermen {
    fn random(&mut self) -> &mut TickRandom {
        self.random
            .get_or_insert_with(|| TickRandom::new(&[0x0e4d]))
    }

    /// The enderman of the UUID, made when it is not known yet.
    fn of(&mut self, id: u128) -> &mut Enderman {
        if self.all.len() >= MOST && !self.all.contains_key(&id) {
            self.all.pop_first();
        }
        self.all.entry(id).or_default()
    }

    /// Takes in what an enderman carries, from its saved data.
    pub(crate) fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let asked = |e: &&mut Enderman| e.asked == Some(reply.ticket);
        let Some(one) = self.all.values_mut().find(asked) else {
            return;
        };
        one.asked = None;
        let saved = reply.result.as_ref().ok().and_then(|tags| tags.first());
        let state = saved.and_then(|tag| blocks::state_of(ctx, tag));
        one.carried = state.map_or(Carried::Nothing, Carried::Block);
    }

    /// After the minds chose: what each enderman of the batch of `world` does besides.
    pub(crate) fn after(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        chosen: &mut Vec<MobAnswer>,
    ) {
        self.ticks = self.ticks.wrapping_add(1);
        let mobs = batch.mobs.iter().filter(|m| m.kind == KIND);
        let mut seen = None;
        for mob in mobs {
            let watchers = seen.get_or_insert_with(|| eyes::Watchers::of(ctx, batch));
            let stared = watchers.around(ctx, world, mob);
            if !chosen.iter().any(|a| a.number == mob.number) {
                chosen.push(MobAnswer {
                    number: mob.number,
                    action: orewyn::chunks::mobs::MobAction::facing(mob.yaw),
                });
            }
            let Some(answer) = chosen.iter_mut().find(|a| a.number == mob.number) else {
                continue;
            };
            let done = self.one(ctx, world, mob, &stared, answer);
            warn(ctx, "run a tick", done);
        }
    }

    fn one(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        mob: &MobSense,
        stared: &[eyes::Seen],
        answer: &mut MobAnswer,
    ) -> Result<(), Error> {
        let ticks = self.ticks;
        let mut random = self.random().clone();
        let day = is_day(ctx, world)?;
        let one = self.of(mob.id);
        if one.carried == Carried::Unknown && one.asked.is_none() {
            let target = DataTarget::Entity(Uuid(mob.id));
            one.asked = Some(ctx.fetch_data(target, "carriedBlockState")?);
        }
        let near: Vec<_> = stared.iter().map(|s| s.provoker).collect();
        let mood = one.temper.tick(&near, mob.hurt_by, &mut random);
        let endermite = mob.near.iter().find(|m| m.kind == "endermite");
        let target = mood.target.or_else(|| endermite.map(|m| m.id));
        if target != one.target {
            (one.target, one.since) = (target, ticks);
        }
        answer.action.target = match target {
            Some(id) => MobTarget::Entity(id),
            None if mob.target.is_some() => MobTarget::Nobody,
            None => MobTarget::Keep,
        };
        if mood.frozen {
            answer.action.drive = orewyn::chunks::physics::Drive::default();
            answer.action.drive.floats = true;
        } else if target.is_some() {
            answer.action.drive.speed *= ANGRY_SPEED;
        }
        let angry = target.is_some();
        if angry != one.angry {
            one.angry = angry;
            answer.action.looks = core::mem::take(&mut answer.action.looks).flag("angry", angry);
        }
        if mood.screams && one.screamed.is_none_or(|at| ticks >= at + STARE_SOUND) {
            one.screamed = Some(ticks);
            if let Some(by) = stared.iter().find(|s| s.provoker.stares) {
                ctx.play_sound_at(world, &Sound::new("entity.enderman.stare"), by.feet)?;
            }
        }
        douse(ctx, world, mob)?;
        let prey = stared.iter().find(|s| Some(s.provoker.id) == target);
        let mut go = match mood.moves {
            Move::Stay => None,
            Move::Flee => Some((None, 1)),
            Move::Close => prey.map(|p| (Some(p.eye), 1)),
        };
        if day
            && ticks >= one.since + DAY_WAIT
            && random.next_below(25) == 0
            && under_sky(ctx, world, orewyn::mobs::block_of(mob.feet))?
        {
            one.temper.calm();
            one.target = None;
            answer.action.target = MobTarget::Nobody;
            go = Some((None, 1));
        }
        let flee = core::mem::take(&mut one.flee);
        if flee > 0 {
            go = Some((None, flee));
        }
        if let Some((toward, tries)) = go
            && let Some(spot) = warp::find(ctx, world, mob.feet, toward, tries, &mut random)?
        {
            answer.action.teleport = Some(spot);
            let sound = Sound::new("entity.enderman.teleport");
            ctx.play_sound_at(world, &sound, mob.feet)?;
            ctx.play_sound_at(world, &sound, spot)?;
        }
        blocks::carry(ctx, world, mob, one, answer, &mut random)?;
        self.random = Some(random);
        Ok(())
    }
}
