//! The commands of chat: `/say`, `/me` and `/msg`.

use fallow_commands::{sender_name, tell_everyone, whisper};
use orewyn::prelude::*;

/// `/say`.
#[orewyn::plugin(id = "fallow:commands/say")]
pub(crate) struct SayCommand;

#[orewyn::handlers(id = "fallow:commands/say")]
impl SayCommand {
    /// Says something to everyone
    #[orewyn::command("say <message:message>", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn say(&mut self, ctx: &mut Ctx, cmd: &Command, message: &str) -> Result<(), Error> {
        let name = sender_name(ctx, cmd.player().ok())?;
        tell_everyone(ctx, &format!("[{name}] {message}"))
    }
}

/// `/me`.
#[orewyn::plugin(id = "fallow:commands/me")]
pub(crate) struct MeCommand;

#[orewyn::handlers(id = "fallow:commands/me")]
impl MeCommand {
    /// Says what you do
    #[orewyn::command("me <action:message>")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn me(&mut self, ctx: &mut Ctx, cmd: &Command, action: &str) -> Result<(), Error> {
        let name = sender_name(ctx, cmd.player().ok())?;
        tell_everyone(ctx, &format!("* {name} {action}"))
    }
}

/// `/msg`, also `/tell` and `/w`.
#[orewyn::plugin(id = "fallow:commands/msg")]
pub(crate) struct MsgCommand;

#[orewyn::handlers(id = "fallow:commands/msg")]
impl MsgCommand {
    /// Sends a private message
    #[orewyn::command("msg <target:players> <message:message>", alias = "tell", alias = "w")]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn msg(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        to: &[PlayerHandle],
        message: &str,
    ) -> Result<(), Error> {
        let from = sender_name(ctx, cmd.player().ok())?;
        for &player in to {
            let said = whisper(ctx, &from, player, message)?;
            cmd.reply(ctx, said);
        }
        Ok(())
    }
}
