//! The bee of vanilla 26.4.1.

use crate::behaviour::Animal;

/// The items of the tag `#minecraft:bee_food`.
const BEE_FOOD: &[&str] = &[
    "minecraft:dandelion",
    "minecraft:open_eyeblossom",
    "minecraft:poppy",
    "minecraft:blue_orchid",
    "minecraft:allium",
    "minecraft:azure_bluet",
    "minecraft:red_tulip",
    "minecraft:orange_tulip",
    "minecraft:white_tulip",
    "minecraft:pink_tulip",
    "minecraft:oxeye_daisy",
    "minecraft:cornflower",
    "minecraft:lily_of_the_valley",
    "minecraft:wither_rose",
    "minecraft:torchflower",
    "minecraft:sunflower",
    "minecraft:lilac",
    "minecraft:peony",
    "minecraft:rose_bush",
    "minecraft:pitcher_plant",
    "minecraft:flowering_azalea_leaves",
    "minecraft:flowering_azalea",
    "minecraft:mangrove_propagule",
    "minecraft:cherry_leaves",
    "minecraft:pink_petals",
    "minecraft:wildflowers",
    "minecraft:chorus_flower",
    "minecraft:spore_blossom",
    "minecraft:cactus_flower",
];

/// A bee. It flies, gathers nectar at flowers and lives in a hive, which the core keeps.
///
/// `ponytail:` it does not sting back, grows no crops, and a wither rose that it is fed does
/// not wither it. Upgrade path: fallow#276.
pub const BEE: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: Some(0.6),
    hive: true,
    panic: 1.0,
    speed: 0.3,
    stroll: 1.0,
    tempt: 1.25,
    follow_parent: 1.25,
    food: BEE_FOOD,
    feeds: BEE_FOOD,
    tamed_by: None,
    shy: false,
    curls: false,
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
};
