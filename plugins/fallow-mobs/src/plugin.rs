//! The plugins `fallow:mobs` and `fallow:mobs/<name>`, which this package and `plugins/fallow`
//! compile. `fallow:mobs` runs the mobs of each world that names it; a `fallow:mobs/<name>` holds
//! no code and only says that the mob of that name is on, but `fallow:mobs/villager`, which runs
//! the trade of villagers.

#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

use fallow_mobs::axolotls::Axolotls;
use fallow_mobs::divers::Divers;
use fallow_mobs::hives::{Hives, harvest};
use fallow_mobs::{
    AXOLOTL, AmphibianMind, DOLPHIN, DiverMind, Kind, call_packs, mob_types, morning_gifts,
    spawn_lists,
};
use orewyn::blocks::{BlockUse, Level};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// What the axolotls ask of the instance.
#[path = "plugin/axolotls.rs"]
mod axolotls;
/// What the dolphins ask of the instance.
#[path = "plugin/dolphins.rs"]
mod dolphins;
/// The trade of villagers.
#[path = "plugin/villager.rs"]
mod villager;
pub(crate) use villager::Villager;

// The type that `provides` implements the contract on: `export!` defines it at the root of
// the crate.
use crate::__OrewynExports;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:mobs")]
#[derive(Default)]
pub(crate) struct Mobs {
    minds: Minds,
    /// The beds that players got up from in the morning, until a batch has them.
    woken: Vec<[i32; 3]>,
    /// Counts the mornings' gifts apart.
    calls: u64,
    hives: Hives,
    /// The config says `hives = true`: the plugin runs the hives, in place of
    /// `vanilla:hives`.
    keeps_hives: bool,
    axolotls: Axolotls,
    dolphins: Divers<WorldHandle>,
}

/// The most beds that wait for a batch of their world.
const MOST_WOKEN: usize = 64;

#[orewyn::handlers(id = "fallow:mobs")]
impl Mobs {
    #[orewyn::react("orewyn:player/wake")]
    fn got_up(&mut self, _: &mut Ctx, woke: &Reaction<PlayerWake>) {
        if woke.event.reason == WakeReason::Day && self.woken.len() < MOST_WOKEN {
            self.woken.push(woke.event.bed.into());
        }
    }

    #[orewyn::react("orewyn:world/entity-damage")]
    fn damaged(&mut self, ctx: &mut Ctx, event: &Reaction<EntityDamage>) {
        axolotls::hurt(ctx, &mut self.axolotls, event.event);
    }

    #[orewyn::react("orewyn:world/entity-death")]
    fn died(&mut self, ctx: &mut Ctx, event: &Reaction<EntityDeath>) {
        axolotls::killed(ctx, &mut self.axolotls, event.event);
    }

    #[orewyn::react("orewyn:player/interact-entity")]
    fn used(&mut self, ctx: &mut Ctx, event: &Reaction<PlayerInteractEntity>) {
        dolphins::used(ctx, &mut self.dolphins, event.event);
    }

    #[orewyn::located]
    fn located(&mut self, _: &mut Ctx, reply: &Answer<Option<BlockPos>>) {
        dolphins::located(&mut self.dolphins, reply);
    }

    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // Only on request: orewyn runs the hives unless `vanilla:hives` is off, and both
        // at once would count the time of each bee twice.
        self.keeps_hives = ctx.setting_as("hives") == Some(true);
        if self.keeps_hives {
            ctx.every("hives", 1)?;
        }
        Ok(())
    }

    #[orewyn::timer]
    fn tick_hives(&mut self, ctx: &mut Ctx, _name: &str) {
        if let Err(e) = self.hives.tick(ctx) {
            ctx.warn(format!("could not run the hives: {e}"));
        }
    }

    #[orewyn::on_world("orewyn:world/chunk-loaded")]
    fn chunk_loaded(&mut self, ctx: &mut Ctx, event: &WorldEvent) {
        let Some(chunk) = event.chunk.filter(|_| self.keeps_hives) else {
            return;
        };
        let done = ctx
            .world(&event.world)
            .and_then(|world| self.hives.loaded(ctx, world, chunk));
        if let Err(e) = done {
            ctx.warn(format!("could not look for hives: {e}"));
        }
    }

    #[orewyn::placed]
    fn placed(&mut self, _ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
        self.hives.found(level.world(), at);
    }

    /// Finds a hive again after a reload.
    #[orewyn::random_tick]
    fn seen(&mut self, _ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.hives.found(level.world(), at);
    }

    #[orewyn::use_block]
    fn take_honey(
        &mut self,
        ctx: &mut Ctx,
        _level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> bool {
        if !self.keeps_hives {
            return false;
        }
        harvest(ctx, used.player, used.hand, at, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not take the honey: {e}"));
            false
        })
    }
}

