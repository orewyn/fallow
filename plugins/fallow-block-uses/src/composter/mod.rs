//! Composters: compostable items add layers, a full one ripens and gives one bone meal.

mod chances;

use alloc::format;

use orewyn::blocks::{ItemCost, Level};
use orewyn::prelude::*;

use crate::cake::play;

pub use chances::compost_chance;

const COMPOSTER: &str = "minecraft:composter";
/// The level of a full composter, which turns into [`READY`] after [`RIPENS`] ticks.
const FULL: u8 = 7;
const READY: u8 = 8;
const RIPENS: u32 = 20;
/// The level event of an item that goes in; its data says whether the level rose.
const FILLED: i32 = 1500;
/// The ticks before a player picks up the bone meal.
const DELAY: u32 = 10;

/// What a click with `item` (empty for an empty hand) does to the composter at `at`: a ready one
/// gives its bone meal, and a compostable item goes in. Returns what it costs the hand. `None`
/// for any other block or item.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn use_composter(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    item: &str,
) -> Result<Option<ItemCost>, Error> {
    let Some(now) = filled(ctx, level, at)? else {
        return Ok(None);
    };
    if now == READY {
        take(ctx, level, at)?;
        return Ok(Some(ItemCost::Keep));
    }
    let chance = compost_chance(item);
    if chance == 0 {
        return Ok(None);
    }
    // A full one takes the click and not the item.
    if now == FULL {
        return Ok(Some(ItemCost::Keep));
    }
    add(ctx, level, at, now, chance)?;
    Ok(Some(ItemCost::UseOne))
}

/// A hopper, a dropper or a plugin puts one `item` into the composter at `at`. Returns whether it
/// went in, which uses it up.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn feed_composter(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    item: &str,
) -> Result<bool, Error> {
    let chance = compost_chance(item);
    match filled(ctx, level, at)? {
        Some(now) if now < FULL && chance > 0 => {
            add(ctx, level, at, now, chance)?;
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// Schedules the ripening of the composter at `at` if it is full. Call it when one is set.
///
/// # Errors
///
/// When the host refuses a read or the tick.
pub fn composter_placed(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
    if filled(ctx, level, at)? == Some(FULL) {
        level.schedule(at, RIPENS, 0)?;
    }
    Ok(())
}

/// The scheduled tick of the composter at `at`: a full one becomes ready.
///
/// # Errors
///
/// When the host refuses a read or a change.
pub fn ripen_composter(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
    if filled(ctx, level, at)? == Some(FULL) {
        set(ctx, level, at, READY)?;
        play(ctx, level.world(), at, "block.composter.ready")?;
    }
    Ok(())
}

/// The level of the composter at `at`; `None` for any other block.
fn filled(ctx: &Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<Option<u8>, Error> {
    let Some(state) = level.get(at) else {
        return Ok(None);
    };
    let name = ctx.block_state_name(state)?;
    let Some(properties) = name.strip_prefix(COMPOSTER) else {
        return Ok(None);
    };
    let value = properties
        .strip_prefix("[level=")
        .and_then(|p| p.strip_suffix(']'));
    Ok(value.and_then(|v| v.parse().ok()))
}

fn set(ctx: &Ctx, level: &mut Level<'_>, at: BlockPos, to: u8) -> Result<(), Error> {
    let state = ctx.block_state(COMPOSTER)?;
    let state = ctx.with_property(state, "level", &format!("{to}"))?;
    level.set(at, state)
}

/// One item goes in: the level rises by `chance` in percent, and always from empty.
fn add(
    ctx: &mut Ctx,
    level: &mut Level<'_>,
    at: BlockPos,
    now: u8,
    chance: u8,
) -> Result<(), Error> {
    let rises = now == 0 || level.random(at).below(100) < u64::from(chance);
    if rises {
        set(ctx, level, at, now + 1)?;
        if now + 1 == FULL {
            level.schedule(at, RIPENS, 0)?;
        }
    }
    level.effect(at, FILLED, i32::from(rises))
}

/// Empties a ready composter, whose bone meal hops out of the top.
fn take(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> Result<(), Error> {
    set(ctx, level, at, 0)?;
    let world = level.world();
    let mut random = level.random(at);
    let mut spread = |width: f64| (random.unit() - 0.5) * width;
    let from = [
        f64::from(at.x) + 0.5 + spread(0.7),
        f64::from(at.y) + 1.01,
        f64::from(at.z) + 0.5 + spread(0.7),
    ];
    let way = [spread(0.2), 0.2, spread(0.2)];
    ctx.spawn_item(world, from, way, &Item::new("bone_meal"), DELAY)?;
    play(ctx, world, at, "block.composter.empty")
}
