//! What a player sees of the stray cats and ocelots that appear by themselves.

use orewyn::test::prelude::*;

fn arena() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("fallow:mobs")
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamemode creative alice")
}

#[test]
fn a_stray_cat_appears_in_a_village_with_beds() {
    let mut scenario = arena();
    for z in 1..=5 {
        for (x, part) in [(2, "foot"), (3, "head")] {
            let bed = format!("setblock {x} 64 {z} minecraft:red_bed[part={part},facing=east]");
            scenario = scenario.console(1, &bed);
        }
    }
    // The try of the first minute.
    scenario.steps(1_300).assert(|view| {
        let seen = view.entities("alice");
        assert!(seen.iter().any(|s| s.kind == "cat"), "{seen:?}");
    });
}

#[test]
fn an_ocelot_appears_in_a_jungle() {
    arena()
        // `/fillbiome` is a command of the part `fallow-commands`.
        .sibling("fallow-commands")
        .console(1, "gamerule max_block_modifications 1000000")
        .console(2, "fillbiome -48 60 -48 47 67 47 minecraft:jungle")
        .console(2, "fill -48 63 -48 47 63 47 minecraft:grass_block")
        .steps(4_000)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "ocelot"), "{seen:?}");
        });
}
