//! One function for each act that counts by itself.

use orewyn::prelude::*;

use crate::custom;
use crate::travel::opened_counter;

/// The items with a vanilla tool: these ends of names, and these whole names.
const TOOL_ENDS: [&str; 5] = ["_sword", "_pickaxe", "_axe", "_shovel", "_hoe"];
const TOOLS: [&str; 3] = ["minecraft:mace", "minecraft:shears", "minecraft:trident"];

fn used(ctx: &mut Ctx, player: PlayerHandle, item: &str) -> Result<(), Error> {
    ctx.add_statistic(player, StatKind::Used, item, 1)
}

/// Counts a block that a player broke outside creative mode: mined, if the tool
/// in hand harvests it, and a use of the tool. React to
/// `orewyn:player/break-block`. Needs `host:clients/read`, `host:blocks/read`,
/// `host:registry/read` and `host:progress/write`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn mined(ctx: &mut Ctx, event: &PlayerBreakBlock) -> Result<(), Error> {
    let player = event.player;
    if ctx.game_mode(player)? == GameMode::Creative {
        return Ok(());
    }
    let tool = event.tool.as_deref().unwrap_or_default();
    if let Some(dug) = event.updates.first() {
        let needs_tool = ctx.block_properties(dug.from)?.requires_tool;
        if !needs_tool || ctx.correct_tool(tool, dug.from)? {
            let name = ctx.block_state_name(dug.from)?;
            let block = name.split_once('[').map_or(name.as_str(), |(b, _)| b);
            ctx.add_statistic(player, StatKind::Mined, block, 1)?;
        }
    }
    if TOOL_ENDS.iter().any(|end| tool.ends_with(end)) || TOOLS.contains(&tool) {
        used(ctx, player, tool)?;
    }
    Ok(())
}

/// Counts the item of a placed block as used. React to `orewyn:player/place-block`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn placed(ctx: &mut Ctx, event: &PlayerPlaceBlock) -> Result<(), Error> {
    used(ctx, event.player, &event.item)
}

/// Counts a bucket that changed blocks: its use, and what it did to a cauldron.
/// React to `orewyn:player/use-bucket`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn bucket(ctx: &mut Ctx, event: &PlayerUseBucket) -> Result<(), Error> {
    used(ctx, event.player, &event.item)?;
    let Some(change) = event.updates.first() else {
        return Ok(());
    };
    let name = ctx.block_state_name(change.from)?;
    let block = name.split_once('[').map_or(name.as_str(), |(b, _)| b);
    if !block.ends_with("cauldron") {
        return Ok(());
    }
    let key = if event.item == "minecraft:bucket" {
        "minecraft:use_cauldron"
    } else {
        "minecraft:fill_cauldron"
    };
    custom(ctx, event.player, key, 1)
}

/// Counts the use of what lit a fire. React to `orewyn:player/ignite`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn ignited(ctx: &mut Ctx, event: &PlayerIgnite) -> Result<(), Error> {
    used(ctx, event.player, &event.item)
}

/// Counts a finished meal or drink as a use. React to `orewyn:player/consume-item`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn consumed(ctx: &mut Ctx, event: &PlayerConsumeItem) -> Result<(), Error> {
    used(ctx, event.player, &event.item)
}

/// Counts a tool or armour that broke. React to `orewyn:player/damage-item`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn broke(ctx: &mut Ctx, event: &PlayerDamageItem) -> Result<(), Error> {
    if !event.breaks {
        return Ok(());
    }
    ctx.add_statistic(event.player, StatKind::Broken, &event.item, 1)
}

/// Counts items that a player threw away. React to `orewyn:player/drop-item`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn dropped(ctx: &mut Ctx, event: &PlayerDropItem) -> Result<(), Error> {
    let count = i32::from(event.count);
    ctx.add_statistic(event.player, StatKind::Dropped, &event.item, count)?;
    custom(ctx, event.player, "minecraft:drop", 1)
}

/// Counts a pickup: the whole stack, also when only a part of it fits, and none
/// in creative mode of an arrow or a trident. React to
/// `orewyn:player/pickup-item`. Needs `host:clients/read`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn picked_up(ctx: &mut Ctx, event: &PlayerPickupItem) -> Result<(), Error> {
    let arrow = event.item.ends_with("arrow") || event.item == "minecraft:trident";
    if arrow && ctx.game_mode(event.player)? == GameMode::Creative {
        return Ok(());
    }
    let count = i32::from(event.count);
    ctx.add_statistic(event.player, StatKind::PickedUp, &event.item, count)
}

/// Counts one craft. React to `orewyn:player/container-craft`. A shift click is
/// not counted: the event does not say how often it crafted.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn crafted(ctx: &mut Ctx, event: &PlayerContainerCraft) -> Result<(), Error> {
    if event.all {
        return Ok(());
    }
    let count = i32::from(event.count);
    ctx.add_statistic(event.player, StatKind::Crafted, &event.item, count)
}

/// Counts the screen of a block that a player opened in the world `world`. React
/// to `orewyn:player/container-open`. Needs `host:blocks/read` and
/// `host:worlds/read`.
///
/// # Errors
///
/// A stale handle or a missing permission.
pub fn opened(ctx: &mut Ctx, world: &str, event: &PlayerContainerOpen) -> Result<(), Error> {
    let world = ctx.world(world)?;
    let Some(state) = ctx.block(world, event.block)? else {
        return Ok(());
    };
    let name = ctx.block_state_name(state)?;
    match opened_counter(&name) {
        Some(key) => custom(ctx, event.player, key, 1),
        None => Ok(()),
    }
}
