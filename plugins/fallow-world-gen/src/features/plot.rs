//! A piece of the running world that worldgen placement reads and writes: some of its
//! chunks, of which only what is asked for is read. Saplings, jigsaw blocks and `/place` use it.

use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::behaviour::{BlockView, Built, Pos};
use orewyn::chunks::{ChunkPos, Compound, Dimension};

use super::{ChunkData, Library, Region, State, StateRegistry, StructureEntity, flag};
use crate::biome::ChunkBiomes;
use crate::state::Anchors;

/// Some chunks of the running world. A block is read from the world when a placement first
/// asks for it, and what differs comes from the writes.
pub struct Plot<'w> {
    /// The blocks.
    region: Region,
    world: &'w dyn BlockView,
    chunks: Vec<ChunkPos>,
}

impl<'w> Plot<'w> {
    /// `height` blocks from `bottom` of the chunks.
    pub fn new(
        world: &'w dyn BlockView,
        library: &Library,
        (bottom, height): (i32, i32),
        (centre, of): (ChunkPos, impl Iterator<Item = ChunkPos>),
    ) -> Self {
        let extent = Dimension {
            min_y: bottom,
            height,
            sky_light: true,
        };
        let anchors = Anchors {
            min_y: bottom,
            height,
            sea_level: 63,
        };
        let no_seed = 0;
        let region = Region::new(Arc::clone(&library.shared), no_seed, extent, anchors);
        let mut region = region.lazily();
        region.center = (centre.x, centre.z);
        let plains: Arc<str> = Arc::from("minecraft:plains");
        let blocks = usize::try_from(256 * height).unwrap_or(0);
        let chunks: Vec<ChunkPos> = of.collect();
        for at in &chunks {
            let biomes = ChunkBiomes::new((at.x, at.z), (bottom, height), no_seed, |_, _, _| {
                Arc::clone(&plains)
            });
            region.insert((at.x, at.z), ChunkData::unread(blocks, Arc::new(biomes)));
        }
        Self {
            region,
            world,
            chunks,
        }
    }

    /// Lets writes reach every chunk, for a placement that is not a decoration, and gives
    /// the placement the world seed.
    pub(crate) fn outside_decoration(&mut self, seed: i64) {
        self.region.seed = seed;
        self.region.write_anywhere();
    }

    /// Runs `place` on the blocks and returns what it answered. It runs again from the start
    /// each time it asked for a block that was not read yet, so it must do the same for the
    /// same blocks, such as by seeding its random numbers itself.
    pub fn place<T>(&mut self, place: impl FnMut(&mut Region) -> T) -> T {
        self.region.place_lazily(self.world, place)
    }

    /// The block entities that the writes made or filled, which starts with none.
    pub fn block_entities(&self) -> impl Iterator<Item = (Pos, &Compound)> {
        self.chunks().flat_map(ChunkData::block_entities)
    }

    /// The chunks, as the writes left them.
    fn chunks(&self) -> impl Iterator<Item = &ChunkData> {
        self.chunks
            .iter()
            .filter_map(|at| self.region.chunk((at.x, at.z)))
    }

    /// Whether a block was written into a chunk that is not loaded. A write above or below
    /// the world is dropped and does not count.
    fn wrote_unloaded(&self) -> bool {
        let (bottom, top) = (self.region.min_y(), self.region.max_y());
        self.chunks.iter().any(|at| {
            let mut written = self.region.written((at.x, at.z)).into_iter();
            let loaded = || {
                let mut column = (bottom..=top).map(|y| [at.x << 4, y, at.z << 4]);
                column.any(|pos| self.world.state(pos).is_some())
            };
            written.any(|(_, new, before)| new != before) && !loaded()
        })
    }

    /// The blocks that differ from the running world, and whether one of the changes fell
    /// outside it.
    #[must_use]
    pub fn changes(&self) -> (Vec<(Pos, State)>, bool) {
        let mut out = Vec::new();
        let mut lost = false;
        for at in &self.chunks {
            for (pos, new, before) in self.region.written((at.x, at.z)) {
                match self.world.state(pos) {
                    Some(old) if old != new => out.push((pos, new)),
                    None if new != before => lost = true,
                    _ => {}
                }
            }
        }
        (out, lost)
    }

    /// What placing made: the changed blocks, full ones first, and the block entities and
    /// entities of loaded positions.
    #[must_use]
    pub fn built(&self) -> Built {
        let (mut blocks, _) = self.changes();
        let unloaded = self.wrote_unloaded();
        full_first(&self.region.shared.registry, &mut blocks);
        let block_entities = self
            .block_entities()
            .filter(|(pos, _)| self.world.state(*pos).is_some())
            .map(|(pos, data)| (pos, data.clone()))
            .collect();
        let entities = self
            .chunks()
            .flat_map(ChunkData::entities)
            .map(StructureEntity::saved)
            .filter(|(pos, _)| self.world.state(*pos).is_some())
            .collect();
        Built {
            blocks,
            block_entities,
            entities,
            unloaded,
        }
    }
}

/// The full blocks first, so that what hangs on them stays.
pub fn full_first(states: &StateRegistry, blocks: &mut [(Pos, State)]) {
    blocks.sort_by_key(|(pos, state)| {
        let full = states.has(*state, flag::FULL_COLLISION);
        (!full, pos[1])
    });
}
