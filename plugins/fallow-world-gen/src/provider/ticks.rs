//! The ticks that a served chunk asks of the running world.

use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;

use orewyn::chunks::ticks::{SavedTick, TickPriority};
use orewyn::chunks::{BlockPos, Chunk};

use crate::features::{StateRegistry, fluid_name};

/// A tick of the block or fluid `name` at a position, `delay` ticks after the chunk loads.
pub(super) fn tick([x, y, z]: [i32; 3], name: &str, delay: i32) -> SavedTick {
    SavedTick {
        pos: BlockPos { x, y, z },
        name: name.to_owned(),
        delay,
        priority: TickPriority::from_value(0),
    }
}

/// Adds the ticks of `new` to `list`, which keeps one tick of a name at a position, as vanilla
/// does.
pub(super) fn add(list: &mut Vec<SavedTick>, new: Vec<SavedTick>) {
    let key = |t: &SavedTick| (t.pos.x, t.pos.y, t.pos.z, String::from(t.name.as_str()));
    let mut known: BTreeSet<_> = list.iter().map(key).collect();
    list.extend(new.into_iter().filter(|t| known.insert(key(t))));
}

/// Ticks the fluid at each marked position, which vanilla does as the chunk becomes full:
/// water and lava then flow, and water between two sources becomes one.
pub(super) fn fluid_ticks(registry: &StateRegistry, marks: &[[i32; 3]], chunk: &mut Chunk) {
    let found = marks.iter().filter_map(|&[x, y, z]| {
        let fluid = fluid_name(registry.flags(chunk.block(x, y, z)?))?;
        Some(tick([x, y, z], fluid, 0))
    });
    let found = found.collect();
    add(&mut chunk.ticks.make_mut().fluids, found);
}
