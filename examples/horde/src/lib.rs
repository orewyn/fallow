//! A plugin that takes the monsters of `fallow-mobs` and not the plugin `fallow:mobs`: its
//! zombies do all that a vanilla zombie does, but they see a player from 64 blocks and run.
#![no_std]
#![forbid(unsafe_code)]
#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

use fallow_mobs::{Animal, Foods, Hostile, Kind, Sights, ZOMBIE, call_packs, spawn_lists};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobBatch, Monster};
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::world::host::rays::query;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// A zombie of the horde. Only its sight and its speed differ.
const RUNNER: Kind = Kind::Walks(Animal {
    speed: 0.3,
    hostile: Some(&Hostile {
        monster: Monster {
            follow_range: 64.0,
            armor: 2.0,
            experience: [5, 12],
            undead: true,
            burns: false,
            alerts: true,
        },
        baby_speed: 1.5,
        swells: None,
        gives: None,
        climbs: false,
        leaps: false,
        calm_in_light: false,
    }),
    ..ZOMBIE
});

/// The plugin of the example.
#[orewyn::plugin]
#[derive(Default)]
struct Horde {
    minds: Minds,
    sights: Sights,
}

#[orewyn::handlers]
impl Horde {}

#[orewyn::provides("orewyn:mobs/api@0.1")]
#[allow(
    clippy::unused_self,
    clippy::unnecessary_wraps,
    clippy::needless_pass_by_value,
    reason = "the contract gives the signatures, and the macro calls them"
)]
impl Horde {
    fn types(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        Ok(types(&[RUNNER.mob_type("zombie", &Foods::default())]))
    }

    fn spawns(&mut self, _world: Handle) -> Result<Vec<u8>, String> {
        // Where zombies appear by themselves as in vanilla. An empty list means none does.
        let mut lists = spawn_lists();
        for list in &mut lists {
            list.mobs.retain(|mob| mob.kind == "zombie");
        }
        Ok(spawns(&lists))
    }

    fn think(&mut self, world: Handle, mobs: Vec<u8>) -> Result<Vec<u8>, String> {
        let mut batch: MobBatch = decode(&mobs).ok_or("the mobs are not valid")?;
        // A hurt one calls the others, as far as a vanilla zombie calls.
        call_packs(&mut batch);
        // Without this they find no player.
        self.sights.tell(
            world.slot,
            &mut batch,
            |_| Some(RUNNER),
            |rays| decode(&query::trace(world, &encode(&rays.to_vec())).ok()?),
        );
        // The host sends the mobs of the types above only.
        self.minds.think(world, &encode(&batch), |_, seed| {
            Some(RUNNER.mind(seed, &Foods::default()))
        })
    }
}
