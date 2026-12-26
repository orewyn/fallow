//! The part `fallow-daylight`: the plugin `fallow:daylight`, the day that passes and the weather
//! that changes by itself.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it and call
//! [`Daylight::tick`] once a tick for the worlds that it names:
//!
//! ```ignore
//! #[orewyn::timer]
//! fn day(&mut self, ctx: &mut Ctx, _name: &str) {
//!     self.daylight.tick(ctx);
//! }
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_daylight;

#[cfg(not(feature = "library"))]
mod plugin;

mod rules;

pub use rules::Daylight;
