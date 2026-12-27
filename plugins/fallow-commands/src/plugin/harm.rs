//! The commands that hurt: `/kill` and `/damage`.

use fallow_commands::{DamageFrom, damage, kill};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

/// `/kill`.
#[orewyn::plugin(id = "fallow:commands/kill")]
pub(crate) struct KillCommand;

#[orewyn::handlers(id = "fallow:commands/kill")]
impl KillCommand {
    /// Kills players and entities
    #[orewyn::command("kill [targets:entities]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn kill(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Option<Vec<Entity>>,
    ) -> Result<(), Error> {
        let targets = match targets {
            Some(targets) => targets,
            None => Vec::from([cmd
                .executor()
                .cloned()
                .ok_or_else(|| Error::new("An entity is required to run this command here"))?]),
        };
        let said = kill(ctx, &targets)?;
        cmd.set_result(ctx, i32::try_from(targets.len()).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/damage`.
#[orewyn::plugin(id = "fallow:commands/damage")]
pub(crate) struct DamageCommand;

/// Hurts the target and answers.
#[allow(
    clippy::cast_possible_truncation,
    reason = "the pattern bounds the amount"
)]
fn hurt(
    ctx: &mut Ctx,
    cmd: &Command,
    target: &Entity,
    amount: f64,
    kind: &str,
    from: DamageFrom<'_>,
) -> Result<(), Error> {
    let said = damage(ctx, target, amount as f32, kind, from)?;
    cmd.succeed(ctx, said);
    Ok(())
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "a command takes an entity by value"
)]
#[orewyn::handlers(id = "fallow:commands/damage")]
impl DamageCommand {
    /// Hurts an entity
    #[orewyn::command(
        "damage <target:entity> <amount:decimal(0..1000000000)> [type:resource(damage_type)]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn plain(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        amount: f64,
        kind: Option<&str>,
    ) -> Result<(), Error> {
        let kind = kind.unwrap_or("generic");
        hurt(ctx, cmd, &target, amount, kind, DamageFrom::Nowhere)
    }

    #[orewyn::command(
        "damage <target:entity> <amount:decimal(0..1000000000)> <type:resource(damage_type)> \
         at <location:position>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn at(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        amount: f64,
        kind: &str,
        location: Vec3,
    ) -> Result<(), Error> {
        let from = DamageFrom::Place(location.into());
        hurt(ctx, cmd, &target, amount, kind, from)
    }

    #[orewyn::command(
        "damage <target:entity> <amount:decimal(0..1000000000)> <type:resource(damage_type)> \
         by <entity:entity>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn by(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        amount: f64,
        kind: &str,
        entity: Entity,
    ) -> Result<(), Error> {
        let from = DamageFrom::Entity(&entity, None);
        hurt(ctx, cmd, &target, amount, kind, from)
    }

    #[orewyn::command(
        "damage <target:entity> <amount:decimal(0..1000000000)> <type:resource(damage_type)> \
         by <entity:entity> from <cause:entity>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::too_many_arguments,
        reason = "one for each word of the command"
    )]
    fn by_from(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        amount: f64,
        kind: &str,
        entity: Entity,
        cause: Entity,
    ) -> Result<(), Error> {
        let from = DamageFrom::Entity(&entity, Some(&cause));
        hurt(ctx, cmd, &target, amount, kind, from)
    }
}
