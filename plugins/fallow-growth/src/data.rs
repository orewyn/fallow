//! The vanilla data that the rules read.

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::Deref;

use fallow_world_gen::biome::BiomeTemperature;
use fallow_world_gen::data::DataError;
use fallow_world_gen::features::{Library, Shared, flag, library_of};
use fallow_world_gen::fs::{PathBuf, read_dir, read_to_string};

/// The block states and tags, the features of trees, and air.
pub(crate) struct Data {
    pub lib: Arc<Library>,
    pub air: u32,
    /// The climate of each biome, by ID; `None` for one without precipitation.
    pub climates: Vec<Option<BiomeTemperature>>,
}

impl Data {
    /// Reads the data that the host gives the plugin.
    pub fn load() -> Result<Self, DataError> {
        let lib = library_of(&PathBuf::from(""))?;
        let air = lib
            .shared
            .registry
            .default_state("minecraft:air")
            .unwrap_or(0);
        Ok(Self {
            lib,
            air,
            climates: climates()?,
        })
    }
}

// ponytail: the biome IDs are the order of the vanilla names, so data packs that add biomes
// shift them. Upgrade path: the names of the biomes over the SDK.
fn climates() -> Result<Vec<Option<BiomeTemperature>>, DataError> {
    let dir = PathBuf::from("data/minecraft/worldgen/biome");
    let mut files = read_dir(&dir).map_err(DataError::invalid)?;
    files.sort();
    let climate = |file: &PathBuf| {
        let text = read_to_string(file).ok()?;
        let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
        (doc["has_precipitation"] == true)
            .then(|| BiomeTemperature::from_json(&doc).ok())
            .flatten()
    };
    Ok(files.iter().map(climate).collect())
}

impl Data {
    /// Whether light gets from a block of `above` into the top of a block of `below`.
    // ponytail: a full block takes all the light unless it is glass, and the lower block is
    // not looked at. Upgrade path: copy orewyn's `LightProps`.
    pub fn lets_light_in(&self, _below: u32, above: u32) -> bool {
        let glass = self
            .blocks
            .contains("impermeable", self.registry.name(above));
        !self.registry.has(above, flag::FULL_COLLISION) || glass
    }
}

impl Deref for Data {
    type Target = Shared;

    fn deref(&self) -> &Shared {
        &self.lib.shared
    }
}
