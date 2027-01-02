//! The start that `/place jigsaw` makes.

use alloc::collections::BTreeSet;
use alloc::string::String;

use orewyn::chunks::behaviour::JigsawStart;

use super::context::{Context, Detail};
use super::generate::Made;
use super::jigsaw;
use super::world::{Start, WorldStructures};
use crate::data::DataError;
use crate::terrain::TerrainGenerator;

impl WorldStructures {
    /// A start of no structure that grows from a jigsaw pool, as `/place jigsaw` makes one;
    /// `None` where the pool or its jigsaw is missing.
    pub(crate) fn jigsaw_anywhere(
        &self,
        terrain: &TerrainGenerator,
        order: &JigsawStart<'_>,
    ) -> Result<Option<Start>, DataError> {
        let biomes: BTreeSet<String> = terrain.possible_biomes().iter().cloned().collect();
        let ctx = Context {
            terrain,
            heights: &self.heights,
            library: &self.library,
            biome_tags: &self.catalog.biomes,
            biomes: &biomes,
            filter: &terrain.biome_filter(&biomes),
            detail: Detail::Pieces,
        };
        let keep_jigsaws = order.keep_jigsaws;
        let pieces = jigsaw::start_at(&ctx, order)?;
        let chunk = (order.at[0] >> 4, order.at[2] >> 4);
        Ok(pieces.map(|pieces| {
            let made = Made::jigsaw(pieces, true, keep_jigsaws);
            made.start(usize::MAX, usize::MAX, chunk)
        }))
    }
}
