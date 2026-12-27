//! What a player sees of `/kill` and `/damage`.

use orewyn::test::prelude::*;

use crate::commands::said;

#[test]
fn damage_and_kill_hurt_with_vanillas_words() {
    let mut scenario = Scenario::new()
        .plugin_under_test()
        .arena()
        .player("alice")
        .operator("alice", 4)
        .player("bob");
    let lines = [
        "damage bob 2",
        "damage bob 1 minecraft:nonsense",
        "gamemode creative bob",
        "damage bob 1",
        "gamemode survival bob",
        "damage bob 1 minecraft:cactus at 0 100 0",
        "damage bob 5000 player_attack by alice from alice",
        // Where alice stands, so that it does not fall to its death first.
        "summon pig",
        "kill @e[type=pig]",
        "kill",
    ];
    for (i, line) in (0..).zip(lines) {
        scenario = scenario.at(10 + i * 20, "alice", Action::Command(line.into()));
    }
    scenario.steps(220).assert(|view| {
        eprintln!("DBG {:?}", view.statuses());
        let said = said(view, "alice");
        for message in [
            "Applied 2.0 damage to bob",
            "Applied 1.0 damage to bob",
            "Can't find element 'minecraft:nonsense'",
            "Target is invulnerable to the given damage type",
            "Applied 5000.0 damage to bob",
            // The death messages, which the client translates.
            "death.attack.player(bob,alice)",
            "Killed minecraft:pig",
            "Killed alice",
            "death.attack.genericKill(alice)",
        ] {
            assert!(said.contains(message), "{message}: {said}");
        }
    });
}
