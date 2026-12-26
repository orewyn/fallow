//! `/gamemode`, with vanilla's messages.

use orewyn::prelude::*;

/// Puts `player` into the game mode `mode`.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn set_game_mode_of(
    ctx: &mut Ctx,
    player: PlayerHandle,
    mode: GameMode,
) -> Result<Text, Error> {
    let name = ctx.player_name(player)?;
    ctx.set_game_mode(player, mode)?;
    let mode = mode.name();
    Ok(text!("Set {name}'s game mode to {mode}"))
}
