//! What becomes of the item that was used on a cauldron.

use orewyn::blocks::{BlockUse, ItemCost};
use orewyn::prelude::*;

use super::wash;

/// What becomes of one of the held item.
pub(super) enum Held {
    /// It turns into a plain item, which the host does.
    Becomes(&'static str),
    /// A glass bottle turns into a water bottle.
    WaterBottle,
    /// It turns into itself without its dye or its top pattern.
    Washed(Item),
}

impl Held {
    /// Gives what has components to the player, and says what the use costs. A creative player
    /// keeps the item and gets nothing, as with Orewyn's own rule.
    pub(super) fn pay(self, ctx: &mut Ctx, used: &BlockUse, item: &str) -> Result<ItemCost, Error> {
        let made = match self {
            Self::Becomes(other) => return Ok(ItemCost::Becomes(other.into())),
            Self::WaterBottle => wash::water_bottle(),
            Self::Washed(clean) => clean,
        };
        if ctx.game_mode(used.player)? == GameMode::Creative {
            return Ok(ItemCost::UseOne);
        }
        if held(ctx, used.player, used.hand)?.is_some_and(|held| held.amount() > 1) {
            ctx.give_items(used.player, &[made])?;
            return Ok(ItemCost::UseOne);
        }
        // ponytail: the cost type makes no item with components, so this use raises no
        // advancement trigger of an item used on a block. Upgrade path: `ItemCost` takes a stack.
        ctx.set_slot(
            used.player,
            slot_of(ctx, used.player, used.hand)?,
            Some(&made),
        )?;
        ctx.add_statistic(used.player, StatKind::Used, item, 1)?;
        Ok(ItemCost::Keep)
    }
}

fn slot_of(ctx: &Ctx, player: PlayerHandle, hand: Hand) -> Result<u8, Error> {
    Ok(match hand {
        Hand::Off => slot::OFF_HAND,
        Hand::Main => slot::hotbar(ctx.held_slot(player)?),
    })
}

/// What `player` holds in `hand`.
pub(crate) fn held(ctx: &Ctx, player: PlayerHandle, hand: Hand) -> Result<Option<Item>, Error> {
    let at = slot_of(ctx, player, hand)?;
    let inventory = ctx.inventory(player)?;
    Ok(inventory
        .into_iter()
        .find(|(slot, _)| *slot == at)
        .map(|(_, item)| item))
}
