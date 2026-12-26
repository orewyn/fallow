//! The part `fallow-loot`: the plugin `fallow:loot` and the loot of the chests of
//! structures, as vanilla's `RandomizableContainer` fills it.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. [`fill_chest`] fills a
//! container that still has its loot table, such as a chest of a dungeon that
//! nobody opened. [`examples/loot`](https://github.com/orewyn/fallow/tree/main/examples/loot)
//! is a plugin that uses it.
//!
//! The plugin needs the permissions `host:blocks/read`, `host:blocks/write` and
//! `host:loot/write`, and `vanilla:loot = false` under `[plugins]`, so that
//! orewyn does not fill the same chests itself. What differs from vanilla is
//! in the [README](https://github.com/orewyn/fallow/tree/main/plugins/fallow-loot).
//!
//! ```
//! use fallow_loot::fill_chest;
//! use orewyn::prelude::*;
//!
//! /// Fills the chest of an arena before the match starts.
//! fn stock(ctx: &mut Ctx, world: WorldHandle) -> Result<(), Error> {
//!     let filled = fill_chest(ctx, world, [0, 64, 0])?;
//!     // `false`: no loot table there, or it was filled before.
//!     # let _ = filled;
//!     Ok(())
//! }
//! # let _ = stock;
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_loot;

#[cfg(not(feature = "library"))]
mod plugin;

mod chest;
mod container;
mod place;

pub use chest::fill_chest;
pub use container::{Unfilled, slots, twin};
pub use place::place;
