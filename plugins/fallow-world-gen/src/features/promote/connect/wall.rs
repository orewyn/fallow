//! Walls, which are low or tall on each side by what is above and raise a post where they do
//! not run straight, and the fence gates that sit lower between them.

use super::{Dir, Region, State, gate_across, never_joins};
use crate::features::registry::flag;
use crate::features::registry::{Class, Property};

/// The wall after its neighbour `towards` changed.
pub(super) fn update(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    if towards == Dir::Down {
        return state;
    }
    let reg = &region.shared.registry;
    let connected = Dir::HORIZONTAL.map(|side| {
        if side == towards {
            joins(region, pos, side)
        } else {
            reg.get(state, side.property()) != Some("none")
        }
    });
    shaped(region, state, pos, connected)
}

fn joins(region: &Region, pos: [i32; 3], towards: Dir) -> bool {
    let reg = &region.shared.registry;
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    let held = region.is_sturdy(at, towards.opposite()) && !never_joins(region, other);
    held || region.shared.blocks.contains("walls", reg.name(other))
        || reg.is_class(other, Class::IronBars)
        || gate_across(region, other, towards)
}

/// The wall with the sides of `connected`, raised by the block above.
// ponytail: the block above covers a side when its bottom face is sturdy or it collides as a
// full cube, as leaves do; partial shapes do not count. Upgrade path: the collision shapes of
// the block report.
fn shaped(region: &Region, mut state: State, pos: [i32; 3], connected: [bool; 4]) -> State {
    let reg = &region.shared.registry;
    let at = Dir::Up.from(pos);
    let above = region.get(at[0], at[1], at[2]);
    let wall_above = region.shared.blocks.contains("walls", reg.name(above));
    let covered = region.can_attach(pos, Dir::Up);
    for (side, joined) in Dir::HORIZONTAL.into_iter().zip(connected) {
        let under_wall = wall_above && reg.get(above, side.property()) != Some("none");
        let height = match (joined, covered || under_wall) {
            (false, _) => "none",
            (true, false) => "low",
            (true, true) => "tall",
        };
        state = reg.with(state, side.property(), height);
    }
    let [north, east, south, west] = connected;
    let straight = north == south && east == west && (north || east);
    let tall = |side: Dir| reg.get(state, side.property()) == Some("tall");
    let tall_line = (tall(Dir::North) && tall(Dir::South)) || (tall(Dir::East) && tall(Dir::West));
    let held_up = region
        .shared
        .blocks
        .contains("wall_post_override", reg.name(above))
        || region.has(
            at[0],
            at[1],
            at[2],
            1 << (flag::CENTER_SHIFT + Dir::Down as u32),
        );
    let post = (wall_above && reg.get(above, Property::Up) == Some("true"))
        || !straight
        || (!tall_line && held_up);
    reg.with(state, Property::Up, if post { "true" } else { "false" })
}

/// A fence gate sits lower while a wall closes against one of its sides.
pub(super) fn gate(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    let Some(facing) = reg.get(state, Property::Facing).and_then(Dir::parse) else {
        return state;
    };
    if facing.clockwise().axis() != towards.axis() {
        return state;
    }
    let wall = |side: Dir| {
        let [x, y, z] = side.from(pos);
        region
            .shared
            .blocks
            .contains("walls", reg.name(region.get(x, y, z)))
    };
    let lower = wall(towards) || wall(towards.opposite());
    reg.with(
        state,
        Property::InWall,
        if lower { "true" } else { "false" },
    )
}
