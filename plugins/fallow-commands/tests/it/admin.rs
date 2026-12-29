//! What a player sees of the commands that tag, keep, watch, mark, summon and search.


use crate::commands::{alice, assert_said, said, two_players, typed};

#[test]
fn tags_are_added_listed_and_removed_with_vanillas_words() {
    let lines = [
        "tag alice add red",
        "tag alice add red",
        "tag alice list",
        "tag alice remove red",
        "tag alice remove red",
        "tag alice list",
    ];
    typed(alice(), 5, &lines).steps(50).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Added tag 'red' to alice",
                "Target either already has the tag or has too many tags",
                "alice has 1 tag(s): red",
                "Removed tag 'red' from alice",
                "Target does not have this tag",
                "alice has no tags",
            ],
        );
    });
}

#[test]
fn chunks_are_force_loaded_with_vanillas_words() {
    let lines = [
        "forceload add 0 0",
        "forceload add 0 0",
        "forceload query 0 0",
        "forceload add 0 0 16 16",
        "forceload remove all",
        "forceload query",
        "forceload add 0 0 4096 0",
    ];
    typed(alice(), 5, &lines).steps(55).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Marked chunk [0, 0] in orewyn:world to be force loaded",
                "No chunks were marked for force loading",
                "Chunk at [0, 0] in orewyn:world is marked for force loading",
                "Marked 3 chunks in orewyn:world from [0, 0] to [1, 1] to be force loaded",
                "Unmarked all force loaded chunks in orewyn:world",
                "No force loaded chunks were found in orewyn:world",
                "Too many chunks in the specified area (maximum 256, but specified 257)",
            ],
        );
    });
}

#[test]
fn a_spectator_views_through_another_player_and_stops() {
    let lines = [
        "spectate bob",
        "gamemode spectator",
        "spectate alice",
        "spectate bob",
        "spectate",
    ];
    typed(two_players(), 5, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "alice is not in spectator mode",
                "Cannot spectate yourself",
                "Now spectating bob",
                "No longer spectating",
            ],
        );
    });
}

#[test]
fn waypoints_are_coloured_and_listed() {
    let lines = [
        "waypoint modify bob color red",
        "waypoint modify bob color hex f00",
        "waypoint modify bob color reset",
        "waypoint modify bob style set bowtie",
        "waypoint modify bob style reset",
        "waypoint list",
    ];
    typed(two_players(), 5, &lines).steps(50).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Waypoint color is now red",
                "Waypoint color is now FF0000",
                "Reset waypoint color",
                "Waypoint style changed",
                "2 waypoint(s) in orewyn:world: alice, bob",
            ],
        );
    });
}

#[test]
fn mobs_and_lightning_are_summoned_and_tagged() {
    let lines = [
        "summon pig 3 100 3 {Tags:[\"penned\"]}",
        "tag @e[type=pig] list",
        "summon lightning_bolt 8 100 8",
        "summon chest_minecart",
        "summon pig 0 100 0 [1]",
    ];
    typed(alice(), 5, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Summoned new Pig",
                "minecraft:pig has 1 tag(s): penned",
                "Summoned new Lightning Bolt",
                "Unable to summon entity",
                "Incorrect argument for command",
            ],
        );
    });
}

#[test]
fn a_point_of_interest_is_located_and_a_world_without_a_generator_says_so() {
    let lines = [
        "setblock 5 100 3 bell",
        "locate poi meeting",
        "locate poi nowhere",
        "locate biome plains",
    ];
    typed(alice(), 10, &lines).steps(60).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "The nearest minecraft:meeting is at ",
                "[5, ~, 3]",
                "Can't find element 'minecraft:nowhere'",
                "the generator of this world cannot be searched",
            ],
        );
    });
}

#[test]
fn a_structure_and_a_biome_of_a_generated_world_are_located() {
    let lines = ["locate structure stronghold", "locate biome #is_overworld"];
    let world =
        alice()
            .sibling("fallow-world-gen")
            .generated_world("orewyn:world", "fallow:world-gen", 1);
    typed(world, 40, &lines).steps(120).assert(|view| {
        let said = said(view, "alice");
        assert_said(
            &said,
            &[
                "The nearest minecraft:stronghold is at ",
                "The nearest #minecraft:is_overworld (minecraft:",
                " blocks away)",
            ],
        );
    });
}
