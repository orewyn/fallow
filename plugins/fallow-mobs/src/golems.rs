//! The golems of vanilla 26.4.1, each as the numbers that differ.

use crate::behaviour::{Animal, Fights, Sentry, Strikes};
use crate::monsters::WILD;

/// The monsters that a golem goes for, without `minecraft:`: the creeper first.
const MONSTERS: [&str; 35] = [
    "creeper",
    "blaze",
    "bogged",
    "breeze",
    "cave_spider",
    "creaking",
    "drowned",
    "elder_guardian",
    "enderman",
    "endermite",
    "evoker",
    "ghast",
    "guardian",
    "hoglin",
    "husk",
    "illusioner",
    "magma_cube",
    "phantom",
    "piglin_brute",
    "pillager",
    "ravager",
    "shulker",
    "silverfish",
    "skeleton",
    "slime",
    "spider",
    "stray",
    "vex",
    "vindicator",
    "warden",
    "witch",
    "wither_skeleton",
    "zoglin",
    "zombie",
    "zombie_villager",
];

/// An iron golem leaves creepers alone.
const BUT_CREEPERS: &[&str] = MONSTERS.split_at(1).1;

/// A golem that walks at `speed` and runs at a foe at `chase` times that.
const fn golem(health: f32, speed: f32, stroll: f32, chase: f32) -> Animal {
    Animal {
        health: Some(health),
        speed,
        stroll,
        // The mind of a sentry picks the damage.
        fights: Some(Fights {
            damage: 0.0,
            chase,
            tamed_health: health,
        }),
        ..WILD
    }
}

/// An iron golem. It guards villagers, flings what it hits and takes iron for repairs.
pub const IRON_GOLEM: Sentry = Sentry {
    body: golem(100.0, 0.25, 0.6, 1.0),
    foes: BUT_CREEPERS,
    range: 16.0,
    strikes: Strikes::Fling {
        damage: [7.5, 21.5],
    },
    clicks: &["minecraft:iron_ingot"],
};

/// A snow golem. It throws snowballs at monsters.
pub const SNOW_GOLEM: Sentry = Sentry {
    body: golem(4.0, 0.2, 1.0, 1.25),
    foes: &MONSTERS,
    range: 16.0,
    strikes: Strikes::Throw {
        within: 10.0,
        every: 20,
    },
    clicks: &[],
};
