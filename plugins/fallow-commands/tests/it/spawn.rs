//! What `/spawnpoint` answers. The harness sends no respawn request, so where the player then
//! appears is Orewyn's to test.

use crate::commands::{assert_said, said, two_players, typed};

#[test]
fn a_spawn_point_is_set_with_vanillas_words() {
    let scenario = two_players().console(25, "spawnpoint bob 7 101 8 -45 0");
    let lines = ["spawnpoint alice 1 101 2", "spawnpoint @a 3 101 4 270 30"];
    typed(scenario, 5, &lines).steps(35).assert(|view| {
        assert_said(
            &said(view, "alice"),
            &[
                "Set spawn point to 1, 101, 2 [0.0, 0.0] in orewyn:world for alice",
                "Set spawn point to 3, 101, 4 [-90.0, 30.0] in orewyn:world for 2 players",
                "Set spawn point to 7, 101, 8 [-45.0, 0.0] in orewyn:world for bob",
            ],
        );
    });
}
