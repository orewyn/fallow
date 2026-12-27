//! `/clone`.

use fallow_commands::{Area, CloneOptions, CloneRequest, clone_blocks};
use orewyn::prelude::*;

/// `/clone`.
#[orewyn::plugin(id = "fallow:commands/clone")]
pub(crate) struct CloneCommand;

#[orewyn::handlers(id = "fallow:commands/clone")]
impl CloneCommand {
    /// Copies a box of blocks
    #[orewyn::command(
        "clone <begin:block_pos> <end:block_pos> <destination:block_pos> [options:text]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn here(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        begin: BlockPos,
        end: BlockPos,
        destination: BlockPos,
        options: Option<&str>,
    ) -> Result<(), Error> {
        let area = Area::new(begin.into(), end.into());
        Self::run(ctx, cmd, (None, area), (None, destination.into()), options)
    }

    #[orewyn::command(
        "clone <begin:block_pos> <end:block_pos> to <target:world> \
         <destination:block_pos> [options:text]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn there(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        begin: BlockPos,
        end: BlockPos,
        to: &str,
        destination: BlockPos,
        options: Option<&str>,
    ) -> Result<(), Error> {
        let area = Area::new(begin.into(), end.into());
        Self::run(
            ctx,
            cmd,
            (None, area),
            (Some(to), destination.into()),
            options,
        )
    }

    #[orewyn::command(
        "clone from <source:world> <begin:block_pos> <end:block_pos> \
         <destination:block_pos> [options:text]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn bring(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: &str,
        begin: BlockPos,
        end: BlockPos,
        destination: BlockPos,
        options: Option<&str>,
    ) -> Result<(), Error> {
        let area = Area::new(begin.into(), end.into());
        Self::run(
            ctx,
            cmd,
            (Some(from), area),
            (None, destination.into()),
            options,
        )
    }

    #[orewyn::command(
        "clone from <source:world> <begin:block_pos> <end:block_pos> \
         to <target:world> <destination:block_pos> [options:text]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn between_worlds(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: &str,
        begin: BlockPos,
        end: BlockPos,
        to: &str,
        destination: BlockPos,
        options: Option<&str>,
    ) -> Result<(), Error> {
        let area = Area::new(begin.into(), end.into());
        Self::run(
            ctx,
            cmd,
            (Some(from), area),
            (Some(to), destination.into()),
            options,
        )
    }
}

impl CloneCommand {
    fn run(
        ctx: &mut Ctx,
        cmd: &Command,
        (from, source): (Option<&str>, Area),
        (to, destination): (Option<&str>, [i32; 3]),
        options: Option<&str>,
    ) -> Result<(), Error> {
        let request = CloneRequest {
            from,
            source,
            to,
            destination,
            options: CloneOptions::parse(options.unwrap_or_default())?,
        };
        let (count, said) = clone_blocks(ctx, cmd.world(), request)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}
