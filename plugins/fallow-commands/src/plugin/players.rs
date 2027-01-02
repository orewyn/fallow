//! The commands that act on players: `/gamemode`, `/give`, `/clear` and `/effect`.

use fallow_commands::{
    NewEffect, clear_items, clear_said, give, give_effect, set_default_mode, set_game_mode_of,
    take_effects,
};
use orewyn::cmd::Entity;
use orewyn::prelude::*;

use super::holders::changed;

/// The players that a command names, or else the one that runs it.
pub(super) fn targets(
    cmd: &Command,
    named: Option<Vec<PlayerHandle>>,
) -> Result<Vec<PlayerHandle>, Error> {
    match named {
        Some(players) => Ok(players),
        None => Ok(Vec::from([cmd.player()?])),
    }
}

/// The entity that runs the command.
pub(super) fn executor(cmd: &Command) -> Result<Entity, Error> {
    cmd.executor()
        .cloned()
        .ok_or_else(|| Error::new("An entity is required to run this command here"))
}

/// `/defaultgamemode`.
#[orewyn::plugin(id = "fallow:commands/defaultgamemode")]
pub(crate) struct DefaultGameModeCommand;

#[orewyn::handlers(id = "fallow:commands/defaultgamemode")]
impl DefaultGameModeCommand {
    /// Sets the game mode of new players
    #[orewyn::command(
        "defaultgamemode <mode:survival|creative|adventure|spectator>",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn defaultgamemode(&mut self, ctx: &mut Ctx, cmd: &Command, mode: &str) -> Result<(), Error> {
        let Some(mode) = GameMode::parse(mode) else {
            return Ok(());
        };
        let said = set_default_mode(ctx, mode)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/gamemode`.
#[orewyn::plugin(id = "fallow:commands/gamemode")]
pub(crate) struct GameModeCommand;

#[orewyn::handlers(id = "fallow:commands/gamemode")]
impl GameModeCommand {
    /// Sets the game mode
    #[orewyn::command(
        "gamemode <mode:survival|creative|adventure|spectator> [targets:players]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn gamemode(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        mode: &str,
        who: Option<Vec<PlayerHandle>>,
    ) -> Result<(), Error> {
        let Some(mode) = GameMode::parse(mode) else {
            return Ok(());
        };
        for player in targets(cmd, who)? {
            let said = set_game_mode_of(ctx, player, mode)?;
            cmd.succeed(ctx, said);
        }
        Ok(())
    }
}

/// `/give`.
#[orewyn::plugin(id = "fallow:commands/give")]
pub(crate) struct GiveCommand;

#[orewyn::handlers(id = "fallow:commands/give")]
impl GiveCommand {
    /// Gives items to players
    #[orewyn::command("give <targets:players> <item:item> [count:int(1..6400)]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn give(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[PlayerHandle],
        item: &str,
        count: Option<i64>,
    ) -> Result<(), Error> {
        let count = count.and_then(|c| u32::try_from(c).ok()).unwrap_or(1);
        for &player in who {
            let said = give(ctx, player, item, count)?;
            cmd.succeed(ctx, said);
        }
        Ok(())
    }
}

/// `/effect`.
#[orewyn::plugin(id = "fallow:commands/effect")]
pub(crate) struct EffectCommand;

#[orewyn::handlers(id = "fallow:commands/effect")]
impl EffectCommand {
    /// Gives and takes status effects
    #[orewyn::command(
        "effect give <targets:entities> <effect:resource_or_tag(mob_effect)> [seconds:word] \
         [amplifier:int(0..255)] [hide:bool]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    #[allow(
        clippy::too_many_arguments,
        reason = "one for each word of the command"
    )]
    fn give(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: &[Entity],
        effect: &str,
        seconds: Option<&str>,
        amplifier: Option<i64>,
        hide: Option<bool>,
    ) -> Result<(), Error> {
        let new = NewEffect {
            effect,
            seconds,
            amplifier: amplifier.and_then(|a| u8::try_from(a).ok()).unwrap_or(0),
            particles: hide != Some(true),
        };
        let said = give_effect(ctx, who, new)?;
        changed(ctx, cmd, said);
        Ok(())
    }

    #[orewyn::command(
        "effect clear [targets:entities] [effect:resource_or_tag(mob_effect)]",
        level = 2
    )]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clear(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: Option<Vec<Entity>>,
        effect: Option<&str>,
    ) -> Result<(), Error> {
        let who = match who {
            Some(who) => who,
            None => Vec::from([executor(cmd)?]),
        };
        let said = take_effects(ctx, &who, effect)?;
        changed(ctx, cmd, said);
        Ok(())
    }
}

/// `/clear`.
#[orewyn::plugin(id = "fallow:commands/clear")]
pub(crate) struct ClearCommand;

#[orewyn::handlers(id = "fallow:commands/clear")]
impl ClearCommand {
    /// Takes items from players
    #[orewyn::command("clear [targets:players] [item:id] [count:int(0..6400)]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clear(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        who: Option<Vec<PlayerHandle>>,
        item: Option<&str>,
        count: Option<i64>,
    ) -> Result<(), Error> {
        let who = targets(cmd, who)?;
        let most = count
            .and_then(|c| u32::try_from(c).ok())
            .unwrap_or(u32::MAX);
        let mut total = 0_u32;
        for &player in &who {
            total = total.saturating_add(clear_items(ctx, player, item, most)?);
        }
        cmd.set_result(ctx, i32::try_from(total).unwrap_or(i32::MAX));
        let said = clear_said(ctx, &who, most, total)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}
