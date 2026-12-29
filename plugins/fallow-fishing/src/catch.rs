//! What reeling in a bite brings.

use orewyn::random::Random;

/// Whether a caught item counts for the statistic `minecraft:fish_caught`: it is in the item
/// tag `minecraft:fishes`. `tagged` says whether an item is in a tag, as `Ctx::item_tagged`
/// does with the tags of the data packs.
///
/// # Errors
///
/// The error of `tagged`.
pub fn counts_as_fish<E>(
    item: &str,
    tagged: impl FnOnce(&str, &str) -> Result<bool, E>,
) -> Result<bool, E> {
    tagged(item, "minecraft:fishes")
}

/// The experience of one caught stack: 1 to 6 points.
pub fn experience(random: &mut Random) -> u32 {
    u32::try_from(random.below(6)).map_or(1, |points| points + 1)
}

/// The velocity, in blocks a tick, of a catch that flies from the bobber to the
/// feet of its player.
#[must_use]
pub fn velocity(bobber: [f64; 3], player: [f64; 3]) -> [f64; 3] {
    let way = [0, 1, 2].map(|a| player[a] - bobber[a]);
    let far = libm::sqrt(way.iter().map(|v| v * v).sum());
    [
        way[0] * 0.1,
        way[1] * 0.1 + libm::sqrt(far) * 0.08,
        way[2] * 0.1,
    ]
}
