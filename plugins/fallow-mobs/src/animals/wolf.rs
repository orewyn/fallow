//! The wolf of vanilla 26.4.1.

use crate::behaviour::{Animal, Fights, Tames};

/// The items of the `wolf_food` tag.
const MEAT: &[&str] = &[
    "minecraft:beef",
    "minecraft:cooked_beef",
    "minecraft:chicken",
    "minecraft:cooked_chicken",
    "minecraft:porkchop",
    "minecraft:cooked_porkchop",
    "minecraft:mutton",
    "minecraft:cooked_mutton",
    "minecraft:rabbit",
    "minecraft:cooked_rabbit",
    "minecraft:rotten_flesh",
    "minecraft:cod",
    "minecraft:cooked_cod",
    "minecraft:salmon",
    "minecraft:cooked_salmon",
    "minecraft:tropical_fish",
    "minecraft:pufferfish",
    "minecraft:rabbit_stew",
];

/// A wolf. A bone tames it, and a tamed one sits or follows its owner, fights for them, breeds
/// by meat and takes a dyed collar. It turns on whoever hurts it.
pub const WOLF: Animal = Animal {
    hostile: None,
    health: Some(8.0),
    fights: Some(Fights {
        damage: 4.0,
        chase: 1.0,
        tamed_health: 40.0,
    }),
    flight: None,
    hive: false,
    perches: false,
    panic: 1.5,
    speed: 0.3,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.0,
    feeds: MEAT,
    food: &[],
    tamed_by: Some(Tames {
        breeds_tamed: true,
        collar: true,
        ..Tames::owned(&["minecraft:bone"])
    }),
    shy: false,
    curls: false,
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
};
