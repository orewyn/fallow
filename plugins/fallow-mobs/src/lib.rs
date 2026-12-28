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
    plugin::Axolotl,
    plugin::Bat,
    plugin::Bee,
    plugin::Cat,
    plugin::Chicken,
    plugin::Cod,
    plugin::Cow,
    plugin::Dolphin,
    plugin::GlowSquid,
    plugin::Goat,
    plugin::Mooshroom,
    plugin::Ocelot,
    plugin::Pig,
    plugin::PolarBear,
    plugin::Pufferfish,
    plugin::Rabbit,
    plugin::Salmon,
    plugin::Sheep,
    plugin::Squid,
    plugin::TropicalFish,
    plugin::Villager,
    plugin::Wolf,
);

mod animals;
pub mod axolotls;
mod behaviour;
pub mod divers;
mod dry;
pub mod hives;
mod kinds;
mod rules;
mod spawns;
mod trade;

pub use animals::{
    ARMADILLO, AXOLOTL, BEE, CAT, CHICKEN, COW, DOLPHIN, GOAT, MOOSHROOM, OCELOT, PIG, POLAR_BEAR,
    RABBIT, SHEEP, WOLF,
};
pub use behaviour::{
    Amphibian, AmphibianMind, Animal, Diver, DiverMind, DiverNotes, Fights, FishMind, FlitMind,
    Guard, Hare, Mind, Notes, SquidMind, Tames, call_packs, morning_gifts,
};
pub use kinds::{KINDS, Kind, mob_types};
pub use rules::{BREEDING, GRAZING, SHEARED, laying, shearing};
pub use spawns::spawn_lists;
pub use trade::{Merchant, Offer, Taken, draw};
