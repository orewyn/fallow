//! What a player sees of the commands that change the world and move players.

use orewyn::test::prelude::*;

use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn blocks_are_set_and_filled_with_vanillas_words() {
    let lines = [
        "setblock 2 100 2 stone",
        "setblock 2 100 2 stone",
        "fill 0 101 0 2 103 2 glass hollow",
        "fill 0 101 0 2 103 2 dirt replace glass",
        "fill 0 101 0 2 103 2 oak_planks keep",
    ];
    typed(alice(), 5, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Changed the block at 2, 100, 2",
                "Could not set the block",
                "Successfully filled 26 block(s)",
                "Successfully filled 1 block(s)",
            ],
        );
    });
}

#[test]
fn biomes_are_filled_and_replaced_with_vanillas_words() {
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
    typed(alice(), 5, &lines).steps(65).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "8 biome entry/entries set between 0, 100, 0 and 1, 101, 1",
                "No biome entries were changed",
                "8 biome entry/entries set between 0, 100, 0 and 2, 101, 1",
                "1 biome entry/entries set between 0, 100, 0 and 0, 100, 0",
                "Can't find element 'minecraft:nowhere' of type 'minecraft:worldgen/biome'",
                "Can't find tag 'minecraft:nothing' of type 'minecraft:worldgen/biome'",
                "Too many blocks in the specified volume (maximum 7, but specified 8)",
            ],
        );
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
    let lines = ["tp 5 100 5", "tp bob alice", "teleport alice bob"];
    typed(two_players(), 10, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Teleported alice to 5.500000, 100.000000, 5.500000",
                "Teleported bob to alice",
                "Teleported alice to bob",
            ],
        );
    });
}

#[test]
fn a_block_takes_the_properties_that_are_not_given_from_its_default() {
    let lines = [
        "setblock 1 101 1 stone",
        "setblock 2 101 1 ladder[facing=east]",
        "setblock 3 101 3 ladder[facing=up]",
        "setblock 3 101 3 ladder[lit=true]",
    ];
    typed(alice(), 5, &lines)
        .observe_block(35, "alice", 2, 101, 1)
        .steps(40)
        .assert(|view| {
            let blocks = view.blocks("alice").join(";");
            assert_said(
                &blocks,
                &["2,101,1 minecraft:ladder[facing=east,waterlogged=false]"],
            );
            assert_said(
                &said(view, "alice"),
                &[
                    "Block minecraft:ladder does not accept 'up' for facing property",
                    "Block minecraft:ladder does not have property 'lit'",
                ],
            );
        });
}
