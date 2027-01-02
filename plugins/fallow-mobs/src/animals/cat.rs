//! The cats and ocelots of vanilla 26.4.1: fish wins them, and until then they keep away from
//! players.
//!
//! `ponytail:` neither hunts, leaps or sneaks, and a cat does not lie on beds or sit on chests.
//! An ocelot panics when hurt, which vanilla's does not. Upgrade path: mobs that hunt, and
//! goals that look for blocks.

use crate::behaviour::{Animal, Tames};

const CAT_FOOD: &[&str] = &["#minecraft:cat_food"];
const OCELOT_FOOD: &[&str] = &["#minecraft:ocelot_food"];
/// A fish heals its nutrition, as in vanilla.
///
/// `ponytail:` a fish that a data pack adds to `#minecraft:cat_food` heals nothing. Upgrade
/// path: the SDK tells the nutrition of an item.
const CAT_HEALING: &[(&str, u16)] = &[("minecraft:cod", 2), ("minecraft:salmon", 2)];

/// A cat. Fish tames and heals it, and a tamed one sits, follows, brings gifts and wears a
/// dyed collar.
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
    feeds: CAT_FOOD,
    food: CAT_FOOD,
    tamed_by: Some(Tames {
        gifts: true,
        collar: true,
        healing: CAT_HEALING,
        ..Tames::owned(CAT_FOOD)
    }),
    shy: true,
    grazes: false,
    lays: false,
    digs: false,
    egg: None,
    curls: false,
    hare: None,
    guards: None,
    wild: None,
};

/// An ocelot. Fish wins its trust, and it then stays near players but follows none.
pub const OCELOT: Animal = Animal {
    feeds: OCELOT_FOOD,
    food: OCELOT_FOOD,
    hostile: None,
    tamed_by: Some(Tames {
        trusts: true,
        ..Tames::owned(OCELOT_FOOD)
    }),
    ..CAT
};
