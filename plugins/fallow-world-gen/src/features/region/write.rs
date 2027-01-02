//! The writes of a region, and the marks they leave for when a chunk becomes full.

use super::{Region, index, update_final_heights};
use crate::features::registry::Class;
use crate::features::registry::State;
use crate::features::registry::narrow::UNREAD;

impl Region {
    /// `setBlock`: writes, and marks the position above a block that asks for that. False when
    /// the position cannot be written.
    pub fn set(&mut self, x: i32, y: i32, z: i32, state: State) -> bool {
        let written = self.set_unmarked(x, y, z, state);
        // Magma and soul sand have the shape above them looked at when the chunk becomes full.
        if written && self.in_height(y) {
            let name = self.shared.registry.name(state);
            if matches!(name, "minecraft:magma_block" | "minecraft:soul_sand") {
                self.mark(x, y + 1, z);
            }
        }
        written
    }

    /// `setBlock` with `UPDATE_KNOWN_SHAPE`, which marks nothing, as jigsaw pieces place.
    pub fn set_unmarked(&mut self, x: i32, y: i32, z: i32, state: State) -> bool {
        if !self.can_write(x, z) {
            return false;
        }
        if !self.in_height(y) {
            return true;
        }
        let extent = self.extent;
        let at = index(extent.min_y, x, y, z);
        let Some(old) = self.replace([x, y, z], at, state) else {
            return false;
        };
        let shared = &*self.shared;
        let Some(chunk) = self.chunks.get_mut((x >> 4, z >> 4)) else {
            return false;
        };
        let same_block = shared.registry.block_index(old) == shared.registry.block_index(state);
        // A block keeps its entity (a chest its loot) when only its state changes.
        if !same_block {
            chunk.replace_block_entity([x, y, z], shared.registry.new_block_entity(state));
        }
        update_final_heights(chunk, shared, extent, [x & 15, y, z & 15], state);
        true
    }

    /// Writes the state at `pos`, which is at `at` of its chunk, and returns the one it
    /// replaces; `None` where no chunk is there.
    pub(super) fn replace(&mut self, pos: [i32; 3], at: usize, state: State) -> Option<State> {
        let chunk = self.chunks.get_mut((pos[0] >> 4, pos[2] >> 4))?;
        let old = chunk.write(at, state);
        // What a write replaces counts: which block it was says what happens to its entity.
        Some(if old == State::from(UNREAD) {
            self.miss(pos)
        } else {
            old
        })
    }

    /// [`Self::set`] for the writers that vanilla has schedule a tick of the fluid they place,
    /// as structure pieces and springs do.
    pub fn set_ticking(&mut self, x: i32, y: i32, z: i32, state: State) {
        if self.set(x, y, z, state) {
            self.mark_fluid(x, y, z);
        }
    }

    /// Marks a fluid block, which the running world then ticks.
    // ponytail: a waterlogged block gets no tick, since a mark would also update its shape,
    // which vanilla's scheduled tick does not. Upgrade path: scheduled ticks in the region.
    pub fn mark_fluid(&mut self, x: i32, y: i32, z: i32) {
        if self
            .shared
            .registry
            .is_class(self.get(x, y, z), Class::Liquid)
        {
            self.mark(x, y, z);
        }
    }

    /// Marks a position to update when the chunk becomes full.
    pub fn mark(&mut self, x: i32, y: i32, z: i32) {
        if let Some(chunk) = self.chunks.get_mut((x >> 4, z >> 4)) {
            chunk.post_process.push([x, y, z]);
        }
    }
}
