//! The registries and tags that every region of a world shares.

use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::fs::Path;

use super::super::heightmap::HeightPredicates;
use super::super::registry::StateRegistry;
use super::super::tags::Tags;
use crate::data::DataError;

/// What the region shares between chunks.
pub struct Shared {
    /// The block states.
    pub registry: StateRegistry,
    /// The block tags.
    pub blocks: Tags,
    /// The fluid tags.
    pub fluids: Tags,
    /// The biome tags, which the structures hold too.
    pub biomes: Arc<Tags>,
    /// The heightmap predicates.
    pub heights: HeightPredicates,
}

impl Shared {
    /// Reads the registry and the tags of the extracted data in `vanilla_dir`.
    ///
    /// # Errors
    /// When a report is missing or malformed.
    pub fn load(vanilla_dir: &Path) -> Result<Self, DataError> {
        let registry = StateRegistry::load(vanilla_dir)?;
        let blocks = Tags::load(vanilla_dir, "block");
        let fluids = Tags::load(vanilla_dir, "fluid");
        let biomes = Arc::new(Tags::load(vanilla_dir, "worldgen/biome"));
        let heights = HeightPredicates::new(&registry, &blocks);
        Ok(Self {
            registry,
            blocks,
            fluids,
            biomes,
            heights,
        })
    }

    /// Takes the block tags of the world's data packs, as [`Tags::follow`] does.
    pub fn follow(&mut self, merged: impl FnMut(&str) -> Option<Vec<String>>) {
        self.blocks.follow(merged);
        self.heights = HeightPredicates::new(&self.registry, &self.blocks);
    }

    /// Takes the fluid tags of the world's data packs, as [`Tags::follow`] does.
    pub fn follow_fluids(&mut self, merged: impl FnMut(&str) -> Option<Vec<String>>) {
        self.fluids.follow(merged);
    }

    /// Takes the biome tags of the world's data packs, as [`Tags::follow`] does.
    pub fn follow_biomes(&mut self, merged: impl FnMut(&str) -> Option<Vec<String>>) {
        Arc::make_mut(&mut self.biomes).follow(merged);
    }
}
