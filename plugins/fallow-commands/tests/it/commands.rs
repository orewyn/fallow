//! What a player sees of the commands that the part takes over.

use orewyn::test::prelude::*;

pub(crate) fn said(view: &View, player: &str) -> String {
    format!("{:?}", view.messages(player))
}

pub(crate) fn assert_said(said: &str, messages: &[&str]) {
    for message in messages {
        assert!(said.contains(message), "{message}: {said}");
    }
}

/// The arena with alice, who is an operator.
pub(crate) fn alice() -> Scenario {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
}

/// [`alice`] and bob.
pub(crate) fn two_players() -> Scenario {
    alice().player("bob")
}

/// Alice types `lines` from step 10 on, `apart` steps one after another.
pub(crate) fn typed(mut scenario: Scenario, apart: u64, lines: &[&str]) -> Scenario {
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * apart, "alice", Action::Command((*line).into()));
    }
    scenario
}

#[test]
fn difficulty_and_weather_answer_with_vanillas_words() {
    alice()
        .at(10, "alice", Action::Command("difficulty hard".into()))
        .at(15, "alice", Action::Command("difficulty".into()))
        .at(20, "alice", Action::Command("difficulty hard".into()))
        .at(25, "alice", Action::Command("weather thunder 100s".into()))
        .steps(35)
        .assert(|view| {
            assert_said(
                &said(view, "alice"),
                &[
                    "The difficulty has been set to Hard",
                    "The difficulty is Hard",
                    "it is already set to hard",
                    "Set the weather to rain & thunder",
                ],
            );
        });
}

#[test]
fn game_rules_and_the_world_spawn_answer_with_vanillas_words() {
    alice()
        .at(
            10,
            "alice",
            Action::Command("gamerule keep_inventory true".into()),
        )
        .at(
            15,
            "alice",
            Action::Command("gamerule keep_inventory".into()),
        )
        .at(20, "alice", Action::Command("setworldspawn 1 80 2".into()))
        .steps(30)
        .assert(|view| {
            assert_said(
                &said(view, "alice"),
                &[
                    "keep_inventory is now set to: true",
                    "keep_inventory is currently set to: true",
                    "Set the world spawn point to 1, 80, 2",
                ],
            );
        });
}

#[test]
fn the_world_border_answers_with_vanillas_words() {
    let lines = [
        "worldborder set 100",
        "worldborder add 10 2s",
        "worldborder center 8 8",
        "worldborder damage amount 1.5",
        "worldborder warning time 10s",
        "worldborder warning time 10s",
    ];
    typed(alice(), 5, &lines).steps(50).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Set the world border to 100.0 block(s) wide",
                "Growing the world border to 110.0 block(s) wide over 2 second(s)",
                "Set the center of the world border to 8.50, 8.50",
                "Set the world border damage to 1.50 per block each second",
                "Set the world border warning time to 10 second(s)",
                "Nothing changed. The world border warning is already that amount of time",
            ],
        );
    });
}

#[test]
fn players_get_items_effects_and_a_game_mode_with_vanillas_words() {
    let lines = [
        "give alice diamond 70",
        "effect give alice minecraft:speed 30",
        "effect clear alice minecraft:speed",
        "effect clear alice",
        "gamemode creative",
    ];
    typed(alice(), 5, &lines).steps(45).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Gave 70 minecraft:diamond to alice",
                "Applied effect speed to alice",
                "Removed effect speed from alice",
                "Target has no effects to remove",
                "Set alice's game mode to creative",
            ],
        );
    });
}

#[test]
fn players_are_cleared_and_sent_messages_and_sounds() {
    let lines = [
        "give alice diamond 5",
        "clear alice diamond 0",
        "clear alice diamond 2",
        "clear",
        "clear",
        "tellraw alice {text:'hello there'}",
        "playsound block.note_block.bell block alice",
        "stopsound alice block",
    ];
    typed(alice(), 5, &lines).steps(60).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Found 5 matching item(s) on player alice",
                "Removed 2 item(s) from player alice",
                "Removed 3 item(s) from player alice",
                "No items were found on player alice",
                "hello there",
                "Played sound minecraft:block.note_block.bell to alice",
                "Stopped all 'block' sounds",
            ],
        );
    });
}

#[test]
fn chat_the_seed_and_the_time_answer_with_vanillas_words() {
    let lines = [
        "say hi all",
        "me waves",
        "tell bob psst",
        "seed",
        "time set noon",
        "time add 100",
        "time query daytime",
        "time query gametime",
    ];
    typed(two_players(), 5, &lines).steps(65).assert(|view| {
        let alice = said(view, "alice");
        let bob = said(view, "bob");
        assert_said(
            &alice,
            &[
                "[alice] hi all",
                "* alice waves",
                "You whisper to bob: psst",
                "Seed: [",
                "Set the time to 6000",
                "The time is ",
            ],
        );
        assert_said(&bob, &["[alice] hi all", "alice whispers to you: psst"]);
    });
}

/// Orewyn's own commands answer with much the same words, so this asks for what only the
/// plugin of the part says.
#[test]
fn the_commands_of_the_package_replace_those_of_orewyn() {
    alice()
        .at(10, "alice", Action::Command("summon pig 2 100 2".into()))
        .at(
            20,
            "alice",
            Action::Command("tp @e[type=pig] 1 40000000 1".into()),
        )
        .steps(30)
        .assert(|view| {
            let said = said(view, "alice");
            // Orewyn's own command takes this position.
            assert!(
                said.contains("Invalid position for teleportation"),
                "{said}"
            );
        });
}
