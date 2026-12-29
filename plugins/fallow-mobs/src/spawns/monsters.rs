//! The monsters of the biomes of the overworld.

use orewyn::chunks::spawning::Category;

use super::{Listed, Row};

/// Spiders, which most lists of the overworld start with.
const SPIDER: &[Listed] = &[("spider", 100, 4, 4)];
/// The zombies of most biomes.
const ZOMBIES: &[Listed] = &[("zombie", 95, 4, 4), ("zombie_villager", 5, 1, 1)];
/// The skeletons of most biomes.
const SKELETON: &[Listed] = &[("skeleton", 100, 4, 4)];
/// What follows them in every list of the overworld.
const USUAL: &[Listed] = &[
    ("creeper", 100, 4, 4),
    ("slime", 100, 4, 4),
    ("enderman", 10, 1, 4),
    ("witch", 5, 1, 1),
];
/// What a frozen biome adds.
const STRAYS: &[Listed] = &[("frostbite", 25, 4, 4), ("stray", 95, 4, 4)];

pub(super) const ROWS: &[Row] = &[
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL],
        &[
            "badlands",
            "beach",
            "birch_forest",
            "cherry_grove",
            "dappled_forest",
            "dark_forest",
            "eroded_badlands",
            "flower_forest",
            "forest",
            "grove",
            "lush_caves",
            "meadow",
            "old_growth_birch_forest",
            "old_growth_spruce_taiga",
            "pale_garden",
            "snowy_beach",
            "snowy_taiga",
            "sparse_jungle",
            "stony_peaks",
            "stony_shore",
            "taiga",
            "windswept_forest",
            "windswept_gravelly_hills",
            "windswept_hills",
            "wooded_badlands",
        ],
    ),
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL, &[("ocelot", 2, 1, 1)]],
        &["bamboo_jungle"],
    ),
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL, &[("drowned", 5, 1, 1)]],
        &[
            "cold_ocean",
            "deep_cold_ocean",
            "deep_lukewarm_ocean",
            "deep_ocean",
            "lukewarm_ocean",
            "ocean",
        ],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            ZOMBIES,
            SKELETON,
            USUAL,
            &[("drowned", 5, 1, 1)],
            STRAYS,
        ],
        &["deep_frozen_ocean", "frozen_ocean"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            &[
                ("zombie", 19, 4, 4),
                ("zombie_villager", 1, 1, 1),
                ("skeleton", 50, 4, 4),
            ],
            USUAL,
            &[("husk", 80, 4, 4), ("parched", 50, 4, 4)],
        ],
        &["desert"],
    ),
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL, &[("drowned", 95, 4, 4)]],
        &["dripstone_caves"],
    ),
    (
        Category::Monster,
        &[STRAYS, SPIDER, ZOMBIES, SKELETON, USUAL],
        &["frozen_peaks"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            ZOMBIES,
            SKELETON,
            USUAL,
            &[("drowned", 1, 1, 1)],
            STRAYS,
        ],
        &["frozen_river"],
    ),
    (
        Category::Monster,
        &[
            &[
                ("creeper", 100, 4, 4),
                ("skeleton", 90, 4, 4),
                ("stray", 10, 4, 4),
                ("frostbite", 50, 4, 4),
                ("slime", 100, 4, 4),
            ],
            SPIDER,
            &[
                ("zombie", 50, 4, 4),
                ("enderman", 10, 1, 4),
                ("witch", 5, 1, 1),
                ("zombie_villager", 5, 1, 1),
            ],
        ],
        &["ice_caves"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            ZOMBIES,
            &[("skeleton", 20, 4, 4)],
            USUAL,
            &[("stray", 80, 4, 4), ("frostbite", 25, 4, 4)],
        ],
        &["ice_spikes"],
    ),
    (
        Category::Monster,
        &[
            &[("frostbite", 10, 4, 4), ("stray", 95, 4, 4)],
            SPIDER,
            ZOMBIES,
            SKELETON,
            USUAL,
        ],
        &["jagged_peaks", "snowy_slopes"],
    ),
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL, &[("ocelot", 2, 1, 3)]],
        &["jungle"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            ZOMBIES,
            &[("skeleton", 70, 4, 4)],
            USUAL,
            &[("slime", 1, 1, 1), ("bogged", 30, 4, 4)],
        ],
        &["mangrove_swamp", "swamp"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            &[("zombie", 100, 4, 4), ("zombie_villager", 25, 1, 1)],
            SKELETON,
            USUAL,
        ],
        &["old_growth_pine_taiga"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            &[
                ("zombie", 90, 4, 4),
                ("zombie_villager", 5, 1, 1),
                ("zombie_horse", 5, 1, 1),
            ],
            SKELETON,
            USUAL,
        ],
        &[
            "plains",
            "savanna",
            "savanna_plateau",
            "sunflower_plains",
            "windswept_savanna",
        ],
    ),
    (
        Category::Monster,
        &[SPIDER, ZOMBIES, SKELETON, USUAL, &[("drowned", 100, 1, 1)]],
        &["river"],
    ),
    (
        Category::Monster,
        &[
            SPIDER,
            &[
                ("zombie", 90, 4, 4),
                ("zombie_villager", 5, 1, 1),
                ("zombie_horse", 5, 1, 1),
                ("skeleton", 20, 4, 4),
            ],
            USUAL,
            &[("stray", 80, 4, 4), ("frostbite", 10, 4, 4)],
        ],
        &["snowy_plains"],
    ),
    (
        Category::Monster,
        &[&[
            ("sulfur_cube", 100, 2, 4),
            ("creeper", 50, 2, 2),
            ("skeleton", 50, 2, 2),
            ("slime", 25, 1, 1),
            ("cave_spider", 20, 1, 1),
            ("zombie", 50, 2, 2),
            ("enderman", 10, 1, 1),
            ("witch", 1, 1, 1),
            ("zombie_villager", 5, 1, 1),
        ]],
        &["sulfur_caves"],
    ),
    (
        Category::Monster,
        &[&[("drowned", 5, 1, 1)], SPIDER, ZOMBIES, SKELETON, USUAL],
        &["warm_ocean"],
    ),
];
