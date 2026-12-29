//! Terrain as decoration reads and writes it, before anything is placed.

use alloc::sync::Arc;
use orewyn::chunks::{Chunk, PaletteKind};

use super::FeatureWorld;
use crate::biome::ChunkBiomes;
use crate::features::region::ChunkData;
use crate::features::registry::narrow;
use crate::math::java;
use crate::terrain::ChunkBuffer;

/// The blocks of one chunk section.
const SECTION: usize = 4096;

impl FeatureWorld {
    /// The terrain of the chunk at `pos` as decoration reads and writes it.
    #[must_use]
    pub fn undecorated(
        &self,
        _: (i32, i32),
        buffer: &ChunkBuffer,
        biomes: Arc<ChunkBiomes>,
    ) -> ChunkData {
        let registry = &self.region.shared.registry;
        let air = registry.default_state("minecraft:air").unwrap_or(0);
        // Terrain has few different blocks: parse each once for the chunk, then copy.
        let (min_y, max_y) = (self.region.min_y(), self.region.max_y());
        let states = buffer.mapped(min_y, max_y, |block| {
            narrow(registry.parse(block.as_str()).unwrap_or(air))
        });
        let mut chunk = ChunkData::new(states, biomes);
        self.region.prime_worldgen(&mut chunk);
        chunk.post_process.clone_from(&buffer.post_process);
        chunk
    }

    /// The chunk at `pos` as the instance holds it: its blocks, and what it carries from the
    /// steps before. A chunk that carries nothing is one of another generator or version,
    /// whose terrain this generator decorates around.
    #[must_use]
    pub fn stored(&mut self, chunk: &Chunk, carried: Option<&[u8]>) -> Option<ChunkData> {
        let air = self
            .region
            .shared
            .registry
            .default_state("minecraft:air")
            .unwrap_or(0);
        let (min_y, max_y) = (self.region.min_y(), self.region.max_y());
        let mut states = self.spare_states();
        states.clear();
        states.reserve(java::index(max_y - min_y + 1) * SECTION);
        // A chunk section is indexed as the chunk is: take it whole.
        for y in (min_y..=max_y).step_by(16) {
            let index = usize::try_from((y - chunk.dimension.min_y) >> 4).ok();
            let end = states.len() + SECTION;
            match index.and_then(|at| chunk.sections.get(at)) {
                None => states.resize(end, narrow(air)),
                Some(section) if section.blocks.kind() == PaletteKind::Single => {
                    states.resize(end, narrow(section.blocks.get(0)));
                }
                Some(section) => {
                    states.extend(section.blocks.values().iter().map(|&s| narrow(s)));
                }
            }
        }
        if let Some(bytes) = carried {
            return ChunkData::from_carried(states, bytes);
        }
        let biomes = self.terrain.chunk_biomes(chunk.pos.x, chunk.pos.z);
        Some(ChunkData::new(states, Arc::new(biomes)))
    }
}

#[cfg(test)]
mod tests {
    use crate::features::FeatureWorld;

    /// The marks of the aquifer and of the surface rules are what the pass after generation
    /// works through: without them a block beside their water keeps the shape it was placed in.
    #[test]
    fn decoration_gets_the_marks_of_the_terrain() {
        let dir =
            crate::fs::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/vanilla/26.4.1");
        let world = FeatureWorld::new(&dir, 12345).unwrap();
        let (mut buffer, biomes) = world.terrain().generate_bearded(0, 0, None).unwrap();
        buffer.mark(3, -40, 5);
        let chunk = world.undecorated((0, 0), &buffer, biomes);
        assert_eq!(chunk.post_process, buffer.post_process);
    }
}
