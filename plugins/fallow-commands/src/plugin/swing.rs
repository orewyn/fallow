//! The command that swings an arm: `/swing`.

use core::time::Duration;

use fallow_commands::{SWING_ANIMATION, SWING_TICKS, swing};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

use super::players::executor;

/// `/swing`.
#[orewyn::plugin(id = "fallow:commands/swing")]
pub(crate) struct SwingCommand;

#[orewyn::handlers(id = "fallow:commands/swing")]
impl SwingCommand {
    /// Swings the arms of entities
    #[orewyn::command(
        "swing [targets:entities] [hand:mainhand|offhand] [animation:none|whack|stab] \
         [duration:duration]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::too_many_arguments,
        reason = "one for each word of the command"
    )]
    fn swing(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        targets: Option<Vec<Entity>>,
        hand: Option<&str>,
        animation: Option<&str>,
        duration: Option<Duration>,
    ) -> Result<(), Error> {
        let targets = match targets {
            Some(targets) => targets,
            None => Vec::from([executor(cmd)?]),
        };
        let hand = match hand {
            Some("offhand") => Hand::Off,
            _ => Hand::Main,
        };
        let animation = match animation {
            Some("none") => SwingAnimation::None,
            Some("stab") => SwingAnimation::Stab,
            _ => SWING_ANIMATION,
        };
        let ticks = duration.map_or(SWING_TICKS, |d| {
            u32::try_from(d.as_millis() / 50).unwrap_or(u32::MAX)
        });
        if ticks == 0 {
            let why = "The tick count must not be less than 1, found 0";
            return Err(Error::new(why));
        }
        let (count, said) = swing(ctx, &targets, hand, animation, ticks)?;
        cmd.set_result(ctx, i32::try_from(count).unwrap_or(i32::MAX));
        cmd.succeed(ctx, said);
        Ok(())
    }
}
