//! The part `fallow-operator-tools`: the plugin `fallow:operator-tools`, vanilla's debug stick
//! and the click that raises the level of a light block.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_operator_tools;

#[cfg(not(feature = "library"))]
mod plugin;

mod stick;
mod tools;

pub use stick::{Chosen, next_property};
pub use tools::OperatorTools;
