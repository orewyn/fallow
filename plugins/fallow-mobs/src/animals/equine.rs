//! The horse, donkey and mule of vanilla 26.4.1.

use crate::behaviour::{Animal, Steed};

/// The items of the `horse_tempt_items` tag, which also put a horse in love.
const GOLDEN: &[&str] = &[
    "minecraft:golden_carrot",
    "minecraft:golden_apple",
    "minecraft:enchanted_golden_apple",
];

/// What the three walk like. Each has its own speed once its mind has seen it.
const EQUINE: Animal = Animal {
    health: Some(22.0),
    fights: None,
    flight: None,
    hive: false,
    perches: false,
    panic: 1.2,
    speed: 0.175,
    stroll: 0.7,
    tempt: 1.25,
    tamed_by: None,
    shy: false,
    curls: false,
    follow_parent: 1.0,
    feeds: GOLDEN,
    food: GOLDEN,
    grazes: false,
    lays: false,
    hare: None,
    guards: None,
    hostile: None,
    digs: false,
    egg: None,
    wild: None,
};

/// A horse: each has its own speed and jump, wears horse armour and has a mule with a donkey.
pub const HORSE: Steed = Steed {
    animal: EQUINE,
    pace: None,
    wears: &[
        "minecraft:leather_horse_armor",
        "minecraft:copper_horse_armor",
        "minecraft:iron_horse_armor",
        "minecraft:golden_horse_armor",
        "minecraft:diamond_horse_armor",
        "minecraft:netherite_horse_armor",
    ],
    chest: 0,
    crosses: &[("horse", "horse"), ("donkey", "mule")],
};

/// A donkey. It carries a chest.
pub const DONKEY: Steed = Steed {
    animal: EQUINE,
    pace: Some((0.175, 0.5)),
    wears: &[],
    chest: 5,
    crosses: &[("donkey", "donkey"), ("horse", "mule")],
};

/// A mule. It carries a chest and has no foals, so no food puts it in love.
pub const MULE: Steed = Steed {
    animal: Animal {
        feeds: &[],
        ..EQUINE
    },
    pace: Some((0.175, 0.5)),
    wears: &[],
    chest: 5,
    crosses: &[],
};
