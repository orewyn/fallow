//! The parrot of vanilla 26.4.1: seeds tame it, and a tamed one sits, follows its owner and
//! rides on their shoulder. It dances to a jukebox by itself, as its client does that.
//!
//! `ponytail:` it flies to any place near, where vanilla's looks for a tree, does not follow
//! other mobs or imitate monsters, and a tamed one first sits, which vanilla's does not
//! (orewyn#4128). Upgrade path: a wander that looks for leaves, and sounds of its own.

use crate::behaviour::{Animal, Tames};

/// A parrot. Seeds tame it, once in 10 of them.
pub const PARROT: Animal = Animal {
    hostile: None,
    health: Some(6.0),
    fights: None,
    flight: Some(0.4),
    hive: false,
    perches: true,
    panic: 1.25,
    speed: 0.2,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.0,
    feeds: &[],
    food: &[],
    tamed_by: Some(Tames {
        one_in: 10,
        follows: [5.0, 1.0],
        ..Tames::owned(&["#minecraft:parrot_food"])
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
