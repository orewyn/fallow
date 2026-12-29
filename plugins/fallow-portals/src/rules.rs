//! The hooks of fire and of Nether portals.

use alloc::collections::BTreeMap;
use core::cell::RefCell;

use orewyn::blocks::Level;
use orewyn::chunks::portal::{Cell, Shape, find, find_empty};
use orewyn::prelude::*;

use crate::gateway::Search;
use crate::throw::Throws;
use crate::travel::Travel;

/// Vanilla's rules of portals.
#[derive(Default)]
pub struct Portals {
    /// The names of the block states that were seen, to ask the host once for each.
    names: BTreeMap<BlockState, String>,
    /// The thrown eyes of ender.
    pub(crate) throws: Throws,
    /// The end gateways whose exit is being looked for.
    pub(crate) searches: Vec<Search>,
    /// The players on their way through a portal.
    pub(crate) travels: Vec<Travel>,
}

impl Portals {
    /// Fire was placed: it lights the frame around it, and else it gets its first tick.
    pub fn fire_placed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let Some(name) = self.name(ctx, level, at) else {
            return;
        };
        if !self.light(ctx, level, at) && name.starts_with("minecraft:fire") {
            // The claim replaces Orewyn's rule, which schedules this tick.
            let delay = 30 + u32::try_from(level.random(at).next_u64() % 10).unwrap_or_default();
            if let Err(e) = level.schedule(at, delay, 0) {
                ctx.warn(format!("could not schedule a tick: {e}"));
            }
        }
    }

    /// Fills the empty obsidian frame around `at` with portal blocks. Returns whether there is
    /// one. Portals light in every world but the End.
    pub fn light(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) -> bool {
        if ctx.dimension(level.world()).as_deref() == Ok("minecraft:the_end") {
            return false;
        }
        let shape = self.shape(ctx, level, |cell| {
            find_empty(cell, [at.x, at.y, at.z], i32::MIN)
        });
        let Some(shape) = shape else {
            return false;
        };
        let axis = if shape.axis_x { "x" } else { "z" };
        let name = format!("minecraft:nether_portal[axis={axis}]");
        for [x, y, z] in shape.blocks() {
            set(ctx, level, BlockPos::new(x, y, z), &name);
        }
        true
    }

    /// A block beside a portal block changed: a portal that lost a part of its frame goes out.
    pub fn shape_changed(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos) {
        let Some(name) = self.name(ctx, level, at) else {
            return;
        };
        if !name.starts_with("minecraft:nether_portal") {
            return;
        }
        // ponytail: vanilla ignores a change in front of or behind a portal, which the hook does
        // not tell; only a portal without a frame differs.
        let axis_x = name.contains("axis=x");
        let shape: Shape = self.shape(ctx, level, |cell| {
            find(cell, [at.x, at.y, at.z], axis_x, i32::MIN)
        });
        if !shape.is_complete() {
            set(ctx, level, at, "minecraft:air");
        }
    }

    /// The name of the block at `at`, with its properties; `None` where no chunk is loaded.
    pub(crate) fn name(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        at: BlockPos,
    ) -> Option<String> {
        let state = level.get(at)?;
        if let Some(name) = self.names.get(&state) {
            return Some(name.clone());
        }
        let name = ctx.block_state_name(state).ok()?;
        self.names.insert(state, name.clone());
        Some(name)
    }

    /// Runs a search for a frame, which reads the blocks through a `Fn`.
    fn shape<T>(
        &mut self,
        ctx: &mut Ctx,
        level: &mut Level<'_>,
        search: impl FnOnce(&dyn Fn([i32; 3]) -> Cell) -> T,
    ) -> T {
        let io = RefCell::new((self, ctx, level));
        search(&|pos| {
            let (portals, ctx, level) = &mut *io.borrow_mut();
            portals.cell(ctx, level, pos)
        })
    }

    fn cell(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, [x, y, z]: [i32; 3]) -> Cell {
        let Some(name) = self.name(ctx, level, BlockPos::new(x, y, z)) else {
            return Cell::Other;
        };
        let block = name.split('[').next().unwrap_or_default();
        cell_of(block, |tag| ctx.block_tagged(block, tag).unwrap_or(false))
    }
}

/// What the block `name` is to a portal, as vanilla's `PortalShape`; `tagged` says whether
/// it is in a block tag.
fn cell_of(name: &str, mut tagged: impl FnMut(&str) -> bool) -> Cell {
    match name {
        "minecraft:nether_portal" => Cell::Portal,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => Cell::Open,
        _ if tagged("minecraft:nether_portal_frame") => Cell::Frame,
        _ if tagged("minecraft:fire") => Cell::Open,
        _ => Cell::Other,
    }
}

/// Sets the block at `at` to the state of this name.
pub(crate) fn set(ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, name: &str) {
    let done = ctx.block_state(name).and_then(|state| level.set(at, state));
    if let Err(e) = done {
        ctx.warn(format!("could not set {name}: {e}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_that_a_pack_tags_as_frame_or_fire_counts_for_a_portal() {
        let packs = |name: &'static str| {
            move |tag: &str| match tag {
                "minecraft:nether_portal_frame" => name == "minecraft:crying_obsidian",
                "minecraft:fire" => name == "minecraft:campfire",
                _ => false,
            }
        };
        let frame = "minecraft:crying_obsidian";
        assert!(matches!(cell_of(frame, packs(frame)), Cell::Frame));
        let fire = "minecraft:campfire";
        assert!(matches!(cell_of(fire, packs(fire)), Cell::Open));
    }
}
