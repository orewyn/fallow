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
