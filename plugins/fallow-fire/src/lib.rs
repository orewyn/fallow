//! The part `fallow-fire`: the plugin `fallow:fire` and vanilla's rules of fire that spreads and
//! burns blocks away, and of lava that sets things alight.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

#[macro_use]
extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_fire;

#[cfg(not(feature = "library"))]
mod plugin;

mod fire;
mod flame;
mod lava;
mod spread;
mod struck;

pub use fire::Fire;
pub use struck::struck;
