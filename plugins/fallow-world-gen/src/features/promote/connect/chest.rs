//! The halves of double chests. A mirror turns a chest but keeps which half it is, so the two
//! halves of a mirrored template point away from each other, and this update splits them.

use super::{Dir, Region, State};
use crate::features::registry::{Class, Property};

/// A single chest takes the other half of a chest that points at it, and a half whose partner
/// is gone becomes single.
pub(super) fn update(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    let at = towards.from(pos);
    let other = region.get(at[0], at[1], at[2]);
    if towards.is_horizontal() && connects(region, state, other) {
        let takes = reg.get(state, Property::Type) == Some("single")
            && reg.get(state, Property::Facing) == reg.get(other, Property::Facing)
            && partner(region, other) == Some(towards.opposite());
        return match reg.get(other, Property::Type) {
            Some("left") if takes => reg.with(state, Property::Type, "right"),
            Some("right") if takes => reg.with(state, Property::Type, "left"),
            _ => state,
        };
    }
    if partner(region, state) == Some(towards) {
        reg.with(state, Property::Type, "single")
    } else {
        state
    }
}

/// Whether the two chests can be halves of one: the same block, or two copper chests.
// ponytail: vanilla also gives a copper chest the less oxidized block of its partner; no
// template places two copper chests of different blocks side by side.
fn connects(region: &Region, state: State, other: State) -> bool {
    let reg = &region.shared.registry;
    let copper = |s| reg.is_class(s, Class::CopperChest);
    reg.block_index(state) == reg.block_index(other) || (copper(state) && copper(other))
}

/// The side of a chest on which its other half belongs.
fn partner(region: &Region, state: State) -> Option<Dir> {
    let reg = &region.shared.registry;
    let facing = Dir::parse(reg.get(state, Property::Facing)?)?;
    let clockwise = facing.clockwise();
    Some(if reg.get(state, Property::Type) == Some("left") {
        clockwise
    } else {
        clockwise.opposite()
    })
}
