//! Which mobs a conduit hunts, as in vanilla. The plugin looks for them and hurts them.

use orewyn::prelude::*;

/// The frame blocks with which a conduit hunts: all of them.
pub const CONDUIT_HUNT_FRAME: u8 = 42;

/// Vanilla's `Enemy` types, without `minecraft:`.
const ENEMIES: &str = "blaze bogged breeze cave_spider creaking creeper drowned elder_guardian \
    ender_dragon enderman endermite evoker frostbite ghast giant guardian hoglin husk illusioner \
    magma_cube parched phantom piglin piglin_brute pillager ravager shulker silverfish skeleton \
    slime spider stray vex vindicator warden witch wither wither_skeleton zoglin zombie \
    zombie_villager zombified_piglin";

/// Whether a conduit hunts mobs of `kind`, a type without `minecraft:`.
///
/// ```
/// assert!(fallow_crafting::conduit_hunts("drowned"));
/// assert!(!fallow_crafting::conduit_hunts("cod"));
/// ```
#[must_use]
pub fn conduit_hunts(kind: &str) -> bool {
    ENEMIES.split_whitespace().any(|enemy| enemy == kind)
}

/// Whether a conduit at `at` can take up a mob whose feet are in the block `feet`: one of
/// the box that reaches 8 blocks to each side.
#[must_use]
pub fn conduit_finds(at: BlockPos, feet: BlockPos) -> bool {
    [feet.x - at.x, feet.y - at.y, feet.z - at.z]
        .iter()
        .all(|off| off.abs() <= 8)
}

/// Whether a conduit at `at` holds on to its target in the block `feet`: less than 8 blocks
/// away.
///
/// ```
/// use orewyn::BlockPos;
///
/// let at = BlockPos::new(0, 0, 0);
/// assert!(fallow_crafting::conduit_keeps(at, BlockPos::new(7, 3, 0)));
/// assert!(!fallow_crafting::conduit_keeps(at, BlockPos::new(8, 0, 0)));
/// ```
#[must_use]
pub fn conduit_keeps(at: BlockPos, feet: BlockPos) -> bool {
    let [x, y, z] = [feet.x - at.x, feet.y - at.y, feet.z - at.z];
    x * x + y * y + z * z < 64
}

/// Whether a mob whose feet are in a block of `state`, such as
/// `minecraft:kelp[age=3]`, is in water.
#[must_use]
pub fn conduit_wets(state: &str) -> bool {
    let block = state.split_once('[').map_or(state, |(block, _)| block);
    matches!(
        block,
        "minecraft:water"
            | "minecraft:bubble_column"
            | "minecraft:kelp"
            | "minecraft:kelp_plant"
            | "minecraft:seagrass"
            | "minecraft:tall_seagrass"
    ) || state.contains("waterlogged=true")
}
