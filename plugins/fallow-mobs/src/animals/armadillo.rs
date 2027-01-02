//! The armadillo of vanilla 26.4.1.

use crate::behaviour::Animal;

/// An armadillo. It rolls up when scared and sheds a scute now and then.
pub const ARMADILLO: Animal = Animal {
    hostile: None,
    health: Some(12.0),
    fights: None,
    flight: None,
    hive: false,
    perches: false,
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
    digs: false,
    egg: None,
    curls: true,
    hare: None,
    guards: None,
    wild: None,
};
