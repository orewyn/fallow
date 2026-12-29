//! What the rules of blocks read of a running world, for the parts that run vanilla's rules on
//! its blocks: the vanilla data and a view of the world.

mod world;

pub use world::World;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::ops::Deref;

use orewyn::prelude::{BiomeClimate, TagRegistry};

use crate::biome::BiomeTemperature;
use crate::data::{DataError, WorldgenData};
use crate::features::{Library, Shared, flag};
use crate::fs::{PathBuf, read_dir, read_to_string};

/// The block states and tags, the features of trees, the biomes and fire.
pub struct Data {
    /// The features, with the block states and tags.
    pub lib: Arc<Library>,
    /// The state of air.
    pub air: u32,
    /// The climate of each biome, by ID; `None` for one without precipitation.
    pub climates: Vec<Option<BiomeTemperature>>,
    /// Whether fire burns out faster in each biome, by ID.
    pub humid: Vec<bool>,
    /// The odds of each block that fire can catch: `(catch, burn)`; only with [`Self::read_fire`].
    pub flammable: BTreeMap<String, (u32, u32)>,
    /// Whether lava can set fire beside each state; only with [`Self::read_fire`].
    lava_lights: Vec<bool>,
}

impl Data {
    /// Reads the data that the host gives the plugin, with the block and fluid tags as `merged`
    /// names them, which the world's data packs may extend (see
    /// [`Tags::follow`](crate::features::Tags::follow)).
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn load(
        mut merged: impl FnMut(TagRegistry, &str) -> Option<Vec<String>>,
    ) -> Result<Self, DataError> {
        // A library of its own: the generator's, which `library_of` keeps, has the file tags.
        let dir = PathBuf::from("");
        let mut shared = Shared::load(&dir)?;
        shared.follow(|tag| merged(TagRegistry::Block, tag));
        shared.follow_fluids(|tag| merged(TagRegistry::Fluid, tag));
        let lib = Arc::new(Library::new(Arc::new(shared), WorldgenData::new(&dir)));
        let air = lib
            .shared
            .registry
            .default_state("minecraft:air")
            .unwrap_or(0);
        let (climates, humid) = biomes()?;
        Ok(Self {
            lib,
            air,
            climates,
            humid,
            flammable: BTreeMap::new(),
            lava_lights: Vec::new(),
        })
    }

    /// Reads what fire and lava need besides [`Self::load`].
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn read_fire(&mut self) -> Result<(), DataError> {
        let path = PathBuf::from("reports/behaviour.json");
        let text = read_to_string(&path).map_err(DataError::invalid)?;
        let doc: serde_json::Value = serde_json::from_str(&text)
            .map_err(|e| DataError::invalid(format!("behaviour.json: {e}")))?;
        let odds = |v: &serde_json::Value| u32::try_from(v.as_u64().unwrap_or(0)).unwrap_or(0);
        self.flammable = doc["flammable"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, v)| (name.clone(), (odds(&v[0]), odds(&v[1]))))
            .collect();
        let states = doc["states"].as_array().into_iter().flatten();
        self.lava_lights = states.map(|row| row[2] == 1).collect();
        Ok(())
    }

    /// Whether lava can set fire beside a block of this state.
    #[must_use]
    pub fn lava_lights(&self, state: u32) -> bool {
        self.lava_lights.get(state as usize) == Some(&true)
    }

    /// Reads rain and humidity by the host's biome IDs, and keeps what the data files gave
    /// where it names none.
    pub fn set_climates(&mut self, rows: &[BiomeClimate]) {
        if rows.is_empty() {
            return;
        }
        self.climates = rows
            .iter()
            .map(|c| {
                c.precipitation
                    .then(|| BiomeTemperature::new(c.temperature, c.frozen))
            })
            .collect();
        self.humid = rows.iter().map(|c| c.increased_fire_burnout).collect();
    }
}

// ponytail: the biome IDs are the order of the vanilla names, so data packs that add biomes
// shift them. Upgrade path: the names of the biomes over the SDK.
type Biomes = (Vec<Option<BiomeTemperature>>, Vec<bool>);

fn biomes() -> Result<Biomes, DataError> {
    let dir = PathBuf::from("data/minecraft/worldgen/biome");
    let mut files = read_dir(&dir).map_err(DataError::invalid)?;
    files.sort();
    let read = |file: &PathBuf| {
        let text = read_to_string(file).ok()?;
        serde_json::from_str::<serde_json::Value>(&text).ok()
    };
    let biome = |file: &PathBuf| {
        let doc = read(file).unwrap_or_default();
        let climate = (doc["has_precipitation"] == true)
            .then(|| BiomeTemperature::from_json(&doc).ok())
            .flatten();
        let humid = doc["attributes"]["minecraft:gameplay/increased_fire_burnout"] == true;
        (climate, humid)
    };
    Ok(files.iter().map(biome).unzip())
}

impl Data {
    /// Whether light gets from a block of `above` into the top of a block of `below`.
    // ponytail: a full block takes all the light unless it is glass, and the lower block is
    // not looked at. Upgrade path: read light properties as Orewyn does.
    #[must_use]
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
