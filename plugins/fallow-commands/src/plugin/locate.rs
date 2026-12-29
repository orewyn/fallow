//! `/locate`. The command waits for its search.

use fallow_commands::{Search, Sought};
use orewyn::blocks::Nearest;
use orewyn::cmd::Later;
use orewyn::prelude::*;

/// `/locate`.
#[orewyn::plugin(id = "fallow:commands/locate")]
#[derive(Default)]
pub(crate) struct LocateCommand {
    /// The searches that run, each with the command that waits for it.
    waiting: Vec<(Search, Later)>,
}

#[orewyn::handlers(id = "fallow:commands/locate")]
impl LocateCommand {
    /// Finds the nearest structure
    #[orewyn::command("locate structure <structure:structure>", level = 2)]
    fn structure(&mut self, ctx: &mut Ctx, cmd: &Command, name: &str) -> Result<(), Error> {
        self.start(ctx, cmd, Sought::Structure, name)
    }

    /// Finds the nearest biome
    #[orewyn::command("locate biome <biome:biome>", level = 2)]
    fn biome(&mut self, ctx: &mut Ctx, cmd: &Command, name: &str) -> Result<(), Error> {
        self.start(ctx, cmd, Sought::Biome, name)
    }

    /// Finds the nearest point of interest
    #[orewyn::command("locate poi <poi:poi>", level = 2)]
    fn poi(&mut self, ctx: &mut Ctx, cmd: &Command, name: &str) -> Result<(), Error> {
        self.start(ctx, cmd, Sought::Poi, name)
    }

    #[orewyn::located]
    fn located(&mut self, ctx: &mut Ctx, reply: &Answer<Option<BlockPos>>) {
        let found = reply.result.as_ref();
        self.finish(ctx, reply.ticket, |search| {
            found.map(|at| search.structure(*at))
        });
    }

    #[orewyn::located_nearest]
    fn located_nearest(&mut self, ctx: &mut Ctx, reply: &Answer<Option<Nearest>>) {
        let found = reply.result.as_ref();
        self.finish(ctx, reply.ticket, |search| {
            found.map(|nearest| search.nearest(nearest.as_ref()))
        });
    }
}

impl LocateCommand {
    fn start(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        what: Sought,
        name: &str,
    ) -> Result<(), Error> {
        let at = cmd.position();
        let block = |v: f64| {
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a world's border is within i32"
            )]
            let block = libm::floor(v) as i32;
            block
        };
        let from = BlockPos::new(block(at.x), block(at.y), block(at.z));
        let search = Search::start(ctx, cmd.world(), what, name, from)?;
        self.waiting.push((search, cmd.later(ctx)));
        Ok(())
    }

    /// Answers the command that waited for the search of `ticket`.
    fn finish<'a>(
        &mut self,
        ctx: &mut Ctx,
        ticket: Ticket,
        said: impl FnOnce(&Search) -> Result<Text, &'a Error>,
    ) {
        let Some(at) = self.waiting.iter().position(|(s, _)| s.ticket == ticket) else {
            return;
        };
        let (search, later) = self.waiting.remove(at);
        match said(&search) {
            Ok(text) => later.reply(ctx, text),
            Err(why) => later.reply(ctx, Text::plain(why.message()).color("red")),
        }
        later.done(ctx);
    }
}
