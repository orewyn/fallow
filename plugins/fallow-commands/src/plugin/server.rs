//! `/help`, `/list` and `/transfer`.

use fallow_commands::{TRANSFER_PORT, help_lines, list_players, transfer_players};
use orewyn::cmd::{Later, Listed};
use orewyn::prelude::*;

use super::players::targets;

/// `/help`.
#[orewyn::plugin(id = "fallow:commands/help")]
#[derive(Default)]
pub(crate) struct HelpCommand {
    /// Who waits for which list of commands, and what they asked about.
    waiting: Vec<(Ticket, Later, String)>,
}

#[orewyn::handlers(id = "fallow:commands/help")]
impl HelpCommand {
    /// Lists the commands you may run
    #[orewyn::command("help [command:text]")]
    fn help(&mut self, ctx: &mut Ctx, cmd: &Command, command: Option<&str>) -> Result<(), Error> {
        let source = cmd.source().ok_or_else(|| Error::new("Unknown command"))?;
        let ticket = cmd.fetch_commands(ctx, source)?;
        let asked = String::from(command.unwrap_or_default());
        self.waiting.push((ticket, cmd.later(ctx), asked));
        Ok(())
    }

    #[orewyn::fetched_commands]
    fn listed(&mut self, ctx: &mut Ctx, listed: &Listed) {
        let ticket = listed.answer.ticket;
        let Some(at) = self.waiting.iter().position(|w| w.0 == ticket) else {
            return;
        };
        let (_, later, asked) = self.waiting.swap_remove(at);
        match &listed.answer.result {
            Ok(commands) => match help_lines(commands, &asked) {
                Some(lines) => later.reply(ctx, text!("{lines}")),
                None => later.reply(ctx, "Unknown command"),
            },
            Err(why) => later.reply(ctx, why.message()),
        }
        later.done(ctx);
    }
}

/// `/list`.
#[orewyn::plugin(id = "fallow:commands/list")]
pub(crate) struct ListCommand;

#[orewyn::handlers(id = "fallow:commands/list")]
impl ListCommand {
    /// Lists the players online
    #[orewyn::command("list")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn list(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        answer(ctx, cmd, false)
    }

    #[orewyn::command("list uuids")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn uuids(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        answer(ctx, cmd, true)
    }
}

fn answer(ctx: &mut Ctx, cmd: &Command, uuids: bool) -> Result<(), Error> {
    let said = list_players(ctx, cmd.player().ok(), uuids)?;
    cmd.set_result(ctx, said.result);
    cmd.reply(ctx, said.said);
    Ok(())
}

/// `/transfer`.
#[orewyn::plugin(id = "fallow:commands/transfer")]
pub(crate) struct TransferCommand;

#[orewyn::handlers(id = "fallow:commands/transfer")]
impl TransferCommand {
    /// Sends players to another instance
    #[orewyn::command(
        "transfer <hostname:word> [port:int(1..65535)] [targets:players]",
        level = 3
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn transfer(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        hostname: &str,
        port: Option<i64>,
        targets_named: Option<Vec<PlayerHandle>>,
    ) -> Result<(), Error> {
        let players = targets(cmd, targets_named)?;
        let port = port.and_then(|p| u16::try_from(p).ok());
        let said = transfer_players(ctx, &players, hostname, port.unwrap_or(TRANSFER_PORT))?;
        cmd.reply(ctx, said);
        Ok(())
    }
}
