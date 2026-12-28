//! The monsters of the Nether and the End, and of the structures that keep their own.

use orewyn::chunks::spawning::Category;

use super::{Listed, Row};

pub(super) const ROWS: &[Row] = &[
    (
        Category::Monster,
        &[&[("ghast", 40, 1, 1), ("magma_cube", 100, 2, 5)]],
        &["basalt_deltas"],
    ),
    (
        Category::Monster,
        &[&[
            ("zombified_piglin", 1, 2, 4),
            ("hoglin", 9, 3, 4),
            ("piglin", 5, 3, 4),
        ]],
        &["crimson_forest"],
    ),
    (
        Category::Monster,
        &[&[("enderman", 10, 4, 4)]],
        &[
            "end_barrens",
            "end_highlands",
            "end_midlands",
            "small_end_islands",
            "the_end",
        ],
    ),
    (
        Category::Monster,
        &[&[
            ("ghast", 50, 4, 4),
            ("zombified_piglin", 100, 4, 4),
            ("magma_cube", 2, 4, 4),
            ("enderman", 1, 4, 4),
            ("piglin", 15, 4, 4),
        ]],
        &["nether_wastes"],
    ),
    (
        Category::Monster,
        &[&[
            ("skeleton", 20, 5, 5),
            ("ghast", 50, 4, 4),
            ("enderman", 1, 4, 4),
        ]],
        &["soul_sand_valley"],
    ),
    (
        Category::Monster,
        &[&[("enderman", 1, 4, 4)]],
        &["warped_forest"],
    ),
];

/// The structures whose monsters replace those of their biomes, and whether that holds
/// within their pieces only.
pub(super) const STRUCTURES: &[(&str, bool, &[Listed])] = &[
    (
        "fortress",
        true,
        &[
            ("blaze", 10, 2, 3),
            ("zombified_piglin", 5, 4, 4),
            ("wither_skeleton", 8, 5, 5),
            ("skeleton", 2, 5, 5),
            ("magma_cube", 3, 4, 4),
        ],
    ),
    ("monument", false, &[("guardian", 1, 2, 4)]),
    ("pillager_outpost", false, &[("pillager", 1, 1, 1)]),
    ("swamp_hut", true, &[("witch", 1, 1, 1)]),
];
