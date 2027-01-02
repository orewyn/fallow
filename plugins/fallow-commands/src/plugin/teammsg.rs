//! `/teammsg`.

use fallow_commands::TeamStore;
use orewyn::prelude::*;

use super::players::executor;

/// `/teammsg`, also `/tm`.
#[orewyn::plugin(id = "fallow:commands/teammsg")]
#[derive(Default)]
pub(crate) struct TeamMsgCommand {
    teams: TeamStore,
}

#[orewyn::handlers(id = "fallow:commands/teammsg")]
impl TeamMsgCommand {
    /// Says something to your team
    #[orewyn::command("teammsg <message:message>", alias = "tm")]
    fn teammsg(&mut self, ctx: &mut Ctx, cmd: &Command, message: &str) -> Result<(), Error> {
        let sender = executor(cmd)?;
        let heard = self.teams.message(ctx, &sender, message)?;
        cmd.set_result(ctx, i32::try_from(heard).unwrap_or(i32::MAX));
        Ok(())
    }
}
