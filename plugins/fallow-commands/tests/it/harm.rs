//! What a player sees of `/kill` and `/damage`.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn damage_and_kill_hurt_with_vanillas_words() {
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
    typed(two_players(), 20, &lines).steps(220).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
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
            ],
        );
    });
}
