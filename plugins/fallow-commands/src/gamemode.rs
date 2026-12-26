//! `/gamemode` and `/defaultgamemode`, with vanilla's messages.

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

/// Makes `mode` the game mode of new players, until the instance stops.
///
/// # Errors
///
/// When the permission is missing.
pub fn set_default_mode(ctx: &mut Ctx, mode: GameMode) -> Result<Text, Error> {
    ctx.set_default_game_mode(mode)?;
    let title = match mode {
        GameMode::Survival => "Survival",
        GameMode::Creative => "Creative",
        GameMode::Adventure => "Adventure",
        GameMode::Spectator => "Spectator",
    };
    Ok(text!("The default game mode is now {title} Mode"))
}
