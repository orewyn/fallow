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
    // Far from the spawn point and high above the floor, so that every block of it is far
    // enough for a mob to appear. The harness loads 2 chunks around a player, and `fill`
    // refuses chunks that are not loaded.
    arena()
        // `/fillbiome` is a command of the part `fallow-commands`.
        .sibling("fallow-commands")
        .console(2, "tp alice 200.5 100 200.5")
        // Few enough layers for the most blocks that one command changes.
        .console(100, "fillbiome 160 60 160 239 64 239 minecraft:jungle")
        .console(100, "fill 160 63 160 239 63 239 minecraft:grass_block")
        .steps(5_000)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(seen.iter().any(|s| s.kind == "ocelot"), "{seen:?}");
        });
}
