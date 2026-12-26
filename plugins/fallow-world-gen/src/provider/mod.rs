//! The vanilla generators as native providers of `orewyn:world-gen/api`, one for each [`Stem`].
//!
//! One step takes a chunk from `empty` to `features`: terrain, surface, carvers and the jittered
//! biomes from [`TerrainGenerator`], then what the decoration of the chunk and its neighbours
//! writes into it, from [`FeatureWorld`], in the order of `order`. The fluid step is not here yet.
//! With structures on, the terrain adapts around the starts that reach the chunk.

use alloc::string::String;
mod bare;
mod convert;
mod decorated;
mod find;
mod generate;
mod half_made;
mod locate;
mod memo;
mod order;
mod place;
mod preset;
mod saved;
mod served;
mod spawn;
mod store;
mod structures;
mod work;

use crate::fs::PathBuf;
use crate::sync::RefCell;
use crate::sync::{Mutex, OnceLock};
use alloc::collections::BTreeMap;
use alloc::sync::Arc;

use orewyn::chunks::{BiomeRegistry, BlockRegistry, Preset};
use sha2::{Digest as _, Sha256};

use crate::blending::OldTerrain;
use crate::cache::Cache;
use crate::features::{Decoration, FeatureWorld, PackedChunk};
use crate::stem::Stem;
use crate::structure::{Catalog, WorldStructures};
use crate::terrain::TerrainGenerator;

/// Seed, whether structures shape the terrain, and chunk position.
type Key3 = (i64, bool, (i32, i32));

/// The most undecorated chunks and decorations that a generator keeps: about 10 MB and 130 MB
/// for the overworld, the decorations of an area of about 45 by 45 chunks. One that was dropped
/// is made again, the same, when it is needed.
const KEPT: (usize, usize) = (1024, 2048);
/// The same with a shared cache, which holds what one call does not need.
const KEPT_WITH_CACHE: (usize, usize) = (256, 256);

/// Data directory, stem ID, preset, seed, whether structures shape the terrain, and the
/// old chunks that it blends with and the cache that it shares, by their addresses: two worlds
/// of one ID are two sets of chunks. What is kept holds both, so no address is given out again.
type Key = (PathBuf, &'static str, Preset, i64, bool, [Option<usize>; 2]);

/// The generators made so far, by [`Key`]. A plugin instance has one thread, so these are the
/// generators of one worker ([ADR 0125](https://github.com/orewyn/orewyn/blob/main/docs/adr/0125-the-vanilla-overworld-provider.md)).
static LOCAL: Mutex<BTreeMap<Key, Arc<Local>>> = Mutex::new(BTreeMap::new());

/// What one worker keeps for one seed.
struct Local {
    seed: i64,
    /// The terrain and its decoration.
    world: RefCell<FeatureWorld>,
    /// The structures, in a world that has them; `world` places their pieces.
    structures: Option<Arc<WorldStructures>>,
    /// The cache of the copies, and the keys of this world in it.
    share: store::Share,
}

/// The generator of one stem, such as `vanilla:overworld`.
pub struct VanillaGenerator {
    stem: Stem,
    dir: PathBuf,
    blocks: Arc<BlockRegistry>,
    biomes: BiomeRegistry,
    /// The structure data, read once and shared by the workers.
    catalog: OnceLock<Result<Arc<Catalog>, String>>,
    /// Undecorated chunks: each is read by the decoration of the 9 chunks around it, and its
    /// terrain costs far more than keeping it.
    terrain: store::Store<PackedChunk>,
    /// What decorating each chunk changed, so that a chunk is decorated once.
    decorations: store::Store<Decoration>,
    /// The cache that the copies of the plugin share, if it was given one.
    cache: Option<Arc<dyn Cache>>,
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
            terrain: store::Store::new(0, KEPT.0),
            decorations: store::Store::new(1, KEPT.1),
            cache: None,
            preset: Preset::Normal,
            presets: Mutex::default(),
            blended: Mutex::default(),
            old: None,
        }
    }

    /// Shares what this generator makes with the other copies through `cache`.
    #[must_use]
    pub fn sharing(mut self, cache: Arc<dyn Cache>) -> Self {
        self.terrain = store::Store::new(0, KEPT_WITH_CACHE.0);
        self.decorations = store::Store::new(1, KEPT_WITH_CACHE.1);
        self.cache = Some(cache);
        self
    }

    /// The cache and the keys of the world of `seed`: a hash of everything but the position
    /// that a chunk depends on. Two worlds that blend with old chunks have two sets of keys.
    fn share(&self, seed: i64, structures: bool) -> store::Share {
        let cache = Arc::clone(self.cache.as_ref()?);
        let world = self.old.as_ref().map(|old| old.world());
        let of = (self.stem.id, &self.preset, seed, structures, world);
        Some((cache, Sha256::digest(format!("{of:?}")).into()))
    }

    /// How many chunk decorations this generator has run.
    #[must_use]
    pub fn decorations_made(&self) -> u64 {
        self.decorations.made()
    }

    fn with_terrain<T>(
        &self,
        seed: i64,
        f: impl FnOnce(&TerrainGenerator) -> T,
    ) -> Result<T, String> {
        self.with_local(seed, false, |local| Ok(f(local.world.borrow().terrain())))?
    }

    /// What [`Key`] tells the old chunks and the cache of this generator by.
    fn addresses(&self) -> [Option<usize>; 2] {
        let old = self.old.as_ref().map(|old| Arc::as_ptr(old).addr());
        let cache = self.cache.as_ref();
        [
            old,
            cache.map(|cache| Arc::as_ptr(cache).cast::<()>().addr()),
        ]
    }

    /// Runs `f` with this worker's state for `seed`, making it on first use.
    fn with_local<T>(
        &self,
        seed: i64,
        structures: bool,
        f: impl FnOnce(&Local) -> T,
    ) -> Result<T, String> {
        let id = self.stem.id;
        let key = (
            self.dir.clone(),
            id,
            self.preset.clone(),
            seed,
            structures,
            self.addresses(),
        );
        let known = LOCAL.lock().get(&key).map(Arc::clone);
        let found = if let Some(found) = known {
            found
        } else {
            let old = self.old.clone();
            let mut world = FeatureWorld::for_world(&self.dir, self.stem, seed, &self.preset, old)
                .map_err(|e| format!("{id}: {e}"))?;
            let share = self.share(seed, structures);
            let structures = self.structures_of(&mut world, structures)?;
            let made = Arc::new(Local {
                seed,
                world: RefCell::new(world),
                structures,
                share,
            });
            LOCAL.lock().insert(key, Arc::clone(&made));
            made
        };
        Ok(f(&found))
    }
}

#[cfg(test)]
mod tests;
