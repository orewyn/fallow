//! The creatures of the biomes.

use orewyn::chunks::spawning::Category;

use super::{Listed, Row};

/// The animals of most green biomes.
const FARM: &[Listed] = &[
    ("sheep", 12, 4, 4),
    ("pig", 10, 4, 4),
    ("chicken", 10, 4, 4),
    ("cow", 8, 4, 4),
];

pub(super) const ROWS: &[Row] = &[
    (
        Category::Creature,
        &[&[("donkey", 1, 1, 2), ("rabbit", 2, 2, 6), ("sheep", 2, 2, 4)]],
        &["meadow"],
    ),
    (
        Category::Creature,
        &[&[("frog", 10, 2, 5)]],
        &["mangrove_swamp"],
    ),
    (
        Category::Creature,
        &[&[("goat", 5, 1, 3)]],
        &["frozen_peaks", "jagged_peaks"],
    ),
    (
        Category::Creature,
        &[&[("mooshroom", 8, 4, 8)]],
        &["mushroom_fields"],
    ),
    (
        Category::Creature,
        &[&[("pig", 1, 1, 2), ("rabbit", 2, 2, 6), ("sheep", 2, 2, 4)]],
        &["cherry_grove"],
    ),
    (
        Category::Creature,
        &[&[("polar_bear", 1, 1, 2)]],
        &["deep_frozen_ocean", "frozen_ocean"],
    ),
    (
        Category::Creature,
        &[&[("rabbit", 4, 2, 3), ("goat", 5, 1, 3)]],
        &["snowy_slopes"],
    ),
    (
        Category::Creature,
        &[&[("rabbit", 10, 2, 3), ("polar_bear", 1, 1, 2)]],
        &["ice_spikes", "snowy_plains"],
    ),
    (
        Category::Creature,
        &[&[("rabbit", 12, 2, 3), ("camel", 1, 1, 1)]],
        &["desert"],
    ),
    (
        Category::Creature,
        &[FARM],
        &["birch_forest", "dark_forest", "old_growth_birch_forest"],
    ),
    (
        Category::Creature,
        &[FARM, &[("armadillo", 6, 1, 2)]],
        &["badlands", "eroded_badlands"],
    ),
    (
        Category::Creature,
        &[FARM, &[("armadillo", 6, 1, 2), ("wolf", 2, 4, 8)]],
        &["wooded_badlands"],
    ),
    (
        Category::Creature,
        &[
            FARM,
            &[
                ("chicken", 10, 4, 4),
                ("parrot", 40, 1, 2),
                ("panda", 1, 1, 2),
            ],
        ],
        &["jungle"],
    ),
    (
        Category::Creature,
        &[
            FARM,
            &[
                ("chicken", 10, 4, 4),
                ("parrot", 40, 1, 2),
                ("panda", 80, 1, 2),
            ],
        ],
        &["bamboo_jungle"],
    ),
    (
        Category::Creature,
        &[FARM, &[("chicken", 10, 4, 4), ("wolf", 8, 2, 4)]],
        &["sparse_jungle"],
    ),
    (
        Category::Creature,
        &[FARM, &[("frog", 10, 2, 5)]],
        &["swamp"],
    ),
    (
        Category::Creature,
        &[
            FARM,
            &[
                ("horse", 1, 2, 6),
                ("donkey", 1, 1, 1),
                ("armadillo", 10, 2, 3),
            ],
        ],
        &["savanna", "windswept_savanna"],
    ),
    (
        Category::Creature,
        &[
            FARM,
            &[
                ("horse", 1, 2, 6),
                ("donkey", 1, 1, 1),
                ("armadillo", 10, 2, 3),
                ("llama", 8, 4, 4),
                ("wolf", 8, 4, 8),
            ],
        ],
        &["savanna_plateau"],
    ),
    (
        Category::Creature,
        &[FARM, &[("horse", 5, 2, 6), ("donkey", 1, 1, 3)]],
        &["plains", "sunflower_plains"],
    ),
    (
        Category::Creature,
        &[FARM, &[("llama", 5, 4, 6)]],
        &[
            "windswept_forest",
            "windswept_gravelly_hills",
            "windswept_hills",
        ],
    ),
    (
        Category::Creature,
        &[FARM, &[("rabbit", 4, 2, 3)]],
        &["flower_forest"],
    ),
    (
        Category::Creature,
        &[FARM, &[("rabbit", 4, 2, 4), ("fox", 4, 2, 4)]],
        &["dappled_forest"],
    ),
    (
        Category::Creature,
        &[FARM, &[("wolf", 5, 4, 4)]],
        &["forest"],
    ),
    (
        Category::Creature,
        &[
            FARM,
            &[("wolf", 8, 4, 4), ("rabbit", 4, 2, 3), ("fox", 8, 2, 4)],
        ],
        &[
            "old_growth_pine_taiga",
            "old_growth_spruce_taiga",
            "snowy_taiga",
            "taiga",
        ],
    ),
    (
        Category::Creature,
        &[&[("strider", 60, 1, 2)]],
        &[
            "basalt_deltas",
            "crimson_forest",
            "nether_wastes",
            "soul_sand_valley",
            "warped_forest",
        ],
    ),
    (Category::Creature, &[&[("turtle", 5, 2, 5)]], &["beach"]),
    (
        Category::Creature,
        &[&[("wolf", 1, 1, 1), ("rabbit", 8, 2, 3), ("fox", 4, 2, 4)]],
        &["grove"],
    ),
];
