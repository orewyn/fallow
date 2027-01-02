//! `/execute`.

use fallow_commands::{EXECUTE_TAG, Execution};
use orewyn::cmd::{Ran, Resolved};
use orewyn::prelude::*;

/// The most chains that wait at once. A chain whose answer never comes, past the limit of
/// nested commands, would stay for ever.
const MOST_WAITING: usize = 1024;

/// `/execute`.
#[orewyn::plugin(id = "fallow:commands/execute")]
#[derive(Default)]
pub(crate) struct ExecuteCommand {
    waiting: Vec<Execution>,
}

impl ExecuteCommand {
    fn keep(&mut self, execution: Execution) {
        if self.waiting.len() >= MOST_WAITING {
            self.waiting.remove(0);
        }
        self.waiting.push(execution);
    }
}

#[orewyn::handlers(id = "fallow:commands/execute")]
impl ExecuteCommand {
    /// Runs a command as others, at other places and if something holds
    #[orewyn::command("execute <chain:text>", level = 2)]
    fn execute(&mut self, ctx: &mut Ctx, cmd: &Command, chain: &str) -> Result<(), Error> {
        let source = cmd
            .source()
            .ok_or_else(|| Error::new("No command source"))?;
        if let Some(execution) = Execution::start(ctx, cmd, source, cmd.sender, chain)? {
            self.keep(execution);
        }
        Ok(())
    }

    #[orewyn::resolved]
    fn resolved(&mut self, ctx: &mut Ctx, resolved: &Resolved) {
        let ticket = resolved.answer.ticket;
        let Some(at) = self.waiting.iter().position(|e| e.waits_for(ticket)) else {
            return;
        };
        let mut execution = self.waiting.remove(at);
        match execution.resolved(ctx, resolved) {
            Ok(true) => self.keep(execution),
            Ok(false) => {}
            Err(why) => {
                resolved.set_result(ctx, 0);
                ctx.info(why.message());
            }
        }
    }

    /// The result of a line that a chain ran is that of the chain.
    #[orewyn::command_ran]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn ran(&mut self, ctx: &mut Ctx, ran: &Ran) -> Result<(), Error> {
        match ran.console {
            Some(console) if ran.tag == EXECUTE_TAG => ctx.command_result(console, ran.result),
            _ => Ok(()),
        }
    }
}
