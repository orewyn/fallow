//! The monsters of vanilla 26.4.1 that the part runs, each as the numbers that differ.
//!
//! `ponytail:` they are born with no armour of their own and leave the difficulty out, a zombie
//! calls no reinforcements, and neither it nor a husk turns into another under water.
//! Upgrade path: Fallow#250 and Fallow#286.

use orewyn::chunks::mobs::Monster;

use crate::behaviour::{Animal, Fights, Gives, Hostile, Lasts};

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
        climbs: false,
        leaps: false,
        calm_in_light: false,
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
            lasts: Lasts::LocalPoint(140),
        }),
        climbs: false,
        leaps: false,
        calm_in_light: false,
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
        climbs: false,
        leaps: false,
        calm_in_light: false,
    }),
    ..WILD
};

/// A spider. It climbs walls, leaps at whom it goes for and is calm in the light.
pub const SPIDER: Animal = Animal {
    health: Some(16.0),
    speed: 0.3,
    stroll: 0.8,
    fights: Some(Fights {
        damage: 2.0,
        chase: 1.0,
        tamed_health: 16.0,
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
        swells: None,
        gives: None,
        climbs: true,
        leaps: true,
        calm_in_light: true,
    }),
    ..WILD
};

/// A cave spider: a smaller spider whose bite poisons on normal and hard.
pub const CAVE_SPIDER: Animal = Animal {
    health: Some(12.0),
    fights: Some(Fights {
        damage: 2.0,
        chase: 1.0,
        tamed_health: 12.0,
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
        swells: None,
        gives: Some(Gives {
            effect: "minecraft:poison",
            lasts: Lasts::Difficulty {
                normal: 140,
                hard: 300,
            },
        }),
        climbs: true,
        leaps: true,
        calm_in_light: true,
    }),
    ..SPIDER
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
