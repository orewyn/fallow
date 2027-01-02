//! `/transfer`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// The port of `/transfer` when the command gives none.
pub const TRANSFER_PORT: u16 = 25_565;

/// Sends `players` to the instance at `host` and `port`, and says so.
///
/// # Errors
///
/// When a handle is stale, `host` is no host or a permission is missing.
pub fn transfer_players(
    ctx: &mut Ctx,
    players: &[PlayerHandle],
    host: &str,
    port: u16,
) -> Result<Text, Error> {
    let who = match players {
        [one] => ctx.player_name(*one)?,
        many => format!("{} players", many.len()),
    };
    for &player in players {
        ctx.transfer(player, host, port)?;
    }
    Ok(text!("Transferring {who} to {host}:{port}"))
}
