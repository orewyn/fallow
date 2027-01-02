//! The generator follows the biome tags of the world's data packs.

use orewyn::test::prelude::*;

/// Vanilla's nearest village of the taiga from 0 0 for seed 4242 (see `locate.rs`).
const VANILLA: u32 = 502;

#[test]
fn a_pack_that_adds_biomes_to_a_structure_tag_moves_its_structures() {
    Scenario::new()
        .plugin_under_test()
        .worlds(["a"])
        .data_pack(
            "data/minecraft/tags/worldgen/biome/has_structure/village_taiga.json",
            r##"{"values":["#minecraft:is_overworld"]}"##,
        )
        .generated_world("a", "fallow:world-gen", 4242)
        .player("alice")
        .operator("alice", 2)
        // ponytail: 600 steps, so that the first chunks of a debug build are there.
        .at(
            600,
            "alice",
            Action::Command(
                "execute positioned 0 0 0 run locate structure minecraft:village_taiga".into(),
            ),
        )
        .steps(900)
        .assert(|view| {
            let said = view.messages("alice").join("\n");
            let away = said
                .split("The nearest minecraft:village_taiga is at ")
                .nth(1)
                .and_then(|line| line.split('(').nth(1))
                .and_then(|rest| rest.split(' ').next())
                .and_then(|n| n.parse::<u32>().ok());
            assert!(away.is_some_and(|away| away < VANILLA), "{said}");
        });
}
