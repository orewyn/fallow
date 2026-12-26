//! The plugin `fallow:world-gen`, which this package and `plugins/fallow` compile.
//! It holds no rule: those are in the modules beside it.
#![allow(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

// The type that `provides` implements the contract on: `export!` defines it at the root of
// the package `fallow`, and `plugin` defines it here in the package of the part, where this
// import then brings nothing.
#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "see the comment above"
)]
use super::*;

use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use fallow_world_gen::cache::Cache;
use fallow_world_gen::contract::Generators;
use orewyn::chunks::ChunkPos;
use orewyn::chunks::provider::{OldChunk, OldChunks};
use orewyn::world::host::types::handles::WorldHandle;
use orewyn::{cache, old_chunks};

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:world-gen")]
#[derive(Default)]
pub(crate) struct WorldGen {
    generators: Sharing,
    /// The worlds that blend with their old chunks already.
    blended: BTreeSet<(u32, u32)>,
}

/// The generators of a copy, which share what they make with the other copies.
struct Sharing(Generators);

impl Default for Sharing {
    fn default() -> Self {
        Self(Generators::sharing(Arc::new(Copies)))
    }
}

/// The cache of the copies of this plugin. Its calls fail only for a key that is too long,
/// which no key of the generator is; a value that is not kept is computed again.
struct Copies;

impl Cache for Copies {
    fn get(&self, key: &[u8]) -> Option<Vec<u8>> {
        cache::get(key).ok().flatten()
    }

    fn claim(&self, key: &[u8]) -> bool {
        cache::claim(key).unwrap_or(true)
    }

    fn wait(&self, key: &[u8]) -> Option<Vec<u8>> {
        cache::wait(key).ok().flatten()
    }

    fn put(&self, key: &[u8], value: &[u8]) {
        drop(cache::put(key, value));
    }
}

#[orewyn::handlers(id = "fallow:world-gen")]
impl WorldGen {}

/// The old chunks of a world, which the host reads from its storage.
struct Stored(WorldHandle);

impl OldChunks for Stored {
    // ponytail: the host does not say whether a world has old chunks, so every overworld is
    // asked, and pays the blending maths. Upgrade path: a host function that says so.
    fn may_hold_old_chunks(&self, _world: &str) -> bool {
        true
    }

    fn old_chunk(&self, _world: &str, pos: ChunkPos) -> Result<Option<OldChunk>, String> {
        old_chunks::old(self.0, pos.x, pos.z).map_err(|e| e.message().into())
    }

    fn keep_blending_heights(&self, _world: &str, pos: ChunkPos, heights: &[f32]) {
        // Heights that are not kept are computed again, from the chunk as it is then.
        drop(old_chunks::keep_heights(self.0, pos.x, pos.z, heights));
    }
}

#[orewyn::provides("orewyn:world-gen/api@0.2")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl WorldGen {
    fn statuses(&mut self, _world: WorldHandle, _about: Vec<u8>) -> Result<Vec<u8>, String> {
        Ok(Generators::statuses())
    }

    fn generate(
        &mut self,
        world: WorldHandle,
        about: Vec<u8>,
        chunk: Vec<u8>,
        status: u8,
        neighbours: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        if self.blended.insert((world.slot, world.generation)) {
            self.generators
                .0
                .use_storage(&about, Arc::new(Stored(world)))?;
        }
        self.generators
            .0
            .generate(&about, &chunk, status, &neighbours)
    }

    fn dimension_types(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<String, String> {
        self.generators.0.dimension_types(&about)
    }

    fn spawn(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<Vec<u8>, String> {
        self.generators.0.spawn(&about)
    }
}

#[orewyn::provides("orewyn:world-gen/structures@0.2")]
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_arguments,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl WorldGen {
    fn find(
        &mut self,
        _world: WorldHandle,
        about: Vec<u8>,
        biome: bool,
        sought: String,
        x: i32,
        y: i32,
        z: i32,
    ) -> Result<Vec<u8>, String> {
        self.generators.0.find(&about, biome, &sought, [x, y, z])
    }

    fn locate(
        &mut self,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
        radius: i32,
    ) -> Result<Vec<u8>, String> {
        self.generators
            .0
            .locate(&about, &structure, [x, y, z], radius)
    }

    fn place_area(
        &mut self,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
    ) -> Result<Vec<u8>, String> {
        self.generators.0.place_area(&about, &structure, [x, y, z])
    }

    fn place(
        &mut self,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
        around: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.generators
            .0
            .place(&about, &structure, [x, y, z], &around)
    }

    fn animals(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<bool, String> {
        self.generators.0.animals(&about)
    }
}
