//! A plugin that takes the behaviours of `fallow-mobs` and not the plugin `fallow:mobs`: its
//! pigs do all that a vanilla pig does, but they follow and breed by gold.
#![no_std]
#![forbid(unsafe_code)]
#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use fallow_mobs::{Animal, Kind, PIG};
use orewyn::mob_provider::{Minds, types};
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// A pig that likes gold.
const GOLD_PIG: Kind = Kind::Walks(Animal {
    food: &["minecraft:gold_ingot"],
    feeds: &["minecraft:gold_ingot"],
    ..PIG
});

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Herd {
    minds: Minds,
}

#[orewyn::handlers]
impl Herd {}

#[orewyn::provides("orewyn:mobs/api@0.1")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl Herd {
    fn types(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        Ok(types(&[GOLD_PIG.mob_type("pig")]))
    }

    fn think(&mut self, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        // The host sends the mobs of the types above only.
        self.minds
            .think(world, &mobs, |_, seed| Some(GOLD_PIG.mind(seed)))
    }
}
