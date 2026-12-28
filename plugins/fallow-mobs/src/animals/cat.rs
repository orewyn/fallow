//! The cats and ocelots of vanilla 26.4.1: fish wins them, and until then they keep away from
//! players.
//!
//! `ponytail:` neither hunts, leaps or sneaks, and a cat does not lie on beds or sit on chests.
//! An ocelot panics when hurt, which vanilla's does not. Upgrade path: mobs that hunt, and
//! goals that look for blocks.

use crate::behaviour::{Animal, Tames};

/// The items of the `cat_food` tag.
const FISH: &[&str] = &["minecraft:cod", "minecraft:salmon"];

/// A cat. Fish tames it, and a tamed one sits, follows and brings gifts.
pub const CAT: Animal = Animal {
    hostile: None,
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    panic: 1.5,
    speed: 0.3,
    stroll: 0.8,
    tempt: 0.6,
    follow_parent: 1.25,
    feeds: FISH,
    food: FISH,
    tamed_by: Some(Tames {
        gifts: true,
        ..Tames::owned(FISH)
    }),
    shy: true,
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    curls: false,
    hare: None,
    guards: None,
};

/// An ocelot. Fish wins its trust, and it then stays near players but follows none.
pub const OCELOT: Animal = Animal {
    hostile: None,
    tamed_by: Some(Tames {
        trusts: true,
        ..Tames::owned(FISH)
    }),
    ..CAT
};
