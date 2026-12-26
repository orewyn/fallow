//! A terrain chunk kept small, a chunk section at a time.

use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::Compound;

use super::ChunkData;
use super::height::WORLDGEN;
use super::section::{SECTION, Section};
use crate::biome::ChunkBiomes;
use crate::features::registry::State;

mod wire;

/// A chunk as the terrain step leaves it, with its `_WG` heightmaps and no other.
pub struct PackedChunk {
    sections: Vec<Section>,
    biomes: Arc<ChunkBiomes>,
    post_process: Vec<[i32; 3]>,
    block_entities: BTreeMap<[i32; 3], Compound>,
    worldgen_heights: [Option<Vec<i16>>; 2],
}

impl PackedChunk {
    /// Packs `chunk`. Of its heightmaps only the `_WG` ones are kept: they never change.
    #[must_use]
    pub fn new(chunk: &ChunkData) -> Self {
        Self {
            sections: chunk
                .states
                .as_chunks::<SECTION>()
                .0
                .iter()
                .map(Section::pack)
                .collect(),
            biomes: Arc::clone(&chunk.biomes),
            post_process: chunk.post_process.clone(),
            block_entities: chunk.block_entities.clone(),
            worldgen_heights: WORLDGEN.map(|map| chunk.heightmaps[map.index()].clone()),
        }
    }

    /// The chunk again, for decoration to write into, with its states in the buffer `states`,
    /// whose old contents are all dropped.
    #[must_use]
    pub fn unpack(&self, mut states: Vec<State>) -> ChunkData {
        // Every section writes all of its blocks, so what the buffer held need not be cleared.
        states.resize(self.sections.len() * SECTION, 0);
        let blocks = states.as_chunks_mut::<SECTION>().0;
        for (section, blocks) in self.sections.iter().zip(blocks) {
            section.unpack_into(blocks);
        }
        let mut chunk = ChunkData::new(states, Arc::clone(&self.biomes));
        chunk.post_process.clone_from(&self.post_process);
        chunk.block_entities.clone_from(&self.block_entities);
        for (map, heights) in WORLDGEN.iter().zip(&self.worldgen_heights) {
            chunk.heightmaps[map.index()].clone_from(heights);
        }
        chunk
    }
}
