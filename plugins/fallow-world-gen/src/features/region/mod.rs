//! The chunks that features read and write, with their heightmaps and biomes.

use crate::math::java;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::{sync::Arc, vec::Vec};
use spin::Mutex;

use orewyn::chunks::Compound;

mod block_entity;
mod carried;
mod changes;
mod chunks;
mod entities;
mod height;
mod journal;
mod lazy;
mod notes;
mod query;
mod random;
mod shared;
mod write;

pub use changes::ChunkChanges;
use chunks::Chunks;
pub use entities::StructureEntity;
use journal::Journal;
use lazy::Lazy;
pub use random::LEVEL_RANDOM;
pub use shared::Shared;

use self::height::{WORLDGEN, prime_missing, update_final_heights};
use super::registry::narrow::UNREAD;
use super::registry::{Narrow, State};
use crate::biome::ChunkBiomes;
use crate::state::Anchors;
use orewyn::chunks::Dimension;

/// One chunk's blocks, biomes and heightmaps.
#[derive(Clone)]
pub struct ChunkData {
    states: Vec<Narrow>,
    biomes: Arc<ChunkBiomes>,
    heightmaps: [Option<Vec<i16>>; 6],
    /// Positions of blocks that vanilla marks for post processing, as block coordinates.
    pub post_process: Vec<[i32; 3]>,
    block_entities: BTreeMap<[i32; 3], Compound>,
    notes: BTreeMap<[i32; 3], [i32; 2]>,
    /// The entities that structures place, in the order in which they were placed.
    entities: Vec<StructureEntity>,
    /// While a decoration is recorded, what it has written.
    journal: Option<Journal>,
    /// In a lazy region, what was written.
    lazy: Option<Lazy>,
}

impl ChunkData {
    /// The biomes of the chunk.
    #[must_use]
    pub fn biomes(&self) -> &ChunkBiomes {
        &self.biomes
    }

    /// The states, indexed as [`Self::new`] takes them.
    pub(crate) fn states(&self) -> &[Narrow] {
        &self.states
    }

    /// The buffer of the states, for another chunk to be unpacked into.
    pub(crate) fn into_states(self) -> Vec<Narrow> {
        self.states
    }

    /// A chunk from its states, indexed `((y - min_y) * 16 + z) * 16 + x`, over the whole height
    /// of the dimension.
    #[must_use]
    pub fn new(states: Vec<Narrow>, biomes: Arc<ChunkBiomes>) -> Self {
        Self {
            states,
            biomes,
            heightmaps: Default::default(),
            post_process: Vec::new(),
            block_entities: BTreeMap::new(),
            notes: BTreeMap::new(),
            entities: Vec::new(),
            journal: None,
            lazy: None,
        }
    }
}

/// The chunks around the chunk being decorated.
pub struct Region {
    /// The shared registries.
    pub shared: Arc<Shared>,
    /// The world seed.
    pub seed: i64,
    chunks: Chunks,
    /// The chunk being decorated: writes land in the 3 by 3 chunks around it.
    pub center: (i32, i32),
    /// Whether it is air: void air, the block outside the height.
    void_air: State,
    extent: Dimension,
    anchors: Anchors,
    level_random: random::LevelRandom,
    writes_anywhere: bool,
    /// In a lazy region, the cells of blocks that were asked for and that it does not hold.
    missed: Option<Mutex<BTreeSet<[i32; 3]>>>,
}

/// The index of a block in the states of a chunk that starts at `min_y`.
fn index(min_y: i32, x: i32, y: i32, z: i32) -> usize {
    ((java::index(y - min_y) * 16) + java::index(z & 15)) * 16 + java::index(x & 15)
}

impl Region {
    /// An empty region of `extent`, whose features resolve vertical anchors against `anchors`.
    #[must_use]
    pub fn new(shared: Arc<Shared>, seed: i64, extent: Dimension, anchors: Anchors) -> Self {
        let void_air = shared
            .registry
            .default_state("minecraft:void_air")
            .unwrap_or(0);
        Self {
            shared,
            seed,
            chunks: Chunks::new(),
            center: (0, 0),
            void_air,
            extent,
            anchors,
            level_random: random::LevelRandom::default(),
            writes_anywhere: false,
            missed: None,
        }
    }

    /// Lets writes reach every chunk, for a placement that is not a decoration.
    pub(crate) fn write_anywhere(&mut self) {
        self.writes_anywhere = true;
    }

    /// Adds a chunk as the terrain step leaves it. The `_WG` heightmaps are taken now, because
    /// no later write changes them.
    pub fn insert(&mut self, pos: (i32, i32), mut chunk: ChunkData) {
        // A lazy region finds a height when it is asked for, from the blocks it needs.
        if !self.is_lazy() {
            self.prime_worldgen(&mut chunk);
        }
        self.chunks.insert(pos, chunk);
    }

    /// Takes the `_WG` maps of `chunk`, unless it has them.
    pub(crate) fn prime_worldgen(&self, chunk: &mut ChunkData) {
        prime_missing(&self.shared, chunk, self.extent, WORLDGEN);
    }

    /// The chunk data at a position.
    #[must_use]
    pub fn chunk(&self, pos: (i32, i32)) -> Option<&ChunkData> {
        self.chunks.get(pos)
    }

    /// The chunk data at a position, to change.
    pub fn chunk_mut(&mut self, pos: (i32, i32)) -> Option<&mut ChunkData> {
        self.chunks.get_mut(pos)
    }

    /// The lowest block Y of the dimension.
    #[must_use]
    pub fn min_y(&self) -> i32 {
        self.extent.min_y
    }

    /// The highest block Y of the dimension.
    #[must_use]
    pub fn max_y(&self) -> i32 {
        self.extent.min_y + self.extent.height - 1
    }

    /// What vertical anchors resolve against.
    #[must_use]
    pub fn anchors(&self) -> Anchors {
        self.anchors
    }

    /// Whether `y` is inside the build height.
    #[must_use]
    pub fn in_height(&self, y: i32) -> bool {
        (self.min_y()..=self.max_y()).contains(&y)
    }

    /// The block state at a position; void air outside the height or the region.
    #[must_use]
    pub fn get(&self, x: i32, y: i32, z: i32) -> State {
        if !self.in_height(y) {
            return self.void_air;
        }
        let Some(chunk) = self.chunks.get((x >> 4, z >> 4)) else {
            return self.void_air;
        };
        match chunk.states[index(self.min_y(), x, y, z)] {
            UNREAD => self.miss([x, y, z]),
            state => State::from(state),
        }
    }

    /// Whether a position is in the 3 by 3 chunks around the centre.
    #[must_use]
    pub fn can_write(&self, x: i32, z: i32) -> bool {
        self.writes_anywhere
            || (x >> 4).abs_diff(self.center.0) <= 1 && (z >> 4).abs_diff(self.center.1) <= 1
    }

    /// The biome name at a block position.
    #[must_use]
    pub fn biome(&self, x: i32, y: i32, z: i32) -> Arc<str> {
        let y = y.clamp(self.min_y(), self.max_y());
        self.chunks.get((x >> 4, z >> 4)).map_or_else(
            || Arc::from("minecraft:plains"),
            |c| c.biomes.biome(x, y, z),
        )
    }
}

#[cfg(test)]
pub(crate) mod tests;
