//! What `/spawnpoint` answers. The harness sends no respawn request, so where the player then
//! appears is orewyn's to test.

use orewyn::test::prelude::*;

use crate::commands::said;

#[test]
fn a_spawn_point_is_set_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob")
        .console(25, "spawnpoint bob 7 101 8 -45 0");
    let lines = ["spawnpoint alice 1 101 2", "spawnpoint @a 3 101 4 270 30"];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 5, "alice", Action::Command(line.into()));
    }
    scenario.steps(35).assert(|view| {
        let said = said(view, "alice");
        for message in [
            "Set spawn point to 1, 101, 2 [0.0, 0.0] in orewyn:world for alice",
            "Set spawn point to 3, 101, 4 [-90.0, 30.0] in orewyn:world for 2 players",
            "Set spawn point to 7, 101, 8 [-45.0, 0.0] in orewyn:world for bob",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}
