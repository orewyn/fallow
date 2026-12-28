//! The commands that wait for what mobs hold, which the instance sends a tick later.

use fallow_commands::{EnchantJob, ItemJob};
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// A command that can have to wait.
pub(super) trait Job: Sized {
    fn waits(&self) -> bool;
    fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool;
    fn finish(self, ctx: &mut Ctx) -> Result<(u32, Text), Error>;
}

macro_rules! job {
    ($job:ty) => {
        impl Job for $job {
            fn waits(&self) -> bool {
                Self::waits(self)
            }
            fn answer(&mut self, reply: &Answer<Vec<Tag>>) -> bool {
                Self::answer(self, reply)
            }
            fn finish(self, ctx: &mut Ctx) -> Result<(u32, Text), Error> {
                Self::finish(self, ctx)
            }
        }
    };
}

job!(EnchantJob);
job!(ItemJob);

/// The commands that wait, each with the player who sent it.
pub(super) struct Waiting<J>(Vec<(J, Option<PlayerHandle>)>);

impl<J> Default for Waiting<J> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<J: Job> Waiting<J> {
    /// Runs the command, at once or when the data of its mobs arrives.
    pub(super) fn run(&mut self, ctx: &mut Ctx, cmd: &Command, job: J) -> Result<(), Error> {
        if job.waits() {
            self.0.push((job, cmd.sender));
            return Ok(());
        }
        let (count, said) = job.finish(ctx)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }

    /// Finishes the command whose mobs have now all been read. Its answer goes to the player
    /// who sent it, and else to the log: the console's answer has gone out already.
    pub(super) fn read(&mut self, ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let Some(at) = self.0.iter_mut().position(|w| w.0.answer(reply)) else {
            return;
        };
        if self.0[at].0.waits() {
            return;
        }
        let (job, sender) = self.0.remove(at);
        let said = match job.finish(ctx) {
            Ok((_, said)) => said,
            Err(why) => Text::plain(why.to_string()).color("red"),
        };
        match sender {
            // The player can have left since.
            Some(player) => drop(ctx.tell_styled(player, &said)),
            None => ctx.info(said.plain_text()),
        }
    }
}
