//! The bee of vanilla 26.4.1.

use crate::behaviour::Animal;

/// A bee. It flies, gathers nectar at flowers and lives in a hive, which the core keeps.
///
/// `ponytail:` it does not sting back, grows no crops, and a wither rose that it is fed does
/// not wither it. Upgrade path: Fallow#276.
pub const BEE: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: Some(0.6),
    hive: true,
    perches: false,
    panic: 1.0,
    speed: 0.3,
    stroll: 1.0,
    tempt: 1.25,
    follow_parent: 1.25,
    food: &["#minecraft:bee_food"],
    feeds: &["#minecraft:bee_food"],
    tamed_by: None,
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
