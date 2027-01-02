//! The plugins `fallow:commands/<name>`, which this package and `plugins/fallow` compile. Each
//! command is a plugin of its own, so an admin turns one off by its ID.

// Paths, as `plugins/fallow` includes this file by one too.
#[path = "plugin/advancement.rs"]
mod advancement;
#[path = "plugin/attribute.rs"]
mod attribute;
#[path = "plugin/biomes.rs"]
mod biomes;
#[path = "plugin/blocks.rs"]
mod blocks;
#[path = "plugin/bossbar.rs"]
mod bossbar;
#[path = "plugin/clone.rs"]
mod clone;
#[path = "plugin/data.rs"]
mod data;
#[path = "plugin/enchant.rs"]
mod enchant;
#[path = "plugin/execute.rs"]
mod execute;
#[path = "plugin/experience.rs"]
mod experience;
#[path = "plugin/forceload.rs"]
mod forceload;
#[path = "plugin/function.rs"]
mod function;
#[path = "plugin/game_test.rs"]
mod game_test;
#[path = "plugin/harm.rs"]
mod harm;
#[path = "plugin/holders.rs"]
mod holders;
#[path = "plugin/item.rs"]
mod item;
#[path = "plugin/locate.rs"]
mod locate;
#[path = "plugin/loot.rs"]
mod loot;
#[path = "plugin/messages.rs"]
mod messages;
#[path = "plugin/place.rs"]
mod place;
#[path = "plugin/players.rs"]
mod players;
#[path = "plugin/random.rs"]
mod random;
#[path = "plugin/return_value.rs"]
mod return_value;
#[path = "plugin/ride.rs"]
mod ride;
#[path = "plugin/rotate.rs"]
mod rotate;
#[path = "plugin/scoreboard.rs"]
mod scoreboard;
#[path = "plugin/screens.rs"]
mod screens;
#[path = "plugin/server.rs"]
mod server;
#[path = "plugin/spawn.rs"]
mod spawn;
#[path = "plugin/spectate.rs"]
mod spectate;
#[path = "plugin/spread.rs"]
mod spread;
#[path = "plugin/summon.rs"]
mod summon;
#[path = "plugin/swing.rs"]
mod swing;
#[path = "plugin/tag.rs"]
mod tag;
#[path = "plugin/talk.rs"]
mod talk;
#[path = "plugin/team.rs"]
mod team;
#[path = "plugin/teleport.rs"]
mod teleport;
#[path = "plugin/tick.rs"]
mod tick;
#[path = "plugin/time.rs"]
mod time;
#[path = "plugin/trigger.rs"]
mod trigger;
#[path = "plugin/waiting.rs"]
mod waiting;
#[path = "plugin/waypoint.rs"]
mod waypoint;
#[path = "plugin/worldborder.rs"]
mod worldborder;

use core::time::Duration;

use fallow_commands::{ask_difficulty, ask_game_rule, set_difficulty, set_game_rule, set_weather};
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

pub(crate) use advancement::AdvancementCommand;
pub(crate) use attribute::AttributeCommand;
pub(crate) use biomes::FillBiomeCommand;
pub(crate) use blocks::{FillCommand, SetBlockCommand};
pub(crate) use bossbar::BossBarCommand;
pub(crate) use clone::CloneCommand;
pub(crate) use data::DataCommand;
pub(crate) use enchant::EnchantCommand;
pub(crate) use execute::ExecuteCommand;
pub(crate) use experience::ExperienceCommand;
pub(crate) use forceload::ForceLoadCommand;
pub(crate) use function::FunctionCommand;
pub(crate) use game_test::TestCommand;
pub(crate) use harm::{DamageCommand, KillCommand};
pub(crate) use item::ItemCommand;
pub(crate) use locate::LocateCommand;
pub(crate) use loot::LootCommand;
pub(crate) use messages::{PlaySoundCommand, StopSoundCommand, TellRawCommand};
pub(crate) use place::PlaceCommand;
pub(crate) use players::{
    ClearCommand, DefaultGameModeCommand, EffectCommand, GameModeCommand, GiveCommand,
};
pub(crate) use random::RandomCommand;
pub(crate) use return_value::ReturnCommand;
pub(crate) use ride::RideCommand;
pub(crate) use rotate::RotateCommand;
pub(crate) use scoreboard::ScoreboardCommand;
pub(crate) use screens::{DialogCommand, RecipeCommand, TitleCommand};
pub(crate) use server::{HelpCommand, ListCommand, TransferCommand};
pub(crate) use spawn::{SetWorldSpawnCommand, SpawnPointCommand};
pub(crate) use spectate::SpectateCommand;
pub(crate) use spread::SpreadPlayersCommand;
pub(crate) use summon::SummonCommand;
pub(crate) use swing::SwingCommand;
pub(crate) use tag::TagCommand;
pub(crate) use talk::{MeCommand, MsgCommand, SayCommand};
pub(crate) use team::{TeamCommand, TeamMsgCommand};
pub(crate) use teleport::TeleportCommand;
pub(crate) use tick::TickCommand;
pub(crate) use time::{SeedCommand, TimeCommand};
pub(crate) use trigger::TriggerCommand;
pub(crate) use waypoint::WaypointCommand;
pub(crate) use worldborder::WorldBorderCommand;
