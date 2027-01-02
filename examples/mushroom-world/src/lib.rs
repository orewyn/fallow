//! A world generator of another author: vanilla's generator from the library of
//! `fallow-world-gen`, told that every world has the single biome of mushroom fields.
#![no_std]
#![forbid(unsafe_code)]
#![allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    clippy::used_underscore_binding,
    reason = "the contracts give the signatures, and the macros call them"
)]

extern crate alloc;

use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use fallow_world_gen::contract::Generators;
use orewyn::chunks::Preset;
use orewyn::chunks::codec::{decode_world, encode_world};
use orewyn::prelude::Ctx;
use orewyn::world::host::types::handles::WorldHandle;

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct MushroomWorld {
    generators: Generators,
}

#[orewyn::handlers]
impl MushroomWorld {}

impl MushroomWorld {
    /// Has the generators go by the block tags of the data packs.
    fn follow(&mut self, ctx: &mut Ctx) -> Result<(), String> {
        self.generators.follow_tags(|registry, tag| {
            ctx.registry_tag(registry, tag)
                .map_err(|e| e.message().into())
        })
    }
}

/// What the instance says about a world, with the preset of the example. Only the overworld
/// takes a preset.
fn mushrooms(about: &[u8]) -> Result<Vec<u8>, String> {
    let mut world = decode_world(about).map_err(|e| e.to_string())?;
    world.preset = Preset::SingleBiome("minecraft:mushroom_fields".into());
    Ok(encode_world(&world))
}

#[orewyn::provides("orewyn:world-gen/api@0.2")]
impl MushroomWorld {
    fn statuses(&mut self, _world: WorldHandle, _about: Vec<u8>) -> Result<Vec<u8>, String> {
        Ok(Generators::statuses())
    }

    fn generate(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        chunk: Vec<u8>,
        status: u8,
        neighbours: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        let about = mushrooms(&about)?;
        self.generators
            .generate(&about, &chunk, status, &neighbours)
    }

    fn dimension_types(&mut self, _world: WorldHandle, about: Vec<u8>) -> Result<String, String> {
        self.generators.dimension_types(&mushrooms(&about)?)
    }

    fn spawn(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        self.generators.spawn(&mushrooms(&about)?)
    }
}

#[orewyn::provides("orewyn:world-gen/tiles@0.2")]
impl MushroomWorld {
    fn generate_tile(
        &mut self,
        ctx: &mut Ctx,
        _world: WorldHandle,
        about: Vec<u8>,
        region: Vec<u8>,
        status: u8,
        centres: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.follow(ctx)?;
        let about = mushrooms(&about)?;
        self.generators
            .generate_tile(&about, &region, status, &centres)
    }
}
