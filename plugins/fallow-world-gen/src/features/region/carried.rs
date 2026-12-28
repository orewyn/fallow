//! What an unfinished chunk keeps beside its blocks, from one generation step to the next
//! (ADR-0032).

use alloc::sync::Arc;
use alloc::vec::Vec;

use super::height::WORLDGEN;
use super::{ChunkChanges, ChunkData};
use crate::biome::ChunkBiomes;
use crate::features::registry::Narrow;
use crate::wire::{Reader, Writer};

impl ChunkData {
    /// The biomes, the `_WG` heightmaps, the post processing marks, the block entities, the
    /// notes and the entities, as bytes.
    pub(crate) fn carried(&self) -> Vec<u8> {
        let mut to = Writer::default();
        self.biomes.write(&mut to);
        for map in WORLDGEN {
            let heights = self.heightmaps[map.index()].as_deref().unwrap_or_default();
            to.list(heights.iter(), |to, h| to.i32(i32::from(*h)));
        }
        self.all_but_states().write(&mut to);
        to.0
    }

    /// The chunk again, from its blocks and what [`Self::carried`] wrote.
    pub(crate) fn from_carried(states: Vec<Narrow>, bytes: &[u8]) -> Option<Self> {
        let mut from = Reader(bytes);
        let biomes = Arc::new(ChunkBiomes::read(&mut from)?);
        let mut chunk = Self::new(states, biomes);
        for map in WORLDGEN {
            let heights: Vec<i16> = from.list(|from| i16::try_from(from.i32()?).ok())?;
            chunk.heightmaps[map.index()] = (!heights.is_empty()).then_some(heights);
        }
        chunk.apply(&ChunkChanges::read(&mut from)?);
        Some(chunk)
    }
}

#[cfg(test)]
mod tests {
    use alloc::sync::Arc;
    use alloc::vec::Vec;

    use super::{ChunkData, WORLDGEN};
    use crate::biome::ChunkBiomes;

    #[test]
    fn what_a_chunk_carries_reads_back_and_cut_bytes_do_not() {
        let plains: Arc<str> = Arc::from("minecraft:plains");
        let biomes = ChunkBiomes::new((0, 0), (0, 16), 0, |_, _, _| Arc::clone(&plains));
        let mut chunk = ChunkData::new(vec![0; 4096], Arc::new(biomes));
        chunk.heightmaps[WORLDGEN[0].index()] = Some(vec![7; 256]);
        chunk.post_process.push([1, 2, 3]);
        chunk.notes.insert([0, 64, 0], [71, 70]);
        let bytes = chunk.carried();
        let read = ChunkData::from_carried(vec![0; 4096], &bytes).expect("reads");
        assert_eq!(read.heightmaps, chunk.heightmaps);
        assert_eq!(read.post_process, chunk.post_process);
        assert_eq!(read.notes, chunk.notes);
        assert_eq!(read.carried(), bytes);
        let cut: Vec<u8> = bytes[..bytes.len() - 1].to_vec();
        assert!(ChunkData::from_carried(vec![0; 4096], &cut).is_none());
    }
}
