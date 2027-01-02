//! `/stop`, `/save-all`, `/save-off`, `/save-on` and `/setidletimeout`.

use fallow_admin::{set_idle_timeout, stop, switch_saving};
use orewyn::cmd::Later;
use orewyn::prelude::*;

/// `/stop`.
#[orewyn::plugin(id = "fallow:commands/stop")]
pub(crate) struct StopCommand;

#[orewyn::handlers(id = "fallow:commands/stop")]
impl StopCommand {
    /// Stops the instance
    #[orewyn::command("stop", level = 4)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn stop(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = stop(ctx)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/save-all`.
#[orewyn::plugin(id = "fallow:commands/save-all")]
#[derive(Default)]
pub(crate) struct SaveAllCommand {
    /// Who waits for which save.
    waiting: Vec<(Ticket, Later)>,
}

#[orewyn::handlers(id = "fallow:commands/save-all")]
impl SaveAllCommand {
    /// Saves the worlds and the players
    #[orewyn::command("save-all", level = 4)]
    fn save_all(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        self.ask(ctx, cmd)
    }

    /// Every save writes the files, so `flush` adds nothing.
    #[orewyn::command("save-all flush", level = 4)]
    fn flush(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        self.ask(ctx, cmd)
    }

    #[orewyn::saved]
    fn saved(&mut self, ctx: &mut Ctx, reply: &Answer<()>) {
        let Some(at) = self.waiting.iter().position(|w| w.0 == reply.ticket) else {
            return;
        };
        let (_, later) = self.waiting.swap_remove(at);
        later.reply(
            ctx,
            if reply.result.is_ok() {
                "Saved the game"
            } else {
                "Unable to save the game (is there enough disk space?)"
            },
        );
        later.done(ctx);
    }
}

impl SaveAllCommand {
    /// Asks for a save, and keeps the sender to tell how it ended.
    fn ask(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let ticket = ctx.save_instance()?;
        cmd.reply(ctx, "Saving the game (this may take a moment!)");
        self.waiting.push((ticket, cmd.later(ctx)));
        Ok(())
    }
}

/// `/save-off`.
#[orewyn::plugin(id = "fallow:commands/save-off")]
pub(crate) struct SaveOffCommand;

#[orewyn::handlers(id = "fallow:commands/save-off")]
impl SaveOffCommand {
    /// Stops saving between ticks
    #[orewyn::command("save-off", level = 4)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn save_off(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = switch_saving(ctx, false)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/save-on`.
#[orewyn::plugin(id = "fallow:commands/save-on")]
pub(crate) struct SaveOnCommand;

#[orewyn::handlers(id = "fallow:commands/save-on")]
impl SaveOnCommand {
    /// Saves between ticks again
    #[orewyn::command("save-on", level = 4)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn save_on(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = switch_saving(ctx, true)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/setidletimeout`.
#[orewyn::plugin(id = "fallow:commands/setidletimeout")]
pub(crate) struct SetIdleTimeoutCommand;

#[orewyn::handlers(id = "fallow:commands/setidletimeout")]
impl SetIdleTimeoutCommand {
    /// Sets the minutes after which an idle player is kicked
    #[orewyn::command("setidletimeout <minutes:int(0..2147483647)>", level = 3)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn setidletimeout(&mut self, ctx: &mut Ctx, cmd: &Command, minutes: i64) -> Result<(), Error> {
        let minutes = u32::try_from(minutes).unwrap_or(0);
        let said = set_idle_timeout(ctx, minutes)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
