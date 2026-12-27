//! The part `fallow-portals`: the plugin `fallow:portals` and vanilla's rules of lighting a
//! Nether portal, keeping it in its frame, filling an end portal frame with eyes of ender and
//! throwing one towards a stronghold, and finding the exit of a new end gateway.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. Such a plugin
//! claims the hooks in its own manifest and passes them on:
//!
//! ```ignore
//! #[orewyn::handlers(id = "acme:arena")]
//! impl Arena {
//!     #[orewyn::placed]
//!     fn lit(&mut self, ctx: &mut Ctx, level: &mut Level<'_>, at: BlockPos, _old: BlockState) {
//!         self.portals.fire_placed(ctx, level, at);
//!     }
//! }
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_portals;

#[cfg(not(feature = "library"))]
mod plugin;

mod eye;
mod flight;
mod gateway;
mod look;
mod nearby;
mod rules;
mod throw;

pub use rules::Portals;
