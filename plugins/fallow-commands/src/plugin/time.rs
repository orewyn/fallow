//! `/seed` and `/time`.

use fallow_commands::{TimeAction, TimeAnswer, ask_game_time, ask_seed, change_time};
use orewyn::prelude::*;

/// `/seed`.
#[orewyn::plugin(id = "fallow:commands/seed")]
pub(crate) struct SeedCommand;

#[orewyn::handlers(id = "fallow:commands/seed")]
impl SeedCommand {
    /// Shows the seed of the world
    #[orewyn::command("seed", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn seed(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = ask_seed(ctx, cmd.world())?;
        cmd.reply(ctx, said);
        Ok(())
    }
}

/// Runs an action that changes a clock, which the operators hear.
fn change(
    ctx: &mut Ctx,
    cmd: &Command,
    clock: Option<&str>,
    action: TimeAction<'_>,
) -> Result<(), Error> {
    let TimeAnswer { result, said } = change_time(ctx, cmd.world(), clock, action)?;
    cmd.succeed(ctx, said);
    cmd.set_result(ctx, result);
    Ok(())
}

/// Says the answer of a query to the sender.
fn tell(ctx: &mut Ctx, cmd: &Command, answer: TimeAnswer) {
    cmd.set_result(ctx, answer.result);
    cmd.reply(ctx, answer.said);
}

fn ask(
    ctx: &mut Ctx,
    cmd: &Command,
    clock: Option<&str>,
    action: TimeAction<'_>,
) -> Result<(), Error> {
    let answer = change_time(ctx, cmd.world(), clock, action)?;
    tell(ctx, cmd, answer);
    Ok(())
}

#[allow(clippy::cast_possible_truncation, reason = "vanilla reads a float")]
fn rate_of(rate: f64) -> TimeAction<'static> {
    TimeAction::Rate(rate as f32)
}

/// `/time`.
#[orewyn::plugin(id = "fallow:commands/time")]
pub(crate) struct TimeCommand;

#[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
#[orewyn::handlers(id = "fallow:commands/time")]
impl TimeCommand {
    /// Sets or asks the time of day
    #[orewyn::command("time set <time:word>", level = 2)]
    fn set(&mut self, ctx: &mut Ctx, cmd: &Command, time: &str) -> Result<(), Error> {
        change(ctx, cmd, None, TimeAction::Set(time))
    }

    #[orewyn::command("time add <time:word>", level = 2)]
    fn add(&mut self, ctx: &mut Ctx, cmd: &Command, time: &str) -> Result<(), Error> {
        change(ctx, cmd, None, TimeAction::Add(time))
    }

    #[orewyn::command("time pause", level = 2)]
    fn pause(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        change(ctx, cmd, None, TimeAction::Pause)
    }

    #[orewyn::command("time resume", level = 2)]
    fn resume(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        change(ctx, cmd, None, TimeAction::Resume)
    }

    #[orewyn::command("time rate <rate:decimal(0.00001..1000)>", level = 2)]
    fn rate(&mut self, ctx: &mut Ctx, cmd: &Command, rate: f64) -> Result<(), Error> {
        change(ctx, cmd, None, rate_of(rate))
    }

    #[orewyn::command("time query time", permission = "fallow:command.time.query")]
    fn query(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        ask(ctx, cmd, None, TimeAction::Query)
    }

    #[orewyn::command("time query gametime", permission = "fallow:command.time.query")]
    fn game_time(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let answer = ask_game_time(ctx, cmd.world())?;
        tell(ctx, cmd, answer);
        Ok(())
    }

    #[orewyn::command("time query <timeline:id>", permission = "fallow:command.time.query")]
    fn timeline(&mut self, ctx: &mut Ctx, cmd: &Command, timeline: &str) -> Result<(), Error> {
        ask(ctx, cmd, None, TimeAction::Timeline(timeline))
    }

    #[orewyn::command(
        "time query <timeline:id> repetition",
        permission = "fallow:command.time.query"
    )]
    fn repetition(&mut self, ctx: &mut Ctx, cmd: &Command, timeline: &str) -> Result<(), Error> {
        ask(ctx, cmd, None, TimeAction::Repetitions(timeline))
    }

    #[orewyn::command(
        "time of <clock:id> set <time:word>",
        permission = "fallow:command.time.set"
    )]
    fn set_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        clock: &str,
        time: &str,
    ) -> Result<(), Error> {
        change(ctx, cmd, Some(clock), TimeAction::Set(time))
    }

    #[orewyn::command(
        "time of <clock:id> add <time:word>",
        permission = "fallow:command.time.add"
    )]
    fn add_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        clock: &str,
        time: &str,
    ) -> Result<(), Error> {
        change(ctx, cmd, Some(clock), TimeAction::Add(time))
    }

    #[orewyn::command("time of <clock:id> pause", permission = "fallow:command.time.pause")]
    fn pause_of(&mut self, ctx: &mut Ctx, cmd: &Command, clock: &str) -> Result<(), Error> {
        change(ctx, cmd, Some(clock), TimeAction::Pause)
    }

    #[orewyn::command("time of <clock:id> resume", permission = "fallow:command.time.resume")]
    fn resume_of(&mut self, ctx: &mut Ctx, cmd: &Command, clock: &str) -> Result<(), Error> {
        change(ctx, cmd, Some(clock), TimeAction::Resume)
    }

    #[orewyn::command(
        "time of <clock:id> rate <rate:decimal(0.00001..1000)>",
        permission = "fallow:command.time.rate"
    )]
    fn rate_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        clock: &str,
        rate: f64,
    ) -> Result<(), Error> {
        change(ctx, cmd, Some(clock), rate_of(rate))
    }

    #[orewyn::command(
        "time of <clock:id> query time",
        permission = "fallow:command.time.query"
    )]
    fn query_of(&mut self, ctx: &mut Ctx, cmd: &Command, clock: &str) -> Result<(), Error> {
        ask(ctx, cmd, Some(clock), TimeAction::Query)
    }

    #[orewyn::command(
        "time of <clock:id> query <timeline:id>",
        permission = "fallow:command.time.query"
    )]
    fn timeline_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        clock: &str,
        timeline: &str,
    ) -> Result<(), Error> {
        ask(ctx, cmd, Some(clock), TimeAction::Timeline(timeline))
    }

    #[orewyn::command(
        "time of <clock:id> query <timeline:id> repetition",
        permission = "fallow:command.time.query"
    )]
    fn repetition_of(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        clock: &str,
        timeline: &str,
    ) -> Result<(), Error> {
        ask(ctx, cmd, Some(clock), TimeAction::Repetitions(timeline))
    }
}
