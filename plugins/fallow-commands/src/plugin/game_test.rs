//! `/test`.

use fallow_commands::{
    CLEAR_RADIUS, clear_tests, reset_closest_test, run_closest_test, run_test, stop_all_tests,
};
use orewyn::prelude::*;

/// `/test`.
#[orewyn::plugin(id = "fallow:commands/test")]
pub(crate) struct TestCommand;

/// The block that a coordinate is in.
#[allow(clippy::cast_possible_truncation, reason = "a world ends far before")]
fn block(at: f64) -> i32 {
    let toward_zero = at as i32;
    if f64::from(toward_zero) > at {
        toward_zero.saturating_sub(1)
    } else {
        toward_zero
    }
}

/// The world and the block that the command runs in.
fn place(ctx: &mut Ctx, cmd: &Command) -> Result<(WorldHandle, BlockPos), Error> {
    let world = ctx.world(cmd.world())?;
    let Vec3 { x, y, z } = cmd.position();
    let [x, y, z] = [x, y, z].map(block);
    Ok((world, BlockPos::new(x, y, z)))
}

#[orewyn::handlers(id = "fallow:commands/test")]
impl TestCommand {
    /// Runs the game tests of data packs
    #[orewyn::command("test run <test:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn run(&mut self, ctx: &mut Ctx, cmd: &Command, test: &str) -> Result<(), Error> {
        let (world, at) = place(ctx, cmd)?;
        let said = run_test(ctx, world, at, test)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("test runclosest", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn runclosest(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let (world, at) = place(ctx, cmd)?;
        let said = run_closest_test(ctx, world, at)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("test resetclosest", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn resetclosest(&mut self, ctx: &mut Ctx, cmd: &Command) -> Result<(), Error> {
        let (world, at) = place(ctx, cmd)?;
        let said = reset_closest_test(ctx, world, at)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("test stop", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn stop(&mut self, ctx: &mut Ctx, _cmd: &Command) -> Result<(), Error> {
        stop_all_tests(ctx)
    }

    #[orewyn::command("test clearall [radius:int(0..1024)]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clearall(&mut self, ctx: &mut Ctx, cmd: &Command, radius: Option<i32>) -> Result<(), Error> {
        let (world, at) = place(ctx, cmd)?;
        let said = clear_tests(ctx, world, at, radius.unwrap_or(CLEAR_RADIUS))?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
