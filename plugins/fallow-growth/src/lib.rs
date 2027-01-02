//! The part `fallow-growth`: the plugin `fallow:growth` and vanilla's rules of the blocks that
//! grow, spread and decay by themselves.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

#[macro_use]
extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_growth;

#[cfg(not(feature = "library"))]
mod plugin;

mod around;
mod growth;
mod hand;
mod rules;
mod struck;
mod weather;

pub use growth::Growth;
pub use hand::{Shears, pick};
pub use struck::struck;
