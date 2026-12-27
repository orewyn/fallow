//! The commands that send players something: `/tellraw`, `/playsound` and `/stopsound`.

use fallow_commands::{PlayedSound, play_to, stop_for};
use orewyn::prelude::*;

/// `/tellraw`.
#[orewyn::plugin(id = "fallow:commands/tellraw")]
pub(crate) struct TellRawCommand;

#[orewyn::handlers(id = "fallow:commands/tellraw")]
impl TellRawCommand {
    /// Sends a message written as a component
    #[orewyn::command("tellraw <targets:players> <message:text>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn tellraw(
        &mut self,
        ctx: &mut Ctx,
        _cmd: &Command,
        who: &[PlayerHandle],
        message: &str,
    ) -> Result<(), Error> {
        let message = ctx.parse_text(message)?;
        for &player in who {
            ctx.tell_styled(player, &message)?;
        }
        Ok(())
    }
}

/// `/playsound`.
#[orewyn::plugin(id = "fallow:commands/playsound")]
pub(crate) struct PlaySoundCommand;

#[orewyn::handlers(id = "fallow:commands/playsound")]
impl PlaySoundCommand {
    /// Plays a sound
    #[orewyn::command(
        "playsound <sound:id> [source:word] [targets:players] [pos:position] \
         [volume:decimal(0..1000)] [pitch:decimal(0..2)]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::too_many_arguments,
        reason = "one for each word of the command"
    )]
    #[allow(clippy::cast_possible_truncation, reason = "the pattern bounds both")]
    fn playsound(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        sound: &str,
        source: Option<&str>,
        who: Option<Vec<PlayerHandle>>,
        pos: Option<Vec3>,
        volume: Option<f64>,
        pitch: Option<f64>,
    ) -> Result<(), Error> {
        let who = match who {
            Some(players) => players,
            None => Vec::from([cmd.player()?]),
        };
        let played = PlayedSound {
            sound,
            source,
            at: pos.unwrap_or_else(|| cmd.position()).into(),
            volume: volume.unwrap_or(1.0) as f32,
            pitch: pitch.unwrap_or(1.0) as f32,
        };
        let said = play_to(ctx, &who, played)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/stopsound`.
#[orewyn::plugin(id = "fallow:commands/stopsound")]
pub(crate) struct StopSoundCommand;

#[orewyn::handlers(id = "fallow:commands/stopsound")]
impl StopSoundCommand {
    /// Stops sounds
    #[orewyn::command("stopsound <targets:players> [source:word] [sound:id]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn stopsound(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        source: Option<&str>,
        sound: Option<&str>,
    ) -> Result<(), Error> {
        let said = stop_for(ctx, who, source, sound)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
