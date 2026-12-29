//! `/spectate`.

use fallow_commands::spectate;
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/spectate`.
#[orewyn::plugin(id = "fallow:commands/spectate")]
pub(crate) struct SpectateCommand;

#[orewyn::handlers(id = "fallow:commands/spectate")]
impl SpectateCommand {
    /// Views through an entity, or stops
    #[orewyn::command("spectate [target:entity]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::needless_pass_by_value,
        reason = "a command takes the entity by value"
    )]
    fn own(&mut self, ctx: &mut Ctx, cmd: &Command, target: Option<Entity>) -> Result<Text, Error> {
        let player = cmd.player()?;
        spectate(ctx, player, target.as_ref())
    }

    /// Lets a player view through an entity
    #[orewyn::command("spectate <target:entity> <player:player>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::needless_pass_by_value,
        reason = "a command takes the entity by value"
    )]
    fn other(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        target: Entity,
        player: PlayerHandle,
    ) -> Result<Text, Error> {
        spectate(ctx, player, Some(&target))
    }
}
