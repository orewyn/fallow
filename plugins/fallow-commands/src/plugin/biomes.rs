//! `/fillbiome`.

use fallow_commands::{Area, BiomeFill, fill_biome};
use orewyn::prelude::*;

/// `/fillbiome`.
#[orewyn::plugin(id = "fallow:commands/fillbiome")]
pub(crate) struct FillBiomeCommand;

#[orewyn::handlers(id = "fallow:commands/fillbiome")]
impl FillBiomeCommand {
    /// Changes the biome of a box
    #[orewyn::command(
        "fillbiome <from:block_pos> <to:block_pos> <biome:resource(worldgen/biome)>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn fill(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: BlockPos,
        to: BlockPos,
        biome: &str,
    ) -> Result<(), Error> {
        let what = BiomeFill {
            area: Area::new(from.into(), to.into()),
            biome,
            only: None,
        };
        Self::run(ctx, cmd, what)
    }

    #[orewyn::command(
        "fillbiome <from:block_pos> <to:block_pos> <biome:resource(worldgen/biome)> \
         replace <filter:resource_or_tag(worldgen/biome)>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn replace(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        from: BlockPos,
        to: BlockPos,
        biome: &str,
        filter: &str,
    ) -> Result<(), Error> {
        let what = BiomeFill {
            area: Area::new(from.into(), to.into()),
            biome,
            only: Some(filter),
        };
        Self::run(ctx, cmd, what)
    }
}

impl FillBiomeCommand {
    fn run(ctx: &mut Ctx, cmd: &Command, what: BiomeFill<'_>) -> Result<(), Error> {
        let (count, said) = fill_biome(ctx, cmd.world(), what)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}
