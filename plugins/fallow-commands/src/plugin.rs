//! The plugins `fallow:commands/<name>`, which this package and `plugins/fallow` compile. Each
//! command is a plugin of its own, so an admin turns one off by its ID.

// A path, as `plugins/fallow` includes this file by one too.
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
    ) -> Result<Text, Error> {
        match difficulty.and_then(Difficulty::parse) {
            Some(to) => set_difficulty(ctx, cmd.world(), to),
            None => ask_difficulty(ctx, cmd.world()),
        }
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
    ) -> Result<Text, Error> {
        set_weather(ctx, cmd.world(), Weather::Clear, duration)
    }

    #[orewyn::command("weather rain [duration:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn rain(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        duration: Option<Duration>,
    ) -> Result<Text, Error> {
        set_weather(ctx, cmd.world(), Weather::Rain, duration)
    }

    #[orewyn::command("weather thunder [duration:duration]", level = 2)]
    #[allow(clippy::unused_self, reason = "the handlers of a plugin take it")]
    fn thunder(
        &mut self,
        ctx: &mut Ctx,
        cmd: &Command,
        duration: Option<Duration>,
    ) -> Result<Text, Error> {
        set_weather(ctx, cmd.world(), Weather::Thunder, duration)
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
    ) -> Result<Text, Error> {
        let Some(value) = value else {
            let (now, answer) = ask_game_rule(ctx, cmd.world(), rule)?;
            // What `execute store` reads: the number, or 1 for true.
            let number = now.parse().unwrap_or_else(|_| i32::from(now == "true"));
            cmd.set_result(ctx, number);
            return Ok(answer);
        };
        set_game_rule(ctx, cmd.world(), rule, value)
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
    ) -> Result<Text, Error> {
        let at = location.unwrap_or_else(|| cmd.position().map(floored));
        set_world_spawn(ctx, cmd.world(), at)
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

pub(crate) use worldborder::WorldBorderCommand;
