//! The part `fallow-daylight`: the plugin `fallow:daylight`, the day that passes, the weather
//! that changes by itself, beds, respawn anchors and the skipped night.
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
//!
//! [`Sleep`] runs beds: call [`Sleep::use_block`] from a `use` claim of the beds and the anchor,
//! [`Sleep::dispensed`] from a `dispense` claim of the anchor,
//! [`Sleep::tick`] once a tick, and [`Sleep::entered`] and [`Sleep::left`] as players come and go.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_daylight;

#[cfg(not(feature = "library"))]
mod plugin;

mod rules;
mod sleep;

pub use rules::Daylight;
pub use sleep::Sleep;
