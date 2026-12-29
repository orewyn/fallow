//! `/enchant`, with vanilla's checks and messages.

mod rules;

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use crate::common::full_id;
use crate::item::ItemPlace;
use crate::item::holder::{Holder, Side};
use crate::item::reads::MobReads;
use crate::item::slots::MAIN_HAND;
use rules::Enchantment;

/// One `/enchant` command.
#[derive(Debug, Clone)]
pub struct EnchantRequest {
    /// The world of the command.
    pub world: String,
    /// The players and mobs whose held items take the enchantment.
    pub targets: Vec<Entity>,
    /// The ID of the enchantment.
    pub enchantment: String,
    /// The level. Level 0 changes nothing, as in vanilla.
    pub level: u32,
}

/// A request that runs, at once or after the instance sent what mobs hold.
#[derive(Debug)]
pub struct EnchantJob {
    request: EnchantRequest,
    enchantment: Enchantment,
    reads: MobReads,
}

/// Why a target's item did not take the enchantment.
enum Refused {
    /// It is no player and no mob that holds things.
    Entity(String),
    /// It holds nothing.
    Itemless(String),
    /// The item cannot have the enchantment, or has one that conflicts.
    Incompatible(String),
}

impl Refused {
    /// Vanilla's answer when it was the only target.
    fn message(self) -> String {
        match self {
            Self::Entity(name) => format!("{name} is not a valid entity for this command"),
            Self::Itemless(name) => format!("{name} is not holding any item"),
            Self::Incompatible(item) => format!("{item} cannot support that enchantment"),
        }
    }
}

impl EnchantJob {
    /// Checks the enchantment and the level, and asks for what the mobs hold. Needs
    /// `host:vanilla-data/read`, and `host:nbt/read` for mobs.
    ///
    /// # Errors
    ///
    /// When vanilla's data has no such enchantment or the level is above its highest.
    pub fn new(ctx: &mut Ctx, request: EnchantRequest) -> Result<Self, Error> {
        let enchantment = Enchantment::load(ctx, &full_id(&request.enchantment))?;
        let max = u32::try_from(enchantment.rules.max_level).unwrap_or(0);
        if request.level > max {
            let level = request.level;
            return Err(Error::from(format!(
                "{level} is higher than the maximum level of {max} supported by that enchantment"
            )));
        }
        let reads = MobReads::new(ctx, &request.targets, &[MAIN_HAND])?;
        Ok(Self {
            request,
            enchantment,
            reads,
        })
    }

    /// Whether the job still waits for `#[orewyn::data_read]`.
    #[must_use]
    pub fn waits(&self) -> bool {
        self.reads.waits()
    }

    /// Takes an answer, and says whether it was one of this job's.
    pub fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
        self.reads.answer(reply)
    }

    /// Enchants the held items, and says how many and vanilla's answer.
    ///
    /// # Errors
    ///
    /// When no item took the enchantment, with vanilla's message.
    pub fn finish(mut self, ctx: &mut Ctx) -> Result<(u32, Text), Error> {
        let world = ctx.world(&self.request.world)?;
        let place = ItemPlace::Entities(core::mem::take(&mut self.request.targets));
        let holders = Holder::of(ctx, world, &place, Side::Target, &self.reads.read)?;
        let mut enchanted = Vec::new();
        for holder in &holders {
            match self.enchant(ctx, holder)? {
                Ok(()) => enchanted.push(holder.name()),
                Err(why) if holders.len() == 1 => return Err(Error::from(why.message())),
                Err(_) => {}
            }
        }
        let count = u32::try_from(enchanted.len()).unwrap_or(u32::MAX);
        let Some(first) = enchanted.first() else {
            return Err(Error::from(String::from(
                "Nothing changed. Targets either have no item in their hands or the \
                 enchantment could not be applied",
            )));
        };
        let to = match holders.len() {
            1 => format!(" to {first}'s item"),
            many => format!(" to {many} entities"),
        };
        let said = Text::plain("Applied enchantment ")
            .then(self.enchantment.name(self.request.level))
            .then(Text::plain(to));
        Ok((count, said))
    }

    fn enchant(&self, ctx: &mut Ctx, holder: &Holder) -> Result<Result<(), Refused>, Error> {
        if !holder.has(MAIN_HAND) {
            return Ok(Err(Refused::Entity(holder.name())));
        }
        let Some(item) = holder.get(MAIN_HAND) else {
            return Ok(Err(Refused::Itemless(holder.name())));
        };
        let Some(item) = self.enchantment.put_on(ctx, &item, self.request.level)? else {
            let id = item.id();
            let named = item.name_text().unwrap_or_else(|| id.into());
            return Ok(Err(Refused::Incompatible(named)));
        };
        holder.put(ctx, &[(MAIN_HAND, Some(item))])?;
        Ok(Ok(()))
    }
}
