//! The `noise` status of a dimension, from a seed to the blocks of a
//! chunk: climate and biomes, carving mask, aquifer, ore veins, surface rules and stone.

use crate::fs::Path;
use alloc::boxed::Box;
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use orewyn::chunks::Preset;

mod blend;
mod env;
mod material;
mod noise;
mod preset;
mod surface_level;
#[cfg(test)]
mod tests;

use super::aquifer::{Config, SurfaceLevels};
use super::load_carvers::load_carvers;
use super::material::MaterialRule;
use super::router::Router;
use super::surface::{MaterialSystem, SurfaceExtensions};
use super::{ChunkBuffer, NoiseSettings};
use crate::biome::{BiomeContext, BiomeProvider, ChunkBiomes};
use crate::blending::OldTerrain;
use crate::carver::Carver;
use crate::data::{DataError, WorldgenData};
use crate::density::Sampler;
use crate::features::{Tags, library_of};
use crate::random::WorldFactory;
use crate::state::{Anchors, RandomState};
use crate::stem::Stem;

/// The terrain of one dimension and seed.
pub struct TerrainGenerator {
    pub(super) seed: i64,
    /// The surface rule tree with its ore veins, read once for every chunk.
    rule: Box<dyn MaterialRule>,
    pub(super) state: Arc<RandomState>,
    pub(super) stem: Stem,
    pub(super) settings: NoiseSettings,
    pub(super) final_density: Sampler,
    pub(super) aquifer_config: Option<Config>,
    chunk_surface_level: Sampler,
    extensions: SurfaceExtensions,
    /// The surface depth noise and the clay bands, which every chunk reads.
    material_system: Arc<MaterialSystem>,
    /// The preliminary surface levels sampled so far, where chunks can share them.
    surface_levels: Option<Arc<SurfaceLevels>>,
    carvers: BTreeMap<String, Carver>,
    biome_carvers: BTreeMap<String, Vec<String>>,
    /// The members of `#minecraft:uncarvable`.
    uncarvable: Arc<BTreeSet<String>>,
    pub(super) biomes: Box<dyn BiomeProvider>,
    /// The noise biome grids of the chunks asked for last, shared by neighbours.
    pub(super) grids: super::biomes::GridCache,
    /// The biomes of carver sources, which neighbours ask again.
    pub(super) source_biomes: super::biomes::SourceBiomes,
    /// The layers of a flat world, which has no noise terrain.
    pub(super) layers: Option<super::flat::Layers>,
    /// The old chunks that new terrain blends with, in a world that was upgraded.
    pub(super) blend: Option<blend::Blending>,
}

impl TerrainGenerator {
    /// The random factory of the world's random state for a name.
    #[must_use]
    pub fn random_factory(&self, name: &str) -> WorldFactory {
        self.state.random_factory(name)
    }

    /// The overworld generator for `seed` over the extracted data in `vanilla_dir`.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    // copy: `FeatureWorld` has the same ways to be made, and each documents its own.
    pub fn new(vanilla_dir: &Path, seed: i64) -> Result<Self, DataError> {
        Self::for_stem(vanilla_dir, Stem::OVERWORLD, seed)
    }

