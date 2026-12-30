//! Taking the honey of a full hive.

use crate::behaviour::block_centre;
use crate::tool::{SHEARS, Tool};
use fallow_nearby::hear;
use orewyn::prelude::*;

use super::rules::{FULL, Hive};

/// The combs that shears cut out of a full hive.
const COMBS: u64 = 3;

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
    let Some(tool_kind) = Kind::of(item) else {
        return Ok(false);
    };
    let world = ctx.world_of(player)?;
    let Some(state) = ctx.block(world, at)? else {
        return Ok(false);
    };
    let Some(emptied) = emptied(ctx, state)? else {
        return Ok(false);
    };
    ctx.set_blocks(world, &[(at, emptied)], true)?;
    let tool = Tool::of(ctx, player, hand)?;
    match tool_kind {
        Kind::Shears => {
            drop_combs(ctx, world, block_centre(at))?;
            tool.wear(ctx, SHEARS, 1)?;
        }
        Kind::Bottle => tool.fill(ctx, "glass_bottle", Item::new("honey_bottle"))?,
    }
    sound(ctx, world, at, tool_kind)?;
    Ok(true)
}

/// What a dispenser's harvest does to the hive and to its item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dispensed {
    /// The state of the hive without its honey, which the caller sets.
    pub emptied: BlockState,
    /// The item that the dispenser's item becomes; `None` for shears, which lose 1 durability.
    pub becomes: Option<&'static str>,
}

/// A dispenser that faces the block `state` at `at` gives out `item`: shears cut the combs out
/// of a full hive, a glass bottle takes its honey. `None` when it is neither, and the dispenser
/// goes on as for any block.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn harvest_from_dispenser(
    ctx: &mut Ctx,
    world: WorldHandle,
    at: BlockPos,
    state: BlockState,
    item: &str,
) -> Result<Option<Dispensed>, Error> {
    let Some(tool) = Kind::of(item) else {
        return Ok(None);
    };
    let Some(emptied) = emptied(ctx, state)? else {
        return Ok(None);
    };
    let becomes = match tool {
        Kind::Shears => {
            drop_combs(ctx, world, block_centre(at))?;
            None
        }
        Kind::Bottle => Some("minecraft:honey_bottle"),
    };
    sound(ctx, world, at, tool)?;
    Ok(Some(Dispensed { emptied, becomes }))
}

/// What takes the honey.
#[derive(Clone, Copy)]
enum Kind {
    Shears,
    Bottle,
}

impl Kind {
    fn of(item: &str) -> Option<Self> {
        match item {
            "minecraft:shears" => Some(Self::Shears),
            "minecraft:glass_bottle" => Some(Self::Bottle),
            _ => None,
        }
    }
}

/// The state of a full hive of `state` without its honey; `None` for any other block.
fn emptied(ctx: &mut Ctx, state: BlockState) -> Result<Option<BlockState>, Error> {
    let name = ctx.block_state_name(state)?;
    match Hive::parse(&name).filter(|h| h.honey == FULL) {
        Some(hive) => ctx.block_state(&hive.with_honey(0)).map(Some),
        None => Ok(None),
    }
}

/// Lets those near hear the tool take the honey.
fn sound(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, tool: Kind) -> Result<(), Error> {
    let name = match tool {
        Kind::Shears => "minecraft:block.beehive.shear",
        Kind::Bottle => "minecraft:item.bottle.fill",
    };
    let sound = Sound::new(name).category(SoundCategory::Block);
    hear(ctx, world, block_centre(at), &sound)
}

fn drop_combs(ctx: &mut Ctx, world: WorldHandle, centre: Vec3) -> Result<(), Error> {
    for comb in 0..COMBS {
        let mut random = Random::seeded(ctx.tick(), comb, 0);
        let mut side = || (random.unit() - 0.5) * 0.2;
        let velocity = Vec3::new(side(), 0.2, side());
        ctx.spawn_item(world, centre, velocity, &Item::new("honeycomb"), 10)?;
    }
    Ok(())
}
