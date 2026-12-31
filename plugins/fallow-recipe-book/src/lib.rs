//! The part `fallow-recipe-book`: the plugin `fallow:recipe-book`, which unlocks vanilla's
//! recipes. With the feature `library` it exports no plugin, so any plugin can link it.
//!
//! Orewyn has the recipe book itself: it shows the book, saves
//! it and, with the game rule `limited_crafting`, crafts only what is in it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_recipe_book;

#[cfg(not(feature = "library"))]
mod plugin;
mod unlock;

pub use unlock::{give_rewards, unlock};
