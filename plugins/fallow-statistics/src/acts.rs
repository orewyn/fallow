//! One function for each event that tells what a player did. Orewyn raises them
//! where its own counting counts, also with that counting off.

use alloc::format;

use orewyn::prelude::*;

use crate::custom;

/// Vanilla does not count a fall shorter than this, in blocks.
const SHORTEST_FALL: f64 = 2.0;

/// A count of an event as a statistic takes it.
fn amount(count: u32) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

/// Counts an item that did something. React to `orewyn:player/used`. This and
/// every function here need `host:progress/write`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn used(ctx: &mut Ctx, event: &PlayerUsed) -> Result<(), Error> {
    ctx.add_statistic(event.player, StatKind::Used, &event.item, 1)
}

/// Counts what a player took from a crafting slot, a station or a furnace.
/// React to `orewyn:player/crafted`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn crafted(ctx: &mut Ctx, event: &PlayerCrafted) -> Result<(), Error> {
    let count = amount(event.count);
    ctx.add_statistic(event.player, StatKind::Crafted, &event.item, count)
}

/// Counts a stack that left a player as a drop. React to
/// `orewyn:player/dropped`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn dropped(ctx: &mut Ctx, event: &PlayerDropped) -> Result<(), Error> {
    let count = amount(event.count);
    ctx.add_statistic(event.player, StatKind::Dropped, &event.item, count)?;
    custom(ctx, event.player, "minecraft:drop", 1)
}

/// Counts a stack that went into an inventory. React to
/// `orewyn:player/picked-up`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn picked_up(ctx: &mut Ctx, event: &PlayerPickedUp) -> Result<(), Error> {
    let count = amount(event.count);
    ctx.add_statistic(event.player, StatKind::PickedUp, &event.item, count)
}

/// Counts a block that was broken and dropped. React to `orewyn:player/mined`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn mined(ctx: &mut Ctx, event: &PlayerMined) -> Result<(), Error> {
    ctx.add_statistic(event.player, StatKind::Mined, &event.block, 1)
}

/// Counts a tool or armour that broke. React to `orewyn:player/broke`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn broke(ctx: &mut Ctx, event: &PlayerBroke) -> Result<(), Error> {
    ctx.add_statistic(event.player, StatKind::Broken, &event.item, 1)
}

/// Counts what a player did with a block or an entity, such as `open_chest` or
/// `sleep_in_bed`. React to `orewyn:player/interacted`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn interacted(ctx: &mut Ctx, event: &PlayerInteracted) -> Result<(), Error> {
    let key = format!("minecraft:{}", event.act);
    custom(ctx, event.player, &key, 1)
}

/// Counts the height of a fall of two blocks or more. React to
/// `orewyn:player/fell`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn fell(ctx: &mut Ctx, event: &PlayerFell) -> Result<(), Error> {
    if event.blocks < SHORTEST_FALL {
        return Ok(());
    }
    #[expect(clippy::cast_possible_truncation, reason = "a distance; saturates")]
    let centimetres = libm::round(event.blocks * 100.0) as i32;
    custom(ctx, event.player, "minecraft:fall_one_cm", centimetres)
}

/// Adds health points in the tenths that vanilla counts.
fn points(ctx: &mut Ctx, player: PlayerHandle, key: &str, damage: f32) -> Result<(), Error> {
    // Vanilla leaves out the damage of `/kill`, which is the largest float.
    if damage >= f32::MAX {
        return Ok(());
    }
    #[expect(clippy::cast_possible_truncation, reason = "a damage; saturates")]
    let tenths = libm::roundf(damage * 10.0) as i32;
    if tenths > 0 {
        custom(ctx, player, key, tenths)?;
    }
    Ok(())
}

/// Counts what a blow cost a player and what was held back. React to
/// `orewyn:player/hurt`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn hurt(ctx: &mut Ctx, event: &PlayerHurt) -> Result<(), Error> {
    for (key, damage) in [
        ("minecraft:damage_blocked_by_shield", event.blocked),
        ("minecraft:damage_resisted", event.resisted),
        ("minecraft:damage_absorbed", event.absorbed),
        ("minecraft:damage_taken", event.taken),
    ] {
        points(ctx, event.player, key, damage)?;
    }
    Ok(())
}

/// Counts the damage that a player dealt to players and mobs. As vanilla,
/// `damage_dealt` is that of a swing or a stab, not of a sweep or a shot, and what
/// the absorption and the resistance of a mob took counts for every blow. React to
/// `orewyn:player/hit`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn hit(ctx: &mut Ctx, event: &PlayerHit) -> Result<(), Error> {
    let dealt = if event.swing { event.health } else { 0.0 };
    for (key, damage) in [
        ("minecraft:damage_dealt", dealt),
        ("minecraft:damage_dealt_absorbed", event.absorbed),
        ("minecraft:damage_dealt_resisted", event.resisted),
    ] {
        points(ctx, event.player, key, damage)?;
    }
    Ok(())
}

/// Counts a mob that a player killed, by its type. React to
/// `orewyn:world/entity-death`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn killed(ctx: &mut Ctx, event: &EntityDeath) -> Result<(), Error> {
    let Some(killer) = event.killer else {
        return Ok(());
    };
    let kind = format!("minecraft:{}", event.entity.kind);
    ctx.add_statistic(killer, StatKind::Killed, &kind, 1)?;
    custom(ctx, killer, "minecraft:mob_kills", 1)
}

/// Counts a player who leaves. React to `orewyn:player/quit`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn quit(ctx: &mut Ctx, event: &PlayerQuit) -> Result<(), Error> {
    custom(ctx, event.player, "minecraft:leave_game", 1)
}
