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

use fallow_world_gen::contract::Generators;
use orewyn::chunks::ChunkPos;
use orewyn::chunks::provider::{OldChunk, OldChunks};
use orewyn::old_chunks;
use orewyn::prelude::Ctx;
use orewyn::world::host::types::handles::WorldHandle;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:world-gen")]
#[derive(Default)]
pub(crate) struct WorldGen {
    generators: Generators,
    /// The worlds that blend with their old chunks already.
    blended: BTreeSet<(u32, u32)>,
}

#[orewyn::handlers(id = "fallow:world-gen")]
impl WorldGen {}

impl WorldGen {
    /// Has the generators go by the tags of the data packs.
    fn follow(&mut self, ctx: &mut Ctx) -> Result<(), String> {
        self.generators.follow_tags(|registry, tag| {
            ctx.registry_tag(registry, tag)
                .map_err(|e| e.message().into())
        })
    }

    /// Gives the generators the old chunks of `world`, on its first call.
    fn blend(&mut self, world: WorldHandle, about: &[u8]) -> Result<(), String> {
        if self.blended.insert((world.slot, world.generation)) {
            self.generators
                .use_storage(about, Arc::new(Stored(world)))?;
        }
        Ok(())
    }
}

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
        ctx: &mut Ctx,
        world: WorldHandle,
        about: Vec<u8>,
        chunk: Vec<u8>,
        status: u8,
        neighbours: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.blend(world, &about)?;
        self.generators
            .generate(&about, &chunk, status, &neighbours)
    }

    fn dimension_types(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<String, String> {
        self.generators.dimension_types(&about)
    }

    fn spawn(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators.spawn(&about)
    }
}

#[orewyn::provides("orewyn:world-gen/tiles@0.2")]
#[allow(
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl WorldGen {
    fn generate_tile(
        &mut self,
        ctx: &mut Ctx,
        world: WorldHandle,
        about: Vec<u8>,
        region: Vec<u8>,
        status: u8,
        centres: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.blend(world, &about)?;
        self.generators
            .generate_tile(&about, &region, status, &centres)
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
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        biome: bool,
        sought: String,
        x: i32,
        y: i32,
        z: i32,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators.find(&about, biome, &sought, [x, y, z])
    }

    fn locate(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
        radius: i32,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators
            .locate(&about, &structure, [x, y, z], radius)
    }

    fn place_area(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators.place_area(&about, &structure, [x, y, z])
    }

    fn place(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        structure: String,
        x: i32,
        y: i32,
        z: i32,
        around: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators
            .place(&about, &structure, [x, y, z], &around)
    }

    fn animals(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<bool, String> {
        self.generators.animals(&about)
    }
}
