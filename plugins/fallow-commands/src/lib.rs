//! The part `fallow-commands`: vanilla commands as plugins, `fallow:commands/<name>` for each.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it and do what a
//! command does:
//!
//! ```ignore
//! let answer = fallow_commands::weather(ctx, "minecraft:overworld", Weather::Rain, None)?;
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the behaviour as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_commands;

#[cfg(not(feature = "library"))]
mod plugin;

mod difficulty;
mod effect;
mod gamemode;
mod gamerule;
mod give;
mod spawn;
mod weather;
mod worldborder;

pub use difficulty::{ask_difficulty, set_difficulty};
pub use effect::{NewEffect, give_effect, take_effects};
pub use gamemode::set_game_mode_of;
pub use gamerule::{ask_game_rule, set_game_rule};
pub use give::give;
pub use spawn::set_world_spawn;
pub use weather::set_weather;
pub use worldborder::{BorderChange, ask_world_border, change_world_border};
