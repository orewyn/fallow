//! The part `fallow-totem`: the plugin `fallow:totem` and vanilla's totem of undying, which
//! saves the player or mob that holds one from death.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_totem;

#[cfg(not(feature = "library"))]
mod plugin;

mod totem;

pub use totem::Totems;
