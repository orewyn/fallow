//! The plugins `fallow:mobs` and `fallow:mobs/<name>`, which this package and `plugins/fallow`
//! compile. `fallow:mobs` runs the mobs of each world that names it; a `fallow:mobs/<name>` holds
//! no code and only says that the mob of that name is on, but `fallow:mobs/villager`, which runs
//! the trade of villagers.

#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

use fallow_mobs::axolotls::Axolotls;
use fallow_mobs::hives::{Hives, harvest};
use fallow_mobs::{
    AXOLOTL, AmphibianMind, EVERY, Egg, Eggs, Foods, Kind, Porters, Schools, Strays, Village,
    any_gives, bites_with_effects, call_packs, mob_types, morning_gifts, scent, settle_mounts,
    spawn_lists, take_sides,
};
use orewyn::blocks::{BlockUse, Level};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::cmd::Ran;
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::nbt_data::Tag;
use orewyn::mobs::block_of;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;
use orewyn::world::host::worlds::read;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// What the axolotls ask of the instance.
#[path = "plugin/axolotls.rs"]
mod axolotls;
/// What pufferfish sound like.
#[path = "plugin/pufferfish.rs"]
mod pufferfish;
/// What a mob that digs does with the blocks, and the drop of an egg.
#[path = "plugin/burrow.rs"]
mod burrow;
/// The foes of the owners of pets.
#[path = "plugin/sides.rs"]
mod sides;
use sides::Sides;

/// Hearing the bell that a player rings.
#[path = "plugin/bell.rs"]
mod bell;
/// The switches of the mobs.
#[path = "plugin/switches.rs"]
mod switches;
pub(crate) use switches::*;
/// What the golems need of the instance.
#[path = "plugin/golems.rs"]
mod golems;
use golems::Golems;
/// The trade of villagers.
#[path = "plugin/villager.rs"]
mod villager;
pub(crate) use villager::Villager;

#[path = "plugin/foxes.rs"]
mod foxes;
use foxes::Foxes;

// The type that `provides` implements the contract on: `export!` defines it at the root of
// the crate.
use crate::__OrewynExports;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:mobs")]
#[derive(Default)]
pub(crate) struct Mobs {
    minds: Minds,
    /// What the tags of the food hold.
    foods: Foods,
    /// The beds that players got up from in the morning, until a batch has them.
    woken: Vec<[i32; 3]>,
    /// The hits of and on players since the last batch.
    sides: Sides,
    /// Counts the mornings' gifts apart.
    calls: u64,
    hives: Hives,
    eggs: Eggs,
    golems: Porters,
    /// The config says `hives = true`: the plugin runs the hives, in place of
    /// `vanilla:hives`.
    keeps_hives: bool,
    foxes: Foxes,
    schools: Schools,
    puffs: pufferfish::Puffs,
    strays: Strays,
    axolotls: Axolotls,
    village: Village,
    golems: Golems,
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

    #[orewyn::react("orewyn:world/entity-damage")]
    fn damaged(&mut self, ctx: &mut Ctx, event: &Reaction<EntityDamage>) {
        axolotls::hurt(ctx, &mut self.axolotls, event.event);
    }

    #[orewyn::react("orewyn:world/entity-death")]
    fn died(&mut self, ctx: &mut Ctx, event: &Reaction<EntityDeath>) {
        axolotls::killed(ctx, &mut self.axolotls, event.event);
    }

    #[orewyn::react("orewyn:world/entity-damage")]
    fn hit_a_mob(&mut self, ctx: &mut Ctx, hit: &Reaction<EntityDamage>) {
        self.sides.hit_a_mob(ctx, hit.event);
    }

    #[orewyn::react("orewyn:player/damage")]
    fn hit_a_player(&mut self, ctx: &mut Ctx, hit: &Reaction<PlayerDamage>) {
        self.sides.hit_a_player(ctx, hit.event);
    }

    #[orewyn::react("orewyn:world/entity-damage")]
    fn hit(&mut self, _: &mut Ctx, damage: &Reaction<EntityDamage>) {
        let event = &damage.event;
        if event.entity.kind == "villager"
            && let Some(by) = event.attacker
        {
            self.golems.offended(by, event.entity.position);
        }
    }

