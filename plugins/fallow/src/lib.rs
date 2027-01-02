//! The package `fallow`: every plugin of every part.
//!
//! Each module is the `plugin.rs` of a part's own package, so no code is
//! written twice.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[path = "../../fallow-advancements/src/plugin.rs"]
mod advancements;
#[path = "../../fallow-archaeology/src/plugin.rs"]
mod archaeology;
#[path = "../../fallow-block-uses/src/plugin.rs"]
mod block_uses;
#[path = "../../fallow-commands/src/plugin.rs"]
mod commands;
#[path = "../../fallow-copper/src/plugin.rs"]
mod copper;
#[path = "../../fallow-crafting/src/plugin.rs"]
mod crafting;
#[path = "../../fallow-daylight/src/plugin.rs"]
mod daylight;
#[path = "../../fallow-equipment/src/plugin.rs"]
mod equipment;
#[path = "../../fallow-fire/src/plugin.rs"]
mod fire;
#[path = "../../fallow-fishing/src/plugin.rs"]
mod fishing;
#[path = "../../fallow-growth/src/plugin.rs"]
mod growth;
#[path = "../../fallow-hunger/src/plugin.rs"]
mod hunger;
#[path = "../../fallow-loot/src/plugin.rs"]
mod loot;
#[path = "../../fallow-maps/src/plugin.rs"]
mod maps;
#[path = "../../fallow-mobs/src/plugin.rs"]
mod mobs;
#[path = "../../fallow-operator-tools/src/plugin.rs"]
mod operator_tools;
#[path = "../../fallow-portals/src/plugin.rs"]
mod portals;
#[path = "../../fallow-recipe-book/src/plugin.rs"]
mod recipe_book;
#[path = "../../fallow-redstone/src/plugin.rs"]
mod redstone;
#[path = "../../fallow-statistics/src/plugin.rs"]
mod statistics;
#[path = "../../fallow-totem/src/plugin.rs"]
mod totem;
#[path = "../../fallow-trials/src/plugin.rs"]
mod trials;
#[path = "../../fallow-world-gen/src/plugin.rs"]
mod world_gen;

orewyn::export!(
    advancements::Advancements,
    archaeology::Brushes,
    block_uses::BlockUses,
    commands::AdvancementCommand,
    commands::BossBarCommand,
    commands::AttributeCommand,
    commands::ClearCommand,
    commands::DialogCommand,
    commands::RecipeCommand,
    commands::TestCommand,
    commands::FunctionCommand,
    commands::ExecuteCommand,
    commands::ReturnCommand,
    commands::TitleCommand,
    commands::CloneCommand,
    commands::DataCommand,
    commands::DamageCommand,
    commands::DefaultGameModeCommand,
    commands::DifficultyCommand,
    commands::EffectCommand,
    commands::EnchantCommand,
    commands::ExperienceCommand,
    commands::FillCommand,
    commands::FillBiomeCommand,
    commands::GameModeCommand,
    commands::GiveCommand,
    commands::ItemCommand,
    commands::KillCommand,
    commands::LootCommand,
    commands::MeCommand,
    commands::MsgCommand,
    commands::PlaceCommand,
    commands::PlaySoundCommand,
    commands::RandomCommand,
    commands::RideCommand,
    commands::RotateCommand,
    commands::SayCommand,
    commands::SeedCommand,
    commands::SetBlockCommand,
    commands::TimeCommand,
    commands::StopSoundCommand,
    commands::TeleportCommand,
    commands::TickCommand,
    commands::TeamCommand,
    commands::TeamMsgCommand,
    commands::ScoreboardCommand,
    commands::TriggerCommand,
    commands::TellRawCommand,
    commands::GameRuleCommand,
    commands::SetWorldSpawnCommand,
    commands::SpawnPointCommand,
    commands::SpreadPlayersCommand,
    commands::SwingCommand,
    commands::ForceLoadCommand,
    commands::LocateCommand,
    commands::SpectateCommand,
    commands::SummonCommand,
    commands::TagCommand,
    commands::WaypointCommand,
    commands::WeatherCommand,
    commands::WorldBorderCommand,
    copper::Copper,
    crafting::Crafting,
    daylight::Daylight,
    equipment::Equipment,
    fire::Fire,
    fishing::Fishing,
    growth::Growth,
    hunger::HungerPlugin,
    loot::Loot,
    maps::Maps,
    mobs::Mobs,
    mobs::MonsterSpawners,
    mobs::Armadillo,
    mobs::Axolotl,
    mobs::Bat,
    mobs::Bee,
    mobs::Cat,
    mobs::Chicken,
    mobs::Cod,
    mobs::CopperGolem,
    mobs::Cow,
    mobs::Fox,
    mobs::Donkey,
    mobs::GlowSquid,
    mobs::Goat,
    mobs::Horse,
    mobs::Creeper,
    mobs::Husk,
    mobs::IronGolem,
    mobs::MagmaCube,
    mobs::Mooshroom,
    mobs::Mule,
    mobs::Ocelot,
    mobs::Pig,
    mobs::PolarBear,
    mobs::Pufferfish,
    mobs::Rabbit,
    mobs::Salmon,
    mobs::Sheep,
    mobs::Slime,
    mobs::Sniffer,
    mobs::SnowGolem,
    mobs::Squid,
    mobs::TropicalFish,
    mobs::Villager,
    mobs::Wolf,
    mobs::Zombie,
    operator_tools::OperatorTools,
    portals::Portals,
    recipe_book::RecipeBook,
    redstone::Redstone,
    statistics::Statistics,
    totem::Totem,
    trials::Trials,
    world_gen::WorldGen,
);
