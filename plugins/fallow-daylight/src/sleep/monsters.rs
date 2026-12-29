//! The monsters that keep a player awake, as with orewyn's beds.

use orewyn::prelude::*;

/// Vanilla's `Monster`s. A zombified piglin only counts when angry, which a plugin cannot
/// ask.
const MONSTERS: &[&str] = &[
    "blaze",
    "bogged",
    "breeze",
    "cave_spider",
    "creaking",
    "creeper",
    "drowned",
    "elder_guardian",
    "enderman",
    "endermite",
    "evoker",
    "giant",
    "guardian",
    "hoglin",
    "husk",
    "illusioner",
    "parched",
    "piglin",
    "piglin_brute",
    "pillager",
    "ravager",
    "silverfish",
    "skeleton",
    "spider",
    "stray",
    "vex",
    "vindicator",
    "warden",
    "witch",
    "wither",
    "wither_skeleton",
    "zoglin",
    "zombie",
    "zombie_villager",
];

/// How far from the middle of the head of a bed a monster counts: across and up or down.
const ACROSS: f64 = 8.0;
const UP: f64 = 5.0;
/// Covers the corners of that box.
const RADIUS: f64 = 13.0;

/// Whether a monster is near the bed whose head is at `head`.
pub(super) fn near(ctx: &Ctx, world: WorldHandle, head: BlockPos) -> Result<bool, Error> {
    let [x, y, z] = [head.x, head.y, head.z].map(f64::from);
    let mobs = ctx.mobs_near(world, [x + 0.5, y, z + 0.5], RADIUS)?;
    Ok(mobs.iter().any(|mob| {
        (mob.position.x - x - 0.5).abs() <= ACROSS
            && (mob.position.y - y).abs() <= UP
            && (mob.position.z - z - 0.5).abs() <= ACROSS
            && MONSTERS.contains(&mob.kind.as_str())
    }))
}
