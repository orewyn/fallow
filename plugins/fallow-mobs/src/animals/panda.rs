//! The panda.

use crate::behaviour::Animal;

const BAMBOO: &[&str] = &["minecraft:bamboo"];

/// A panda. It sits down to eat bamboo and cake, and rolls, sneezes and lies about as its
/// genes say.
///
/// `ponytail:` an aggressive one does not bite and a worried one does not mind thunder.
/// Upgrade path: a fight that depends on the genes, and the weather in the mind.
pub const PANDA: Animal = Animal {
    health: Some(20.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 2.0,
    speed: 0.15,
    stroll: 1.0,
    tempt: 1.0,
    tamed_by: None,
    shy: false,
    curls: false,
    follow_parent: 1.25,
    feeds: BAMBOO,
    food: BAMBOO,
    grazes: false,
    lays: false,
    hare: None,
    guards: None,
    wild: None,
    idles: Some(&["minecraft:bamboo", "minecraft:cake"]),
};
