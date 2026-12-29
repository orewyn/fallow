//! A plugin that takes the behaviours of `fallow-mobs` and not the plugin `fallow:mobs`: its
//! pigs do all that a vanilla pig does, but they follow and breed by gold, and their babies are
//! grown after one minute.
#![no_std]
#![forbid(unsafe_code)]
#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use fallow_mobs::{Animal, BREEDING, Foods, Kind, PIG, spawn_lists};
use orewyn::chunks::mobs::{Breeding, MobRules, MobType};
use orewyn::mob_provider::{Minds, spawns, types};
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// A pig that likes gold.
const GOLD_PIG: Kind = Kind::Walks(Animal {
    food: &["minecraft:gold_ingot"],
    feeds: &["minecraft:gold_ingot"],
    ..PIG
});

/// What the instance is told of the gold pig: the rules of a pig, with another rule of
/// breeding.
fn gold_pig() -> MobType {
    let pig = GOLD_PIG.mob_type("pig", &Foods::default());
    let breeding = Some(Breeding {
        growth: 1_200,
        ..BREEDING
    });
    MobType {
        rules: MobRules {
            breeding,
            ..pig.rules
        },
        ..pig
    }
}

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
        Ok(types(&[gold_pig()]))
    }

    fn spawns(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        // Where pigs appear by themselves as in vanilla. An empty list means none does.
        let mut lists = spawn_lists();
        for list in &mut lists {
            list.mobs.retain(|mob| mob.kind == "pig");
        }
        Ok(spawns(&lists))
    }

    fn think(&mut self, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        // The host sends the mobs of the types above only.
        self.minds.think(world, &mobs, |_, seed| {
            Some(GOLD_PIG.mind(seed, &Foods::default()))
        })
    }
}
