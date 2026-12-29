//! Taking the honey of a full hive.

use fallow_nearby::hear;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::rules::{FULL, Hive};

/// The combs that shears cut out of a full hive.
const COMBS: u64 = 3;
/// The durability of shears.
const SHEARS: u32 = 238;

/// What a player takes the honey with.
#[derive(Clone, Copy)]
struct Tool {
    player: PlayerHandle,
    slot: u8,
    creative: bool,
}

/// A right click of `player` with `item` in `hand` on the block at `at`: shears cut the combs
/// out of a full hive, a glass bottle takes its honey. `false` when it is neither.
///
/// The plugin needs the query `players` with `host:player/position`.
///
/// `ponytail:` a harvest angers no bee, with smoke or without. Upgrade path: Fallow#276.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn harvest(
    ctx: &mut Ctx,
    player: PlayerHandle,
    hand: Hand,
    at: BlockPos,
    item: &str,
) -> Result<bool, Error> {
    let shears = item == "minecraft:shears";
    if !shears && item != "minecraft:glass_bottle" {
        return Ok(false);
    }
    let world = ctx.world_of(player)?;
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let state = ctx.block_state_name(state)?;
    let Some(hive) = Hive::parse(&state).filter(|h| h.honey == FULL) else {
        return Ok(false);
    };
    let emptied = ctx.block_state(&hive.with_honey(0))?;
    ctx.set_blocks(world, &[(at, emptied)], true)?;
    let tool = Tool {
        player,
        slot: match hand {
            Hand::Off => slot::OFF_HAND,
            Hand::Main => slot::hotbar(ctx.held_slot(player)?),
        },
        creative: ctx.game_mode(player)? == GameMode::Creative,
    };
    let centre = Vec3::new(
        f64::from(at.x) + 0.5,
        f64::from(at.y) + 0.5,
        f64::from(at.z) + 0.5,
    );
    let name = if shears {
        cut(ctx, world, centre, tool)?;
        "minecraft:block.beehive.shear"
    } else {
        fill(ctx, tool)?;
        "minecraft:item.bottle.fill"
    };
    let sound = Sound::new(name).category(SoundCategory::Block);
    hear(ctx, world, centre, &sound)?;
    Ok(true)
}

/// Drops the combs and wears the shears.
fn cut(ctx: &mut Ctx, world: WorldHandle, centre: Vec3, tool: Tool) -> Result<(), Error> {
    for comb in 0..COMBS {
        let mut random = Random::seeded(ctx.tick(), comb, 0);
        let mut side = || (random.unit() - 0.5) * 0.2;
        let velocity = Vec3::new(side(), 0.2, side());
        ctx.spawn_item(world, centre, velocity, &Item::new("honeycomb"), 10)?;
    }
    if tool.creative {
        return Ok(());
    }
    let Some(held) = held(ctx, tool)? else {
        return Ok(());
    };
    // As vanilla's Unbreaking: the wear is left out in all but one of its level and one uses.
    let level = match held.get("minecraft:enchantments") {
        Some(Tag::Compound(all)) => match all.get("minecraft:unbreaking") {
            Some(Tag::Int(level)) => u64::try_from(*level).unwrap_or(0),
            _ => 0,
        },
        _ => 0,
    };
    if Random::seeded(ctx.tick(), COMBS, 0).below(level + 1) != 0 {
        return Ok(());
    }
    let used = held.used_durability() + 1;
    let worn = held.damage(used);
    ctx.set_slot(tool.player, tool.slot, (used < SHEARS).then_some(&worn))
}

/// One bottle of the hand becomes a bottle of honey.
fn fill(ctx: &mut Ctx, tool: Tool) -> Result<(), Error> {
    let honey = Item::new("honey_bottle");
    let bottles = held(ctx, tool)?.map_or(0, |i| i.amount());
    if !tool.creative && bottles == 1 {
        return ctx.set_slot(tool.player, tool.slot, Some(&honey));
    }
    if !tool.creative && bottles > 1 {
        let left = Item::new("glass_bottle").count(bottles - 1);
        ctx.set_slot(tool.player, tool.slot, Some(&left))?;
    }
    ctx.give_items(tool.player, &[honey])
}

/// The stack in the hand.
fn held(ctx: &mut Ctx, tool: Tool) -> Result<Option<Item>, Error> {
    let inventory = ctx.inventory(tool.player)?;
    let found = inventory.into_iter().find(|(slot, _)| *slot == tool.slot);
    Ok(found.map(|(_, item)| item))
}
