//! What the instance tells `fallow:mobs`: events, timers, answers and uses of blocks.

use orewyn::blocks::{BlockUse, Dispense, ItemCost, Level, Strike, StrikeOutcome};
use orewyn::cmd::Ran;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::bell;
use super::construct;
use super::dispense::dispensed;
use super::{EVERY, Foods, Mobs, TRAP_EVERY, axolotls, harvest};

#[orewyn::handlers(id = "fallow:mobs")]
impl Mobs {
    #[orewyn::react("orewyn:world/entity-damage")]
    fn damaged(&mut self, ctx: &mut Ctx, hit: &Reaction<EntityDamage>) {
        let event = hit.event;
        if event.entity.kind == "villager"
            && let Some(by) = event.attacker
        {
            self.golems.offended(by, event.entity.position);
        }
        self.sides.hit_a_mob(ctx, event);
        axolotls::hurt(ctx, &mut self.axolotls, event);
        self.endermen.hurt(event);
    }

    #[orewyn::react("orewyn:world/entity-death")]
    fn died(&mut self, ctx: &mut Ctx, died: &Reaction<EntityDeath>) {
        if let Err(e) = self.village.died(ctx, died.event.entity.uuid.0) {
            ctx.warn(format!("could not free a bed: {e}"));
        }
        axolotls::killed(ctx, &mut self.axolotls, died.event);
        if let Err(e) = self.endermen.died(ctx, died.event) {
            ctx.warn(format!("could not drop what an enderman carried: {e}"));
        }
    }

    #[orewyn::on("orewyn:player/interact-entity")]
    fn shearing(
        &mut self,
        ctx: &mut Ctx,
        used: &PlayerInteractEntity,
    ) -> Decisions<PlayerInteractEntity> {
        match self.gear.used(ctx, used) {
            Ok(true) => Decisions::new().cancel(),
            Ok(false) => Decisions::new(),
            Err(e) => {
                ctx.warn(format!("could not shear a mob: {e}"));
                Decisions::new()
            }
        }
    }

    #[orewyn::on("orewyn:world/projectile-hit")]
    fn dodged(&mut self, _ctx: &mut Ctx, hit: &ProjectileHit) -> Decisions<ProjectileHit> {
        if self.endermen.dodges(hit) {
            Decisions::new().cancel()
        } else {
            Decisions::new()
        }
    }

    /// A strike of a storm is the plugin's, so that the trap of the instance does not run.
    #[orewyn::on("orewyn:world/lightning-strike")]
    fn storm(&mut self, ctx: &mut Ctx, bolt: &LightningStrike) -> Decisions<LightningStrike> {
        if bolt.cause != LightningCause::Weather {
            return Decisions::new();
        }
        let world = ctx.event_world().to_string();
        match self.traps.strike(ctx, &world, bolt.position) {
            Ok(true) => Decisions::new().cancel(),
            Ok(false) => Decisions::new(),
            Err(e) => {
                ctx.warn(format!("could not run a strike of the storm: {e}"));
                Decisions::new()
            }
        }
    }

    #[orewyn::react("orewyn:player/attack")]
    fn swung(&mut self, ctx: &mut Ctx, swing: &Reaction<PlayerAttack>) {
        self.sides.attacked(ctx, swing.event);
    }

    #[orewyn::data_read]
    fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        self.handwork.read(ctx, reply);
        self.gear.read(ctx, reply);
        self.foxes.read(reply);
        self.porters.read(reply);
        self.golems.read(ctx, reply);
        self.endermen.read(ctx, reply);
    }

    #[orewyn::start]
    fn start(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        // Here too: after a reload the minds can choose before anyone asks for the types.
        self.foods = Foods::read(|tag| ctx.item_tag(tag))?;
        ctx.every("hives", 1)?;
        ctx.every("foxes", 1)?;
        ctx.every("pufferfish", 1)?;
        ctx.every("shearing", 1)?;
        ctx.every("strays", EVERY)?;
        ctx.every("traps", TRAP_EVERY)?;
        self.phantoms.start(ctx)?;
        Ok(())
    }

    #[orewyn::timer]
    fn tick(&mut self, ctx: &mut Ctx, name: &str) {
        let done = match name {
            "strays" => self.strays.try_one(ctx),
            "traps" => self.traps.tick(ctx),
            "phantoms" => self.phantoms.tick(ctx),
            "hives" => self.hives.tick(ctx),
            "foxes" => self.foxes.tick(ctx),
            "shearing" => self.gear.tick(ctx),
            _ => self.puffs.play(ctx),
        };
        if let Err(e) = done {
            ctx.warn(format!("could not run the {name}: {e}"));
        }
    }

    #[orewyn::visited]
    fn phantoms_appear(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        self.phantoms.visited(ctx, level, at);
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

    #[orewyn::command_ran]
    fn cats_counted(&mut self, ctx: &mut Ctx, ran: &Ran) {
        if let Err(e) = self.strays.counted(ctx, ran) {
            ctx.warn(format!("could not summon a stray cat: {e}"));
        }
    }

    #[orewyn::on_world("orewyn:world/chunk-loaded")]
    fn chunk_loaded(&mut self, ctx: &mut Ctx, event: &WorldEvent) {
        self.porters.world(&event.world);
        self.golems.world(&event.world);
        let Some(chunk) = event.chunk else {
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

    /// The head of a golem's pattern, set by a player or a dispenser.
    #[orewyn::built]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn built_golem(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        head: BlockState,
        _: Option<PlayerHandle>,
    ) -> bool {
        construct::built(ctx, level, at, head).unwrap_or_else(|e| {
            ctx.warn(format!("could not build a golem: {e}"));
            false
        })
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
    ) -> Option<ItemCost> {
        match self.hear_bell(ctx, level.world(), at) {
            Ok(true) => return None,
            Ok(false) => {}
            Err(e) => ctx.warn(format!("could not hear the bell: {e}")),
        }
        let taken = harvest(ctx, used.player, used.hand, at, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not take the honey: {e}"));
            false
        });
        taken.then_some(ItemCost::Keep)
    }

    /// A projectile that hits a bell rings it.
    #[orewyn::struck]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn struck_bell(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        strike: &Strike,
    ) -> StrikeOutcome {
        bell::struck(ctx, level, at, strike).unwrap_or_else(|e| {
            ctx.warn(format!(
                "could not ring the bell that a projectile hit: {e}"
            ));
            StrikeOutcome::Nothing
        })
    }

    #[orewyn::dispensed]
    #[allow(clippy::unused_self, reason = "a handler is a method of the plugin")]
    fn dispense_honey(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
        _facing: u8,
        item: &str,
    ) -> Option<Dispense> {
        dispensed(ctx, level, at, item).unwrap_or_else(|e| {
            ctx.warn(format!("could not take the honey for a dispenser: {e}"));
            None
        })
    }
}
