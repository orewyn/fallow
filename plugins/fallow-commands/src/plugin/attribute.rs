//! `/attribute`.

use fallow_commands::{AttributeRequest, AttributeStore, attribute};
use orewyn::cmd::Entity;
use orewyn::players::ModifierOperation;
use orewyn::prelude::*;

/// `/attribute`.
#[orewyn::plugin(id = "fallow:commands/attribute")]
#[derive(Default)]
pub(crate) struct AttributeCommand {
    kept: AttributeStore,
}

impl AttributeCommand {
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: &Entity,
        name: &str,
        request: AttributeRequest<'_>,
    ) -> Result<(), Error> {
        let answer = attribute(ctx, &mut self.kept, target, name, request)?;
        cmd.set_result(ctx, answer.result);
        if answer.changed {
            cmd.succeed(ctx, answer.said);
        } else {
            cmd.reply(ctx, answer.said);
        }
        Ok(())
    }
}

#[allow(
    clippy::needless_pass_by_value,
    reason = "a command takes an entity by value"
)]
#[orewyn::handlers(id = "fallow:commands/attribute")]
impl AttributeCommand {
    #[orewyn::react("orewyn:player/join")]
    fn joined(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerJoin>) {
        if let Err(why) = self.kept.joined(ctx, r.event.player, &r.event.uuid) {
            ctx.warn(why.message());
        }
    }

    /// Reads and changes attributes
    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> get [scale:decimal]",
        level = 2
    )]
    fn value(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        scale: Option<f64>,
    ) -> Result<(), Error> {
        let scale = scale.unwrap_or(1.0);
        let request = AttributeRequest::Value { scale };
        self.run(ctx, cmd, &target, name, request)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> base get [scale:decimal]",
        level = 2
    )]
    fn base(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        scale: Option<f64>,
    ) -> Result<(), Error> {
        let scale = scale.unwrap_or(1.0);
        let request = AttributeRequest::Base { scale };
        self.run(ctx, cmd, &target, name, request)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> base set <value:decimal>",
        level = 2
    )]
    fn set(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        value: f64,
    ) -> Result<(), Error> {
        let request = AttributeRequest::SetBase(value);
        self.run(ctx, cmd, &target, name, request)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> base reset",
        level = 2
    )]
    fn reset(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
    ) -> Result<(), Error> {
        self.run(ctx, cmd, &target, name, AttributeRequest::ResetBase)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> modifier add <id:id> \
         <value:decimal> <operation:add_value|add_multiplied_base|add_multiplied_total>",
        level = 2
    )]
    #[allow(
        clippy::too_many_arguments,
        reason = "one for each word of the command"
    )]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        id: &str,
        amount: f64,
        operation: &str,
    ) -> Result<(), Error> {
        let operation = match operation {
            "add_multiplied_base" => ModifierOperation::AddMultipliedBase,
            "add_multiplied_total" => ModifierOperation::AddMultipliedTotal,
            _ => ModifierOperation::AddValue,
        };
        let request = AttributeRequest::Add {
            id,
            amount,
            operation,
        };
        self.run(ctx, cmd, &target, name, request)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> modifier remove <id:id>",
        level = 2
    )]
    fn remove(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        id: &str,
    ) -> Result<(), Error> {
        let request = AttributeRequest::Remove { id };
        self.run(ctx, cmd, &target, name, request)
    }

    #[orewyn::command(
        "attribute <target:entity> <attribute:resource(attribute)> modifier value get <id:id> \
         [scale:decimal]",
        level = 2
    )]
    fn modifier(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: Entity,
        name: &str,
        id: &str,
        scale: Option<f64>,
    ) -> Result<(), Error> {
        let scale = scale.unwrap_or(1.0);
        let request = AttributeRequest::Modifier { id, scale };
        self.run(ctx, cmd, &target, name, request)
    }
}
