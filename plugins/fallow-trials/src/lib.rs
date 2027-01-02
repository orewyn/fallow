//! The part `fallow-trials`: the plugin `fallow:trials` and the rules of trial
//! spawners and vaults, as vanilla has them.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
//! The rules make no host call: [`tick`] asks a [`Room`] for what it needs, and
//! [`vault::Machine`] a [`vault::Room`].
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;
// `plugin.rs` names the rules as `plugins/fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_trials;

#[cfg(not(feature = "library"))]
mod plugin;

mod config;
mod data;
mod gear;
mod mobs;
mod room;
/// Vaults.
pub mod vault;
mod waves;

pub use config::{Config, FullConfig, pick};
pub use data::{Falling, Mob, Spawner};
pub use gear::{item, worn};
pub use mobs::{block_of, health, height, width};
pub use room::{Block, Cue, Hover, Offer, Phase, Room};
pub use waves::tick;
