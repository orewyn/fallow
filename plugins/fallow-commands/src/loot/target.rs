//! Where the stacks of a roll go.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use super::LootTarget;
use crate::item::holder::{Holder, Side};
use crate::item::{ItemPlace, slots};
use crate::loaded::check_loaded;

/// One stack that a target took. `None` is the empty stack that emptied a slot.
type Used = Vec<Option<Item>>;

/// Puts `items` into the target, and says which stacks it took.
pub(super) fn put(
    ctx: &mut Ctx,
    world: WorldHandle,
    target: &LootTarget,
    items: &[Item],
) -> Result<Used, Error> {
    match target {
        LootTarget::Give(players) => give(ctx, players, items),
        LootTarget::Insert(at) => insert(ctx, world, *at, items),
        LootTarget::Spawn(at) => spawn(ctx, world, *at, items),
        LootTarget::ReplaceBlock { at, slot, count } => {
            let place = ItemPlace::Block(*at);
            replace(ctx, world, &place, slot, *count, items)?
                .ok_or_else(|| Error::from(format!("The target does not have slot {slot}")))
        }
        LootTarget::ReplaceEntity {
            targets,
            slot,
            count,
        } => replace_each(ctx, world, targets, slot, *count, items),
    }
}

fn give(ctx: &mut Ctx, players: &[PlayerHandle], items: &[Item]) -> Result<Used, Error> {
    let mut used = Vec::new();
    for &player in players {
        ctx.give_items(player, items)?;
        used.extend(items.iter().cloned().map(Some));
    }
    Ok(used)
}

fn spawn(ctx: &mut Ctx, world: WorldHandle, at: Vec3, items: &[Item]) -> Result<Used, Error> {
    for (number, item) in (0..).zip(items) {
        // As vanilla throws a new item: a little to a side, and up.
        let mut random = ctx.random(number);
        let (x, z) = (random.unit() * 0.2 - 0.1, random.unit() * 0.2 - 0.1);
        ctx.spawn_item(world, at, [x, 0.2, z], item, 10)?;
    }
    Ok(items.iter().cloned().map(Some).collect())
}

/// Fills the container as a hopper does: onto stacks of the same item, then into an empty
/// slot.
fn insert(ctx: &mut Ctx, world: WorldHandle, at: BlockPos, items: &[Item]) -> Result<Used, Error> {
    check_loaded(ctx, world, &[at.into()])?;
    let container = ctx.container(world, at).map_err(|_| {
        let BlockPos { x, y, z } = at;
        Error::from(format!("Target position {x}, {y}, {z} is not a container"))
    })?;
    let mut slots: Vec<Option<Item>> = (0..container.size).map(|_| None).collect();
    for (slot, item) in container.slots {
        if let Some(held) = slots.get_mut(usize::from(slot)) {
            *held = Some(item);
        }
    }
    let mut changed = Vec::new();
    let mut used = Vec::new();
    for item in items {
        let most = ctx.item_properties(item.id())?.max_stack.max(1);
        let mut left = item.amount();
        for (number, held) in (0u8..).zip(&mut slots) {
            let now = match held {
                None => left,
                Some(h) if h.clone().count(1) == item.clone().count(1) => {
                    left.min(most.saturating_sub(h.amount()))
                }
                Some(_) => 0,
            };
            if now == 0 {
                continue;
            }
            let total = held.as_ref().map_or(0, Item::amount).saturating_add(now);
            *held = Some(item.clone().count(total));
            changed.retain(|c: &(u8, Option<Item>)| c.0 != number);
            changed.push((number, held.clone()));
            left -= now;
            if left == 0 {
                break;
            }
        }
        if left < item.amount() {
            used.push(Some(item.clone()));
        }
    }
    if !changed.is_empty() {
        ctx.set_container(world, at, &changed)?;
    }
    Ok(used)
}

/// Sets the slots from `slot` on at one place, or says `None` when it has no such slot.
fn replace(
    ctx: &mut Ctx,
    world: WorldHandle,
    place: &ItemPlace,
    slot: &str,
    count: Option<u32>,
    items: &[Item],
) -> Result<Option<Used>, Error> {
    let [first] = slots::parse(slot)?[..] else {
        let why = format!("Only single slots allowed, got '{slot}'");
        return Err(Error::from(why));
    };
    let holders = Holder::of(ctx, world, place, Side::Target, &[])?;
    let Some(holder) = holders.first().filter(|h| h.has(first)) else {
        return Ok(None);
    };
    let count = count.map_or(items.len(), |c| c as usize);
    let changes: Vec<(u16, Option<Item>)> = (first..u16::MAX)
        .take(count)
        .enumerate()
        .filter(|&(_, number)| holder.has(number))
        .map(|(i, number)| (number, items.get(i).cloned()))
        .collect();
    holder.put(ctx, &changes)?;
    Ok(Some(changes.into_iter().map(|c| c.1).collect()))
}

/// Entities without the slot take nothing.
fn replace_each(
    ctx: &mut Ctx,
    world: WorldHandle,
    targets: &[Entity],
    slot: &str,
    count: Option<u32>,
    items: &[Item],
) -> Result<Used, Error> {
    let mut used = Vec::new();
    for target in targets {
        let place = ItemPlace::Entities(Vec::from([target.clone()]));
        used.extend(replace(ctx, world, &place, slot, count, items)?.unwrap_or_default());
    }
    Ok(used)
}
