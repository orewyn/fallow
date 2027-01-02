//! What a chain goes on through.

use orewyn::cmd::{Resolved, Words};
use orewyn::events::CommandSource;
use orewyn::prelude::*;

/// The tag of the lines that a chain runs, whose results the command takes.
pub const EXECUTE_TAG: u32 = 0x0e8e;

/// What a chain goes on through: the command that was typed, or the answer to its words.
pub trait Asker {
    /// Resolves words for `source` as part of the command.
    ///
    /// # Errors
    ///
    /// As [`Ctx::resolve`].
    fn resolve(
        &self,
        ctx: &mut Ctx,
        source: &CommandSource,
        words: &[Words<'_>],
    ) -> Result<Ticket, Error>;

    /// Runs `line` for `source` as part of the command.
    ///
    /// # Errors
    ///
    /// As [`Ctx::run_command`].
    fn run(&self, ctx: &mut Ctx, source: &CommandSource, line: &str) -> Result<(), Error>;

    /// Gives the command its result.
    fn result(&self, ctx: &mut Ctx, value: i32);

    /// Says `text` to who sent the command.
    fn say(&self, ctx: &mut Ctx, sender: Option<PlayerHandle>, text: Text);
}

impl Asker for Command<'_> {
    fn resolve(
        &self,
        ctx: &mut Ctx,
        source: &CommandSource,
        words: &[Words<'_>],
    ) -> Result<Ticket, Error> {
        Command::resolve(self, ctx, source, words)
    }

    fn run(&self, ctx: &mut Ctx, source: &CommandSource, line: &str) -> Result<(), Error> {
        Command::run(self, ctx, source, line, EXECUTE_TAG)
    }

    fn result(&self, ctx: &mut Ctx, value: i32) {
        self.set_result(ctx, value);
    }

    fn say(&self, ctx: &mut Ctx, _sender: Option<PlayerHandle>, text: Text) {
        self.reply(ctx, text);
    }
}

impl Asker for Resolved {
    fn resolve(
        &self,
        ctx: &mut Ctx,
        source: &CommandSource,
        words: &[Words<'_>],
    ) -> Result<Ticket, Error> {
        Resolved::resolve(self, ctx, source, words)
    }

    fn run(&self, ctx: &mut Ctx, source: &CommandSource, line: &str) -> Result<(), Error> {
        Resolved::run(self, ctx, source, line, EXECUTE_TAG)
    }

    fn result(&self, ctx: &mut Ctx, value: i32) {
        self.set_result(ctx, value);
    }

    fn say(&self, ctx: &mut Ctx, sender: Option<PlayerHandle>, text: Text) {
        // Fails only for a player who left, or without the grant.
        let _ = match (sender, self.console) {
            (Some(player), _) => ctx.tell(player, &text),
            (None, Some(console)) => ctx.answer_console(console, text),
            (None, None) => Ok(()),
        };
    }
}
