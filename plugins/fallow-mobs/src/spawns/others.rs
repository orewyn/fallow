//! The other lists of the biomes: bats, axolotls and what lives in water.

use orewyn::chunks::spawning::Category;

use super::Row;

/// The biomes of the overworld that have bats and glow squid.
const OVERWORLD: &[&str] = &[
    "badlands",
    "bamboo_jungle",
    "beach",
    "birch_forest",
    "cherry_grove",
    "cold_ocean",
    "dappled_forest",
    "dark_forest",
    "deep_cold_ocean",
    "deep_frozen_ocean",
    "deep_lukewarm_ocean",
    "deep_ocean",
    "desert",
    "dripstone_caves",
    "eroded_badlands",
    "flower_forest",
    "forest",
    "frozen_ocean",
    "frozen_peaks",
    "frozen_river",
    "grove",
    "ice_spikes",
    "jagged_peaks",
    "jungle",
    "lukewarm_ocean",
    "lush_caves",
    "mangrove_swamp",
    "meadow",
    "mushroom_fields",
    "ocean",
    "old_growth_birch_forest",
    "old_growth_pine_taiga",
    "old_growth_spruce_taiga",
    "pale_garden",
    "plains",
    "river",
    "savanna",
    "savanna_plateau",
    "snowy_beach",
    "snowy_plains",
    "snowy_slopes",
    "snowy_taiga",
    "sparse_jungle",
    "stony_peaks",
    "stony_shore",
    "sunflower_plains",
    "swamp",
    "taiga",
    "warm_ocean",
    "windswept_forest",
    "windswept_gravelly_hills",
    "windswept_hills",
    "windswept_savanna",
    "wooded_badlands",
];

pub(super) const ROWS: &[Row] = &[
    // The ocelots of the jungles, and the share of the monsters that the part does not list.
    (
        Category::Monster,
        &[&[("ocelot", 2, 1, 3), ("", 515, 1, 1)]],
        &["jungle"],
    ),
    (
        Category::Monster,
        &[&[("ocelot", 2, 1, 1), ("", 515, 1, 1)]],
        &["bamboo_jungle"],
    ),
    (Category::Ambient, &[&[("bat", 10, 8, 8)]], OVERWORLD),
    (
        Category::Ambient,
        &[&[("bat", 10, 8, 8)]],
        &["ice_caves", "sulfur_caves"],
    ),
    (
        Category::Axolotls,
        &[&[("axolotl", 10, 4, 6)]],
        &["lush_caves"],
    ),
    (
        Category::UndergroundWaterCreature,
        &[&[("glow_squid", 10, 2, 4)]],
        &["ice_caves"],
    ),
    (
        Category::UndergroundWaterCreature,
        &[&[("glow_squid", 10, 4, 6)]],
        OVERWORLD,
    ),
    (
        Category::WaterAmbient,
        &[&[
            ("cod", 8, 3, 6),
            ("pufferfish", 5, 1, 3),
            ("tropical_fish", 25, 8, 8),
        ]],
        &["deep_lukewarm_ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[("cod", 10, 3, 6)]],
        &["deep_ocean", "ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[
            ("cod", 15, 3, 6),
            ("pufferfish", 5, 1, 3),
            ("tropical_fish", 25, 8, 8),
        ]],
        &["lukewarm_ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[("cod", 15, 3, 6), ("salmon", 15, 1, 5)]],
        &["cold_ocean", "deep_cold_ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[("pufferfish", 15, 1, 3), ("tropical_fish", 25, 8, 8)]],
        &["warm_ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[("salmon", 5, 1, 5)]],
        &["frozen_river", "river"],
    ),
    (
        Category::WaterAmbient,
        &[&[("salmon", 15, 1, 5)]],
        &["deep_frozen_ocean", "frozen_ocean"],
    ),
    (
        Category::WaterAmbient,
        &[&[("tropical_fish", 25, 8, 8)]],
        &["lush_caves", "mangrove_swamp"],
    ),
    (
        Category::WaterCreature,
        &[&[
            ("nautilus", 5, 1, 1),
            ("squid", 10, 4, 4),
            ("dolphin", 2, 1, 2),
        ]],
        &["warm_ocean"],
    ),
    (
        Category::WaterCreature,
        &[&[
            ("squid", 1, 1, 4),
            ("dolphin", 1, 1, 2),
            ("nautilus", 5, 1, 1),
        ]],
        &["deep_ocean", "ocean"],
    ),
    (
        Category::WaterCreature,
        &[&[("squid", 1, 1, 4), ("nautilus", 2, 1, 1)]],
        &["deep_frozen_ocean", "frozen_ocean"],
    ),
    (
        Category::WaterCreature,
        &[&[("squid", 2, 1, 4)]],
        &["frozen_river", "river"],
    ),
    (
        Category::WaterCreature,
        &[&[("squid", 3, 1, 4), ("nautilus", 2, 1, 1)]],
        &["cold_ocean", "deep_cold_ocean"],
    ),
    (
        Category::WaterCreature,
        &[&[
            ("squid", 8, 1, 4),
            ("dolphin", 2, 1, 2),
            ("nautilus", 5, 1, 1),
        ]],
        &["deep_lukewarm_ocean"],
    ),
    (
        Category::WaterCreature,
        &[&[
            ("squid", 10, 1, 2),
            ("dolphin", 2, 1, 2),
            ("nautilus", 5, 1, 1),
        ]],
        &["lukewarm_ocean"],
    ),
];
