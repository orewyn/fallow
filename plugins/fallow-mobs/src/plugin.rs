//! The plugins `fallow:mobs` and `fallow:mobs/<name>`, which this package and `plugins/fallow`
//! compile. `fallow:mobs` runs the mobs of each world that names it; a `fallow:mobs/<name>` holds
//! no code and only says that the mob of that name is on, but `fallow:mobs/villager`, which runs
//! the trade of villagers.

#![expect(
    clippy::used_underscore_binding,
    reason = "the macro `provides` passes every argument of the contract on, the unused ones too"
)]

use fallow_mobs::axolotls::Axolotls;
use fallow_mobs::hives::{Hives, harvest};
use fallow_mobs::{
    AXOLOTL, AmphibianMind, EVERY, Egg, Eggs, Foods, Kind, Phantoms, Porters, Schools, Sights,
    Strays, TRAP_EVERY, Traps, Village, bites_with_effects, is_off, mob_types, morning_gifts,
    scent, settle_mounts, spawn_lists, take_sides,
};
use fallow_mobs::{Gear, Handwork};
use orewyn::chunks::db::{decode, encode};
use orewyn::chunks::mobs::{MobAnswer, MobBatch};
use orewyn::mob_provider::{Minds, spawns, types};
use orewyn::mobs::block_of;
use orewyn::prelude::*;
use orewyn::world::host::worlds::read;
// The handle of the contract, not the `WorldHandle` of the prelude.
use orewyn::world::host::types::handles::WorldHandle as Handle;

/// What the axolotls ask of the instance.
#[path = "plugin/axolotls.rs"]
mod axolotls;
/// What a mob that digs does with the blocks, and the drop of an egg.
#[path = "plugin/burrow.rs"]
mod burrow;
/// What pufferfish sound like.
#[path = "plugin/pufferfish.rs"]
mod pufferfish;
/// The foes of the owners of pets.
#[path = "plugin/sides.rs"]
mod sides;
/// What the strikes of storms leave.
#[path = "plugin/storm.rs"]
mod storm;
use sides::Sides;
/// The mobs that water hurts.
#[path = "plugin/water.rs"]
mod water;

/// Hearing the bell that a player rings.
#[path = "plugin/bell.rs"]
mod bell;
/// What a player sends back at the one who shot it.
#[path = "plugin/shots.rs"]
mod shots;
/// The switches of the mobs.
#[path = "plugin/switches.rs"]
mod switches;
pub(crate) use switches::*;
/// What the golems need of the instance.
#[path = "plugin/golems.rs"]
mod golems;
use golems::Golems;
/// Building a golem of blocks.
#[path = "plugin/construct.rs"]
mod construct;
/// What a dispenser does with a hive.
#[path = "plugin/dispense.rs"]
mod dispense;
/// What the instance tells the plugin.
#[path = "plugin/handlers.rs"]
mod handlers;
/// The minds of the mobs, as the contract asks for them.
#[path = "plugin/minds.rs"]
mod minds;
use minds::switched_on;
#[path = "plugin/mornings.rs"]
mod mornings;
use mornings::Mornings;
#[path = "plugin/sights.rs"]
mod sights;
#[path = "plugin/villager.rs"]
mod villager;
pub(crate) use villager::Villager;
#[path = "plugin/spawners.rs"]
mod spawners;
pub(crate) use spawners::MonsterSpawners;
#[path = "plugin/foxes.rs"]
mod foxes;
use foxes::Foxes;

// The type that `provides` implements the contract on: `export!` defines it at the root of
// the crate.
use crate::__OrewynExports;

/// The plugin of the part.
#[orewyn::plugin(id = "fallow:mobs")]
#[derive(Default)]
pub(crate) struct Mobs {
    minds: Minds,
    /// What the tags of the food hold.
    foods: Foods,
    /// The beds that players got up from in the morning, until a batch has them.
    woken: Vec<BlockPos>,
    mornings: Mornings,
    /// The hits of and on players since the last batch.
    sides: Sides,
    /// Counts the mornings' gifts apart.
    calls: u64,
    hives: Hives,
    eggs: Eggs,
    porters: Porters,
    handwork: Handwork,
    gear: Gear,
    foxes: Foxes,
    schools: Schools,
    puffs: pufferfish::Puffs,
    strays: Strays,
    traps: Traps,
    phantoms: Phantoms,
    sights: Sights,
    axolotls: Axolotls,
    village: Village,
    golems: Golems,
}

/// The switch of the villager's mind and trade.
const VILLAGER: &str = "fallow:mobs/villager";

/// The most beds that wait for a batch of their world.
const MOST_WOKEN: usize = 64;
