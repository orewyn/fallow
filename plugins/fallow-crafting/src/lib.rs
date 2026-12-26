//! The part `fallow-crafting`: the plugin `fallow:crafting` and vanilla's brewing,
//! smelting and enchanting table.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it: [`Brewing`]
//! holds recipes and says what a brewing stand makes of its bottles,
//! [`Smelting`] what a furnace cooks, and [`Enchanting`] what an enchanting table offers.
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

mod brewing;
mod enchanting;
mod smelting;
mod tags;

pub use brewing::Brewing;
pub use enchanting::{Enchanting, Registry};
pub use serde_json::Error;
pub use smelting::{Cooked, Furnace, Smelting};
