//! The part `fallow-mobs`: the plugin `fallow:mobs` and what vanilla's animals, bats, bees,
//! fish and squid want, where the animals appear and how villagers trade.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. The behaviours
//! name no mob: an [`Animal`] is numbers and food, so a plugin gives the mind of a cow to a mob
//! that follows something else. [`Kind::mob_type`] also gives the rules of its body, which a
//! plugin can change.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_mobs;

#[cfg(not(feature = "library"))]
mod plugin;

// A package of several plugins names each; `plugins/fallow` has its own list.
#[cfg(not(feature = "library"))]
orewyn::export!(
    plugin::Mobs,
    plugin::MonsterSpawners,
    plugin::Armadillo,
    plugin::Axolotl,
    plugin::Bat,
    plugin::Bee,
    plugin::Cat,
    plugin::CaveSpider,
    plugin::Chicken,
    plugin::Cod,
    plugin::CopperGolem,
    plugin::Cow,
    plugin::Fox,
    plugin::Donkey,
    plugin::GlowSquid,
    plugin::Goat,
    plugin::Horse,
    plugin::Creeper,
    plugin::Husk,
    plugin::IronGolem,
    plugin::MagmaCube,
    plugin::Mooshroom,
    plugin::Mule,
    plugin::Ocelot,
    plugin::Pig,
    plugin::PolarBear,
    plugin::Pufferfish,
    plugin::Rabbit,
    plugin::Salmon,
    plugin::Sheep,
    plugin::Slime,
    plugin::Sniffer,
    plugin::SnowGolem,
    plugin::Spider,
    plugin::Squid,
    plugin::TropicalFish,
    plugin::Villager,
    plugin::Wolf,
    plugin::Zombie,
);

mod animals;
pub mod axolotls;
mod behaviour;
mod burrow;
mod foods;
mod golems;
mod handwork;
pub mod hives;
mod jockeys;
mod kin;
mod kinds;
mod monsters;
// Its spawns go through the blocks of a visit, as those of the spawners.
#[cfg(any(not(feature = "library"), feature = "spawners"))]
mod phantoms;
mod porters;
mod rules;
mod shear_gear;
mod sky;
// The blocks of a hook are only there in a plugin that claims blocks.
#[cfg(any(not(feature = "library"), feature = "spawners"))]
pub mod spawners;
mod spawns;
mod strays;
mod tool;
mod trade;
mod traps;
mod village;

pub use animals::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, DONKEY, FOX, GOAT, HORSE, MOOSHROOM, MULE, OCELOT,
    PIG, POLAR_BEAR, RABBIT, SHEEP, SNIFFER, WOLF,
};
pub use behaviour::{
    Activity, Amphibian, AmphibianMind, Animal, Bed, Clash, CubeMind, DYES, DoorMove, Fights,
    FishMind, FlitMind, Foe, Gives, Guard, Hare, Hostile, Lasts, Mind, Notes, Schools, Sentry,
    SentryMind, Sights, SquidMind, Steed, Strikes, Tames, Townsfolk, Wild, any_gives,
    bites_with_effects, call_packs, mark_lit, morning_gifts, settle_mounts, take_sides,
};
pub use burrow::{Egg, Eggs, scent};
pub use foods::Foods;
pub use golems::{IRON_GOLEM, SNOW_GOLEM};
pub use handwork::Handwork;
pub use jockeys::Jockeys;
pub use kin::Kin;
pub use kinds::{KINDS, Kind, is_off, mob_types};
pub use monsters::{CAVE_SPIDER, CREEPER, HUSK, SPIDER, ZOMBIE};
#[cfg(any(not(feature = "library"), feature = "spawners"))]
pub use phantoms::{PHANTOM_EVERY, Phantoms, RESTLESS};
pub use porters::{Order, Porters};
pub use rules::{BREEDING, GRAZING, SHEARED, brushing, laying, shearing};
pub use shear_gear::Gear;
pub use sky::lit;
pub use spawns::spawn_lists;
pub use strays::{EVERY, Strays};
pub use trade::{Merchant, Offer, Taken, draw};
pub use traps::{TRAP_EVERY, Traps};
pub use village::Village;
