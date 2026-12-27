//! `/experience`, also `/xp`.

use fallow_commands::{ExperienceUnit, add_experience, ask_experience, set_experience};
use orewyn::prelude::*;

/// `/experience`.
#[orewyn::plugin(id = "fallow:commands/experience")]
pub(crate) struct ExperienceCommand;

#[orewyn::handlers(id = "fallow:commands/experience")]
impl ExperienceCommand {
    /// Gives experience to players
    #[orewyn::command(
        "experience add <targets:players> <amount:int(-2147483648..2147483647)> \
         [unit:points|levels]",
        level = 2,
        alias = "xp"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        amount: i64,
        unit: Option<&str>,
    ) -> Result<(), Error> {
        let amount = i32::try_from(amount).unwrap_or(0);
        let said = add_experience(ctx, who, amount, ExperienceUnit::of(unit))?;
        cmd.set_result(ctx, i32::try_from(who.len()).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Sets the experience of players
    #[orewyn::command(
        "experience set <targets:players> <amount:int(0..2147483647)> [unit:points|levels]",
        level = 2,
        alias = "xp"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        amount: i64,
        unit: Option<&str>,
    ) -> Result<(), Error> {
        let amount = u32::try_from(amount).unwrap_or(0);
        let (set, said) = set_experience(ctx, who, amount, ExperienceUnit::of(unit))?;
        cmd.set_result(ctx, i32::try_from(set).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Asks the experience of a player
    #[orewyn::command(
        "experience query <target:player> <unit:points|levels>",
        level = 2,
        alias = "xp"
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn query(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        target: PlayerHandle,
        unit: &str,
    ) -> Result<(), Error> {
        let (value, said) = ask_experience(ctx, target, ExperienceUnit::of(Some(unit)))?;
        cmd.set_result(ctx, i32::try_from(value).unwrap_or(i32::MAX));
        cmd.reply(ctx, said);
        Ok(())
    }
}
