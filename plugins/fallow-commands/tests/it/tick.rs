//! What a player sees of `/tick`.

use orewyn::test::prelude::*;

use crate::commands::said;

/// Runs `lines` as an operator, one every five steps, and asserts that the
/// player hears each message.
fn answered(lines: &[&str], messages: &'static [&str]) {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4);
    let mut at = 10;
    for line in lines {
        scenario = scenario.at(at, "alice", Action::Command((*line).into()));
        at += 5;
    }
    scenario.steps(at + 20).assert(move |view| {
        let said = said(view, "alice");
        for message in messages {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}

#[test]
fn a_frozen_game_is_stepped_with_vanillas_words() {
    answered(
        &[
            "tick step",
            "tick freeze",
            "tick step 100",
            "tick step stop",
            "tick step stop",
            "tick query",
            "tick unfreeze",
        ],
        &[
            "Unable to step the game - the game must be frozen first",
            "The game is frozen",
            "Stepping 100 tick(s)",
            "Interrupted the current tick step",
            "No tick step in progress",
            "Target tick rate: 20.0 per second.",
            "The game is running normally",
        ],
    );
}

#[test]
fn a_sprint_reports_its_time_and_stops_with_vanillas_words() {
    answered(
        &[
            "tick rate 40",
            "tick sprint 6",
            "tick sprint stop",
            "tick sprint 100d",
            "tick sprint stop",
        ],
        &[
            "Set the target tick rate to 40.0 per second",
            "The game is sprinting",
            "Sprint completed with ",
            "No tick sprint in progress",
            "Interrupted the current tick sprint",
        ],
    );
}
