//! `/op`, `/deop` and `/whitelist`.

use fallow_admin::{deop, op, whitelist_add, whitelist_list, whitelist_remove, whitelist_switch};
use orewyn::cmd::Profile;
use orewyn::prelude::*;

/// `/op`.
#[orewyn::plugin(id = "fallow:commands/op")]
pub(crate) struct OpCommand;

#[orewyn::handlers(id = "fallow:commands/op")]
impl OpCommand {
    /// Makes a player an operator
    #[orewyn::command("op <name:offline_player>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn op(&mut self, ctx: &mut Ctx, cmd: &Command, who: Profile) -> Result<(), Error> {
        let said = op(ctx, who.uuid, &who.name)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/deop`.
#[orewyn::plugin(id = "fallow:commands/deop")]
pub(crate) struct DeopCommand;

#[orewyn::handlers(id = "fallow:commands/deop")]
impl DeopCommand {
    /// Takes operator status away
    #[orewyn::command("deop <name:offline_player>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn deop(&mut self, ctx: &mut Ctx, cmd: &Command, who: Profile) -> Result<(), Error> {
        let said = deop(ctx, &who.name)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/whitelist`.
#[orewyn::plugin(id = "fallow:commands/whitelist")]
pub(crate) struct WhitelistCommand;

#[orewyn::handlers(id = "fallow:commands/whitelist")]
impl WhitelistCommand {
    /// Turns the whitelist on
    #[orewyn::command("whitelist on", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn on(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = whitelist_switch(ctx, true)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Turns the whitelist off
    #[orewyn::command("whitelist off", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn off(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = whitelist_switch(ctx, false)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Shows the whitelist
    #[orewyn::command("whitelist list", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = whitelist_list(ctx)?;
        cmd.reply(ctx, said);
        Ok(())
    }

    /// Reads whitelist.json again
    #[orewyn::command("whitelist reload", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn reload(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        ctx.reload_whitelist()?;
        cmd.succeed(ctx, "Reloaded the whitelist");
        Ok(())
    }

    /// Puts a player on the whitelist
    #[orewyn::command("whitelist add <name:offline_player>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(&mut self, ctx: &mut Ctx, cmd: &Command, who: Profile) -> Result<(), Error> {
        let said = whitelist_add(ctx, who.uuid, &who.name)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Takes a player off the whitelist
    #[orewyn::command("whitelist remove <name:offline_player>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn remove(&mut self, ctx: &mut Ctx, cmd: &Command, who: Profile) -> Result<(), Error> {
        let said = whitelist_remove(ctx, &who.name)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
