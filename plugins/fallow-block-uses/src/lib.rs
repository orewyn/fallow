//! The part `fallow-block-uses`: the plugin `fallow:block-uses`, what clicks on blocks do as in
//! vanilla. So far cauldrons, flower pots, cakes, pumpkins, composters, the dragon egg, mud from
//! water bottles, and what axes, hoes and shovels do to blocks.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the rules as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_block_uses;

#[cfg(not(feature = "library"))]
mod plugin;

mod cake;
mod cauldron;
mod composter;
mod egg;
mod mud;
mod pots;
mod pumpkin;
mod tools;
mod uses;

pub use cake::use_cake;
pub use cauldron::use_cauldron;
pub use composter::{
    compost_chance, composter_placed, feed_composter, ripen_composter, use_composter,
};
pub use egg::jump;
pub use mud::dispense_mud;
pub use pots::{potted, potted_item, use_pot};
pub use pumpkin::carve;
pub use tools::{ToolChange, douse, tool_change};
pub use uses::BlockUses;

/// The block of `state`, without the properties that its name has.
fn block_name(
    ctx: &orewyn::prelude::Ctx,
    state: orewyn::prelude::BlockState,
) -> Result<alloc::string::String, orewyn::prelude::Error> {
    let mut name = ctx.block_state_name(state)?;
    name.truncate(name.find('[').unwrap_or(name.len()));
    Ok(name)
}
