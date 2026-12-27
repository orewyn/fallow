//! The part `fallow-crafting`: the plugin `fallow:crafting` and vanilla's brewing,
//! smelting, enchanting table, anvil, smithing table, grindstone, beacons and conduits.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it: [`Brewing`]
//! holds recipes and says what a brewing stand makes of its bottles,
//! [`Smelting`] what a furnace or campfire cooks, [`Smithing`] what a smithing table makes,
//! [`Enchanting`] what an enchanting table offers, an anvil forges and a grindstone makes, and [`beacon_gifts`]
//! and [`conduit_gifts`] what a beacon and a conduit give.
//!
//! ```
//! use fallow_crafting::Brewing;
//!
//! let mut brewing = Brewing::default();
//! brewing.add(br#"{"type": "minecraft:brewing",
//!     "input": {"item": "minecraft:potion", "potion_contents": {"potions": "minecraft:water"}},
//!     "reagent": {"item": "minecraft:nether_wart"},
//!     "output": {"id": "minecraft:potion",
//!         "components": {"minecraft:potion_contents": {"potion": "minecraft:awkward"}}}}"#)?;
//! # Ok::<(), fallow_crafting::Error>(())
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_crafting;

#[cfg(not(feature = "library"))]
mod plugin;

mod beacons;
mod brewing;
mod components;
mod enchanting;
mod report;
mod smelting;
mod smithing;
mod tags;

pub use beacons::{
    Power, beacon_gifts, beacon_powers, beacon_reaches, conduit_gifts, conduit_reaches,
};
pub use brewing::Brewing;
pub use enchanting::{Enchanting, Registry};
pub use serde_json::Error;
pub use smelting::{Cooked, Furnace, Smelting};
pub use smithing::Smithing;
