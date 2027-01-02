//! The part `fallow-sculk`: the plugin `fallow:sculk` and vanilla's sculk sensor, which wakes
//! to the vibrations near it.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_sculk;

#[cfg(not(feature = "library"))]
mod plugin;

mod ears;
mod sensor;
mod signal;

pub use sensor::Sensors;
