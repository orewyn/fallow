//! The part `fallow-archaeology`: the plugin `fallow:archaeology` and the rules of brushing
//! suspicious sand and gravel, as vanilla has them.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
// `plugin.rs` names the rules as `plugins/fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_archaeology;

#[cfg(not(feature = "library"))]
mod plugin;

mod brushing;
mod dust;
mod unpack;

pub use brushing::Archaeology;
