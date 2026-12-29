//! One iron golem from tick to tick: what is read of it, and its repair.

use fallow_nearby::hear;
use orewyn::Uuid;
use orewyn::chunks::mobs::{ClickAnswer, MobSense};
use orewyn::nbt_data::{DataTarget, Tag};
use orewyn::prelude::*;

use super::Order;

/// The health of an iron golem that needs no repair.
const WHOLE: f32 = 100.0;
/// The amplifiers of instant health that add up to 24 points.
const REPAIR: [u8; 2] = [2, 1];
/// The ticks between two reads of an iron golem. Not every hurt shows in the senses.
const READ_EVERY: u32 = 10;

/// What is known of one iron golem.
#[derive(Debug, Default)]
pub(super) struct Iron {
    health: Option<f32>,
    /// A player built it, so it never turns on players.
    pub(super) made: bool,
    pub(super) asked: Option<Ticket>,
    /// The ticks since its data was asked for.
    stale: u32,
}

impl Iron {
    /// Takes in the data that was asked for.
    pub(super) fn read(&mut self, reply: &Answer<Vec<Tag>>) {
        self.asked = None;
        let Some(Tag::Compound(data)) = reply.result.as_ref().ok().and_then(|d| d.first()) else {
            return;
        };
        if let Some(Tag::Float(health)) = data.get("Health") {
            self.health = Some(*health);
        }
        self.made = matches!(data.get("PlayerCreated"), Some(Tag::Byte(made)) if *made != 0);
    }

    /// Reads what changed of one iron golem, and repairs it.
    pub(super) fn tick(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        mob: &MobSense,
        orders: &mut Vec<Order>,
    ) -> Result<(), Error> {
        let new = self.health.is_none() && self.asked.is_none();
        self.stale += 1;
        if new || self.stale >= READ_EVERY {
            self.stale = 0;
            self.asked = Some(ctx.fetch_data(DataTarget::Entity(Uuid(mob.id)), "")?);
        }
        let ingot = mob
            .clicked
            .as_ref()
            .is_some_and(|c| c.item == "minecraft:iron_ingot");
        let Some(health) = self.health.filter(|&h| ingot && h < WHOLE) else {
            return Ok(());
        };
        for amplifier in REPAIR {
            let target = Uuid(mob.id);
            ctx.add_effect_any(target, "minecraft:instant_health", amplifier, 1, false)?;
        }
        self.health = Some(WHOLE.min(health + 24.0));
        orders.push(Order {
            number: mob.number,
            answer: ClickAnswer::Use,
        });
        let sound = Sound::new("entity.iron_golem.repair").category(SoundCategory::Neutral);
        hear(
            ctx,
            world,
            Vec3::new(mob.feet[0], mob.feet[1], mob.feet[2]),
            &sound,
        )
    }
}
