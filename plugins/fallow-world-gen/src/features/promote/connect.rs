//! Shape updates of the blocks that structures place: fences, fence gates, iron bars, walls,
//! stairs, doors, torches, ladders, wall banners and chests.

mod chest;
mod stairs;
#[cfg(test)]
mod tests;
mod wall;

use super::{Dir, Region, State, removed};
use crate::features::registry::flag;
use crate::features::registry::{Class, Property, Shape};

/// The new state of a block of a `shape` that joins or hangs on its neighbours; any other
/// stays as it is.
pub(super) fn update(
    region: &Region,
    state: State,
    pos: [i32; 3],
    towards: Dir,
    shape: Shape,
) -> State {
    let rule: Rule = match shape {
        Shape::Fence | Shape::Bars => pane,
        Shape::Stairs => stairs::update,
        Shape::Wall => wall::update,
        Shape::FenceGate => wall::gate,
        Shape::Door => door,
        Shape::WallBanner => banner,
        Shape::Chest => chest::update,
        Shape::HungOnSide | Shape::Torch => hung,
        _ => return state,
    };
    rule(region, state, pos, towards)
}

type Rule = fn(&Region, State, [i32; 3], Dir) -> State;

/// A fence or an iron bar joins what is beside it.
fn pane(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    if !Dir::HORIZONTAL.contains(&towards) {
        return state;
    }
    let reg = &region.shared.registry;
    let joins = if reg.shape(state) == Shape::Fence {
        fence_joins(region, state, pos, towards)
    } else {
        bars_join(region, pos, towards)
    };
    let joins = if joins { "true" } else { "false" };
    reg.with(state, towards.property(), joins)
}

/// A torch or a ladder drops when the block that holds it is gone.
fn hung(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    // Where the block that holds it is, and the face of that block it hangs on.
    let (holder, face) = if reg.shape(state) == Shape::Torch {
        (Dir::Down, Dir::Up)
    } else {
        let Some(facing) = reg.get(state, Property::Facing).and_then(Dir::parse) else {
            return state;
        };
        (facing.opposite(), facing)
    };
    if towards != holder {
        return state;
    }
    let at = holder.from(pos);
    let held = if holder == Dir::Down {
        region.has(at[0], at[1], at[2], 1 << (flag::CENTER_SHIFT + face as u32))
    } else {
        region.is_sturdy(at, face)
    };
    if held { state } else { removed(region, state) }
}

/// A wall banner drops when the block it hangs on is gone.
fn banner(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let facing = region.shared.registry.get(state, Property::Facing);
    let Some(holder) = facing.and_then(Dir::parse).map(Dir::opposite) else {
        return state;
    };
    let at = holder.from(pos);
    if towards != holder || region.has(at[0], at[1], at[2], flag::SOLID) {
        state
    } else {
        removed(region, state)
    }
}

/// A door half takes the rest of its state from the other half.
fn door(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    let Some(half) = reg.get(state, Property::Half) else {
        return state;
    };
    let other_side = if half == "lower" { Dir::Up } else { Dir::Down };
    if towards != other_side {
        return state;
    }
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    if reg.is_class(other, Class::Door) && reg.get(other, Property::Half) != Some(half) {
        reg.with(other, Property::Half, half)
    } else {
        removed(region, state)
    }
}

/// Whether a sturdy face of `name` still joins nothing.
fn never_joins(region: &Region, state: State) -> bool {
    let reg = &region.shared.registry;
    reg.is_class(state, Class::Leaves)
        || matches!(
            reg.name(state),
            "minecraft:barrier"
                | "minecraft:carved_pumpkin"
                | "minecraft:jack_o_lantern"
                | "minecraft:melon"
                | "minecraft:pumpkin"
        )
        || region
            .shared
            .blocks
            .contains("shulker_boxes", reg.name(state))
}

/// Whether a fence connects to the block.
fn fence_joins(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> bool {
    let reg = &region.shared.registry;
    let tags = &region.shared.blocks;
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    let name = reg.name(other);
    let wooden = |n: &str| tags.contains("wooden_fences", n);
    let same = tags.contains("fences", name) && wooden(name) == wooden(reg.name(state));
    let solid = region.is_sturdy(at, towards.opposite()) && !never_joins(region, other);
    solid || same || gate_across(region, other, towards)
}

/// Whether `other` is a fence gate that closes across `towards`, so that fences and walls
/// beside it join it.
fn gate_across(region: &Region, other: State, towards: Dir) -> bool {
    let reg = &region.shared.registry;
    reg.is_class(other, Class::FenceGate)
        && reg
            .get(other, Property::Facing)
            .and_then(Dir::parse)
            .is_some_and(|facing| facing.axis() != towards.axis())
}

/// Whether an iron bar connects to the block.
fn bars_join(region: &Region, pos: [i32; 3], towards: Dir) -> bool {
    let reg = &region.shared.registry;
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    let solid = region.is_sturdy(at, towards.opposite()) && !never_joins(region, other);
    solid
        || reg.is_class(other, Class::IronBars)
        || region.shared.blocks.contains("walls", reg.name(other))
}
