//! `/forceload`.

use fallow_commands::{Columns, force_chunks, query_forced, release_all_chunks};
use orewyn::prelude::*;

/// `/forceload`.
#[orewyn::plugin(id = "fallow:commands/forceload")]
pub(crate) struct ForceLoadCommand;

#[orewyn::handlers(id = "fallow:commands/forceload")]
impl ForceLoadCommand {
    /// Keeps chunks loaded
    #[orewyn::command("forceload add <from:column_pos> [to:column_pos]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn add(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: [i32; 2],
        to: Option<[i32; 2]>,
    ) -> Result<(), Error> {
        Self::change(ctx, cmd, from, to, true)
    }

    /// Ends keeping chunks loaded
    #[orewyn::command("forceload remove <from:column_pos> [to:column_pos]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn remove(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: [i32; 2],
        to: Option<[i32; 2]>,
    ) -> Result<(), Error> {
        Self::change(ctx, cmd, from, to, false)
    }

    /// Ends keeping any chunk loaded
    #[orewyn::command("forceload remove all", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn remove_all(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let said = release_all_chunks(ctx, cmd.world())?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Asks which chunks are kept loaded
    #[orewyn::command("forceload query [at:column_pos]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn query(&mut self, ctx: &mut Ctx, cmd: &Command, at: Option<[i32; 2]>) -> Result<Text, Error> {
        query_forced(ctx, cmd.world(), at)
    }
}

impl ForceLoadCommand {
    fn change(
        ctx: &mut Ctx,
        cmd: &Command,
        from: [i32; 2],
        to: Option<[i32; 2]>,
        add: bool,
    ) -> Result<(), Error> {
        let columns = Columns {
            from,
            to: to.unwrap_or(from),
        };
        let said = force_chunks(ctx, cmd.world(), columns, add)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
