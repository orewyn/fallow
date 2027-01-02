//! The witches of a world: what they throw and drink, beside the minds that walk them.
//!
//! `ponytail:` a witch takes the full harm of its own potions, a death by a potion does not
//! name it, and one that throws at a mob takes it to be well. Upgrade paths: the shooter of
//! `spawn_projectile` and the health and effects of a mob in Orewyn.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;

use fallow_mobs::witches::{
    DRINK_TICKS, Drink, Need, THROW_EVERY, THROW_WITHIN, WITCH_HEALTH, drunk, ground, throw, thrown,
};
use orewyn::Uuid;
use orewyn::chunks::mobs::{MobAnswer, MobBatch, MobSense, MobTarget};
use orewyn::chunks::ticks::TickRandom;
use orewyn::nbt_data::{Compound, DataTarget, Tag};
use orewyn::prelude::*;

#[path = "witches/facts.rs"]
mod facts;
use facts::{bottle, place, say, under_water, victim};

/// The ticks between two reads of a witch.
const READ_EVERY: u32 = 10;
/// The most witches that are remembered.
const MOST: usize = 1024;

/// What is known of one witch.
#[derive(Debug, Default)]
struct Witch {
    asked: Option<Ticket>,
    stale: u32,
    hurt: bool,
    burning: bool,
    effects: BTreeSet<String>,
    /// The ticks until it throws again.
    wait: u32,
    /// What it drinks, and the ticks left.
    drinks: Option<(Drink, u32)>,
}

#[derive(Debug, Default)]
pub(super) struct Witches {
    known: BTreeMap<u128, Witch>,
    random: Option<TickRandom>,
}

impl Witch {
    fn read(&mut self, data: &Compound) {
        if let Some(&Tag::Float(health)) = data.get("Health") {
            self.hurt = health < WITCH_HEALTH;
        }
        self.burning = matches!(data.get("Fire"), Some(&Tag::Short(fire)) if fire > 0);
        self.effects.clear();
        let Some(Tag::List(list)) = data.get("active_effects") else {
            return;
        };
        for effect in list {
            if let Tag::Compound(effect) = effect
                && let Some(Tag::String(id)) = effect.get("id")
            {
                self.effects.insert(id.clone());
            }
        }
    }

    fn has(&self, effect: &str) -> bool {
        self.effects.contains(effect)
    }
}

fn roll(random: &mut TickRandom) -> f32 {
    #[expect(clippy::cast_precision_loss, reason = "below 1,000")]
    let part = random.next_below(1_000) as f32;
    part / 1_000.0
}

impl Witches {
    /// Takes in the data of a witch that was asked for.
    pub(super) fn read(&mut self, reply: &Answer<Vec<Tag>>) {
        let witch = self
            .known
            .values_mut()
            .find(|w| w.asked == Some(reply.ticket));
        let Some(witch) = witch else {
            return;
        };
        witch.asked = None;
        if let Some(Tag::Compound(data)) = reply.result.as_ref().ok().and_then(|d| d.first()) {
            witch.read(data);
        }
    }

    /// One tick of the witches of `batch`, after their minds chose.
    pub(super) fn after(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        answers: &mut [MobAnswer],
    ) {
        for mob in batch.mobs.iter().filter(|m| m.kind == "witch") {
            let Some(answer) = answers.iter_mut().find(|a| a.number == mob.number) else {
                continue;
            };
            if let Err(e) = self.tick(ctx, world, batch, mob, answer) {
                ctx.warn(format!("could not run a witch: {e}"));
            }
        }
        // `ponytail:` a witch that is gone is forgotten only when there are many.
        if self.known.len() > MOST {
            self.known
                .retain(|id, _| batch.mobs.iter().any(|m| m.id == *id));
        }
    }

