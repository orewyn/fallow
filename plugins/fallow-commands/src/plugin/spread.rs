//! `/spreadplayers`.

use fallow_commands::{SpreadJob, SpreadRequest};
use orewyn::cmd::{Entity, Later};
use orewyn::nbt_data::Tag;
use orewyn::prelude::*;

/// The timer that steps the runs that wait.
const STEP: &str = "spread-players";

/// `/spreadplayers`.
#[orewyn::plugin(id = "fallow:commands/spreadplayers")]
pub(crate) struct SpreadPlayersCommand {
    waiting: Vec<(SpreadJob, Later)>,
}

#[orewyn::handlers(id = "fallow:commands/spreadplayers")]
impl SpreadPlayersCommand {
    /// Scatters entities over an area
    #[orewyn::command(
        "spreadplayers <center:vec2> <distance:decimal(0..60000000)> <range:decimal(1..60000000)> \
         <teams:bool> <targets:entities>",
        level = 2
    )]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn spread(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        center: [f64; 2],
        distance: f64,
        range: f64,
        teams: bool,
        targets: &[Entity],
    ) -> Result<(), Error> {
        let request = SpreadRequest {
            center,
            distance,
            range,
            max_height: None,
            teams,
        };
        self.run(ctx, cmd, request, targets)
    }

    #[orewyn::command(
        "spreadplayers <center:vec2> <distance:decimal(0..60000000)> <range:decimal(1..60000000)> under \
         <height:int> <teams:bool> <targets:entities>",
        level = 2
    )]
    #[allow(clippy::needless_pass_by_value, reason = "the argument is owned")]
    #[allow(clippy::too_many_arguments, reason = "one for each argument")]
    fn under(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        center: [f64; 2],
        distance: f64,
        range: f64,
        height: i32,
        teams: bool,
        targets: &[Entity],
    ) -> Result<(), Error> {
        let request = SpreadRequest {
            center,
            distance,
            range,
            max_height: Some(height),
            teams,
        };
        self.run(ctx, cmd, request, targets)
    }

    #[orewyn::data_read]
    fn rotation_read(&mut self, _ctx: &mut Ctx, reply: &Answer<Vec<Tag>>) {
        let _ = self.waiting.iter_mut().any(|(job, _)| job.answer(reply));
    }

    #[orewyn::timer]
    fn step(&mut self, ctx: &mut Ctx, _name: &str) -> Result<(), Error> {
        for (mut job, later) in core::mem::take(&mut self.waiting) {
            match job.step(ctx) {
                Ok(None) => self.waiting.push((job, later)),
                Ok(Some((count, said))) => {
                    later.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
                    later.reply(ctx, said);
                    later.done(ctx);
                }
                Err(why) => {
                    later.reply(ctx, Text::plain(why.to_string()).color("red"));
                    later.done(ctx);
                }
            }
        }
        if !self.waiting.is_empty() {
            ctx.after(STEP, 1)?;
        }
        Ok(())
    }
}

impl SpreadPlayersCommand {
    /// Runs the command, at once when all that it reads is at hand.
    fn run(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        request: SpreadRequest,
        targets: &[Entity],
    ) -> Result<(), Error> {
        let mut job = SpreadJob::new(ctx, cmd.world(), request, targets)?;
        if let Some((count, said)) = job.step(ctx)? {
            cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
            cmd.succeed(ctx, said);
        } else {
            ctx.after(STEP, 1)?;
            self.waiting.push((job, cmd.later(ctx)));
        }
        Ok(())
    }
}
