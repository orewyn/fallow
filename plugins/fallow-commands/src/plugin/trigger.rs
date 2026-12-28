//! `/trigger`.

use fallow_commands::ScoreStore;
use orewyn::prelude::*;

/// `/trigger`.
#[orewyn::plugin(id = "fallow:commands/trigger")]
#[derive(Default)]
pub(crate) struct TriggerCommand {
    scores: ScoreStore,
}

impl TriggerCommand {
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
        change: Option<(bool, i32)>,
    ) -> Result<(), Error> {
        let holder = ctx.player_name(cmd.player()?)?;
        let answer = self.scores.trigger(ctx, &holder, objective, change)?;
        cmd.set_result(ctx, answer.result);
        cmd.succeed(ctx, answer.said);
        Ok(())
    }
}

#[orewyn::handlers(id = "fallow:commands/trigger")]
impl TriggerCommand {
    /// Uses a trigger that was enabled for you
    #[orewyn::command("trigger <objective:word>", needs_player)]
    fn once(&mut self, ctx: &mut Ctx, cmd: &Command, objective: &str) -> Result<(), Error> {
        self.run(ctx, cmd, objective, None)
    }

    #[orewyn::command("trigger <objective:word> add <value:int>", needs_player)]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
        value: i32,
    ) -> Result<(), Error> {
        self.run(ctx, cmd, objective, Some((true, value)))
    }

    #[orewyn::command("trigger <objective:word> set <value:int>", needs_player)]
    fn set(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
        value: i32,
    ) -> Result<(), Error> {
        self.run(ctx, cmd, objective, Some((false, value)))
    }

    #[orewyn::suggests("trigger <objective:word>", "objective")]
    fn usable(&mut self, ctx: &mut Ctx, at: &PlayerCommandSuggest) -> Vec<String> {
        let holder = ctx.player_name(at.player);
        holder
            .and_then(|holder| self.scores.triggers(ctx, &holder))
            .unwrap_or_default()
    }
}
