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
    plugin::Armadillo,
    plugin::Bat,
    plugin::Bee,
    plugin::Cat,
    plugin::Chicken,
    plugin::Cod,
    plugin::Cow,
    plugin::Creeper,
    plugin::GlowSquid,
    plugin::Goat,
    plugin::IronGolem,
    plugin::MagmaCube,
    plugin::Mooshroom,
    plugin::Ocelot,
    plugin::Pig,
    plugin::PolarBear,
    plugin::Pufferfish,
    plugin::Rabbit,
    plugin::Salmon,
    plugin::Sheep,
    plugin::Slime,
    plugin::SnowGolem,
    plugin::Squid,
    plugin::TropicalFish,
    plugin::Villager,
    plugin::Wolf,
    plugin::Zombie,
);

mod animals;
mod behaviour;
mod golems;
pub mod hives;
mod kinds;
mod monsters;
mod rules;
mod spawns;
mod strays;
mod trade;

pub use animals::{
    ARMADILLO, BEE, CAT, CHICKEN, COW, GOAT, MOOSHROOM, OCELOT, PIG, POLAR_BEAR, RABBIT, SHEEP,
    WOLF,
};
pub use behaviour::{
    Animal, CubeMind, Fights, FishMind, FlitMind, Guard, Hare, Hostile, Mind, Sentry, SentryMind,
    SquidMind, Strikes, Tames, call_packs, morning_gifts,
};
pub use golems::{IRON_GOLEM, SNOW_GOLEM};
pub use kinds::{KINDS, Kind, mob_types};
pub use monsters::{CREEPER, ZOMBIE};
pub use rules::{BREEDING, GRAZING, SHEARED, laying, shearing};
pub use spawns::spawn_lists;
pub use strays::{EVERY, Strays};
pub use trade::{Merchant, Offer, Taken, draw};
