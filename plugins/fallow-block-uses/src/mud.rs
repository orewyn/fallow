//! A water bottle makes mud of dirt, coarse dirt and rooted dirt, as vanilla's `PotionItem`
//! and its dispense behaviour do.

use fallow_nearby::hear;
use orewyn::blocks::{Dispense, ItemCost, Level};
use orewyn::prelude::*;

use crate::cauldron::{held, water_potion};

const MUD: &str = "minecraft:mud";
const BOTTLE: &str = "minecraft:glass_bottle";
const EMPTIED: &str = "item.bottle.empty";

/// What a water bottle turns into mud.
const CONVERTIBLE: [&str; 3] = [
    "minecraft:dirt",
    "minecraft:coarse_dirt",
    "minecraft:rooted_dirt",
];

/// Whether the water bottle that `player` holds in `hand`, used on the block at `at`, makes
/// mud there. `down` says that the bottom of the block was clicked. It changes nothing, so a decide handler can ask it.
pub(crate) fn muddies(
    ctx: &mut Ctx,
    player: PlayerHandle,
    hand: Hand,
    at: BlockPos,
    down: bool,
    item: &str,
) -> Result<bool, Error> {
    if item != "minecraft:potion" || down || ctx.game_mode(player)? == GameMode::Adventure {
        return Ok(false);
    }
    let world = ctx.world_of(player)?;
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    if !CONVERTIBLE.contains(&crate::block_name(ctx, state)?.as_str()) {
        return Ok(false);
    }
    Ok(held(ctx, player, hand)?.is_some_and(|stack| water_potion(item, &stack)))
}

/// What a water bottle costs that made mud.
pub(crate) fn cost() -> ItemCost {
    ItemCost::Becomes(BOTTLE.into())
}

/// Turns the block at `at` into mud after a use by hand, and lets players hear it.
// ponytail: no splash particles. Upgrade path: send them to the players that `hear` finds.
pub(crate) fn pour(ctx: &mut Ctx, world: WorldHandle, at: BlockPos) -> Result<(), Error> {
    let mud = ctx.block_state(MUD)?;
    ctx.set_blocks(world, &[(at, mud)], true)?;
    for sound in ["entity.generic.splash", EMPTIED] {
        say(ctx, world, at, sound)?;
    }
    Ok(())
}

/// What a dispenser that faces the block at `at` does with `item`: `None` to go on as for any
/// block. Give it the dispensers that face the blocks that your manifest claims for
/// `dispense`. The host asks for a potion only when it is a water bottle.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn dispense_mud(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    item: &str,
) -> Result<Option<Dispense>, Error> {
    let world = level.world();
    if item != "minecraft:potion" {
        return Ok(None);
    }
    let Some(state) = ctx.block(world, at)? else {
        return Ok(None);
    };
    if !CONVERTIBLE.contains(&crate::block_name(ctx, state)?.as_str()) {
        return Ok(None);
    }
    level.set(at, ctx.block_state(MUD)?)?;
    say(ctx, world, at, EMPTIED)?;
    Ok(Some(Dispense::Used(cost())))
}

fn say(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, sound: &str) -> Result<(), Error> {
    let centre = [at.x, at.y, at.z].map(|v| f64::from(v) + 0.5);
    let sound = Sound::new(sound).category(SoundCategory::Block);
    hear(ctx, world, centre.into(), &sound)
}
