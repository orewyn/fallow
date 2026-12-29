//! The plugins `fallow:mobs` and `fallow:mobs/<name>`, which this package and `plugins/fallow`
//! compile. `fallow:mobs` runs the mobs of each world that names it; a `fallow:mobs/<name>` holds
//! no code and only says that the mob of that name is on, but `fallow:mobs/villager`, which runs
//! the trade of villagers.

#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

use fallow_mobs::hives::{Hives, harvest};
use fallow_mobs::{
    EVERY, Kind, Strays, Village, call_packs, mob_types, morning_gifts, spawn_lists,
};
use orewyn::blocks::{BlockUse, Level};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::cmd::Ran;
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::prelude::*;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// Hearing the bell that a player rings.
#[path = "plugin/bell.rs"]
mod bell;
/// The switches of the mobs.
#[path = "plugin/switches.rs"]
mod switches;
pub(crate) use switches::*;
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
    strays: Strays,
    village: Village,
}

/// The switch of the villager's mind and trade.
const VILLAGER: &str = "fallow:mobs/villager";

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

    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // Only on request: orewyn runs the hives unless `vanilla:hives` is off, and both
        // at once would count the time of each bee twice.
        self.keeps_hives = ctx.setting_as("hives") == Some(true);
        if self.keeps_hives {
            ctx.every("hives", 1)?;
        }
        ctx.every("strays", EVERY)?;
        Ok(())
    }

    #[orewyn::timer]
    fn tick(&mut self, ctx: &mut Ctx, name: &str) {
        if name == "strays" {
            if let Err(e) = self.strays.try_one(ctx) {
                ctx.warn(format!("could not try a stray cat: {e}"));
            }
        } else if let Err(e) = self.hives.tick(ctx) {
            ctx.warn(format!("could not run the hives: {e}"));
        }
    }

    #[orewyn::points_found]
    fn beds(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<BlockPos>>) {
        if let Err(e) = self.strays.beds(ctx, reply) {
            ctx.warn(format!("could not count the cats: {e}"));
        }
        if let Err(e) = self.village.found(ctx, reply) {
            ctx.warn(format!("could not claim a point: {e}"));
        }
    }

    #[orewyn::point_claimed]
    fn claimed(&mut self, ctx: &mut Ctx, reply: &Answer<bool>) {
        if let Err(e) = self.village.claimed(ctx, reply) {
            ctx.warn(format!("could not claim a point: {e}"));
        }
    }

    #[orewyn::react("orewyn:world/entity-death")]
    fn mob_died(&mut self, ctx: &mut Ctx, died: &Reaction<EntityDeath>) {
        if let Err(e) = self.village.died(ctx, died.event.entity.uuid) {
            ctx.warn(format!("could not free a bed: {e}"));
        }
    }

    #[orewyn::command_ran]
    fn cats_counted(&mut self, ctx: &mut Ctx, ran: &Ran) {
        if let Err(e) = self.strays.counted(ctx, ran) {
            ctx.warn(format!("could not summon a stray cat: {e}"));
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

    /// A use of a hive, or of a bell, which villagers hear.
    #[orewyn::use_block]
    fn used_block(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        used: BlockUse,
        item: &str,
    ) -> bool {
        match self.hear_bell(ctx, level.world(), at) {
            Ok(true) => return false,
            Ok(false) => {}
            Err(e) => ctx.warn(format!("could not hear the bell: {e}")),
        }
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
    fn types(&mut self, ctx: &mut Ctx, world: Handle) -> Result<Vec<u8>, String> {
        self.strays.runs(world.slot, world.generation);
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
        // The village has the minds of the villagers.
        let answers = self.minds.think(world, &encode(&batch), |name, seed| {
            let kind = Kind::of(name).filter(|kind| !matches!(kind, Kind::Villager));
            kind.map(|kind| kind.mind(seed))
        })?;
        let villagers = if ctx.running_plugins().iter().any(|id| id == VILLAGER) {
            self.village.think(ctx, world, &batch).unwrap_or_else(|e| {
                ctx.warn(format!("could not run the villagers: {e}"));
                Vec::new()
            })
        } else {
            Vec::new()
        };
        if givers.is_empty() && !self.keeps_hives && villagers.is_empty() {
            return Ok(answers);
        }
        let mut chosen: Vec<MobAnswer> = decode(&answers).ok_or("the answers are not valid")?;
        for answer in &mut chosen {
            answer.action.lays |= givers.contains(&answer.number);
        }
        if self.keeps_hives {
            self.hives.arrive(&batch, &chosen);
        }
        chosen.extend(villagers);
        Ok(encode(&chosen))
    }
}
