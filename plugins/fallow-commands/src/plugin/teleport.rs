//! `/teleport`, also `/tp`.

use fallow_commands::{Destination, teleport};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/teleport`.
#[orewyn::plugin(id = "fallow:commands/teleport")]
pub(crate) struct TeleportCommand;

#[orewyn::handlers(id = "fallow:commands/teleport")]
impl TeleportCommand {
    /// Moves the sender to a player
    #[orewyn::command("teleport <destination:entity>", level = 2, alias = "tp")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn visit(&mut self, ctx: &mut Ctx, cmd: &Command, destination: Entity) -> Result<(), Error> {
        let sender = Self::sender(cmd)?;
        Self::run(ctx, cmd, &sender, Destination::Entity(&destination))
    }

    /// Moves the sender to a position
    #[orewyn::command("teleport <location:position>", level = 2, alias = "tp")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn go(&mut self, ctx: &mut Ctx, cmd: &Command, location: [f64; 3]) -> Result<(), Error> {
        let sender = Self::sender(cmd)?;
        Self::run(ctx, cmd, &sender, Destination::Place(location, None))
    }

    /// Moves players to a player
    #[orewyn::command(
        "teleport <targets:entities> <destination:entity>",
        level = 2,
        alias = "tp"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn bring(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &[Entity],
        destination: Entity,
    ) -> Result<(), Error> {
        Self::run(ctx, cmd, targets, Destination::Entity(&destination))
    }

    /// Moves players to a position
    #[orewyn::command(
        "teleport <targets:entities> <location:position> [rotation:rotation]",
        level = 2,
        alias = "tp"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn send(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &[Entity],
        location: [f64; 3],
        rotation: Option<[f32; 2]>,
    ) -> Result<(), Error> {
        Self::run(ctx, cmd, targets, Destination::Place(location, rotation))
    }
}

impl TeleportCommand {
    fn sender(cmd: &Command) -> Result<Vec<Entity>, Error> {
        match cmd.executor() {
            Some(executor) => Ok(Vec::from([executor.clone()])),
            None => Err(Error::from(String::from("Name the players to move"))),
        }
    }

    fn run(
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &[Entity],
        to: Destination<'_>,
    ) -> Result<(), Error> {
        let said = teleport(ctx, cmd.world(), targets, to)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
