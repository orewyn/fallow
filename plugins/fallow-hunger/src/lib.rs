//! The part `fallow-hunger`: the plugin `fallow:hunger` and vanilla's rules of hunger.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it: [`Hunger`]
//! keeps the players of one plugin, and [`FoodData`] is the rules alone. Orewyn runs
//! hunger itself, so an instance that uses this turns that off with
//! `[plugins] "vanilla:hunger" = false`.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_hunger;

#[cfg(not(feature = "library"))]
mod plugin;

mod food;
mod foods;
mod players;

pub use food::{FoodData, Living, Starve, Travel, peaceful_regeneration};
pub use foods::{Food, FoodEffect, food};
pub use orewyn::world_settings::Difficulty;
pub use players::Hunger;
