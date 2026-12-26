//! The plugin `fallow:world-gen`, which this package and `plugins/fallow` compile.
//! It holds no rule: those belong in the library.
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

use alloc::string::String;
use alloc::vec::Vec;

use fallow_world_gen::contract::{DIMENSION_TYPES, Generators};
use orewyn::chunks::codec::encode_spawn;
use orewyn::world::host::types::handles::WorldHandle;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:world-gen")]
#[derive(Default)]
pub(crate) struct WorldGen {
    generators: Generators,
}

#[orewyn::handlers(id = "fallow:world-gen")]
impl WorldGen {}

#[orewyn::provides("orewyn:world-gen/api@0.1")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl WorldGen {
    fn statuses(&mut self, _world: WorldHandle) -> Result<Vec<u8>, String> {
        Ok(Generators::statuses())
    }

    fn generate(
        &mut self,
        _world: WorldHandle,
        seed: i64,
        chunk: Vec<u8>,
        status: u8,
        neighbours: Vec<u8>,
    ) -> Result<Vec<u8>, String> {
        self.generators.generate(seed, &chunk, status, &neighbours)
    }

    fn dimension_types(&mut self, _world: WorldHandle) -> Result<String, String> {
        Ok(String::from(DIMENSION_TYPES))
    }

    fn spawn(&mut self, _world: WorldHandle, _seed: i64) -> Result<Vec<u8>, String> {
        // The config or storage decides (https://github.com/orewyn/orewyn/issues/1529).
        Ok(encode_spawn(None))
    }
}
