//! The wolf of vanilla 26.4.1.

use crate::behaviour::{Animal, Fights, Tames};

/// A wolf. A bone tames it, and a tamed one sits or follows its owner. It turns on whoever hurts it.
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
    panic: 1.5,
    speed: 0.3,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.0,
    feeds: &[],
    food: &[],
    tamed_by: Some(Tames::owned(&["minecraft:bone"])),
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
