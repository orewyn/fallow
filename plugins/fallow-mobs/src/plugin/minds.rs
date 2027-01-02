//! The contract of the mobs: their types, where they spawn and what each does in a tick.

use super::{
    __OrewynExports, AXOLOTL, AmphibianMind, Box, Ctx, Egg, Error, Foods, Golems, Handle, Kind,
    MobAnswer, MobBatch, Mobs, Porters, String, ToString, VILLAGER, Vec, axolotls,
    bites_with_effects, block_of, burrow, decode, encode, format, is_off, light, mark_lit,
    mob_types, morning_gifts, read, scent, settle_mounts, sights, spawn_lists, spawns, take_sides,
    types,
};
use orewyn::chunks::Vec3;
use orewyn::prelude::WorldHandle;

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
        self.traps.runs(world.slot, world.generation);
        self.phantoms.runs(world.slot, world.generation);
        let on = ctx.running_plugins();
        let is_on = |name: &str| switched_on(&on, name);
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
        sights::before_minds(&mut self.sights, world, &mut batch);
        mark_lit(&mut batch, |places| light::bright(ctx, world, places));
        self.foxes.before(world, &mut batch);
        self.schools.lead(&mut batch);
        let on = ctx.running_plugins();
        // A villager stays: the golems of its village look after it.
        batch
            .mobs
            .retain(|m| m.kind == "villager" || !is_off(&m.kind, |name| switched_on(&on, name)));
        take_sides(&mut batch, &self.sides.take());
        if let Err(e) = found_world(ctx, world).and_then(|at| self.jockeys.think(ctx, at, &batch)) {
            ctx.warn(format!("could not put a rider on a spider: {e}"));
        }
        settle_mounts(&mut batch);
        self.calls = self.calls.wrapping_add(1);
        let found = burrow::world(ctx, world);
        if let Ok(at) = found {
            scent(&mut batch, self.calls, |places| {
                burrow::diggable(ctx, at, places)
            });
        }
        if let Ok(at) = found
            && let Err(e) = self.mornings.watch(ctx, at, &mut self.woken)
        {
            ctx.warn(format!("could not see who got up: {e}"));
        }
        let givers = morning_gifts(&batch, &mut self.woken, self.calls);
        let swimmers = &mut self.axolotls;
        let carried = self.porters.think(ctx, world, &mut batch);
        let carried = carried.unwrap_or_else(|e| {
            ctx.warn(format!("could not run the copper golems: {e}"));
            Vec::new()
        });
        let orders = self.golems.before(ctx, world, &mut batch);
        // The village has the minds of the villagers.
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
        Porters::apply(carried, &mut chosen);
        let hard = light::difficulty_for_bites(ctx, world, &batch);
        bites_with_effects(
            &batch,
            &mut chosen,
            |feet| difficulty_at(ctx, world, feet),
            || hard,
        );
        Golems::after(ctx, &batch, orders, &mut chosen);
        match found_world(ctx, world) {
            Ok(at) => self.handwork.clicked(ctx, at, &batch, &mut chosen),
            Err(e) => ctx.warn(format!("could not answer the clicks: {e}")),
        }
        self.hives.arrive(&batch, &chosen);
        axolotls::dry_out(ctx, self.axolotls.tick(&batch, &chosen));
        self.foxes.after(&batch, &chosen);
        self.puffs.note(world, &batch, &chosen);
        chosen.extend(villagers);
        Ok(encode(&chosen))
    }
}

/// The world of the handle of the contract.
pub(super) fn found_world(ctx: &mut Ctx, world: Handle) -> Result<WorldHandle, Error> {
    let name = read::id(world).map_err(Error::from)?;
    ctx.world(&name)
}

/// The local difficulty of the chunk of `feet`, or 0 when the instance does not say.
fn difficulty_at(ctx: &mut Ctx, world: Handle, feet: Vec3) -> f32 {
    let at = block_of(feet);
    let asked = found_world(ctx, world).and_then(|world| ctx.local_difficulty(world, at));
    asked.unwrap_or_else(|e| {
        ctx.warn(format!("could not read the local difficulty: {e}"));
        0.0
    })
}

/// Whether the plugin of the mob `name` is among those that run.
fn switched_on(running: &[String], name: &str) -> bool {
    running
        .iter()
        .any(|id| id.strip_prefix("fallow:mobs/") == Some(name))
}
