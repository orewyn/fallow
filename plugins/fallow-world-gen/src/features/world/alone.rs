//! One decoration at a time over chunks that the caller loads, for a served world: the caller
//! loads every chunk as the instance holds it and writes back what a decoration changed.

use super::FeatureWorld;
use crate::data::DataError;
use crate::features::promote::promote;
use crate::features::region::{ChunkChanges, ChunkData, Region};
use crate::features::registry::Narrow;
use alloc::vec::Vec;

/// The most buffers that are kept: one for each chunk that a tile of 2 by 2 decorations reads.
const SPARE: usize = 16;

/// The 3 by 3 chunks around a chunk, as offsets from it.
pub(super) fn offsets() -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz)))
}

/// What decorating one chunk changed in the 3 by 3 chunks around it.
pub struct Decoration {
    /// In the order of [`offsets`].
    chunks: Vec<ChunkChanges>,
}

impl Decoration {
    /// The changes to the chunk at `offset` from the decorated chunk, if it is one of the 9.
    #[must_use]
    pub fn of(&self, offset: (i32, i32)) -> Option<&ChunkChanges> {
        let at = offsets().position(|o| o == offset)?;
        self.chunks.get(at)
    }
}

impl FeatureWorld {
    /// Forgets every chunk, and keeps the state buffers of some for the next ones.
    pub fn clear(&mut self) {
        let dropped = self.region.drain().map(ChunkData::into_states);
        self.spare.extend(dropped);
        self.spare.truncate(SPARE);
        self.biomes.clear();
        self.decorated.clear();
    }

    /// A buffer for the states of a chunk, that of a forgotten one when there is one. What it
    /// holds is of no use: write all of it.
    pub(crate) fn spare_states(&mut self) -> Vec<Narrow> {
        self.spare.pop().unwrap_or_default()
    }

    pub(crate) fn region_mut(&mut self) -> &mut Region {
        &mut self.region
    }

    /// Adds the chunk at `pos` as it is.
    pub fn load(&mut self, pos: (i32, i32), chunk: ChunkData) {
        self.insert_chunk(pos, chunk);
    }

    fn loaded(&mut self, pos: (i32, i32)) -> Result<&mut ChunkData, DataError> {
        let chunk = self.region.chunk_mut(pos);
        chunk.ok_or_else(|| DataError::invalid("decoration of a chunk that is not loaded"))
    }

    /// Updates the blocks that decoration marked in the chunk at `pos`, as vanilla does when the
    /// chunk becomes full. A marked block at a border reads the chunk beside it, so load that.
    /// Returns what that changed there, or `None` when the chunk is not loaded.
    pub fn promote(&mut self, pos: (i32, i32)) -> Option<ChunkChanges> {
        let before = self.region.chunk_mut(pos)?.begin();
        promote(&mut self.region, pos);
        Some(self.region.chunk_mut(pos)?.finish(before))
    }

    /// Decorates chunk `(cx, cz)`, whose 3 by 3 chunks are loaded, and returns what changed.
    ///
    /// # Errors
    /// When the data of a feature is missing or malformed, or a chunk is not loaded.
    pub fn record(&mut self, cx: i32, cz: i32) -> Result<Decoration, DataError> {
        let around: Vec<(i32, i32)> = offsets().map(|(dx, dz)| (cx + dx, cz + dz)).collect();
        let before = around
            .iter()
            .map(|pos| Ok(self.loaded(*pos)?.begin()))
            .collect::<Result<Vec<_>, DataError>>()?;
        self.decorate_chunk(cx, cz)?;
        let chunks = around
            .iter()
            .zip(before)
            .map(|(pos, then)| Ok(self.loaded(*pos)?.finish(then)))
            .collect::<Result<_, DataError>>()?;
        Ok(Decoration { chunks })
    }
}
