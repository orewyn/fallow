//! The dolphin.

use crate::behaviour::Diver;

/// The items of the `fishes` tag.
const FISH: &[&str] = &[
    "minecraft:cod",
    "minecraft:cooked_cod",
    "minecraft:salmon",
    "minecraft:cooked_salmon",
    "minecraft:pufferfish",
    "minecraft:tropical_fish",
];

/// A dolphin. As `Dolphin`.
///
/// `ponytail:` it plays with these items only, not with any: a type names what its mind is
/// told of, 64 at most. Upgrade path: a type that wants every item.
pub const DOLPHIN: Diver = Diver {
    health: 10.0,
    damage: 3.0,
    food: FISH,
    toys: &[
        "minecraft:apple",
        "minecraft:bamboo",
        "minecraft:bone",
        "minecraft:bowl",
        "minecraft:cod",
        "minecraft:egg",
        "minecraft:feather",
        "minecraft:ink_sac",
        "minecraft:kelp",
        "minecraft:leather",
        "minecraft:nautilus_shell",
        "minecraft:rotten_flesh",
        "minecraft:salmon",
        "minecraft:stick",
        "minecraft:tropical_fish",
    ],
};
