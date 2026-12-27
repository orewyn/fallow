//! `/setblock` and `/fill`.

use fallow_commands::{Area, BlockMode, Fill, fill, set_block};
use orewyn::prelude::*;

/// `/setblock`.
#[orewyn::plugin(id = "fallow:commands/setblock")]
pub(crate) struct SetBlockCommand;

#[orewyn::handlers(id = "fallow:commands/setblock")]
impl SetBlockCommand {
    /// Changes a block
    #[orewyn::command(
        "setblock <pos:block_pos> <block:block> [mode:destroy|keep|replace|strict]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set_block(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        pos: BlockPos,
        block: &str,
        mode: Option<&str>,
    ) -> Result<(), Error> {
        let said = set_block(ctx, cmd.world(), pos.into(), block, BlockMode::parse(mode))?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/fill`.
#[orewyn::plugin(id = "fallow:commands/fill")]
pub(crate) struct FillCommand;

#[orewyn::handlers(id = "fallow:commands/fill")]
impl FillCommand {
    /// Changes a box of blocks
    #[orewyn::command(
        "fill <from:block_pos> <to:block_pos> <block:block> \
         [mode:destroy|hollow|keep|outline|strict]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn fill(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: BlockPos,
        to: BlockPos,
        block: &str,
        mode: Option<&str>,
    ) -> Result<(), Error> {
        let fill = Fill {
            area: Area::new(from.into(), to.into()),
            block,
            mode: BlockMode::parse(mode),
            only: None,
        };
        Self::run(ctx, cmd, fill)
    }

    #[orewyn::command(
        "fill <from:block_pos> <to:block_pos> <block:block> replace [filter:block]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn replace(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: BlockPos,
        to: BlockPos,
        block: &str,
        filter: Option<&str>,
    ) -> Result<(), Error> {
        let fill = Fill {
            area: Area::new(from.into(), to.into()),
            block,
            mode: BlockMode::Replace,
            only: filter,
        };
        Self::run(ctx, cmd, fill)
    }
}

impl FillCommand {
    fn run(ctx: &mut Ctx, cmd: &Command, what: Fill<'_>) -> Result<(), Error> {
        let (count, said) = fill(ctx, cmd.world(), what)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}
