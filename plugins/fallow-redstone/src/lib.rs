//! The part `fallow-redstone`: the plugin `fallow:redstone` and vanilla's circuits, copied from
//! orewyn's engine, over the public SDK.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_redstone;

#[cfg(not(feature = "library"))]
mod plugin;

mod claims;
mod ground;
pub mod redstone;
mod rules;

pub use rules::Rules;
