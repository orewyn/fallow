//! `/say`, `/me` and `/msg`, with vanilla's messages.

use orewyn::Uuid;
use orewyn::message::{MessageLine, MessageType};
use orewyn::prelude::*;

/// What the sender of a command is called: the player's name, or `Server` without one.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn sender_name(ctx: &mut Ctx, player: Option<PlayerHandle>) -> Result<String, Error> {
    player.map_or_else(|| Ok(String::from("Server")), |p| ctx.player_name(p))
}

/// Sends `line` to everyone who is online.
///
/// # Errors
///
/// When a permission is missing.
pub fn tell_everyone(ctx: &mut Ctx, line: &str) -> Result<(), Error> {
    let line = text!("{line}");
    for player in ctx.online_players()? {
        ctx.tell(player, &line)?;
    }
    Ok(())
}

/// Shows `reader` a message of a command. The reader gets it with the sender's signature when
/// `typed`, [`Command::message`], names it. Without one, such as from the console, the reader
/// gets the words of vanilla's chat type.
///
/// # Errors
///
/// When the player is gone or a permission is missing.
pub fn show_message(
    ctx: &mut Ctx,
    reader: PlayerHandle,
    typed: Option<Uuid>,
    line: &MessageLine<'_>,
) -> Result<(), Error> {
    match typed {
        Some(id) => ctx.send_player_message(reader, id, line),
        None => ctx.tell(reader, words(line)),
    }
}

/// The message as vanilla's client words its chat type.
fn words(line: &MessageLine<'_>) -> Text {
    let name = line.name.clone();
    let target = line.target.cloned().unwrap_or_else(|| Text::plain(""));
    let text = line.text;
    match line.kind {
        MessageType::Say => text!("[").then(name).then(text!("] {text}")),
        MessageType::Emote => text!("* ").then(name).then(text!(" {text}")),
        MessageType::Incoming => name.then(text!(" whispers to you: {text}")),
        MessageType::Outgoing => text!("You whisper to ")
            .then(target)
            .then(text!(": {text}")),
        MessageType::TeamIncoming => target.then(text!(" <")).then(name).then(text!("> {text}")),
        MessageType::TeamOutgoing => text!("-> ")
            .then(target)
            .then(text!(" <"))
            .then(name)
            .then(text!("> {text}")),
    }
}

/// `/say` and `/me`: everyone who is online gets `message` under the chat type `kind`.
///
/// # Errors
///
/// When the sender is gone or a permission is missing.
pub fn broadcast(
    ctx: &mut Ctx,
    cmd: &Command,
    kind: MessageType,
    message: &str,
) -> Result<(), Error> {
    let name = Text::plain(sender_name(ctx, cmd.player().ok())?);
    let line = MessageLine {
        kind,
        name: &name,
        target: None,
        text: message,
    };
    for player in ctx.online_players()? {
        show_message(ctx, player, cmd.message(), &line)?;
    }
    Ok(())
}

/// `/msg`: `to` gets `message` from the sender, who hears whom they whispered to.
///
/// # Errors
///
/// When a player is gone or a permission is missing.
pub fn whisper(ctx: &mut Ctx, cmd: &Command, to: PlayerHandle, message: &str) -> Result<(), Error> {
    let sender = cmd.player().ok();
    let from = Text::plain(sender_name(ctx, sender)?);
    let target = Text::plain(ctx.player_name(to)?);
    let mut line = MessageLine {
        kind: MessageType::Incoming,
        name: &from,
        target: None,
        text: message,
    };
    show_message(ctx, to, cmd.message(), &line)?;
    line.kind = MessageType::Outgoing;
    line.target = Some(&target);
    if let (Some(sender), Some(id)) = (sender, cmd.message()) {
        return show_message(ctx, sender, Some(id), &line);
    }
    cmd.reply(ctx, words(&line));
    Ok(())
}
