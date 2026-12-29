//! Bone meal on a grass block brings up the flowers of the biome, and on a tall flower it
//! drops one more.

use orewyn::test::prelude::*;

/// The steps between two doses.
const APART: u64 = 5;
const DOSES: u64 = 12;
const LAST: u64 = 10 + DOSES * APART;

/// A player with bone meal on the arena.
fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .console(1, "gamemode creative alice")
        .console(1, "give alice minecraft:bone_meal 64")
}

#[test]
fn bone_meal_on_grass_brings_up_the_flowers_of_plains() {
    let mut scenario = arena().console(2, "fill -3 63 -3 3 63 3 minecraft:grass_block");
    for dose in 0..DOSES {
        let step = 10 + dose * APART;
        scenario = scenario.at(step, "alice", Action::Use(0, 63, 0, Face::Up));
    }
    for x in -3..=3 {
        for z in -3..=3 {
            scenario = scenario.observe_block(LAST, "alice", x, 64, z);
        }
    }
    scenario.steps(LAST + 2).assert(|view| {
        let seen = view.blocks("alice").join(" ");
        // What the flower feature of plains places.
        let flowers = [
            "dandelion",
            "poppy",
            "azure_bluet",
            "oxeye_daisy",
            "cornflower",
            "tulip",
        ];
        assert!(flowers.iter().any(|f| seen.contains(f)), "{seen}");
    });
}

#[test]
fn bone_meal_on_a_tall_flower_drops_one() {
    arena()
        .watch_entities("alice")
        .console(2, "setblock 2 64 0 minecraft:sunflower[half=lower] strict")
        .console(2, "setblock 2 65 0 minecraft:sunflower[half=upper] strict")
        .at(10, "alice", Action::Use(2, 64, 0, Face::Up))
        .observe_block(30, "alice", 2, 64, 0)
        .steps(32)
        .assert(|view| {
            let seen = view.blocks("alice").join(" ");
            assert!(seen.contains("sunflower"), "{seen}");
            let entities = view.entities("alice");
            let dropped = entities.iter().any(|e| e.kind == "item");
            assert!(dropped, "{entities:?}");
        });
}
