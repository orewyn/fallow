//! The command that seats entities: `/ride`.

use fallow_commands::{dismount, mount};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/ride`.
#[orewyn::plugin(id = "fallow:commands/ride")]
pub(crate) struct RideCommand;

#[orewyn::handlers(id = "fallow:commands/ride")]
impl RideCommand {
    /// Puts an entity on another
    #[orewyn::command("ride <target:entity> mount <vehicle:entity>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn mount(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        vehicle: Entity,
    ) -> Result<(), Error> {
        let said = mount(ctx, &target, &vehicle)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Takes an entity off what it rides
    #[orewyn::command("ride <target:entity> dismount", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn dismount(&mut self, ctx: &mut Ctx, cmd: &Command, target: Entity) -> Result<(), Error> {
        let said = dismount(ctx, &target)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
