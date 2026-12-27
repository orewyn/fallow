//! What a player sees of the commands that change the world and move players.

use orewyn::test::prelude::*;

use crate::commands::said;

#[test]
fn blocks_are_set_and_filled_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let lines = [
        "setblock 2 100 2 stone",
        "setblock 2 100 2 stone",
        "fill 0 101 0 2 103 2 glass hollow",
        "fill 0 101 0 2 103 2 dirt replace glass",
        "fill 0 101 0 2 103 2 oak_planks keep",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(45).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Changed the block at 2, 100, 2",
            "Could not set the block",
            "Successfully filled 26 block(s)",
            "Successfully filled 1 block(s)",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn biomes_are_filled_and_replaced_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let lines = [
        "fillbiome 0 100 0 1 101 1 desert",
        "fillbiome 0 100 0 1 101 1 desert",
        "fillbiome 0 100 0 2 101 1 swamp replace minecraft:desert",
        // A tag that names other tags does not hold the swamp; one of its own does.
        "fillbiome 0 100 0 1 101 1 taiga replace #minecraft:is_ocean",
        "fillbiome 0 100 0 0 100 0 taiga replace #minecraft:allows_surface_slime_spawns",
        "fillbiome 0 100 0 1 101 1 nowhere",
        "fillbiome 0 100 0 1 101 1 desert replace #nothing",
        "gamerule max_block_modifications 7",
        "fillbiome 0 100 0 1 101 1 desert",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(65).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "8 biome entry/entries set between 0, 100, 0 and 1, 101, 1",
            "No biome entries were changed",
            "8 biome entry/entries set between 0, 100, 0 and 2, 101, 1",
            "1 biome entry/entries set between 0, 100, 0 and 0, 100, 0",
            "Can't find element 'minecraft:nowhere' of type 'minecraft:worldgen/biome'",
            "Can't find tag 'minecraft:nothing' of type 'minecraft:worldgen/biome'",
            "Too many blocks in the specified volume (maximum 7, but specified 8)",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn the_default_game_mode_is_set_with_vanillas_words() {
    Scenario::new()
        .plugin_under_test()
        .player("alice")
        .operator("alice", 4)
        .at(
            10,
            "alice",
            Action::Command("defaultgamemode creative".into()),
        )
        .steps(20)
        .assert(|view| {
            let said = said(view, "alice");
            let message = "The default game mode is now Creative Mode";
            assert!(said.contains(message), "{said}");
        });
}

#[test]
fn players_are_teleported_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
    let lines = ["tp 5 100 5", "tp bob alice", "teleport alice bob"];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 10, "alice", Action::Command(line.into()));
    }
    scenario.steps(45).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Teleported alice to 5.500000, 100.000000, 5.500000",
            "Teleported bob to alice",
            "Teleported alice to bob",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}
