use crate::behaviour::{Animal, Wild};

/// The items of the `fox_food` tag.
const BERRIES: &[&str] = &["minecraft:sweet_berries", "minecraft:glow_berries"];

/// A fox. It sleeps by day, shuns players who do not sneak, pounces on small animals, eats
/// berries off bushes and carries what it finds.
///
/// `ponytail:` no crouching or pouncing pose, no face in the snow, and it does not eat what
/// it carries. Upgrade path: the SDK shows those poses and can use up a held item.
pub const FOX: Animal = Animal {
    health: Some(10.0),
    fights: None,
    flight: None,
    hive: false,
    perches: false,
    panic: 2.2,
    speed: 0.3,
    stroll: 1.0,
    tempt: 1.0,
    follow_parent: 1.25,
    feeds: BERRIES,
    food: &[],
    tamed_by: None,
    shy: false,
    curls: false,
    grazes: false,
    lays: false,
    hare: None,
    guards: None,
    hostile: None,
    wild: Some(&Wild {
        hunts: &["chicken", "rabbit"],
        damage: 2.0,
        shuns: &["wolf", "polar_bear"],
        bushes: &["minecraft:sweet_berry_bush"],
        eats: BERRIES,
        finds: &[
            "minecraft:sweet_berries",
            "minecraft:glow_berries",
            "minecraft:chicken",
            "minecraft:rabbit",
            "minecraft:egg",
            "minecraft:emerald",
            "minecraft:feather",
            "minecraft:leather",
            "minecraft:rabbit_foot",
            "minecraft:rabbit_hide",
            "minecraft:wheat",
        ],
        gear: &[
            ("minecraft:emerald", 25),
            ("minecraft:egg", 25),
            ("minecraft:rabbit_foot", 20),
            ("minecraft:rabbit_hide", 20),
            ("minecraft:wheat", 10),
            ("minecraft:leather", 10),
            ("minecraft:feather", 10),
        ],
    }),
    digs: false,
    egg: None,
};
