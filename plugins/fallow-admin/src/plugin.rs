//! The plugins `fallow:commands/<name>`. Each command is a plugin of its own, so an admin turns
//! one off by its ID.

mod bans;
mod lists;
mod server;

pub(crate) use bans::{
    BanCommand, BanIpCommand, BanListCommand, KickCommand, PardonCommand, PardonIpCommand,
};
pub(crate) use lists::{DeopCommand, OpCommand, WhitelistCommand};
pub(crate) use server::{
    SaveAllCommand, SaveOffCommand, SaveOnCommand, SetIdleTimeoutCommand, StopCommand,
};

use orewyn::prelude::*;

/// Who a ban says it is from.
fn source(ctx: &mut Ctx, cmd: &Command) -> Result<String, Error> {
    let player = cmd.player().ok();
    player.map_or_else(|| Ok(String::from("Server")), |p| ctx.player_name(p))
}
