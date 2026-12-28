//! The roll of each source.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

use super::{LootRequest, LootSource};
use crate::item::holder::{self, Holder, Side};
use crate::item::{ItemPlace, slots};
use crate::loaded::not_loaded;

/// The mobs whose drops depend on their data: a fleece, or a size.
const BY_DATA: [&str; 3] = ["minecraft:sheep", "minecraft:slime", "minecraft:magma_cube"];

const DYES: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

/// What a roll gave, and the table that the answer names.
pub(super) struct Rolled {
    pub(super) items: Vec<Item>,
    pub(super) table: Option<String>,
}

fn hand(tool: Option<&str>) -> Option<u16> {
    match tool? {
        "mainhand" => Some(slots::MAIN_HAND),
        "offhand" => Some(slots::OFF_HAND),
        _ => None,
    }
}

/// The entity and the path of the data to read before the roll.
pub(super) fn needed(request: &LootRequest) -> Option<(&str, &'static str)> {
    match &request.source {
        LootSource::Kill(entity) => {
            let by_data = BY_DATA.contains(&entity.kind.as_str());
            by_data.then_some((entity.uuid.as_str(), ""))
        }
        LootSource::Mine { tool, .. } | LootSource::Fish { tool, .. } => {
            let slot = hand(tool.as_deref())?;
            let mob = request.executor.as_ref()?;
            holder::wears(mob, &[slot]).then_some((mob.uuid.as_str(), "equipment"))
        }
        LootSource::Table(_) => None,
    }
}

/// The item that `tool` names.
fn held(
    ctx: &mut Ctx,
    world: WorldHandle,
    executor: Option<&Entity>,
    tool: Option<&str>,
    data: &[Tag],
) -> Result<Option<Item>, Error> {
    let Some(slot) = hand(tool) else {
        return tool.map(|text| ctx.parse_item(text)).transpose();
    };
    let none = || Error::new("Entity can't hold any items");
    let executor = executor.ok_or_else(none)?;
    let read = Vec::from([(executor.uuid.clone(), data.to_vec())]);
    let place = ItemPlace::Entities(Vec::from([executor.clone()]));
    let holders = Holder::of(ctx, world, &place, Side::Source, &read)?;
    let holder = holders.first().filter(|h| h.has(slot)).ok_or_else(none)?;
    Ok(holder.get(slot))
}

/// `id` with its namespace.
fn full(id: &str) -> String {
    if id.contains(':') {
        id.into()
    } else {
        format!("minecraft:{id}")
    }
}

/// The table of a block state. A block on a wall drops as the one on the ground does.
fn block_table(state: &str) -> String {
    let block = state.split('[').next().unwrap_or(state);
    let (space, path) = block.split_once(':').unwrap_or(("minecraft", block));
    format!("{space}:blocks/{}", path.replace("wall_", ""))
}

/// What the host says of a table that is not there, as `or` says it.
fn missing(why: Error, or: String) -> Error {
    if why.to_string().contains("no loot table") {
        Error::from(or)
    } else {
        why
    }
}

fn unknown(table: &str) -> String {
    format!("Can't find element '{table}' in registry 'minecraft:loot_table'")
}

pub(super) fn roll(
    ctx: &mut Ctx,
    world: WorldHandle,
    request: &LootRequest,
    data: &[Tag],
) -> Result<Rolled, Error> {
    let executor = request.executor.as_ref();
    match &request.source {
        LootSource::Table(table) => {
            let table = full(table);
            let context = LootContext {
                at: Some(request.at),
                ..LootContext::default()
            };
            let items = ctx
                .roll_loot_with(world, &table, &context)
                .map_err(|why| missing(why, unknown(&table)))?;
            Ok(Rolled { items, table: None })
        }
        LootSource::Kill(entity) => kill(ctx, world, request, entity, data),
        LootSource::Mine { at, tool } => {
            let tool = held(ctx, world, executor, tool.as_deref(), data)?;
            let state = ctx.block(world, *at)?.ok_or_else(not_loaded)?;
            let name = ctx.block_state_name(state)?;
            let table = block_table(&name);
            let context = LootContext {
                at: Some(center(*at)),
                block: Some(state),
                tool: tool.as_ref(),
                ..LootContext::default()
            };
            let none = || {
                let block = name.split('[').next().unwrap_or(&name);
                format!("Block {block} has no loot table")
            };
            let items = ctx
                .roll_loot_with(world, &table, &context)
                .map_err(|why| missing(why, none()))?;
            Ok(Rolled {
                items,
                table: Some(table),
            })
        }
        LootSource::Fish { table, at, tool } => {
            let tool = held(ctx, world, executor, tool.as_deref(), data)?;
            let table = full(table);
            let items = ctx
                .roll_fishing(world, &table, tool.as_ref(), 0, false, center(*at))
                .map_err(|why| missing(why, unknown(&table)))?;
            Ok(Rolled { items, table: None })
        }
    }
}

fn center(at: BlockPos) -> Vec3 {
    let [x, y, z] = <[i32; 3]>::from(at).map(|v| f64::from(v) + 0.5);
    [x, y, z].into()
}

/// The number that the data of a mob holds under `key`.
fn number(data: &[Tag], key: &str) -> Option<i32> {
    let Some(Tag::Compound(saved)) = data.first() else {
        return None;
    };
    match saved.get(key)? {
        Tag::Byte(v) => Some((*v).into()),
        Tag::Int(v) => Some(*v),
        _ => None,
    }
}

/// What `entity` would drop, killed by the one who runs the command.
fn kill(
    ctx: &mut Ctx,
    world: WorldHandle,
    request: &LootRequest,
    entity: &Entity,
    data: &[Tag],
) -> Result<Rolled, Error> {
    let kind = entity
        .kind
        .strip_prefix("minecraft:")
        .unwrap_or(&entity.kind);
    let table = format!("minecraft:entities/{kind}");
    let killer = request.executor.as_ref();
    let player = killer.and_then(|k| k.player);
    let tool = match player {
        Some(player) => {
            let slot = slot::hotbar(ctx.held_slot(player)?);
            let held = ctx.inventory(player)?;
            held.into_iter().find(|h| h.0 == slot).map(|h| h.1)
        }
        None => None,
    };
    let color = number(data, "Color").and_then(|c| DYES.get(usize::try_from(c).ok()?));
    let context = LootContext {
        at: Some(request.at),
        tool: tool.as_ref(),
        mob: Some(LootMob {
            kind: &entity.kind,
            on_fire: false,
            sheared: number(data, "Sheared").is_some_and(|s| s != 0),
            color: color.copied(),
            // A cube saves one less than its size.
            size: number(data, "Size").map(|s| s.saturating_add(1)),
        }),
        killer: killer.map(|k| k.kind.as_str()),
        direct: killer.map(|k| k.kind.as_str()),
        damage: Some("minecraft:magic"),
        by_player: player.is_some(),
        ..LootContext::default()
    };
    let none = format!("Entity {} has no loot table", entity.kind);
    let items = ctx
        .roll_loot_with(world, &table, &context)
        .map_err(|why| missing(why, none))?;
    Ok(Rolled {
        items,
        table: Some(table),
    })
}