#[orewyn::provides("orewyn:mobs/api@0.1")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl Mobs {
    fn types(&mut self, ctx: &mut Ctx, _world: Handle) -> Result<Vec<u8>, String> {
        let on = ctx.running_plugins();
        let is_on = |name: &str| {
            on.iter()
                .any(|id| id.strip_prefix("fallow:mobs/") == Some(name))
        };
        Ok(types(&mob_types(is_on)))
    }

    fn spawns(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        Ok(spawns(&spawn_lists()))
    }

    fn think(&mut self, ctx: &mut Ctx, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut batch: MobBatch = decode(&mobs).ok_or("the mobs are not valid")?;
        call_packs(&mut batch);
        self.calls = self.calls.wrapping_add(1);
        let givers = morning_gifts(&batch, &mut self.woken, self.calls);
        let (amphibians, divers) = (&mut self.axolotls, &mut self.dolphins);
        let answers = self
            .minds
            .think(world, &encode(&batch), |name, seed| match name {
                "axolotl" => {
                    let mind = AmphibianMind::new(AXOLOTL, seed);
                    amphibians.watch(seed, mind.notes());
                    Some(Box::new(mind))
                }
                "dolphin" => {
                    let mind = DiverMind::new(DOLPHIN, seed);
                    divers.watch(seed, mind.notes());
                    Some(Box::new(mind))
                }
                _ => Kind::of(name).map(|kind| kind.mind(seed)),
            })?;
        dolphins::tick(ctx, &mut self.dolphins, &batch);
        let swims = batch.mobs.iter().any(|m| m.kind == "axolotl");
        if givers.is_empty() && !self.keeps_hives && !swims {
            return Ok(answers);
        }
        let mut chosen: Vec<MobAnswer> = decode(&answers).ok_or("the answers are not valid")?;
        for answer in &mut chosen {
            answer.action.lays |= givers.contains(&answer.number);
        }
        if self.keeps_hives {
            self.hives.arrive(&batch, &chosen);
        }
        axolotls::dry_out(ctx, self.axolotls.tick(&batch, &chosen));
        Ok(encode(&chosen))
    }
}

/// The plugins that turn one mob on, each with its struct.
macro_rules! switches {
    ($($name:ident = $id:literal),* $(,)?) => {$(
        /// A switch of one mob.
        #[orewyn::plugin(id = $id)]
        #[derive(Default)]
        pub(crate) struct $name;

        #[orewyn::handlers(id = $id)]
        impl $name {}
    )*};
}

switches!(
    Armadillo = "fallow:mobs/armadillo",
    Axolotl = "fallow:mobs/axolotl",
    Bat = "fallow:mobs/bat",
    Bee = "fallow:mobs/bee",
    Cat = "fallow:mobs/cat",
    Chicken = "fallow:mobs/chicken",
    Cod = "fallow:mobs/cod",
    Cow = "fallow:mobs/cow",
    Dolphin = "fallow:mobs/dolphin",
    GlowSquid = "fallow:mobs/glow_squid",
    Goat = "fallow:mobs/goat",
    Mooshroom = "fallow:mobs/mooshroom",
    Ocelot = "fallow:mobs/ocelot",
    Pig = "fallow:mobs/pig",
    PolarBear = "fallow:mobs/polar_bear",
    Pufferfish = "fallow:mobs/pufferfish",
    Rabbit = "fallow:mobs/rabbit",
    Salmon = "fallow:mobs/salmon",
    Sheep = "fallow:mobs/sheep",
    Squid = "fallow:mobs/squid",
    TropicalFish = "fallow:mobs/tropical_fish",
    Wolf = "fallow:mobs/wolf",
);
