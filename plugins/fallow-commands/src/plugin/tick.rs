//! `/tick`.

use core::time::Duration;

use fallow_commands::{
    ask_tick, freeze_ticks, set_tick_rate, sprint_game, sprint_report, sprint_said, step_game,
    stop_sprint, stop_step,
};
use orewyn::prelude::*;

/// The timer that fires when a sprint is over.
const SPRINT_OVER: &str = "tick-sprint";

/// Who started a sprint.
#[derive(Clone, Copy)]
enum Sprinter {
    Player(PlayerHandle),
    /// The console or RCON.
    Console,
}

/// `/tick`.
#[orewyn::plugin(id = "fallow:commands/tick")]
pub(crate) struct TickCommand {
    /// Who started the sprint that runs. The log hears its report, and so does
    /// a player.
    sprinter: Option<Sprinter>,
}

impl TickCommand {
    /// Says the report of the sprint that just ended, if one of ours did.
    fn report(&mut self, ctx: &mut Ctx) {
        let Some(sprinter) = self.sprinter.take() else {
            return;
        };
        let report = sprint_report(ctx);
        ctx.info(report.plain_text());
        if let Sprinter::Player(player) = sprinter {
            // The player can have left since.
            drop(ctx.tell_styled(player, &report));
        }
    }

    /// Ends the sprint that runs: reports it and forgets its timer.
    fn ended(&mut self, ctx: &mut Ctx) -> Result<(), Error> {
        if self.sprinter.is_some() {
            ctx.cancel(SPRINT_OVER)?;
            self.report(ctx);
        }
        Ok(())
    }

    fn freeze_as(&mut self, ctx: &mut Ctx, cmd: &Command, frozen: bool) -> Result<(), Error> {
        let said = freeze_ticks(ctx, frozen)?;
        self.ended(ctx)?;
        // What `execute store` reads, as vanilla gives it.
        cmd.set_result(ctx, i32::from(frozen));
        cmd.succeed(ctx, said);
        Ok(())
    }
}

#[orewyn::handlers(id = "fallow:commands/tick")]
impl TickCommand {
    /// Shows how fast the game runs
    #[orewyn::command("tick query", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn query(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let (rate, lines) = ask_tick(ctx)?;
        cmd.set_result(ctx, rate);
        for line in lines {
            cmd.reply(ctx, line);
        }
        Ok(())
    }

    #[orewyn::command("tick rate <rate:decimal(1..10000)>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the pattern keeps the rate in an f32"
    )]
    fn rate(&mut self, ctx: &mut Ctx, cmd: &Command, rate: f64) -> Result<(), Error> {
        let (value, said) = set_tick_rate(ctx, rate as f32)?;
        cmd.set_result(ctx, value);
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("tick freeze", level = 3)]
    fn freeze(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        self.freeze_as(ctx, cmd, true)
    }

    #[orewyn::command("tick unfreeze", level = 3)]
    fn unfreeze(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        self.freeze_as(ctx, cmd, false)
    }

    #[orewyn::command("tick step [time:duration]", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn step(&mut self, ctx: &mut Ctx, cmd: &Command, time: Option<Duration>) -> Result<(), Error> {
        let said = step_game(ctx, time)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("tick step stop", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn step_stop(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = stop_step(ctx)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("tick sprint <time:duration>", level = 3)]
    fn sprint(&mut self, ctx: &mut Ctx, cmd: &Command, time: Duration) -> Result<(), Error> {
        let (ticks, replaced) = sprint_game(ctx, time)?;
        // A sprint that this one replaces has no report, as in vanilla. Its
        // timer is replaced by name.
        self.sprinter = Some(cmd.sender.map_or(Sprinter::Console, Sprinter::Player));
        ctx.after(SPRINT_OVER, ticks.saturating_add(1))?;
        for said in sprint_said(replaced).into_iter().flatten() {
            cmd.succeed(ctx, said);
        }
        Ok(())
    }

    #[orewyn::command("tick sprint stop", level = 3)]
    fn sprint_stop(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = stop_sprint(ctx)?;
        self.ended(ctx)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::timer]
    fn sprint_over(&mut self, ctx: &mut Ctx, _name: &str) -> Result<(), Error> {
        // The sprint stands still while the game is paused with nobody on it,
        // and another plugin can have started a longer one.
        let left = ctx.ticking()?.sprint_left;
        if left > 0 {
            ctx.after(SPRINT_OVER, left)?;
        } else {
            self.report(ctx);
        }
        Ok(())
    }
}
