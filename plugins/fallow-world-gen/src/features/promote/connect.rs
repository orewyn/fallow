//! Shape updates of the blocks that structures place: fences, fence gates, iron bars, walls,
//! stairs, doors, torches, ladders and wall banners.

mod stairs;
#[cfg(test)]
mod tests;
mod wall;

use super::{Dir, Region, State, removed};
use crate::features::registry::flag;
use crate::math::java;

/// The new state of a block that takes its shape or its hold from its neighbours; `None` for
/// other blocks.
pub(super) fn update(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> Option<State> {
    let reg = &region.shared.registry;
    let fence = reg.is_class(state, "FenceBlock");
    if fence || reg.is_class(state, "IronBarsBlock") {
        if !Dir::HORIZONTAL.contains(&towards) {
            return Some(state);
        }
        let joins = if fence {
            fence_joins(region, state, pos, towards)
        } else {
            bars_join(region, pos, towards)
        };
        let joins = if joins { "true" } else { "false" };
        return Some(reg.with(state, towards.name(), joins));
    }
    if let Some(next) = reshaped(region, state, pos, towards) {
        return Some(next);
    }
    // Where the block that holds it is, and the face of that block it hangs on.
    let (holder, face) =
        if reg.is_class(state, "WallTorchBlock") || reg.is_class(state, "LadderBlock") {
            let facing = Dir::parse(reg.get(state, "facing")?)?;
            (facing.opposite(), facing)
        } else if reg.is_class(state, "TorchBlock") {
            (Dir::Down, Dir::Up)
        } else {
            return None;
        };
    if towards != holder {
        return Some(state);
    }
    let at = holder.from(pos);
    let held = if holder == Dir::Down {
        region.has(at[0], at[1], at[2], 1 << (flag::CENTER_SHIFT + index(face)))
    } else {
        region.is_sturdy(at, face)
    };
    Some(if held { state } else { removed(region, state) })
}

/// The new state of a stair, a wall, a fence gate, a door or a wall banner; `None` for other
/// blocks.
fn reshaped(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> Option<State> {
    let reg = &region.shared.registry;
    let rules: [(&str, Rule); 5] = [
        ("StairBlock", stairs::update),
        ("WallBlock", wall::update),
        ("FenceGateBlock", wall::gate),
        ("DoorBlock", door),
        ("WallBannerBlock", banner),
    ];
    let (_, rule) = rules.into_iter().find(|(c, _)| reg.is_class(state, c))?;
    Some(rule(region, state, pos, towards))
}

type Rule = fn(&Region, State, [i32; 3], Dir) -> State;

/// A wall banner drops when the block it hangs on is gone.
fn banner(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let facing = region.shared.registry.get(state, "facing");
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
    let Some(half) = reg.get(state, "half") else {
        return state;
    };
    let other_side = if half == "lower" { Dir::Up } else { Dir::Down };
    if towards != other_side {
        return state;
    }
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    if reg.is_class(other, "DoorBlock") && reg.get(other, "half") != Some(half) {
        reg.with(other, "half", half)
    } else {
        removed(region, state)
    }
}

fn index(dir: Dir) -> u32 {
    java::count(Dir::ALL.iter().position(|d| *d == dir).unwrap_or(0)).cast_unsigned()
}

/// Whether a sturdy face of `name` still joins nothing.
fn never_joins(region: &Region, state: State) -> bool {
    let reg = &region.shared.registry;
    reg.is_class(state, "LeavesBlock")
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
    reg.is_class(other, "FenceGateBlock")
        && reg
            .get(other, "facing")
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
        || reg.is_class(other, "IronBarsBlock")
        || region.shared.blocks.contains("walls", reg.name(other))
}
