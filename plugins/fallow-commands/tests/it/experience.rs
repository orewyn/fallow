//! What a player sees of `/experience` and `/xp`.

use orewyn::test::prelude::*;

use crate::commands::said;

#[test]
fn experience_moves_the_bar_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
    let lines = [
        "xp add bob 10",
        "xp query bob levels",
        "experience query bob points",
        "experience add bob -5 points",
        "xp query bob points",
        "experience add @a 3 levels",
        "xp set bob 30 levels",
        "xp set bob 111 points",
        "xp query bob points",
        "xp set bob 112 points",
        "xp add bob -100 levels",
        "xp query bob levels",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 10, "alice", Action::Command(line.into()));
    }
    // The console and RCON run a command the same way, with no player behind it.
    scenario = scenario.console(140, "xp add bob 7 levels").at(
        150,
        "alice",
        Action::Command("xp query bob levels".into()),
    );
    scenario.steps(160).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Gave 10 experience points to bob",
            "bob has 1 experience levels",
            "bob has 3 experience points",
            "Gave -5 experience points to bob",
            "bob has 5 experience points",
            "Gave 3 experience levels to 2 players",
            "Set 30 experience levels on bob",
            "Set 111 experience points on bob",
            "bob has 111 experience points",
            "Cannot set experience points above the maximum points",
            "Gave -100 experience levels to bob",
            "bob has 0 experience levels",
            "bob has 7 experience levels",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
        let bar: Vec<&str> = view
            .log()
            .of_kind("experience")
            .into_iter()
            .filter(|o| o.subject == "bob")
            .map(|o| o.value.as_str())
            .collect();
        // Level and total, as bob's client holds them.
        for seen in ["1 10", "30 10", "7 10"] {
            assert!(bar.iter().any(|b| b.ends_with(seen)), "{seen}: {bar:?}");
        }
    });
}
