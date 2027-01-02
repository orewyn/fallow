//! Shape updates for the blocks that generation reaches, and
//! the pass after generation: when a chunk becomes full, each block that generation
//! marked takes the shape its neighbours give it. Fluid
//! ticks at the marked positions belong to the running world, not to generation.

mod connect;
pub(crate) mod speleothem;
#[cfg(test)]
mod tests;

use super::feature::{mossy_has_faces, mossy_updated};
use super::predicate::Dir;
use super::region::Region;
use super::registry::{State, flag};
use super::survive::can_survive;
use crate::features::registry::{Property, Shape};

/// The order in which neighbours update a shape.
const ORDER: [Dir; 6] = [
    Dir::West,
    Dir::East,
    Dir::North,
    Dir::South,
    Dir::Down,
    Dir::Up,
];

/// Updates the marked blocks of the chunk at `pos`, and forgets the marks.
pub fn promote(region: &mut Region, pos: (i32, i32)) {
    let Some(chunk) = region.chunk_mut(pos) else {
        return;
    };
    let marked = core::mem::take(&mut chunk.post_process);
    region.center = pos;
    for [x, y, z] in marked {
        let state = region.get(x, y, z);
        let updated = ORDER.into_iter().fold(state, |state, towards| {
            update_shape(region, state, [x, y, z], towards)
        });
        if updated != state {
            region.set(x, y, z, updated);
        }
    }
}

/// What the block `state` at `pos` becomes when its neighbour `towards` changes. Blocks whose
/// update only schedules a tick (leaves, sugar cane, cactus, falling blocks) stay as they are.
#[must_use]
pub fn update_shape(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    match reg.shape(state) {
        Shape::Still => state,
        Shape::Speleothem => speleothem::update(region, state, pos, towards).unwrap_or(state),
        Shape::DoublePlant => double_plant(region, state, pos),
        Shape::MossyCarpet => mossy_carpet(region, state, pos),
        Shape::Multiface => multiface(region, state, pos, towards),
        Shape::Vine if towards == Dir::Down => state,
        Shape::Vine => vine(region, state, pos),
        Shape::Snowy if towards != Dir::Up => state,
        Shape::Snowy => snowy(region, state, pos),
        Shape::Fragile if can_survive(region, state, pos) => state,
        Shape::Fragile => removed(region, state),
        joining => connect::update(region, state, pos, towards, joining),
    }
}

/// A pale moss carpet breaks without its support or its last face.
fn mossy_carpet(region: &Region, state: State, pos: [i32; 3]) -> State {
    if !can_survive(region, state, pos) {
        return removed(region, state);
    }
    let next = mossy_updated(region, state, pos, false);
    if mossy_has_faces(region, next) {
        next
    } else {
        removed(region, state)
    }
}

/// Snow above makes the block snowy.
fn snowy(region: &Region, state: State, [x, y, z]: [i32; 3]) -> State {
    let reg = &region.shared.registry;
    let above = reg.name(region.get(x, y + 1, z));
    let snowy = region.shared.blocks.contains("snow", above);
    reg.with(state, Property::Snowy, if snowy { "true" } else { "false" })
}

/// What is left where a block breaks: its water, or air.
fn removed(region: &Region, state: State) -> State {
    let reg = &region.shared.registry;
    let block = if reg.get(state, Property::Waterlogged) == Some("true") {
        "minecraft:water"
    } else {
        "minecraft:air"
    };
    reg.default_state(block).unwrap_or(state)
}

/// A half without its other half breaks.
fn double_plant(region: &Region, state: State, [x, y, z]: [i32; 3]) -> State {
    let reg = &region.shared.registry;
    let lower = reg.get(state, Property::Half) == Some("lower");
    let other = region.get(x, if lower { y + 1 } else { y - 1 }, z);
    let other_half = if lower { "upper" } else { "lower" };
    let whole = reg.block_index(other) == reg.block_index(state)
        && reg.get(other, Property::Half) == Some(other_half);
    if whole && (!lower || can_survive(region, state, [x, y, z])) {
        state
    } else {
        removed(region, state)
    }
}

/// The face towards a support that is gone drops, and the block
/// with the last face. It leaves air even under water, as vanilla does.
fn multiface(region: &Region, state: State, pos: [i32; 3], towards: Dir) -> State {
    let reg = &region.shared.registry;
    if reg.get(state, towards.property()) != Some("true") || region.can_attach(pos, towards) {
        return state;
    }
    let state = reg.with(state, towards.property(), "false");
    if Dir::ALL
        .iter()
        .any(|d| reg.get(state, d.property()) == Some("true"))
    {
        state
    } else {
        reg.default_state("minecraft:air").unwrap_or(state)
    }
}

/// Each face stays while its support, or the vine above with the
/// same face, does.
fn vine(region: &Region, mut state: State, [x, y, z]: [i32; 3]) -> State {
    let reg = &region.shared.registry;
    let above = region.get(x, y + 1, z);
    let same_above = reg.block_index(above) == reg.block_index(state);
    let mut any = false;
    for dir in Dir::ALL {
        if dir == Dir::Down || reg.get(state, dir.property()) != Some("true") {
            continue;
        }
        let hangs = dir != Dir::Up && same_above && reg.get(above, dir.property()) == Some("true");
        // For the top face vanilla asks the top face of the block above, not the one that the
        // vine touches.
        let holds = if dir == Dir::Up {
            region.is_sturdy([x, y + 1, z], Dir::Up)
                || region.has(x, y + 1, z, flag::FULL_COLLISION)
        } else {
            region.can_attach([x, y, z], dir)
        };
        if holds || hangs {
            any = true;
        } else {
            state = reg.with(state, dir.property(), "false");
        }
    }
    if any { state } else { removed(region, state) }
}
