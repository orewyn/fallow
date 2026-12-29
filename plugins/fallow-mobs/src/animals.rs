//! The animals of vanilla 26.4.1, each as the numbers and the food that differ.
//!
//! `ponytail:` of the goals that fight, the animals have only the turn on whoever hurts them.
//! A goat does not ram and keeps its horns, no rabbit is a killer bunny or raids crops, and a
//! chicken has no jockey. Upgrade path: mobs that hit, jump and change blocks.

use crate::behaviour::{Animal, Fights, Guard, Hare};

mod axolotl;
mod armadillo;
mod bee;
mod cat;
mod fox;
mod sniffer;
mod equine;
mod wolf;

pub use axolotl::AXOLOTL;
pub use armadillo::ARMADILLO;
pub use bee::BEE;
pub use cat::{CAT, OCELOT};
pub use fox::FOX;
pub use sniffer::SNIFFER;
pub use equine::{DONKEY, HORSE, MULE};
pub use wolf::WOLF;

/// An armadillo. It rolls up when scared and sheds a scute now and then.
pub const ARMADILLO: Animal = Animal {
    hostile: None,
    health: Some(12.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 2.0,
    speed: 0.14,
    stroll: 1.0,
    tempt: 1.25,
    tamed_by: None,
    shy: false,
    follow_parent: 1.25,
    feeds: &["#minecraft:armadillo_food"],
    food: &["#minecraft:armadillo_food"],
    grazes: false,
    lays: true,
    curls: true,
    hare: None,
    guards: None,
    wild: None,
};

/// A chicken. It also lays eggs.
pub const CHICKEN: Animal = Animal {
    hostile: None,
    health: Some(4.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 1.4,
    speed: 0.25,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.1,
    feeds: &["#minecraft:chicken_food"],
    food: &["#minecraft:chicken_food"],
    lays: true,
    digs: false,
    egg: None,
    grazes: false,
    hare: None,
    guards: None,
    wild: None,
    tamed_by: None,
    shy: false,
    curls: false,
};

/// A cow. As `AbstractCow`.
pub const COW: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 2.0,
    speed: 0.2,
    stroll: 1.0,
    tempt: 1.25,
    tamed_by: None,
    shy: false,
    curls: false,
    follow_parent: 1.25,
    feeds: &["#minecraft:cow_food"],
    food: &["#minecraft:cow_food"],
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
};

/// A goat. What sets a goat apart, its scream and its horns, is the core's.
pub const GOAT: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 2.0,
    speed: 0.2,
    stroll: 1.0,
    tempt: 1.25,
    tamed_by: None,
    shy: false,
    follow_parent: 1.25,
    feeds: &["#minecraft:goat_food"],
    food: &["#minecraft:goat_food"],
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
    curls: false,
};

/// A mooshroom. A cow to all that it does here.
pub const MOOSHROOM: Animal = COW;

/// A pig. As `Pig`.
pub const PIG: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 1.25,
    speed: 0.25,
    stroll: 1.0,
    tempt: 1.2,
    tamed_by: None,
    shy: false,
    curls: false,
    follow_parent: 1.1,
    feeds: &["#minecraft:pig_food"],
    food: &["#minecraft:pig_food", "minecraft:carrot_on_a_stick"],
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
};

/// A polar bear. It guards its cubs, hunts foxes and rears up before it bites.
pub const POLAR_BEAR: Animal = Animal {
    hostile: None,
    health: Some(30.0),
    fights: Some(Fights {
        damage: 6.0,
        chase: 1.25,
        tamed_health: 30.0,
    }),
    guards: Some(Guard {
        hunts: &["fox"],
        rears: true,
    }),
    wild: None,
    panic: 2.0,
    speed: 0.25,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.25,
    feeds: &[],
    food: &[],
    tamed_by: None,
    shy: false,
    curls: false,
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    flight: None,
    hive: false,
};

/// A rabbit. It hops, and runs from players who do not hold its food.
pub const RABBIT: Animal = Animal {
    hostile: None,
    health: Some(3.0),
    panic: 2.2,
    speed: 0.3,
    stroll: 0.6,
    tempt: 1.0,
    follow_parent: 1.0,
    feeds: &["#minecraft:rabbit_food"],
    food: &["#minecraft:rabbit_food"],
    lays: false,
    digs: false,
    egg: None,
    grazes: false,
    fights: None,
    flight: None,
    hive: false,
    curls: false,
    hare: Some(Hare {
        flee: 2.2,
        breed: 0.8,
        look: 10.0,
    }),
    guards: None,
    wild: None,
    tamed_by: None,
    shy: false,
};

/// A sheep. It also eats grass.
pub const SHEEP: Animal = Animal {
    hostile: None,
    health: Some(8.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 1.25,
    speed: 0.23,
    stroll: 1.0,
    tempt: 1.1,
    tamed_by: None,
    shy: false,
    curls: false,
    follow_parent: 1.1,
    feeds: &["#minecraft:sheep_food"],
    food: &["#minecraft:sheep_food"],
    grazes: true,
    lays: false,
    digs: false,
    egg: None,
    hare: None,
    guards: None,
    wild: None,
};
