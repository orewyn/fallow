//! The corner shape that neighbouring stairs make.

use super::{Dir, Region, State};
use crate::features::registry::{Class, Property};

/// The half and facing of `state`, when it is a stair.
fn stair(region: &Region, state: State) -> Option<(&str, Dir)> {
    let reg = &region.shared.registry;
    if !reg.is_class(state, Class::Stair) {
        return None;
    }
    let facing = Dir::parse(reg.get(state, Property::Facing)?)?;
    Some((reg.get(state, Property::Half)?, facing))
}

/// The shape of the stair `own` at `pos` beside its neighbours.
fn shape(region: &Region, pos: [i32; 3], own: (&str, Dir)) -> &'static str {
    let (half, facing) = own;
    let beside = |side: Dir| {
        let [x, y, z] = side.from(pos);
        stair(region, region.get(x, y, z))
    };
    // A stair of the same half that turns across this one.
    let turn = |side: Dir| {
        beside(side)
            .filter(|&(h, d)| h == half && d.axis() != facing.axis())
            .map(|(_, d)| d)
    };
    // Whether no stair in the same position holds this one straight.
    let can_turn = |side: Dir| beside(side) != Some(own);
    let left = facing.clockwise().opposite();
    if let Some(behind) = turn(facing)
        && can_turn(behind.opposite())
    {
        return if behind == left {
            "outer_left"
        } else {
            "outer_right"
        };
    }
    if let Some(front) = turn(facing.opposite())
        && can_turn(front)
    {
        return if front == left {
            "inner_left"
        } else {
            "inner_right"
        };
    }
    "straight"
}

/// The stair after its neighbour `towards` changed.
pub(super) fn update(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    match stair(region, state) {
        Some(own) if Dir::HORIZONTAL.contains(&towards) => {
            let reg = &region.shared.registry;
            reg.with(state, Property::Shape, shape(region, pos, own))
        }
        _ => state,
    }
}
