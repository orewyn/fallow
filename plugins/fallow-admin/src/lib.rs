//! The part `fallow-admin`: vanilla's commands that operate the instance, a plugin
//! `fallow:commands/<name>` for each.
//!
//! The package `fallow` leaves this part out: the plugins here can change who may join and who
//! is an operator, and every plugin of one package has the permissions of all of them.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it and do what a
//! command does.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the behaviour by the name of the package.
#[cfg(not(feature = "library"))]
extern crate self as fallow_admin;

#[cfg(not(feature = "library"))]
mod plugin;

// A package of several plugins names each.
#[cfg(not(feature = "library"))]
orewyn::export!(
    plugin::OpCommand,
    plugin::DeopCommand,
    plugin::KickCommand,
    plugin::BanCommand,
    plugin::BanIpCommand,
    plugin::BanListCommand,
    plugin::PardonCommand,
    plugin::PardonIpCommand,
    plugin::WhitelistCommand,
    plugin::StopCommand,
    plugin::SaveAllCommand,
    plugin::SaveOffCommand,
    plugin::SaveOnCommand,
    plugin::SetIdleTimeoutCommand,
);

mod bans;
mod lists;
mod server;

pub use bans::{ban, ban_ip, banlist, kick, pardon, pardon_ip};
pub use lists::{deop, op, whitelist_add, whitelist_list, whitelist_remove, whitelist_switch};
pub use server::{set_idle_timeout, stop, switch_saving};
