//! The part `fallow-commands`: vanilla commands as plugins, `fallow:commands/<name>` for each.
//!
//! With the feature `library` it exports no plugin, so any plugin can link it and do what a
//! command does:
//!
//! ```ignore
//! let answer = fallow_commands::weather(ctx, "minecraft:overworld", Weather::Rain, None)?;
//! ```
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

// `plugin.rs` names the behaviour as the package `fallow`, which compiles it too, does.
#[cfg(not(feature = "library"))]
extern crate self as fallow_commands;

#[cfg(not(feature = "library"))]
mod plugin;

// A package of several plugins names each; `plugins/fallow` has its own list.
#[cfg(not(feature = "library"))]
orewyn::export!(
    plugin::AttributeCommand,
    plugin::AdvancementCommand,
    plugin::BossBarCommand,
    plugin::ClearCommand,
    plugin::DialogCommand,
    plugin::RecipeCommand,
    plugin::TestCommand,
    plugin::FunctionCommand,
    plugin::ExecuteCommand,
    plugin::ReturnCommand,
    plugin::TitleCommand,
    plugin::CloneCommand,
    plugin::DataCommand,
    plugin::DamageCommand,
    plugin::DefaultGameModeCommand,
    plugin::DifficultyCommand,
    plugin::EffectCommand,
    plugin::EnchantCommand,
    plugin::ExperienceCommand,
    plugin::FillCommand,
    plugin::FillBiomeCommand,
    plugin::GameModeCommand,
    plugin::GiveCommand,
    plugin::ItemCommand,
    plugin::KillCommand,
    plugin::LootCommand,
    plugin::MeCommand,
    plugin::MsgCommand,
    plugin::PlaceCommand,
    plugin::PlaySoundCommand,
    plugin::RandomCommand,
    plugin::RideCommand,
    plugin::RotateCommand,
    plugin::SayCommand,
    plugin::ScoreboardCommand,
    plugin::SeedCommand,
    plugin::SetBlockCommand,
    plugin::TimeCommand,
    plugin::StopSoundCommand,
    plugin::TeamCommand,
    plugin::TeamMsgCommand,
    plugin::TeleportCommand,
    plugin::TickCommand,
    plugin::TriggerCommand,
    plugin::TellRawCommand,
    plugin::GameRuleCommand,
    plugin::SetWorldSpawnCommand,
    plugin::SpawnPointCommand,
    plugin::SpreadPlayersCommand,
    plugin::SwingCommand,
    plugin::ForceLoadCommand,
    plugin::LocateCommand,
    plugin::SpectateCommand,
    plugin::SummonCommand,
    plugin::TagCommand,
    plugin::WaypointCommand,
    plugin::WeatherCommand,
    plugin::WorldBorderCommand,
    plugin::HelpCommand,
    plugin::ListCommand,
    plugin::TransferCommand,
);

mod advancement;
mod attribute;
mod biomes;
mod blocks;
mod bossbar;
mod clear;
mod clone;
mod common;
mod data;
mod dialog;
mod difficulty;
mod effect;
mod enchant;
mod execute;
mod experience;
mod forceload;
mod game_test;
mod gamemode;
mod gamerule;
mod give;
mod harm;
mod help;
mod item;
mod kept;
mod list;
mod living;
mod loaded;
mod locate;
mod loot;
mod place;
mod random;
mod recipe;
mod ride;
mod rotate;
mod score;
mod sound;
mod spawn;
mod spectate;
mod spread;
mod sprint;
mod summon;
mod swing;
mod tag;
mod talk;
mod team;
mod teleport;
mod tick;
mod time;
mod title;
mod transfer;
mod waypoint;
mod weather;
mod worldborder;

pub use advancement::{AdvancementAction, AdvancementScope, change_advancements, change_criterion};
pub use attribute::{AttributeAnswer, AttributeRequest, AttributeStore, attribute};
pub use biomes::{BiomeFill, fill_biome};
pub use blocks::{Area, BlockMode, Fill, fill, set_block};
pub use bossbar::{BarAnswer, BarQuestion, BarSetting, BarViewer, BossBarStore};
pub use clear::{clear_items, clear_said};
pub use clone::{CloneFilter, CloneMode, CloneOptions, CloneRequest, clone_blocks};
pub use common::Said;
pub use data::{
    DataAction, DataDone, DataEdit, DataFrom, DataJob, DataJobs, DataSlice, DataSpot, storage_id,
};
pub use dialog::change_dialog;
pub use difficulty::{ask_difficulty, set_difficulty};
pub use effect::{NewEffect, give_effect, take_effects};
pub use enchant::{EnchantJob, EnchantRequest};
pub use execute::{Asker, EXECUTE_TAG, Execution};
pub use experience::{ExperienceUnit, add_experience, ask_experience, set_experience};
pub use fallow_random::Xoroshiro128;
pub use forceload::{Columns, force_chunks, query_forced, release_all_chunks};
pub use game_test::{
    CLEAR_RADIUS, clear_tests, reset_closest_test, run_closest_test, run_test, stop_all_tests,
};
pub use gamemode::{set_default_mode, set_game_mode_of};
pub use gamerule::{ask_game_rule, set_game_rule};
pub use give::give;
pub use harm::{DamageFrom, damage, kill};
pub use help::help_lines;
pub use item::{ItemChange, ItemJob, ItemPlace, ItemRequest, ItemSlots, ItemSpread};
pub use kept::kept_world;
pub use list::list_players;
pub use locate::{Search, Sought};
pub use loot::{LootJob, LootRequest, LootSource, LootTarget};
pub use place::{Placing, place};
pub use random::{RandomRange, Seeding, Sequences};
pub use recipe::{RecipeChange, change_recipes};
pub use ride::{dismount, mount};
pub use rotate::{Turn, rotate};
pub use score::{Counted, Modify, Operation, Picked, ScoreOp, ScoreStore, slot};
pub use sound::{PlayedSound, play_to, stop_for};
pub use spawn::{set_spawn_point, set_world_spawn};
pub use spectate::spectate;
pub use spread::{SpreadJob, SpreadRequest};
pub use sprint::{sprint_game, sprint_report, sprint_said, stop_sprint};
pub use summon::summon;
pub use swing::{SWING_ANIMATION, SWING_TICKS, swing};
pub use tag::{TagChange, change_tag, list_tags};
pub use talk::{sender_name, tell_everyone, whisper};
pub use team::{TeamAnswer, TeamSetting, TeamStore, leave_team};
pub use teleport::{Destination, teleport};
pub use tick::{ask_tick, freeze_ticks, set_tick_rate, step_game, stop_step};
pub use time::{add_time, ask_seed, ask_time, set_time, time_of};
pub use title::{TitleChange, change_title};
pub use transfer::{TRANSFER_PORT, transfer_players};
pub use waypoint::{WaypointChange, change_waypoint, list_waypoints};
pub use weather::set_weather;
pub use worldborder::{BorderChange, ask_world_border, change_world_border};
