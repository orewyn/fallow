//! The part `fallow-copper`: the plugin `fallow:copper`, vanilla's ageing, waxing, scraping and
//! lightning cleaning of copper, and its golem statues.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_copper;

#[cfg(not(feature = "library"))]
mod plugin;

mod ageing;
mod hand;
mod lightning;
mod statue;
mod turn;
mod world;

pub use ageing::Copper;
