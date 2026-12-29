//! The vanilla generators as native providers of `orewyn:world-gen/api`, one for each [`Stem`].
//!
//! A chunk takes three steps (`steps`): terrain, surface, carvers and the jittered biomes from
//! [`TerrainGenerator`]; then its decoration, from [`FeatureWorld`], which also writes into the
//! chunks around; then, once those are decorated too, the finishing step. The fluid step is not
//! here yet. With structures on, the terrain adapts around the starts that reach the chunk.

use alloc::string::String;
mod carried;
mod convert;
mod find;
mod generate;
mod half_made;
mod locate;
mod place;
mod preset;
mod saved;
mod serve;
mod served;
mod spawn;
mod steps;
mod structures;
mod ticks;

use crate::fs::PathBuf;
use crate::sync::RefCell;
use crate::sync::{Mutex, OnceLock};
use alloc::collections::BTreeMap;
use alloc::sync::Arc;

use orewyn::chunks::{BiomeRegistry, BlockRegistry, Preset};

use crate::blending::OldTerrain;
use orewyn::chunks::Dimension;

use crate::features::FeatureWorld;
use crate::stem::Stem;
use crate::structure::{Catalog, WorldStructures};
use crate::terrain::TerrainGenerator;

/// Data directory, stem ID, preset, seed, whether structures shape the terrain, and the
/// old chunks that it blends with, by their address: two worlds of one ID are two sets of
/// chunks. What is kept holds them, so no address is given out again.
type Key = (PathBuf, &'static str, Preset, i64, bool, Option<usize>);

/// The generators made so far, by [`Key`]. A plugin instance has one thread, so these are the
/// generators of one worker.
static LOCAL: Mutex<BTreeMap<Key, Arc<Local>>> = Mutex::new(BTreeMap::new());

/// What one worker keeps for one seed.
struct Local {
    /// The terrain and its decoration.
    world: RefCell<FeatureWorld>,
    /// The structures, in a world that has them; `world` places their pieces.
    structures: Option<Arc<WorldStructures>>,
}

/// The generator of one stem, such as `vanilla:overworld`.
pub struct VanillaGenerator {
    stem: Stem,
    dir: PathBuf,
    blocks: Arc<BlockRegistry>,
    biomes: BiomeRegistry,
    /// The structure data, read once and shared by the workers.
    catalog: OnceLock<Result<Arc<Catalog>, String>>,
    /// The preset of the worlds that this generator serves; [`Self::of`] picks it.
    preset: Preset,
    /// The generators of the other presets, made on first use.
    presets: Mutex<BTreeMap<Preset, Arc<VanillaGenerator>>>,
    /// The generators of the worlds that keep their chunks in a storage, by world ID, which
    /// blend new terrain with the old chunks there.
    blended: Mutex<BTreeMap<String, Arc<VanillaGenerator>>>,
    /// The old chunks that this generator blends with.
    old: Option<Arc<OldTerrain>>,
}

/// `vanilla:overworld`, the generator that [`VanillaGenerator::new`] makes.
pub type VanillaOverworld = VanillaGenerator;
pub use serve::Served;
pub(crate) use steps::plan;

impl VanillaGenerator {
    /// The overworld generator over the extracted data in `vanilla_dir` (`data/vanilla/<version>`),
    /// mapping block states and biomes to the IDs of these registries.
    #[must_use]
    pub fn new(vanilla_dir: PathBuf, blocks: Arc<BlockRegistry>, biomes: BiomeRegistry) -> Self {
        Self::for_stem(Stem::OVERWORLD, vanilla_dir, blocks, biomes)
    }

    /// The generator of `stem`.
    #[must_use]
    pub fn for_stem(
        stem: Stem,
        vanilla_dir: PathBuf,
        blocks: Arc<BlockRegistry>,
        biomes: BiomeRegistry,
    ) -> Self {
        Self {
            stem,
            dir: vanilla_dir,
            blocks,
            biomes,
            catalog: OnceLock::new(),
            preset: Preset::Normal,
            presets: Mutex::default(),
            blended: Mutex::default(),
            old: None,
        }
    }

    /// The data folder and the extent of the dimension.
    pub(crate) fn data(&self) -> (PathBuf, Dimension) {
        (self.dir.clone(), self.stem.dimension)
    }

    fn with_terrain<T>(
        &self,
        seed: i64,
        f: impl FnOnce(&TerrainGenerator) -> T,
    ) -> Result<T, String> {
        self.with_local(seed, false, |local| Ok(f(local.world.borrow().terrain())))?
    }

    /// The key of this worker's state for `seed`.
    fn key(&self, seed: i64, structures: bool) -> Key {
        let old = self.old.as_ref().map(|old| Arc::as_ptr(old).addr());
        let preset = self.preset.clone();
        (
            self.dir.clone(),
            self.stem.id,
            preset,
            seed,
            structures,
            old,
        )
    }

    /// Runs `f` with this worker's state for `seed`, making it on first use.
    fn with_local<T>(
        &self,
        seed: i64,
        structures: bool,
        f: impl FnOnce(&Local) -> T,
    ) -> Result<T, String> {
        let id = self.stem.id;
        let key = self.key(seed, structures);
        let known = LOCAL.lock().get(&key).map(Arc::clone);
        let found = if let Some(found) = known {
            found
        } else {
            let old = self.old.clone();
            let mut world = FeatureWorld::for_world(&self.dir, self.stem, seed, &self.preset, old)
                .map_err(|e| format!("{id}: {e}"))?;
            let structures = self.structures_of(&mut world, structures)?;
            let made = Arc::new(Local {
                world: RefCell::new(world),
                structures,
            });
            LOCAL.lock().insert(key, Arc::clone(&made));
            made
        };
        Ok(f(&found))
    }
}

#[cfg(test)]
mod tests;
