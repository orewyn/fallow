//! What reeling in a bite brings: `FishingHook.retrieve`.

use orewyn::random::Random;

/// The items that count as a caught fish: vanilla's `#fishes`.
const FISHES: [&str; 4] = [
    "minecraft:cod",
    "minecraft:salmon",
    "minecraft:tropical_fish",
    "minecraft:pufferfish",
];

/// Whether a caught item counts for the statistic `minecraft:fish_caught`.
#[must_use]
pub fn counts_as_fish(item: &str) -> bool {
    FISHES.contains(&item)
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
