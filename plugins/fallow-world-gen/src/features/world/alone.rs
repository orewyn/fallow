//! One decoration at a time over chunks that the caller loads, for a served world: the caller
//! keeps what each decoration changed and chooses what every chunk holds before the next one.

use super::FeatureWorld;
use crate::cache::Shareable;
use crate::data::DataError;
use crate::features::promote::promote;
use crate::features::region::{ChunkChanges, ChunkData, Region};
use crate::features::registry::State;
use crate::wire::{Reader, Writer};
use alloc::vec::Vec;

/// The most buffers that are kept: a decoration takes one for each of its 9 chunks.
const SPARE: usize = 9;

/// The 3 by 3 chunks around a chunk, as offsets from it.
fn offsets() -> impl Iterator<Item = (i32, i32)> {
    (-1..=1).flat_map(|dz| (-1..=1).map(move |dx| (dx, dz)))
}

/// What decorating one chunk changed in the 3 by 3 chunks around it.
pub struct Decoration {
    /// In the order of [`offsets`].
    chunks: Vec<ChunkChanges>,
}

impl Decoration {
    /// What an old chunk's decoration changes: nothing, since it is never decorated again.
    #[must_use]
    pub fn none() -> Self {
        Self { chunks: Vec::new() }
    }

    /// The changes to the chunk at `offset` from the decorated chunk, if it is one of the 9.
    #[must_use]
    pub fn of(&self, offset: (i32, i32)) -> Option<&ChunkChanges> {
        let at = offsets().position(|o| o == offset)?;
        self.chunks.get(at)
    }
}

impl Shareable for Decoration {
    fn to_bytes(&self) -> Vec<u8> {
        let mut to = Writer::default();
        to.list(self.chunks.iter(), |to, chunk| chunk.write(to));
        to.0
    }

    fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let chunks = Reader(bytes).list(ChunkChanges::read)?;
        Some(Self { chunks })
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
    pub(crate) fn spare_states(&mut self) -> Vec<State> {
        self.spare.pop().unwrap_or_default()
    }

    pub(crate) fn region_mut(&mut self) -> &mut Region {
        &mut self.region
    }

    /// Adds the chunk at `pos`: its terrain, then what `earlier` decorations changed in it, in
    /// the order in which they ran.
    pub fn load<'a>(
        &mut self,
        pos: (i32, i32),
        terrain: ChunkData,
        earlier: impl IntoIterator<Item = &'a ChunkChanges>,
    ) {
        self.insert_chunk(pos, terrain);
        if let Some(chunk) = self.region.chunk_mut(pos) {
            for changes in earlier {
                chunk.apply(changes);
            }
        }
    }

    fn loaded(&mut self, pos: (i32, i32)) -> Result<&mut ChunkData, DataError> {
        let chunk = self.region.chunk_mut(pos);
        chunk.ok_or_else(|| DataError::invalid("decoration of a chunk that is not loaded"))
    }

    /// Updates the blocks that decoration marked in the chunk at `pos`, as vanilla does when the
    /// chunk becomes full. A marked block at a border reads the chunk beside it, so load that.
    pub fn promote(&mut self, pos: (i32, i32)) {
        promote(&mut self.region, pos);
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
