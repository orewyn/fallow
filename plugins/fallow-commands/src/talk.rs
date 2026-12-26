//! `/say`, `/me` and `/msg`, with vanilla's messages.

use alloc::format;

use orewyn::prelude::*;

/// What the sender of a command is called: the player's name, or `Server` without one.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn sender_name(ctx: &mut Ctx, player: Option<PlayerHandle>) -> Result<String, Error> {
    player.map_or_else(|| Ok(String::from("Server")), |p| ctx.player_name(p))
}

/// Sends `line` to everyone who is online.
///
/// # Errors
///
/// When a permission is missing.
pub fn tell_everyone(ctx: &mut Ctx, line: &str) -> Result<(), Error> {
    let line = text!("{line}");
    for player in ctx.online_players()? {
        ctx.tell_styled(player, &line)?;
    }
    Ok(())
}

/// Whispers `message` from `from` to `to`, and says what the sender hears.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn whisper(ctx: &mut Ctx, from: &str, to: PlayerHandle, message: &str) -> Result<Text, Error> {
    let name = ctx.player_name(to)?;
    let line = format!("{from} whispers to you: {message}");
    ctx.tell_styled(to, &text!("{line}"))?;
    Ok(text!("You whisper to {name}: {message}"))
}
