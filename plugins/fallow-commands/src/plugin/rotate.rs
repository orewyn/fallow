//! The command that turns an entity: `/rotate`.

use fallow_commands::{Turn, rotate};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/rotate`.
#[orewyn::plugin(id = "fallow:commands/rotate")]
pub(crate) struct RotateCommand;

#[orewyn::handlers(id = "fallow:commands/rotate")]
impl RotateCommand {
    /// Turns an entity to angles
    #[orewyn::command("rotate <target:entity> <rotation:rotation>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn to(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        rotation: [f32; 2],
    ) -> Result<(), Error> {
        Self::run(ctx, cmd, &target, Turn::To(rotation))
    }

    /// Turns an entity towards a position
    #[orewyn::command("rotate <target:entity> facing <location:position>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn facing(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        location: [f64; 3],
    ) -> Result<(), Error> {
        Self::run(ctx, cmd, &target, Turn::Facing(location))
    }

    /// Turns an entity towards another
    #[orewyn::command(
        "rotate <target:entity> facing entity <other:entity> [anchor:feet|eyes]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    fn facing_entity(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        other: Entity,
        anchor: Option<&str>,
    ) -> Result<(), Error> {
        let turn = Turn::FacingEntity(&other, anchor == Some("eyes"));
        Self::run(ctx, cmd, &target, turn)
    }
}

impl RotateCommand {
    fn run(ctx: &mut Ctx, cmd: &Command, target: &Entity, turn: Turn<'_>) -> Result<(), Error> {
        let said = rotate(ctx, target, turn)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
