//! The part `fallow-statistics`: the plugin `fallow:statistics` and the rules of counting
//! what vanilla counts.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it. Each function takes one event
//! of the SDK and adds what vanilla's counters take from it; [`Counter`] holds
//! what moves and time need. Orewyn stores and shows the statistics, so an
//! instance that uses this turns Orewyn's own counting off with
//! `[plugins] "vanilla:statistics" = false`, or each act counts twice.
//! [`examples/statistics`](https://github.com/orewyn/fallow/tree/main/examples/statistics)
//! is a plugin that uses it.
//!
//! What the SDK does not tell a plugin is not counted: the
//! [README](https://github.com/orewyn/fallow/tree/main/plugins/fallow-statistics)
//! lists it.
//!
//! A statistic that is added shows from the end of the tick: a read in the same
//! handler still sees the old value.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_statistics;

#[cfg(not(feature = "library"))]
mod plugin;

mod acts;
mod counter;
mod travel;

pub use acts::{
    broke, bucket, consumed, crafted, dropped, ignited, mined, opened, picked_up, placed,
};
pub use counter::Counter;
pub use travel::{Move, Surface, opened_counter, travel};

use orewyn::prelude::*;

/// Adds to one of vanilla's named counters, such as `minecraft:jump`.
///
/// # Errors
///
/// A stale handle, no such statistic, or `host:progress/write` is missing.
pub fn custom(ctx: &mut Ctx, player: PlayerHandle, key: &str, amount: i32) -> Result<(), Error> {
    ctx.add_statistic(player, StatKind::Custom, key, amount)
}
