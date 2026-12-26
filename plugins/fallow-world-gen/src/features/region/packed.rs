//! A terrain chunk kept small: most of its chunk sections hold one state or few.

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::Compound;

use super::ChunkData;
use super::height::WORLDGEN;
use crate::biome::ChunkBiomes;
use crate::features::registry::State;

const SECTION: usize = 4096;

enum Section {
    /// Every block is this state.
    Uniform(State),
    /// The states, when all of them fit 16 bits.
    Narrow(Box<[u16]>),
    Wide(Box<[State]>),
}

/// A chunk as the terrain step leaves it, with its `_WG` heightmaps and no other.
pub struct PackedChunk {
    sections: Vec<Section>,
    biomes: Arc<ChunkBiomes>,
    post_process: Vec<[i32; 3]>,
    block_entities: BTreeMap<[i32; 3], Compound>,
    worldgen_heights: [Option<Vec<i16>>; 2],
}

fn pack(states: &[State]) -> Section {
    match states.first() {
        Some(first) if states.iter().all(|s| s == first) => Section::Uniform(*first),
        // Checked first, so that the copy is allocated once, at its size.
        _ if states.iter().all(|s| u16::try_from(*s).is_ok()) => Section::Narrow(
            states
                .iter()
                .map(|s| u16::try_from(*s).unwrap_or_default())
                .collect(),
        ),
        _ => Section::Wide(states.into()),
    }
}

impl PackedChunk {
    /// Packs `chunk`. Of its heightmaps only the `_WG` ones are kept: they never change.
    #[must_use]
    pub fn new(chunk: &ChunkData) -> Self {
        Self {
            sections: chunk.states.chunks(SECTION).map(pack).collect(),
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
        states.clear();
        states.reserve_exact(self.sections.len() * SECTION);
        for section in &self.sections {
            match section {
                Section::Uniform(state) => states.resize(states.len() + SECTION, *state),
                Section::Narrow(s) => states.extend(s.iter().map(|s| State::from(*s))),
                Section::Wide(s) => states.extend_from_slice(s),
            }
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
