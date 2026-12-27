//! The features step of the provider.

use alloc::collections::BTreeSet;

use orewyn::chunks::provider::{WorldCtx, WorldGenerator};
use orewyn::chunks::{Chunk, Status};

use super::{empty, serve_one, setup};

mod trees;

#[test]
fn a_chunk_has_ores_and_is_the_same_whatever_was_generated_before() {
    let (g, blocks, biomes) = setup();
    let world = WorldCtx {
        world: "minecraft:overworld".into(),
        seed: 1,
        structures: false,
        dimension: "minecraft:overworld".into(),
        preset: orewyn::chunks::Preset::Normal,
    };
    let make = |x, z| serve_one(&g, &world, (x, z));
    let first = make(3, -2);
    assert_eq!(first.status, Status::Full);
    let names = |c: &Chunk| -> BTreeSet<String> {
        (-64..100)
            .flat_map(|y| (0..256).map(move |i| (48 + i % 16, y, -32 + i / 16)))
            .filter_map(|(x, y, z)| blocks.block_name(c.block(x, y, z)?).map(str::to_owned))
            .collect()
    };
    let bare = empty(&blocks, &biomes, 3, -2);
    let terrain = names(&g.generate(&world, bare, Status::Carvers, &[]).unwrap());
    let decorated = names(&first);
    for ore in ["minecraft:copper_ore", "minecraft:iron_ore"] {
        assert!(decorated.contains(ore), "{ore} in {decorated:?}");
        assert!(!terrain.contains(ore), "{ore} before the features step");
    }
    // Neighbours asked for first must not change the answer.
    make(2, -2);
    make(4, -1);
    let again = make(3, -2);
    assert_eq!(first.sections, again.sections);
    assert_eq!(first.heightmaps, again.heightmaps);
}

#[test]
fn a_forest_chunk_has_trees_and_grass() {
    let (g, blocks, _) = setup();
    let world = WorldCtx {
        world: "minecraft:overworld".into(),
        seed: 12345,
        structures: false,
        dimension: "minecraft:overworld".into(),
        preset: orewyn::chunks::Preset::Normal,
    };
    // Chunks of the forest around the spawn of this seed.
    let mut names = BTreeSet::new();
    for (cx, cz) in [(5, -3), (6, -2), (7, -1)] {
        let chunk = serve_one(&g, &world, (cx, cz));
        for y in 60..200 {
            for i in 0..256 {
                let id = chunk.block(cx * 16 + i % 16, y, cz * 16 + i / 16).unwrap();
                names.insert(blocks.block_name(id).unwrap().to_owned());
            }
        }
    }
    for wanted in [
        "minecraft:dark_oak_log",
        "minecraft:dark_oak_leaves",
        "minecraft:short_grass",
    ] {
        assert!(names.contains(wanted), "{wanted} in {names:?}");
    }
}
