//! The turtle, as `Turtle` of vanilla 26.4.1.

use crate::behaviour::Amphibian;

/// A turtle. It follows seagrass, breeds by it and lays eggs on its home beach.
///
/// `ponytail:` clients see no egg on its back and no digging, it does not travel far from the
/// shore and goes home only with an egg. Upgrade path: the `has_egg` and `laying_egg` looks in
/// Orewyn ([orewyn#4145](https://github.com/orewyn/orewyn/issues/4145)).
pub const TURTLE: Amphibian = Amphibian {
    health: 30.0,
    damage: 0.0,
    food: &["#minecraft:turtle_food"],
    hunts: &[],
    hates: &[],
    variants: &[],
    rare: "",
    rare_one_in: 1,
    land: 0.1,
    nests: true,
};
