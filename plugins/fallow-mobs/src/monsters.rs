//! The monsters of vanilla 26.4.1 that the part runs, each as the numbers that differ.
//!
//! `ponytail:` they are born with no armour of their own and leave the difficulty out, a zombie
//! calls no reinforcements, and neither it nor a husk turns into another under water.
//! Upgrade path: Fallow#250 and Fallow#286.

use orewyn::chunks::mobs::Monster;

use crate::behaviour::{Animal, Fights, Gives, Hostile};

/// A mob with nothing of an animal.
pub(crate) const WILD: Animal = Animal {
    hostile: None,
    health: None,
    fights: None,
    flight: None,
    hive: false,
    panic: 1.0,
    speed: 0.0,
    stroll: 1.0,
    tempt: 1.0,
    food: &[],
    follow_parent: 1.0,
    feeds: &[],
    tamed_by: None,
    shy: false,
    grazes: false,
    lays: false,
    curls: false,
    hare: None,
    guards: None,
    wild: None,
    digs: false,
    egg: None,
};

/// A zombie. It goes for players on sight, calls the others when hurt, breaks wooden doors in
/// a hard world and burns in daylight.
pub const ZOMBIE: Animal = Animal {
    health: Some(20.0),
    speed: 0.23,
    fights: Some(Fights {
        damage: 3.0,
        chase: 1.0,
        tamed_health: 20.0,
    }),
    hostile: Some(&Hostile {
        monster: Monster {
            follow_range: 35.0,
            armor: 2.0,
            experience: [5, 12],
            undead: true,
            burns: true,
            alerts: true,
        },
        // `SPEED_MODIFIER_BABY` adds half to the base speed.
        baby_speed: 1.5,
        swells: None,
        gives: None,
        shuns: None,
        collects: &[],
    }),
    ..WILD
};

/// A husk: a zombie of the desert that the sun does not burn. Its bite gives hunger.
pub const HUSK: Animal = Animal {
    hostile: Some(&Hostile {
        monster: Monster {
            follow_range: 35.0,
            armor: 2.0,
            experience: [5, 12],
            undead: true,
            burns: false,
            alerts: true,
        },
        baby_speed: 1.5,
        swells: None,
        gives: Some(Gives {
            effect: "minecraft:hunger",
            ticks: 140,
        }),
        shuns: None,
        collects: &[],
    }),
    ..ZOMBIE
};

/// A creeper. It goes for players, swells beside them and runs from cats and ocelots.
pub const CREEPER: Animal = Animal {
    health: Some(20.0),
    speed: 0.25,
    stroll: 0.8,
    // It goes after whom it is angry at, and never bites them.
    fights: Some(Fights {
        damage: 0.0,
        chase: 1.0,
        tamed_health: 20.0,
    }),
    hostile: Some(&Hostile {
        monster: Monster {
            follow_range: 16.0,
            armor: 0.0,
            experience: [5, 5],
            undead: false,
            burns: false,
            alerts: false,
        },
        baby_speed: 1.0,
        swells: Some(1.2),
        gives: None,
        shuns: None,
        collects: &[],
    }),
    ..WILD
};

/// A slime or magma cube. Its health, damage and armour grow with its size, which the instance
/// gives.
pub(crate) const CUBE: Monster = Monster {
    follow_range: 16.0,
    armor: 0.0,
    experience: [1, 1],
    undead: false,
    burns: false,
    alerts: false,
};

/// The item that piglins barter for.
pub const GOLD_INGOT: &str = "minecraft:gold_ingot";

/// A monster of the Nether of `health`, that walks at `speed` and bites for `damage`.
const fn nether(health: f32, speed: f32, damage: f32, hostile: &'static Hostile) -> Animal {
    Animal {
        health: Some(health),
        speed,
        fights: Some(Fights {
            damage,
            chase: 1.0,
            tamed_health: health,
        }),
        hostile: Some(hostile),
        ..WILD
    }
}

/// The hostility of one that sees 16 blocks, with `experience` for its death.
const fn nether_hostile(
    experience: u32,
    shuns: Option<&'static str>,
    collects: &'static [&'static str],
) -> Hostile {
    Hostile {
        monster: Monster {
            follow_range: 16.0,
            armor: 0.0,
            experience: [experience; 2],
            undead: false,
            burns: false,
            alerts: true,
        },
        baby_speed: 1.2,
        swells: None,
        gives: None,
        shuns,
        collects,
    }
}

/// A piglin. It goes for players on sight, but for those in gold armour, which the plugin
/// sees to, runs from soul fire and walks to gold ingots.
pub const PIGLIN: Animal = nether(
    16.0,
    0.35,
    5.0,
    &nether_hostile(5, Some("piglin_repellents"), &[GOLD_INGOT]),
);

/// A piglin brute. Gold and soul fire do not stop it.
pub const PIGLIN_BRUTE: Animal = nether(50.0, 0.35, 7.0, &nether_hostile(20, None, &[]));

/// A hoglin. It runs from warped fungus and nether portals.
pub const HOGLIN: Animal = nether(
    40.0,
    0.3,
    6.0,
    &nether_hostile(5, Some("hoglin_repellents"), &[]),
);
