//! `/return`: ends the function that runs it. Outside a function it only runs the line of
//! `return run`.

use orewyn::prelude::*;

/// `/return`.
#[orewyn::plugin(id = "fallow:commands/return")]
pub(crate) struct ReturnCommand;

#[orewyn::handlers(id = "fallow:commands/return")]
impl ReturnCommand {
    /// Ends a function with a value
    #[orewyn::command("return <value:int>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn value(&mut self, ctx: &mut Ctx, _cmd: &Command, value: i32) -> Result<(), Error> {
        ctx.end_function(value)
    }

    /// Ends a function as failed
    #[orewyn::command("return fail", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn fail(&mut self, ctx: &mut Ctx, _cmd: &Command) -> Result<(), Error> {
        ctx.end_function(0)
    }

    /// Ends a function with the result of a command
    #[orewyn::command("return run <command:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn run(&mut self, ctx: &mut Ctx, cmd: &Command, command: &str) -> Result<(), Error> {
        let source = cmd
            .source()
            .ok_or_else(|| Error::new("No command source"))?;
        cmd.return_run(ctx, source, command)
    }
}