    /// The generator of `stem` for `seed`.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn for_stem(vanilla_dir: &Path, stem: Stem, seed: i64) -> Result<Self, DataError> {
        Self::for_preset(vanilla_dir, stem, seed, &Preset::Normal)
    }

    /// The generator of `stem` under a world preset, which only the overworld has.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn for_preset(
        vanilla_dir: &Path,
        stem: Stem,
        seed: i64,
        preset: &Preset,
    ) -> Result<Self, DataError> {
        Self::for_world(vanilla_dir, stem, seed, preset, None)
    }

    /// [`Self::for_preset`], blending with the old chunks of a world if it has `old` ones.
    ///
    /// # Errors
    /// When the data is missing or malformed.
    pub fn for_world(
        vanilla_dir: &Path,
        stem: Stem,
        seed: i64,
        preset: &Preset,
        old: Option<Arc<OldTerrain>>,
    ) -> Result<Self, DataError> {
        let data = WorldgenData::new(vanilla_dir);
        let noise = preset::noise_settings(&stem, preset);
        let settings = NoiseSettings::parse(&*data.read("noise_settings", noise)?)?;
        let layers = match preset {
            Preset::Flat(flat) => Some(super::flat::Layers::new(flat)),
            _ => None,
        };
        let anchors = match layers {
            Some(_) => super::flat::Layers::anchors(stem.dimension),
            None => settings.anchors(stem.dimension),
        };
        let state = RandomState::with_algorithm(data.clone(), seed, anchors, settings.algorithm);
        let blend = old
            .map(|old| blend::Blending::new(&data, old))
            .transpose()?;
        let state = Arc::new(match &blend {
            Some(_) => state.blending(),
            None => state,
        });
        let router = Router::compile(&state, &settings.router)?;
        let context = BiomeContext {
            state: &state,
            climate: router.climate,
            vanilla_dir,
        };
        let biomes = preset::biomes(&stem, preset, &context)?;
        let carved = if layers.is_some() {
            &[]
        } else {
            biomes.possible()
        };
        let (carvers, biome_carvers) = load_carvers(&data, carved)?;
        let aquifer_config = settings
            .aquifers
            .as_ref()
            .map(|json| Config::from_json(&state, json))
            .transpose()?;
        let rule = material::load_material_rule(&data, &state, &settings.material_rule)?;
        let surface_levels = surface_level::shared(&state, &settings)?;
        let uncarvable = uncarvable_of(&library_of(vanilla_dir)?.shared.blocks);
        Ok(Self {
            uncarvable,
            rule,
            aquifer_config,
            extensions: SurfaceExtensions::new(&state, settings.sea_level)?,
            material_system: Arc::new(MaterialSystem::new(&state, settings.sea_level)?),
            surface_levels: surface_levels.map(Arc::new),
            final_density: router.final_density,
            chunk_surface_level: router.chunk_surface_level,
            seed,
            state,
            stem,
            settings,
            carvers,
            biome_carvers,
            biomes,
            grids: super::biomes::GridCache::default(),
            source_biomes: super::biomes::SourceBiomes::default(),
            layers,
            blend,
        })
    }

    /// The dimension that the generator fills.
    #[must_use]
    pub fn stem(&self) -> &Stem {
        &self.stem
    }

    /// The heights that the noise fills and that vertical anchors resolve against.
    #[must_use]
    pub fn anchors(&self) -> Anchors {
        self.state.anchors()
    }

    /// The biomes that the dimension's biome source can give.
    #[must_use]
    pub fn possible_biomes(&self) -> &[String] {
        self.biomes.possible()
    }

    /// The biome at a quart position.
    #[must_use]
    pub fn biome_at_quart(&self, qx: i32, qy: i32, qz: i32) -> Arc<str> {
        self.biomes.biome(qx, qy, qz)
    }

    /// The `noise` status of chunk `(cx, cz)`: stone, ore veins, fluids and the surface,
    /// with the carvers' blocks removed.
    ///
    /// # Errors
    /// When the data of a rule or a biome is missing or malformed.
    pub fn generate(&self, cx: i32, cz: i32) -> Result<ChunkBuffer, DataError> {
        self.generate_with_biomes(cx, cz).map(|(blocks, _)| blocks)
    }

    /// Like [`Self::generate`], with the block biomes that the surface rules read, which are
    /// the biomes that the chunk keeps.
    ///
    /// # Errors
    /// When the data of a rule or a biome is missing or malformed.
    pub fn generate_with_biomes(
        &self,
        cx: i32,
        cz: i32,
    ) -> Result<(ChunkBuffer, Arc<ChunkBiomes>), DataError> {
        self.generate_bearded(cx, cz, None)
    }
}

/// The blocks that no carver removes, by the block tags.
fn uncarvable_of(tags: &Tags) -> Arc<BTreeSet<String>> {
    let members = tags.members("minecraft:uncarvable");
    Arc::new(members.into_iter().map(String::from).collect())
}
