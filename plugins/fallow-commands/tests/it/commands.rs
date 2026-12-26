//! What a player sees of the commands that the part takes over.

use orewyn::test::prelude::*;

fn said(view: &View, player: &str) -> String {
    format!("{:?}", view.messages(player))
}

#[test]
fn difficulty_and_weather_answer_with_vanillas_words() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .at(10, "alice", Action::Command("difficulty hard".into()))
        .at(15, "alice", Action::Command("difficulty".into()))
        .at(20, "alice", Action::Command("difficulty hard".into()))
        .at(25, "alice", Action::Command("weather thunder 100s".into()))
        .steps(35)
        .assert(|view| {
            let said = said(view, "alice");
            for message in [
                "The difficulty has been set to Hard",
                "The difficulty is Hard",
                "it is already set to hard",
                "Set the weather to rain & thunder",
            ] {
                assert!(said.contains(message), "{message}: {said}");
            }
        });
}

#[test]
fn game_rules_and_the_world_spawn_answer_with_vanillas_words() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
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
            let said = said(view, "alice");
            for message in [
                "keep_inventory is now set to: true",
                "keep_inventory is currently set to: true",
                "Set the world spawn point to 1, 80, 2",
            ] {
                assert!(said.contains(message), "{message}: {said}");
            }
        });
}

#[test]
fn the_world_border_answers_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let lines = [
        "worldborder set 100",
        "worldborder add 10 2s",
        "worldborder center 8 8",
        "worldborder damage amount 1.5",
        "worldborder warning time 10s",
        "worldborder warning time 10s",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(50).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Set the world border to 100.0 block(s) wide",
            "Growing the world border to 110.0 block(s) wide over 2 second(s)",
            "Set the center of the world border to 8.50, 8.50",
            "Set the world border damage to 1.50 per block each second",
            "Set the world border warning time to 10 second(s)",
            "Nothing changed. The world border warning is already that amount of time",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn players_get_items_effects_and_a_game_mode_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let lines = [
        "give alice diamond 70",
        "effect give alice minecraft:speed 30",
        "effect clear alice minecraft:speed",
        "effect clear alice",
        "gamemode creative",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(45).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Gave 70 minecraft:diamond to alice",
            "Applied effect speed to alice",
            "Removed effect speed from alice",
            "Target has no effects to remove",
            "Set alice's game mode to creative",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn players_are_cleared_and_sent_messages_and_sounds() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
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
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(60).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Found 5 matching item(s) on player alice",
            "Removed 2 item(s) from player alice",
            "Removed 3 item(s) from player alice",
            "No items were found on player alice",
            "hello there",
            "Played sound minecraft:block.note_block.bell to alice",
            "Stopped all 'block' sounds",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn chat_the_seed_and_the_time_answer_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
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
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(65).assert(|view| {
        let alice = said(view, "alice");
        let bob = said(view, "bob");
        for message in [
            "[alice] hi all",
            "* alice waves",
            "You whisper to bob: psst",
            "Seed: [",
            "Set the time to 6000",
            "The time is ",
        ] {
            assert!(alice.contains(message), "{message}: {alice}");
        }
        for message in ["[alice] hi all", "alice whispers to you: psst"] {
            assert!(bob.contains(message), "{message}: {bob}");
        }
    });
}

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
