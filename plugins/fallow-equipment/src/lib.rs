//! The part `fallow-equipment`: the plugin `fallow:equipment` and what vanilla's worn gear
//! gives the player who wears it.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_equipment;

#[cfg(not(feature = "library"))]
mod plugin;

mod turtle;
mod water;

pub use turtle::turtle_helmets;
