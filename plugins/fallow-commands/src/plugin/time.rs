//! `/seed` and `/time`.

use fallow_commands::{add_time, ask_seed, ask_time, set_time, time_of};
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

/// `/time`.
#[orewyn::plugin(id = "fallow:commands/time")]
pub(crate) struct TimeCommand;

#[orewyn::handlers(id = "fallow:commands/time")]
impl TimeCommand {
    /// Sets or asks the time of day
    #[orewyn::command("time set <value:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set(&mut self, ctx: &mut Ctx, cmd: &Command, value: &str) -> Result<(), Error> {
        let said = set_time(ctx, cmd.world(), time_of(value)?)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("time add <ticks:int(0..2147483647)>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(&mut self, ctx: &mut Ctx, cmd: &Command, ticks: i64) -> Result<(), Error> {
        let said = add_time(ctx, cmd.world(), u64::try_from(ticks).unwrap_or(0))?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("time query <what:daytime|gametime|day>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn query(&mut self, ctx: &mut Ctx, cmd: &Command, what: &str) -> Result<(), Error> {
        let (value, said) = ask_time(ctx, cmd.world(), what)?;
        cmd.set_result(ctx, i32::try_from(value).unwrap_or(i32::MAX));
        cmd.reply(ctx, said);
        Ok(())
    }
}
