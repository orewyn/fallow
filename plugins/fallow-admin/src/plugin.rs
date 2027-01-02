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

use orewyn::cmd::Profile;
use orewyn::prelude::*;

/// Who a ban says it is from.
fn source(ctx: &mut Ctx, cmd: &Command) -> Result<String, Error> {
    let player = cmd.player().ok();
    player.map_or_else(|| Ok(String::from("Server")), |p| ctx.player_name(p))
}

/// Changes a list for each of the players that a command names, and says each change. Fails
/// if nothing changed, with why the last one did not.
fn each(
    ctx: &mut Ctx,
    cmd: &Command,
    who: &[Profile],
    mut change: impl FnMut(&mut Ctx, &Profile) -> Result<String, Error>,
) -> Result<(), Error> {
    let mut changed = false;
    let mut unchanged = Ok(());
    for player in who {
        match change(ctx, player) {
            Ok(said) => {
                changed = true;
                cmd.succeed(ctx, said);
            }
            Err(why) => unchanged = Err(why),
        }
    }
    if changed { Ok(()) } else { unchanged }
}
