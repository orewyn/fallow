//! The axolotl of vanilla 26.4.1.

use crate::behaviour::Amphibian;

/// An axolotl. It hunts what lives in water, follows buckets of tropical fish and breeds by them.
pub const AXOLOTL: Amphibian = Amphibian {
    health: 14.0,
    damage: 2.0,
    food: &["minecraft:tropical_fish_bucket"],
    hunts: &[
        "cod",
        "glow_squid",
        "pufferfish",
        "salmon",
        "squid",
        "tadpole",
        "tropical_fish",
    ],
    // ponytail: the drowned and the guardians have no body in orewyn yet, so it sees none.
    // Upgrade path: their bodies.
    hates: &["drowned", "elder_guardian", "guardian"],
    variants: &["lucy", "wild", "gold", "cyan"],
    rare: "blue",
    rare_one_in: 1_200,
    land: 0.15,
    nests: false,
};