    fn tick(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        batch: &MobBatch,
        mob: &MobSense,
        answer: &mut MobAnswer,
    ) -> Result<(), Error> {
        // It never bites.
        answer.action.attack = None;
        let random = self
            .random
            .get_or_insert_with(|| TickRandom::new(&[u64::try_from(mob.id >> 64).unwrap_or(0)]));
        let witch = self.known.entry(mob.id).or_default();
        witch.stale += 1;
        if witch.asked.is_none() && witch.stale >= READ_EVERY {
            witch.stale = 0;
            witch.asked = Some(ctx.fetch_data(DataTarget::Entity(Uuid(mob.id)), "")?);
        }
        witch.wait = witch.wait.saturating_sub(1);
        let target = match answer.action.target {
            MobTarget::Entity(id) => Some(id),
            MobTarget::Keep => mob.hurt_by,
            MobTarget::Nobody => None,
        };
        let at = target.and_then(|id| Some((id, place(batch, mob, id)?)));
        let far =
            at.map(|(_, [feet, _])| ground(Vec3::new(mob.feet.x, mob.feet.y, mob.feet.z), feet));
        if let Some((drink, left)) = witch.drinks {
            stand(answer);
            return witch.swallow(ctx, mob, answer, drink, left);
        }
        let need = Need {
            under_water: under_water(ctx, world, mob)?,
            burning: witch.burning,
            hurt: witch.hurt,
            far_from_target: far.is_some_and(|f| f > 11.0),
            breathes: witch.has("minecraft:water_breathing"),
            fireproof: witch.has("minecraft:fire_resistance"),
            swift: witch.has("minecraft:speed"),
        };
        let rolls = [roll(random), roll(random), roll(random), roll(random)];
        if let Some(drink) = drunk(need, rolls) {
            stand(answer);
            witch.drinks = Some((drink, DRINK_TICKS));
            let held = bottle("potion", drink.potion);
            ctx.equip_any(Uuid(mob.id), &[(EquipmentSlot::MainHand, Some(held))])?;
            answer.action.looks = core::mem::take(&mut answer.action.looks).flag("drinking", true);
            return say(ctx, world, mob, "entity.witch.drink");
        }
        let (Some((id, [_, eyes])), Some(far)) = (at, far) else {
            return Ok(());
        };
        if far > THROW_WITHIN || !mob.sees_target {
            return Ok(());
        }
        stand(answer);
        if witch.wait > 0 {
            return Ok(());
        }
        witch.wait = THROW_EVERY;
        let potion = thrown(&victim(ctx, id, far)?, roll(random));
        let mut off = || f64::from(roll(random) - roll(random));
        let spread = [off(), off(), off()];
        let from = Vec3::new(mob.feet.x, mob.feet.y + f64::from(mob.size[2]), mob.feet.z);
        let (from, velocity) = throw(from, eyes, spread);
        ctx.spawn_projectile(
            world,
            from,
            velocity,
            &bottle("splash_potion", potion),
            None,
        )?;
        say(ctx, world, mob, "entity.witch.throw")
    }
}

impl Witch {
    /// One tick of a drink, which takes effect with the last.
    fn swallow(
        &mut self,
        ctx: &mut Ctx,
        mob: &MobSense,
        answer: &mut MobAnswer,
        drink: Drink,
        left: u32,
    ) -> Result<(), Error> {
        let left = left.saturating_sub(1);
        if left > 0 {
            self.drinks = Some((drink, left));
            return Ok(());
        }
        self.drinks = None;
        // Until the next read it counts as what it drank for.
        self.effects.insert(drink.effect.into());
        self.hurt &= drink.effect != "minecraft:instant_health";
        let amplifier = 0;
        ctx.add_effect_any(Uuid(mob.id), drink.effect, amplifier, drink.ticks, true)?;
        ctx.equip_any(Uuid(mob.id), &[(EquipmentSlot::MainHand, None)])?;
        answer.action.looks = core::mem::take(&mut answer.action.looks).flag("drinking", false);
        Ok(())
    }
}

/// Stops the walk of a witch that drinks or throws.
fn stand(answer: &mut MobAnswer) {
    let drive = &mut answer.action.drive;
    (drive.ahead, drive.side, drive.speed) = (0.0, 0.0, 0.0);
}
