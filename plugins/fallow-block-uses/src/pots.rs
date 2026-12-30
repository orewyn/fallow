//! Flower pots, where a plant goes in and a click takes it out again.

use alloc::format;

use orewyn::prelude::*;

const EMPTY: &str = "minecraft:flower_pot";
const POTTED: &str = "minecraft:potted_";

/// The pot with the item `item` in it, whether or not such a block exists. The azaleas are the
/// two whose block is named apart.
#[must_use]
pub fn potted(item: &str) -> String {
    let name = item.strip_prefix("minecraft:").unwrap_or(item);
    let bush = if name.ends_with("azalea") {
        "_bush"
    } else {
        ""
    };
    format!("{POTTED}{name}{bush}")
}

/// The item in the pot `block`; `None` for any other block.
#[must_use]
pub fn potted_item(block: &str) -> Option<String> {
    let name = block.strip_prefix(POTTED)?;
    let bush = name.strip_suffix("_bush");
    let name = bush.filter(|n| n.ends_with("azalea")).unwrap_or(name);
    Some(format!("minecraft:{name}"))
}

/// What a click of `player` with `item` (empty for an empty hand) does to the flower pot at
/// `at`: the plant goes in and `pot_flower` is counted, or an empty hand or one with no plant
/// takes it out. Returns `false` for a block that is no flower pot.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn use_pot(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    player: PlayerHandle,
    item: &str,
) -> Result<bool, Error> {
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let block = ctx.block_state_name(state)?;
    let content = potted_item(&block);
    if block != EMPTY && content.is_none() {
        return Ok(false);
    }
    // An item that is no plant has no potted block.
    let plant = ctx.block_state(&potted(item)).ok();
    match (plant, content) {
        (Some(planted), None) => {
            ctx.set_blocks(world, &[(at, planted)], true)?;
            take_one(ctx, player)?;
            ctx.add_statistic(player, StatKind::Custom, "minecraft:pot_flower", 1)?;
        }
        (None, Some(content)) => {
            let empty = ctx.block_state(EMPTY)?;
            ctx.set_blocks(world, &[(at, empty)], true)?;
            ctx.give_items(player, &[Item::new(&content)])?;
        }
        // Nothing is placed against a pot, and a full one takes no second plant.
        (None, None) | (Some(_), Some(_)) => {}
    }
    Ok(true)
}

/// Takes one of what the main hand holds, which a creative player keeps.
fn take_one(ctx: &mut Ctx, player: PlayerHandle) -> Result<(), Error> {
    if ctx.game_mode(player)? == GameMode::Creative {
        return Ok(());
    }
    let slot = slot::hotbar(ctx.held_slot(player)?);
    let inventory = ctx.inventory(player)?;
    let held = inventory.into_iter().find(|(s, _)| *s == slot);
    let Some((_, held)) = held else {
        return Ok(());
    };
    let left = held.amount().saturating_sub(1);
    ctx.set_slot(player, slot, (left > 0).then(|| held.count(left)).as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_item_and_its_pot_are_named_after_each_other() {
        for (item, pot) in [
            ("minecraft:poppy", "minecraft:potted_poppy"),
            ("minecraft:azalea", "minecraft:potted_azalea_bush"),
            (
                "minecraft:flowering_azalea",
                "minecraft:potted_flowering_azalea_bush",
            ),
        ] {
            assert_eq!(potted(item), pot);
            assert_eq!(potted_item(pot).as_deref(), Some(item));
        }
        assert_eq!(potted_item(EMPTY), None);
    }
}
