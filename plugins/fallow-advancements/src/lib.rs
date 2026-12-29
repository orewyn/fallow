//! The part `fallow-advancements`: the plugin `fallow:advancements`, vanilla's advancements and
//! their rewards.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it and add all of
//! vanilla's tree, or a part of it, with [`add_vanilla`]:
//!
//! ```ignore
//! #[orewyn::react("orewyn:advancement/load")]
//! fn load(&mut self, ctx: &mut Ctx, _: &Reaction<'_, AdvancementLoad>) {
//!     let added = fallow_advancements::add_vanilla(ctx, |name| name.starts_with("story/"));
//! }
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_advancements;

#[cfg(not(feature = "library"))]
mod plugin;

mod tree;

pub use tree::add_vanilla;
