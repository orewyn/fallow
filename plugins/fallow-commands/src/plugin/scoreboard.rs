//! `/scoreboard`.

use fallow_commands::{Counted, Modify, Operation, ScoreOp, ScoreStore};
use orewyn::cmd::Resolved;
use orewyn::prelude::*;

use super::holders::{Waiting, changed, told};

/// `/scoreboard`.
#[orewyn::plugin(id = "fallow:commands/scoreboard")]
#[derive(Default)]
pub(crate) struct ScoreboardCommand {
    scores: ScoreStore,
    waiting: Waiting,
    counted: Counted,
}

impl ScoreboardCommand {
    fn players(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        op: ScoreOp,
        targets: &str,
    ) -> Result<(), Error> {
        self.waiting
            .run(ctx, cmd, &mut self.scores, op, [targets, ""])
    }
}

#[orewyn::handlers(id = "fallow:commands/scoreboard")]
impl ScoreboardCommand {
    /// Keeps and shows scores
    #[orewyn::command("scoreboard objectives list", level = 2)]
    fn objectives(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let answer = self.scores.list_objectives(ctx)?;
        told(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command(
        "scoreboard objectives add <objective:word> <criteria:word> [name:component]",
        level = 2
    )]
    fn add_objective(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
        criteria: &str,
        name: Option<&str>,
    ) -> Result<(), Error> {
        let answer = self.scores.add_objective(ctx, objective, criteria, name)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("scoreboard objectives remove <objective:word>", level = 2)]
    fn remove_objective(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
    ) -> Result<(), Error> {
        let answer = self.scores.remove_objective(ctx, objective)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command(
        "scoreboard objectives modify <objective:word> <option:displayname|rendertype> <value:text>",
        level = 2
    )]
    fn modify(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        objective: &str,
        option: &str,
        value: &str,
    ) -> Result<(), Error> {
        let change = Modify::parse(option, value)?;
        let answer = self.scores.modify_objective(ctx, objective, change)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command(
        "scoreboard objectives setdisplay <slot:word> [objective:word]",
        level = 2
    )]
    fn display(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        slot: &str,
        objective: Option<&str>,
    ) -> Result<(), Error> {
        let answer = self.scores.set_display(ctx, slot, objective)?;
        changed(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("scoreboard players list [target:word]", level = 2)]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command, target: Option<&str>) -> Result<(), Error> {
        if let Some(target) = target {
            return self.players(ctx, cmd, ScoreOp::List, target);
        }
        let answer = self.scores.list_holders(ctx)?;
        told(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("scoreboard players get <target:word> <objective:word>", level = 2)]
    fn get(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: &str,
        objective: &str,
    ) -> Result<(), Error> {
        self.players(ctx, cmd, ScoreOp::Get(objective.into()), target)
    }

    #[orewyn::command(
        "scoreboard players set <targets:word> <objective:word> <score:int>",
        level = 2
    )]
    fn set(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        objective: &str,
        score: i32,
    ) -> Result<(), Error> {
        self.players(ctx, cmd, ScoreOp::Set(objective.into(), score), targets)
    }

    #[orewyn::command(
        "scoreboard players add <targets:word> <objective:word> <score:int(0..2147483647)>",
        level = 2
    )]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        objective: &str,
        score: i32,
    ) -> Result<(), Error> {
        self.players(ctx, cmd, ScoreOp::Add(objective.into(), score), targets)
    }

    #[orewyn::command(
        "scoreboard players remove <targets:word> <objective:word> <score:int(0..2147483647)>",
        level = 2
    )]
    fn take(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        objective: &str,
        score: i32,
    ) -> Result<(), Error> {
        self.players(ctx, cmd, ScoreOp::Remove(objective.into(), score), targets)
    }

    #[orewyn::command("scoreboard players reset <targets:word> [objective:word]", level = 2)]
    fn reset(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        objective: Option<&str>,
    ) -> Result<(), Error> {
        self.players(
            ctx,
            cmd,
            ScoreOp::Reset(objective.map(String::from)),
            targets,
        )
    }

    #[orewyn::command("scoreboard players enable <targets:word> <objective:word>", level = 2)]
    fn enable(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        objective: &str,
    ) -> Result<(), Error> {
        self.players(ctx, cmd, ScoreOp::Enable(objective.into()), targets)
    }

    #[orewyn::command(
        "scoreboard players operation <targets:word> <into:word> <operation:word> <source:word> <from:word>",
        level = 2
    )]
    #[allow(
        clippy::too_many_arguments,
        reason = "a method takes each argument of its command"
    )]
    fn operation(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: &str,
        into: &str,
        operation: &str,
        source: &str,
        from: &str,
    ) -> Result<(), Error> {
        let operation = Operation::parse(operation)?;
        let op = ScoreOp::Operation(into.into(), operation, from.into());
        self.waiting
            .run(ctx, cmd, &mut self.scores, op, [targets, source])
    }

    #[orewyn::resolved]
    fn resolved(&mut self, ctx: &mut Ctx, resolved: &Resolved) {
        self.waiting.resolved(ctx, &mut self.scores, resolved);
    }

    // A count has nobody to tell of an error: a handle is stale only when the player left
    // in the same tick, and the manifest asks for every permission.
    #[orewyn::react("orewyn:statistic/change")]
    fn statistic(&mut self, ctx: &mut Ctx, r: &Reaction<StatisticChange>) {
        let _ = self.scores.count_statistic(ctx, r.event);
    }

    #[orewyn::react("orewyn:player/death")]
    fn died(&mut self, ctx: &mut Ctx, r: &Reaction<PlayerDeath>) {
        let _ = self.scores.count_death(ctx, r.event.player);
    }

    #[orewyn::tick]
    fn counts(&mut self, ctx: &mut Ctx) {
        let _ = self.scores.count_tick(ctx, &mut self.counted);
    }
}
