//! The plugins `fallow:commands/<name>`, which this package and `plugins/fallow` compile. Each
//! command is a plugin of its own, so an admin turns one off by its ID.

use core::time::Duration;

use fallow_commands::{ask_difficulty, set_difficulty, set_weather};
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
