//! What a player sees of the zombies of the example.

use orewyn::test::prelude::*;

#[test]
fn a_zombie_comes_from_farther_than_a_vanilla_one_sees() {
    Scenario::new()
        .plugin_under_test()
        .arena()
        .mobs("example:horde")
        .player("alice")
        .watch_entities("alice")
        .console(1, "gamemode survival alice")
        .console(1, "difficulty hard")
        .console(1, "time set midnight")
        .console(1, "gamerule spawn_mobs false")
        .console(1, "fill 0 63 -1 45 63 1 minecraft:stone")
        .console(2, "summon minecraft:zombie 42.5 64 0.5 {IsBaby:0b}")
        .steps(300)
        .assert(|view| {
            let seen = view.entities("alice");
            assert!(
                view.reached("alice", "zombie", [0.5, 64.0, 0.5], 3.0)
                    .is_some(),
                "{seen:?}"
            );
        });
}
