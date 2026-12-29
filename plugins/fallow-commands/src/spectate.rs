//! `/spectate`, with vanilla's messages.

use alloc::format;

use orewyn::cmd::Entity;
use orewyn::prelude::*;

use crate::teleport::called;

/// `/spectate [target] [player]`: `player` views through `target`, or without one through
/// its own eyes again.
///
/// # Errors
///
/// When the player is no spectator or is the target, with vanilla's message.
pub fn spectate(
    ctx: &mut Ctx,
    player: PlayerHandle,
    target: Option<&Entity>,
) -> Result<Text, Error> {
    if target.is_some_and(|t| t.player == Some(player)) {
        return Err(Error::new("Cannot spectate yourself"));
    }
    if ctx.game_mode(player)? != GameMode::Spectator {
        let name = ctx.player_name(player)?;
        return Err(Error::from(format!("{name} is not in spectator mode")));
    }
    let Some(target) = target else {
        ctx.stop_spectating(player)?;
        return Ok(Text::plain("No longer spectating"));
    };
    ctx.spectate(player, &target.uuid)?;
    let name = called(ctx, target)?;
    Ok(text!("Now spectating {name}"))
}
