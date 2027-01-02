//! A region that holds only the blocks it was asked for. A read of a block that it does not
//! hold is noted and answers void air. [`Region::place_lazily`] then reads what was noted
//! and places again from the start, until a placement noted nothing: that one saw the same
//! blocks as one over a full copy. So a placement costs what it touches, however many
//! chunks the region spans.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::sync::Arc;
use alloc::vec::Vec;
use orewyn::chunks::behaviour::{BlockView, Pos};

use super::random::LevelRandom;
use super::{ChunkData, Region, index};
use crate::biome::ChunkBiomes;
use crate::features::registry::narrow::UNREAD;
use crate::features::registry::{Narrow, State, narrow};
use spin::Mutex;

/// The side of the cube of blocks that a noted read fetches: a feature that reads a block
/// mostly reads its neighbours next, which then need no placement of their own.
const CELL: i32 = 4;

/// What a chunk of a lazy region keeps to start a placement again.
#[derive(Clone, Default)]
pub(super) struct Lazy {
    /// For each index that was written, what it held before, [`UNREAD`] included. The
    /// order is that of the indexes of the chunk.
    pub(super) written: BTreeMap<usize, Narrow>,
}

impl ChunkData {
    /// A chunk of `blocks` blocks of which none is held yet.
    pub(crate) fn unread(blocks: usize, biomes: Arc<ChunkBiomes>) -> Self {
        Self {
            lazy: Some(Lazy::default()),
            ..Self::new(vec![UNREAD; blocks], biomes)
        }
    }

    /// Takes back every write, and what came with it.
    fn restart(&mut self) {
        if let Some(lazy) = &mut self.lazy {
            for (at, before) in core::mem::take(&mut lazy.written) {
                self.states[at] = before;
            }
        }
        self.post_process.clear();
        self.block_entities.clear();
        self.notes.clear();
        self.entities.clear();
    }
}

impl Region {
    /// Whether the region holds only what it was asked for.
    pub(super) fn is_lazy(&self) -> bool {
        self.missed.is_some()
    }

    /// Makes the region lazy. Only chunks of [`ChunkData::unread`] belong in one.
    pub(crate) fn lazily(mut self) -> Self {
        self.missed = Some(Mutex::default());
        self
    }

    /// Notes that a block was asked for that the region does not hold, and answers for it.
    pub(super) fn miss(&self, [x, y, z]: Pos) -> State {
        if let Some(missed) = &self.missed {
            let cell = [x, y, z].map(|v| v.div_euclid(CELL));
            missed.lock().insert(cell);
        }
        self.void_air
    }

    /// Runs `place` until every block that it asked for was read from `world`, and returns
    /// what the last run answered. `place` must do the same each time for the same blocks,
    /// such as by seeding its random numbers itself.
    pub(crate) fn place_lazily<T>(
        &mut self,
        world: &dyn BlockView,
        mut place: impl FnMut(&mut Self) -> T,
    ) -> T {
        loop {
            let answer = place(self);
            let missed = self
                .missed
                .as_ref()
                .map(|m| core::mem::take(&mut *m.lock()));
            let missed: BTreeSet<Pos> = missed.unwrap_or_default();
            if missed.is_empty() {
                return answer;
            }
            self.chunks.for_each_mut(ChunkData::restart);
            self.level_random = LevelRandom::default();
            for cell in missed {
                self.read_cell(world, cell);
            }
        }
    }

    /// Reads the blocks of a cell from `world`; void air where it has none.
    fn read_cell(&mut self, world: &dyn BlockView, cell: Pos) {
        let [x, y, z] = cell.map(|v| v * CELL);
        let (bottom, top) = (self.min_y(), self.max_y());
        let Some(chunk) = self.chunks.get_mut((x >> 4, z >> 4)) else {
            return;
        };
        for y in (y..y + CELL).filter(|y| (bottom..=top).contains(y)) {
            for (x, z) in (x..x + CELL).flat_map(|x| (z..z + CELL).map(move |z| (x, z))) {
                let state = world.state([x, y, z]).unwrap_or(self.void_air);
                chunk.states[index(bottom, x, y, z)] = narrow(state);
            }
        }
    }

    /// The blocks of the chunk at `pos` that were written, in the order of their indexes,
    /// with what each holds now and held before.
    pub(crate) fn written(&self, pos: (i32, i32)) -> Vec<(Pos, State, State)> {
        let lazy = self.chunk(pos).and_then(|c| Some((c, c.lazy.as_ref()?)));
        let Some((chunk, lazy)) = lazy else {
            return Vec::new();
        };
        let (bottom, x, z) = (self.min_y(), pos.0 << 4, pos.1 << 4);
        let written = lazy.written.iter().filter_map(|(&at, &before)| {
            let i = i32::try_from(at).ok()?;
            let pos = [x + (i & 15), bottom + (i >> 8), z + ((i >> 4) & 15)];
            Some((pos, State::from(chunk.states[at]), State::from(before)))
        });
        written.collect()
    }
}
