//! What a player's use of an item does to the item: it wears, or it becomes another.

use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// The durability of shears.
pub(crate) const SHEARS: u32 = 238;

/// What a player uses, and where it is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tool {
    pub(crate) player: PlayerHandle,
    pub(crate) slot: u8,
    pub(crate) creative: bool,
}

impl Tool {
    /// The item of the player's `hand`.
    pub(crate) fn of(ctx: &mut Ctx, player: PlayerHandle, hand: Hand) -> Result<Self, Error> {
        Ok(Self {
            player,
            slot: match hand {
                Hand::Off => slot::OFF_HAND,
                Hand::Main => slot::hotbar(ctx.held_slot(player)?),
            },
            creative: ctx.game_mode(player)? == GameMode::Creative,
        })
    }

    /// The stack there.
    pub(crate) fn held(self, ctx: &mut Ctx) -> Result<Option<Item>, Error> {
        let inventory = ctx.inventory(self.player)?;
        let found = inventory.into_iter().find(|(slot, _)| *slot == self.slot);
        Ok(found.map(|(_, item)| item))
    }

    /// Costs the tool `cost` durability of its `max`, which creative mode spares.
    pub(crate) fn wear(self, ctx: &mut Ctx, max: u32, cost: u32) -> Result<(), Error> {
        if self.creative {
            return Ok(());
        }
        let Some(held) = self.held(ctx)? else {
            return Ok(());
        };
        // As vanilla's Unbreaking: a point of wear is left out in all but one of its level
        // and one uses.
        let level = match held.get("minecraft:enchantments") {
            Some(Tag::Compound(all)) => match all.get("minecraft:unbreaking") {
                Some(Tag::Int(level)) => u64::try_from(*level).unwrap_or(0),
                _ => 0,
            },
            _ => 0,
        };
        let worn = (0..cost)
            .filter(|&point| Random::seeded(ctx.tick(), u64::from(point), 0).below(level + 1) == 0)
            .count();
        let used = held.used_durability() + u32::try_from(worn).unwrap_or(cost);
        if used == held.used_durability() {
            return Ok(());
        }
        let item = held.damage(used);
        ctx.set_slot(self.player, self.slot, (used < max).then_some(&item))
    }

    /// One of the `empty` vessels there becomes `filled`. Creative mode keeps the vessel and
    /// gets `filled`.
    pub(crate) fn fill(self, ctx: &mut Ctx, empty: &str, filled: Item) -> Result<(), Error> {
        let vessels = self.held(ctx)?.map_or(0, |i| i.amount());
        if !self.creative && vessels == 1 {
            return ctx.set_slot(self.player, self.slot, Some(&filled));
        }
        if !self.creative && vessels > 1 {
            let left = Item::new(empty).count(vessels - 1);
            ctx.set_slot(self.player, self.slot, Some(&left))?;
        }
        ctx.give_items(self.player, &[filled])
    }
}
