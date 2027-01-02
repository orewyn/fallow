//! `/function`: the instance runs the function and answers, as for its built-in command.

use orewyn::prelude::*;

/// `/function`.
#[orewyn::plugin(id = "fallow:commands/function")]
pub(crate) struct FunctionCommand;

/// Runs `name` as the source of `cmd`, with the SNBT compound of a macro or nothing.
fn call(ctx: &mut Ctx, cmd: &Command, name: &str, arguments: &str) -> Result<(), Error> {
    let source = cmd
        .source()
        .ok_or_else(|| Error::new("No command source"))?;
    cmd.run_function(ctx, source, name, arguments, 0)
}

#[orewyn::handlers(id = "fallow:commands/function")]
impl FunctionCommand {
    /// Runs the functions of data packs
    #[orewyn::command("function <name:word>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn run(&mut self, ctx: &mut Ctx, cmd: &Command, name: &str) -> Result<(), Error> {
        call(ctx, cmd, name, "")
    }

    /// Runs a function with the arguments of its macro lines
    #[orewyn::command("function <name:word> <arguments:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn with(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        name: &str,
        arguments: &str,
    ) -> Result<(), Error> {
        call(ctx, cmd, name, arguments)
    }
}