    #[orewyn::data_read]
    fn read(&mut self, _ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        self.golems.read(reply);
    }

    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // Here too: after a reload the minds can choose before anyone asks for the types.
        self.foods = Foods::read(|tag| ctx.item_tag(tag))?;
                // Only on request: Orewyn runs the hives unless `vanilla:hives` is off, and both
        // at once would count the time of each bee twice.
        self.keeps_hives = ctx.setting_as("hives") == Some(true);
        if self.keeps_hives {
            ctx.every("hives", 1)?;
        }
        ctx.every("foxes", 1)?;
        ctx.every("pufferfish", 1)?;
        ctx.every("strays", EVERY)?;
        Ok(())
    }

    #[orewyn::timer]
    fn tick(&mut self, ctx: &mut Ctx, name: &str) {
        let done = match name {
            "strays" => self.strays.try_one(ctx),
            "hives" => self.hives.tick(ctx),
            "foxes" => self.foxes.tick(ctx),
            _ => self.puffs.play(ctx),
        };
        if let Err(e) = done {
            ctx.warn(format!("could not run the {name}: {e}"));
        }
    }

    #[orewyn::data_read]
    fn read(&mut self, _: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        self.foxes.read(reply);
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
        self.golems.world(&event.world);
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

    #[orewyn::data_read]
    fn read(&mut self, _ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        self.golems.read(reply);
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
        let foods = Foods::read(|tag| ctx.item_tag(tag)).map_err(|e| e.to_string())?;
        let answer = types(&mob_types(is_on, &foods));
        self.foods = foods;
        Ok(answer)
    }

    fn spawns(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        Ok(spawns(&spawn_lists()))
    }

    fn think(&mut self, ctx: &mut Ctx, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut batch: MobBatch = decode(&mobs).ok_or("the mobs are not valid")?;
        call_packs(&mut batch);
        self.foxes.before(world, &mut batch);
        self.schools.lead(&mut batch);
        take_sides(&mut batch, &self.sides.take());
        settle_mounts(&mut batch);
        self.calls = self.calls.wrapping_add(1);
        let found = burrow::world(ctx, world);
        if let Ok(at) = found {
            scent(&mut batch, self.calls, |places| {
                burrow::diggable(ctx, at, places)
            });
        }
        let givers = morning_gifts(&batch, &mut self.woken, self.calls);
        let swimmers = &mut self.axolotls;
        let orders = self.golems.think(ctx, world, &mut batch);
        let orders = orders.unwrap_or_else(|e| {
            ctx.warn(format!("could not run the golems: {e}"));
            Vec::new()
        });
        // The village has the minds of the villagers.
        let orders = self.golems.before(ctx, world, &mut batch);
        let answers = self.minds.think(world, &encode(&batch), |name, seed| {
            if name != "axolotl" {
                let kind = Kind::of(name).filter(|kind| !matches!(kind, Kind::Villager));
                return kind.map(|kind| kind.mind(seed, &self.foods));
            }
            let mind = AmphibianMind::new(AXOLOTL, seed);
            swimmers.watch(seed, mind.notes());
            Some(Box::new(mind))
        })?;
        let villagers = if ctx.running_plugins().iter().any(|id| id == VILLAGER) {
            self.village.think(ctx, world, &batch).unwrap_or_else(|e| {
                ctx.warn(format!("could not run the villagers: {e}"));
                Vec::new()
            })
        } else {
            Vec::new()
        };
        let mut chosen: Vec<MobAnswer> = decode(&answers).ok_or("the answers are not valid")?;
        for answer in &mut chosen {
            answer.action.lays |= givers.contains(&answer.number);
        }
        let eggs: Vec<Egg> = self.eggs.take(&batch, &mut chosen, self.calls);
        if let Err(e) = found.and_then(|at| burrow::drop_eggs(ctx, at, &eggs)) {
            ctx.warn(format!("could not drop an egg: {e}"));
        }
        Porters::apply(orders, &mut chosen);
        bites_with_effects(&batch, &mut chosen, |feet| difficulty_at(ctx, world, feet));
        Golems::after(ctx, &batch, orders, &mut chosen);
        if self.keeps_hives {
            self.hives.arrive(&batch, &chosen);
        }
        axolotls::dry_out(ctx, self.axolotls.tick(&batch, &chosen));
        self.foxes.after(&batch, &chosen);
        self.puffs.note(world, &batch, &chosen);
        chosen.extend(villagers);
        Ok(encode(&chosen))
    }
}

/// The local difficulty of the chunk of `feet`, or 0 when the instance does not say.
fn difficulty_at(ctx: &mut Ctx, world: Handle, feet: [f64; 3]) -> f32 {
    let at = BlockPos::from(block_of(feet));
    let asked = read::id(world)
        .map_err(Error::from)
        .and_then(|name| ctx.world(&name))
        .and_then(|world| ctx.local_difficulty(world, at));
    asked.unwrap_or_else(|e| {
        ctx.warn(format!("could not read the local difficulty: {e}"));
        0.0
    })
}

