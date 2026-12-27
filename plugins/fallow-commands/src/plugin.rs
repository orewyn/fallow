//! The plugins `fallow:commands/<name>`, which this package and `plugins/fallow` compile. Each
//! command is a plugin of its own, so an admin turns one off by its ID.

// Paths, as `plugins/fallow` includes this file by one too.
#[path = "plugin/blocks.rs"]
mod blocks;
#[path = "plugin/clone.rs"]
mod clone;
#[path = "plugin/experience.rs"]
mod experience;
#[path = "plugin/harm.rs"]
mod harm;
#[path = "plugin/messages.rs"]
mod messages;
#[path = "plugin/players.rs"]
mod players;
#[path = "plugin/rotate.rs"]
mod rotate;
#[path = "plugin/talk.rs"]
mod talk;
#[path = "plugin/teleport.rs"]
mod teleport;
#[path = "plugin/tick.rs"]
mod tick;
#[path = "plugin/time.rs"]
mod time;
#[path = "plugin/worldborder.rs"]
mod worldborder;

use core::time::Duration;

use fallow_commands::{
    ask_difficulty, ask_game_rule, set_difficulty, set_game_rule, set_weather, set_world_spawn,
};
use orewyn::prelude::*;

/// `/difficulty`.
#[orewyn::plugin(id = "fallow:commands/difficulty")]
pub(crate) struct DifficultyCommand;

#[orewyn::handlers(id = "fallow:commands/difficulty")]
impl DifficultyCommand {
    /// Sets or asks the difficulty
    #[orewyn::command("difficulty [difficulty:peaceful|easy|normal|hard]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn difficulty(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        difficulty: Option<&str>,
    ) -> Result<(), Error> {
        if let Some(to) = difficulty.and_then(Difficulty::parse) {
            let said = set_difficulty(ctx, cmd.world(), to)?;
            cmd.succeed(ctx, said);
        } else {
            let answer = ask_difficulty(ctx, cmd.world())?;
            cmd.reply(ctx, answer);
        }
        Ok(())
    }
}

/// `/weather`.
#[orewyn::plugin(id = "fallow:commands/weather")]
pub(crate) struct WeatherCommand;

#[orewyn::handlers(id = "fallow:commands/weather")]
impl WeatherCommand {
    /// Sets the weather
    #[orewyn::command("weather clear [duration:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn clear(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        duration: Option<Duration>,
    ) -> Result<(), Error> {
        let said = set_weather(ctx, cmd.world(), Weather::Clear, duration)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("weather rain [duration:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn rain(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        duration: Option<Duration>,
    ) -> Result<(), Error> {
        let said = set_weather(ctx, cmd.world(), Weather::Rain, duration)?;
        cmd.succeed(ctx, said);
        Ok(())
    }

    #[orewyn::command("weather thunder [duration:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn thunder(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        duration: Option<Duration>,
    ) -> Result<(), Error> {
        let said = set_weather(ctx, cmd.world(), Weather::Thunder, duration)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/gamerule`.
#[orewyn::plugin(id = "fallow:commands/gamerule")]
pub(crate) struct GameRuleCommand;

#[orewyn::handlers(id = "fallow:commands/gamerule")]
impl GameRuleCommand {
    /// Sets or asks a game rule
    #[orewyn::command("gamerule <rule:word> [value:word]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn gamerule(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        rule: &str,
        value: Option<&str>,
    ) -> Result<(), Error> {
        let Some(value) = value else {
            let (now, answer) = ask_game_rule(ctx, cmd.world(), rule)?;
            // What `execute store` reads: the number, or 1 for true.
            let number = now.parse().unwrap_or_else(|_| i32::from(now == "true"));
            cmd.set_result(ctx, number);
            cmd.reply(ctx, answer);
            return Ok(());
        };
        let said = set_game_rule(ctx, cmd.world(), rule, value)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// `/setworldspawn`.
#[orewyn::plugin(id = "fallow:commands/setworldspawn")]
pub(crate) struct SetWorldSpawnCommand;

#[orewyn::handlers(id = "fallow:commands/setworldspawn")]
impl SetWorldSpawnCommand {
    /// Sets where players appear
    #[orewyn::command("setworldspawn [location:block_pos]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn set_spawn(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        location: Option<[i32; 3]>,
    ) -> Result<(), Error> {
        let at = location.unwrap_or_else(|| cmd.position().map(floored));
        let said = set_world_spawn(ctx, cmd.world(), at)?;
        cmd.succeed(ctx, said);
        Ok(())
    }
}

/// The block that holds a coordinate.
#[allow(
    clippy::cast_possible_truncation,
    reason = "a world is smaller than an i32"
)]
fn floored(at: f64) -> i32 {
    let block = at as i32;
    if f64::from(block) > at {
        block - 1
    } else {
        block
    }
}

pub(crate) use blocks::{FillCommand, SetBlockCommand};
pub(crate) use clone::CloneCommand;
pub(crate) use experience::ExperienceCommand;
pub(crate) use harm::{DamageCommand, KillCommand};
pub(crate) use messages::{PlaySoundCommand, StopSoundCommand, TellRawCommand};
pub(crate) use players::{
    ClearCommand, DefaultGameModeCommand, EffectCommand, GameModeCommand, GiveCommand,
};
pub(crate) use rotate::RotateCommand;
pub(crate) use talk::{MeCommand, MsgCommand, SayCommand};
pub(crate) use teleport::TeleportCommand;
pub(crate) use tick::TickCommand;
pub(crate) use time::{SeedCommand, TimeCommand};
pub(crate) use worldborder::WorldBorderCommand;
